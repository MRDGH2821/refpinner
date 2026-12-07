use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::config::BackupPolicy;

use crate::discover::Scan;
use crate::edit::{self, Edit};
use crate::lint::{display, fail};
use crate::reference::{Kind, Reference, State};
use crate::registry::Registry;
use crate::resolve::{Remote, Resolution, Resolver};
use crate::settings::Actions;
use crate::{image, lint, write};

/// Exit status when every reference resolved.
const OK: u8 = 0;
/// Exit status when a file or reference could not be processed.
const ERROR: u8 = 2;

/// A previewed edit of one reference.
pub struct Change {
    /// What changes, shown after the reference in the preview; empty for a pin.
    pub summary: String,
    /// Edits of the file's original text.
    pub edits: Vec<Edit>,
    /// The reference's new value, which the write checks the edited file holds.
    pub value: String,
}

struct PendingFile {
    path: PathBuf,
    shown: String,
    source: String,
    backup_policy: BackupPolicy,
    changes: Vec<(usize, write::Value, Vec<Edit>)>,
}

/// Previews pins for the unpinned references in the files selected by `scan`.
///
/// With `write`, each file's pins are applied using `backup_override` or project settings.
/// When stdin is a terminal the user picks each pin; otherwise every pin that resolved is applied.
pub fn run(
    scan: &Scan,
    write: bool,
    backup_override: Option<BackupPolicy>,
    settings: &Actions,
) -> ExitCode {
    let mut resolver = Resolver::default();
    let mut registry = Registry::from_env();
    let mut gitlab = crate::gitlab_resolve::GitLab::from_env();
    apply(
        scan,
        write,
        backup_override,
        State::Unpinned,
        "pin",
        |input, source, reference| {
            if reference.kind == Kind::Image {
                return image_change(source, reference, &mut registry).map(Some);
            }
            if reference.kind == Kind::GitLab {
                return crate::gitlab::plan(source, reference, &mut gitlab).map(Some);
            }
            let (remote, action) = resolver.action(input, reference, settings)?;
            let edits = edits(source, reference, remote, &action)?;
            // `edits` succeeded, so the text has an `@` and edit 0 is the commit.
            let action = reference.text.rsplit_once('@').map_or("", |(a, _)| a);
            let value = format!("{action}@{}", edits[0].text);
            Ok(Some(Change {
                summary: String::new(),
                edits,
                value,
            }))
        },
    )
}

/// Previews the change `plan` returns for each `target` reference in the files selected by
/// `scan`; `None` means the reference needs no change.
///
/// With `write`, each file's changes are applied using `backup_override` or project settings.
/// When stdin is a terminal the user picks each `noun`; otherwise every change that resolved is
/// applied.
pub fn apply(
    scan: &Scan,
    write: bool,
    backup_override: Option<BackupPolicy>,
    target: State,
    noun: &str,
    mut plan: impl FnMut(&crate::discover::Input, &str, &Reference) -> Result<Option<Change>, String>,
) -> ExitCode {
    let (root, discovery) = match lint::discovery(scan) {
        Ok(loaded) => loaded,
        Err(error) => return fail(&error),
    };
    let root = &root;
    for skip in &discovery.warnings {
        println!("{}: warning: {}", skip.path, skip.message);
    }
    let interactive = write && io::stdin().is_terminal();
    let select_updates = interactive && noun == "update";
    let mut pending = Vec::new();
    let mut options = Vec::new();
    let mut vcs = crate::vcs::Detector::default();
    let mut status = OK;
    for input in discovery.files {
        let file = &input.path;
        let shown = display(file.strip_prefix(root).unwrap_or(file));
        let parsed = fs::read_to_string(file)
            .map_err(|error| error.to_string())
            .and_then(|source| {
                let references =
                    lint::references(input.platform, &source).map_err(|error| error.to_string())?;
                Ok((source, references))
            });
        let (source, references) = match parsed {
            Ok(parsed) => parsed,
            Err(error) => {
                eprintln!("refpinner: {shown}: {error}");
                status = ERROR;
                continue;
            }
        };
        // Editing a file with anchors or aliases could change other nodes that share them.
        let aliased = references
            .iter()
            .any(|r| r.state == State::Warning && r.text.starts_with("unsupported YAML "));
        let mut chosen = Vec::new();
        let mut values = Vec::new();
        let mut changes = Vec::new();
        for reference in &references {
            if !input.settings.includes(reference, scan.scan_excluded) {
                continue;
            }
            let location = format!("{shown}:{}:{}", reference.line, reference.column);
            match reference.state {
                State::Warning => {
                    println!("{location}: warning {}", reference.text);
                    continue;
                }
                state if state != target => continue,
                _ if aliased => {
                    eprintln!(
                        "refpinner: {location}: {}: not edited because the file uses YAML anchors or aliases",
                        reference.text
                    );
                    status = ERROR;
                    continue;
                }
                _ => {}
            }
            match plan(&input, &source, reference) {
                Ok(Some(change)) => {
                    let mut header = format!("{location}: {}", reference.text);
                    if !change.summary.is_empty() {
                        header = format!("{header}: {}", change.summary);
                    }
                    preview(&header, &source, reference, &change.edits);
                    if write && (select_updates || !interactive || confirm(noun)) {
                        let value = if reference.kind == crate::reference::Kind::GitLab
                            && !reference.text.contains('@')
                        {
                            write::Value::GitLabRef(reference.line, reference.column, change.value)
                        } else {
                            write::Value::Scalar(reference.line, reference.column, change.value)
                        };
                        if select_updates {
                            options.push(header);
                            changes.push((options.len(), value, change.edits));
                        } else {
                            values.push(value);
                            chosen.extend(change.edits);
                        }
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    eprintln!("refpinner: {location}: {}: {error}", reference.text);
                    status = ERROR;
                }
            }
        }
        let backup_policy = backup_override
            .or(input.settings.backup)
            .unwrap_or_default();
        if select_updates && !changes.is_empty() {
            pending.push(PendingFile {
                path: file.clone(),
                shown,
                source,
                backup_policy,
                changes,
            });
            continue;
        }
        if chosen.is_empty() {
            continue;
        }
        if !write_and_report(
            file,
            &shown,
            root,
            &source,
            &chosen,
            &values,
            backup_policy,
            &mut vcs,
        ) {
            status = ERROR;
        }
    }
    if !options.is_empty() {
        let selected = select(&options);
        for file in pending {
            let mut edits = Vec::new();
            let mut values = Vec::new();
            for (number, value, change) in file.changes {
                if selected.contains(&number) {
                    values.push(value);
                    edits.extend(change);
                }
            }
            if edits.is_empty() {
                continue;
            }
            if !write_and_report(
                &file.path,
                &file.shown,
                root,
                &file.source,
                &edits,
                &values,
                file.backup_policy,
                &mut vcs,
            ) {
                status = ERROR;
            }
        }
    }
    ExitCode::from(status)
}

#[allow(clippy::too_many_arguments)]
fn write_and_report(
    path: &Path,
    shown: &str,
    root: &Path,
    source: &str,
    edits: &[Edit],
    values: &[write::Value],
    policy: BackupPolicy,
    vcs: &mut crate::vcs::Detector,
) -> bool {
    let create_backup = should_backup(policy, path, vcs);
    match write::replace(path, source, edits, values, create_backup) {
        Ok(Some(backup)) => {
            println!(
                "wrote {shown} (backup {})",
                display(backup.strip_prefix(root).unwrap_or(&backup))
            );
            true
        }
        Ok(None) => {
            println!("wrote {shown}");
            true
        }
        Err(error) => {
            eprintln!("refpinner: {shown}: not written: {error}");
            false
        }
    }
}

fn should_backup(policy: BackupPolicy, file: &Path, vcs: &mut crate::vcs::Detector) -> bool {
    match policy {
        BackupPolicy::Always => true,
        BackupPolicy::Never => false,
        BackupPolicy::Auto => !vcs.is_tracked(file),
    }
}

fn select(options: &[String]) -> Vec<usize> {
    eprintln!("Available updates:");
    for (index, option) in options.iter().enumerate() {
        eprintln!("  {}. {option}", index + 1);
    }
    loop {
        eprint!("Select updates (numbers separated by spaces, all, or none) [none]: ");
        let _ = io::stderr().flush();
        let mut answer = String::new();
        if io::stdin().lock().read_line(&mut answer).unwrap_or(0) == 0 {
            return Vec::new();
        }
        let answer = answer.trim();
        if answer.is_empty() || answer.eq_ignore_ascii_case("none") {
            return Vec::new();
        }
        if answer.eq_ignore_ascii_case("all") {
            return (1..=options.len()).collect();
        }
        let numbers: Option<Vec<usize>> = answer
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .map(|s| {
                s.parse::<usize>()
                    .ok()
                    .filter(|n| (1..=options.len()).contains(n))
            })
            .collect();
        if let Some(numbers) = numbers.filter(|n| !n.is_empty()) {
            return numbers;
        }
        eprintln!("Enter valid update numbers, all, or none.");
    }
}

/// Asks whether to apply the `noun` just previewed; anything but `y` or `yes` declines.
fn confirm(noun: &str) -> bool {
    eprint!("apply this {noun}? [y/N] ");
    let _ = io::stderr().flush();
    let mut answer = String::new();
    io::stdin().lock().read_line(&mut answer).is_ok()
        && matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// Computes the edits that pin `reference` to the commit its revision names now.
///
/// The value keeps its quoting. The annotation goes after the value, before any comment.
pub fn edits(
    source: &str,
    reference: &Reference,
    remote: &mut Remote,
    action: &str,
) -> Result<Vec<Edit>, String> {
    let quoted = quoted(source, reference)?;
    let after = &source[reference.span.end..line_end(source, reference.span.end)];
    if !(after.trim().is_empty() || after.trim_start().starts_with('#')) {
        return Err(String::from(
            "cannot annotate a reference followed by other content",
        ));
    }
    let (_, revision) = reference
        .text
        .rsplit_once('@')
        .ok_or("reference has no @revision")?;
    let resolution = remote.resolve(action, revision)?;
    let revision_end = reference.span.end - usize::from(quoted);
    Ok(vec![
        Edit {
            start: revision_end - revision.len(),
            end: revision_end,
            text: resolution.commit.clone(),
        },
        Edit {
            start: reference.span.end,
            end: reference.span.end,
            text: format!(" # {}", annotation(revision, &resolution)),
        },
    ])
}

/// Computes the pin of an image `reference` to the digest its tag names now.
///
/// The tag stays in the value as the annotation, `name:tag@sha256:...`; an implicit tag is
/// written out as `:latest`. The value keeps its quoting and any comment.
fn image_change(
    source: &str,
    reference: &Reference,
    registry: &mut Registry,
) -> Result<Change, String> {
    let quoted = quoted(source, reference)?;
    let name = image::parse(&reference.text)?;
    let digest = registry.resolve(&name)?;
    let tag = if name.tag.is_none() { ":latest" } else { "" };
    let text = format!("{tag}@{digest}");
    let end = reference.span.end - usize::from(quoted);
    Ok(Change {
        summary: String::new(),
        value: format!("{}{text}", reference.text),
        edits: vec![Edit {
            start: end,
            end,
            text,
        }],
    })
}

/// Reports whether the value of `reference` is quoted; fails when the source spells it
/// differently from its text, such as with escapes or line breaks.
fn quoted(source: &str, reference: &Reference) -> Result<bool, String> {
    let raw = &source[reference.span.clone()];
    let quoted = raw.starts_with(['"', '\'']);
    let inner = if quoted { &raw[1..raw.len() - 1] } else { raw };
    if inner != reference.text {
        return Err(String::from(
            "cannot edit a reference with escapes or line breaks",
        ));
    }
    Ok(quoted)
}

/// Records the exact version when known and the source track when it differs.
fn annotation(revision: &str, resolution: &Resolution) -> String {
    match &resolution.version {
        Some(version) if version == revision => version.clone(),
        Some(version) => format!("{version} (track: {revision})"),
        None => revision.to_owned(),
    }
}

/// Prints `header` and the reference's line before and after the edits.
fn preview(header: &str, source: &str, reference: &Reference, edits: &[Edit]) {
    let start = source[..reference.span.start]
        .rfind('\n')
        .map_or(0, |newline| newline + 1);
    let end = line_end(source, reference.span.end);
    let shifted: Vec<Edit> = edits
        .iter()
        .map(|edit| Edit {
            start: edit.start - start,
            end: edit.end - start,
            text: edit.text.clone(),
        })
        .collect();
    let line = &source[start..end];
    println!("{header}");
    println!("-{line}");
    println!("+{}", edit::apply(line, &shifted));
}

/// Byte offset of the end of the line holding `offset`, before any `\r\n` or `\n`.
pub fn line_end(source: &str, offset: usize) -> usize {
    let end = source[offset..]
        .find('\n')
        .map_or(source.len(), |newline| offset + newline);
    if source[..end].ends_with('\r') {
        end - 1
    } else {
        end
    }
}

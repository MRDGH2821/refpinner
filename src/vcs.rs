use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GIT_ENV_OVERRIDES: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Vcs {
    Git,
    Svn,
    Jj,
    Hg,
    Sl,
    Bzr,
    Darcs,
    Fossil,
}

const MARKERS: [(&str, Vcs); 9] = [
    (".git", Vcs::Git),
    (".svn", Vcs::Svn),
    (".jj", Vcs::Jj),
    (".hg", Vcs::Hg),
    (".sl", Vcs::Sl),
    (".bzr", Vcs::Bzr),
    ("_darcs", Vcs::Darcs),
    (".fslckout", Vcs::Fossil),
    ("_FOSSIL_", Vcs::Fossil),
];

/// Resolves whether target files are actively tracked by a nearby VCS, caching ancestor
/// marker lookups and unavailable binaries across a single `pin`/`update` run.
#[derive(Default)]
pub struct Detector {
    roots: HashMap<PathBuf, Option<(PathBuf, Vec<Vcs>)>>,
    missing: HashSet<Vcs>,
    darcs_files: HashMap<PathBuf, Option<HashSet<String>>>,
}

impl Detector {
    /// Returns `true` when `file` sits under an active VCS marker and that VCS confirms the
    /// file is tracked. Returns `false` on missing markers, missing CLIs, or errors so
    /// callers fall back to creating a backup.
    pub fn is_tracked(&mut self, file: &Path) -> bool {
        let Some(dir) = file.parent() else {
            return false;
        };
        let Some((root, markers)) = self.nearest_markers(dir).cloned() else {
            return false;
        };
        let Ok(rel) = file.strip_prefix(&root) else {
            return false;
        };
        markers
            .into_iter()
            .any(|vcs| self.is_tracked_by(vcs, &root, rel))
    }

    fn nearest_markers(&mut self, dir: &Path) -> Option<&(PathBuf, Vec<Vcs>)> {
        if !self.roots.contains_key(dir) {
            let found = dir.ancestors().find_map(|ancestor| {
                let mut matched = Vec::new();
                for (marker, vcs) in MARKERS {
                    if ancestor.join(marker).symlink_metadata().is_ok() && !matched.contains(&vcs) {
                        matched.push(vcs);
                    }
                }
                (!matched.is_empty()).then(|| (ancestor.to_path_buf(), matched))
            });
            self.roots.insert(dir.to_path_buf(), found);
        }
        self.roots.get(dir).and_then(Option::as_ref)
    }

    fn is_tracked_by(&mut self, vcs: Vcs, root: &Path, rel: &Path) -> bool {
        if self.missing.contains(&vcs) {
            return false;
        }
        let result = match vcs {
            Vcs::Darcs => return self.is_darcs_tracked(root, rel),
            Vcs::Git => run_git(root, rel),
            Vcs::Svn => run_vcs("svn", root, &["info", "--non-interactive", "--"], rel),
            Vcs::Jj => run_vcs(
                "jj",
                root,
                &[
                    "--repository",
                    ".",
                    "--ignore-working-copy",
                    "file",
                    "list",
                    "--",
                ],
                rel,
            ),
            Vcs::Hg => run_hg_like("hg", root, rel),
            Vcs::Sl => run_hg_like("sl", root, rel),
            Vcs::Bzr => run_bzr(root, rel),
            Vcs::Fossil => run_vcs("fossil", root, &["ls", "--"], rel),
        };
        let output = match result {
            Ok(output) => output,
            Err(error) => {
                if error.kind() == io::ErrorKind::NotFound {
                    self.missing.insert(vcs);
                }
                return false;
            }
        };
        if !output.status.success() {
            return false;
        }
        match vcs {
            Vcs::Git | Vcs::Svn => true,
            Vcs::Jj | Vcs::Hg | Vcs::Sl | Vcs::Bzr | Vcs::Fossil => {
                !String::from_utf8_lossy(&output.stdout).trim().is_empty()
            }
            Vcs::Darcs => unreachable!("returned in first match"),
        }
    }

    fn is_darcs_tracked(&mut self, root: &Path, rel: &Path) -> bool {
        if !self.darcs_files.contains_key(root) {
            let loaded = match Command::new("darcs")
                .current_dir(root)
                .args(["show", "files", "--no-directories"])
                .output()
            {
                Ok(output) if output.status.success() => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let files = stdout
                        .lines()
                        .map(|line| {
                            let line = line.trim();
                            line.strip_prefix("./").unwrap_or(line).to_owned()
                        })
                        .filter(|line| !line.is_empty())
                        .collect();
                    Some(files)
                }
                Ok(_) => None,
                Err(error) => {
                    if error.kind() == io::ErrorKind::NotFound {
                        self.missing.insert(Vcs::Darcs);
                    }
                    None
                }
            };
            self.darcs_files.insert(root.to_path_buf(), loaded);
        }
        let target = slash_path(rel);
        self.darcs_files
            .get(root)
            .and_then(Option::as_ref)
            .is_some_and(|files| files.contains(&target))
    }
}

fn run_git(root: &Path, rel: &Path) -> io::Result<Output> {
    let mut command = Command::new("git");
    command
        .current_dir(root)
        .args(["-C", ".", "ls-files", "--error-unmatch", "--"])
        .arg(rel);
    for key in GIT_ENV_OVERRIDES {
        command.env_remove(key);
    }
    command.output()
}

fn run_hg_like(bin: &str, root: &Path, rel: &Path) -> io::Result<Output> {
    Command::new(bin)
        .current_dir(root)
        .env("HGPLAIN", "1")
        .args(["status", "-m", "-a", "-c", "--"])
        .arg(rel)
        .output()
}

fn run_bzr(root: &Path, rel: &Path) -> io::Result<Output> {
    match run_vcs("brz", root, &["ls", "--versioned", "--"], rel) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            run_vcs("bzr", root, &["ls", "--versioned", "--"], rel)
        }
        other => other,
    }
}

fn run_vcs(bin: &str, root: &Path, args: &[&str], rel: &Path) -> io::Result<Output> {
    Command::new(bin)
        .current_dir(root)
        .args(args)
        .arg(rel)
        .output()
}

fn slash_path(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

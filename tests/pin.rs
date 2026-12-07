mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::Forge;

/// Routes for `actions/setup-node`: tag `v4` and annotated tag `v4.2.1` share commit `1111…`.
fn setup_node() -> Vec<(&'static str, u16, &'static str)> {
    vec![
        (
            "/repos/actions/setup-node/git/ref/tags/v4",
            200,
            r#"{"ref":"refs/tags/v4","object":{"sha":"1111111111111111111111111111111111111111","type":"commit"}}"#,
        ),
        (
            "/repos/actions/setup-node/git/matching-refs/tags/v4.",
            200,
            concat!(
                r#"[{"ref":"refs/tags/v4.0.0","object":{"sha":"2222222222222222222222222222222222222222","type":"commit"}},"#,
                r#"{"ref":"refs/tags/v4.2.1","object":{"sha":"3333333333333333333333333333333333333333","type":"tag"}}]"#,
            ),
        ),
        (
            "/repos/actions/setup-node/git/tags/3333333333333333333333333333333333333333",
            200,
            r#"{"sha":"3333333333333333333333333333333333333333","object":{"sha":"1111111111111111111111111111111111111111","type":"commit"}}"#,
        ),
    ]
}

/// Builds a fresh project under the system temporary directory; paths are relative to the project root.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir()
        .join(format!("refpinner-pin-{}", std::process::id()))
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    for (file, body) in files {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create project");
        std::fs::write(path, body).expect("write file");
    }
    root
}

fn pin(dir: &Path, forge: &Forge) -> Output {
    refpinner(dir, forge, &["pin"])
}

fn refpinner_command(dir: &Path, forge: &Forge, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_refpinner"));
    command
        .args(args)
        .current_dir(dir)
        .env("REFPINNER_GITHUB_API_URL", &forge.url)
        .env("REFPINNER_GITLAB_API_URL", &forge.url);
    for proxy in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ] {
        command.env_remove(proxy);
    }
    command
}

fn refpinner(dir: &Path, forge: &Forge, args: &[&str]) -> Output {
    refpinner_command(dir, forge, args)
        .output()
        .expect("run refpinner")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn gitlab_local_include_is_previewed_and_written_with_backup() {
    let ci =
        "include:\n  - project: group/sub/project\n    ref: release/v1\n    file: /build.yml\n";
    let root = project(
        "gitlab-local-write",
        &[
            (".gitlab-ci.yml", "include: /ci/build.yml\n"),
            ("ci/build.yml", ci),
        ],
    );
    let forge = Forge::new(&[(
        "/projects/group%2Fsub%2Fproject/repository/commits/release%2Fv1?stats=false",
        200,
        r#"{"id":"1111111111111111111111111111111111111111"}"#,
    )]);
    let preview = pin(&root, &forge);
    assert_eq!(preview.status.code(), Some(0));
    assert!(stdout(&preview).contains("ci/build.yml"));
    assert_eq!(
        std::fs::read_to_string(root.join("ci/build.yml")).unwrap(),
        ci
    );
    let written = refpinner(&root, &forge, &["pin", "--write"]);
    assert_eq!(written.status.code(), Some(0));
    assert!(
        std::fs::read_to_string(root.join("ci/build.yml"))
            .unwrap()
            .contains("1111111111111111111111111111111111111111")
    );
    assert_eq!(
        std::fs::read_to_string(root.join("ci/build.yml.bkp")).unwrap(),
        ci
    );
}

#[test]
fn gitlab_selected_ref_preview_and_write_preserve_source_and_track() {
    let ci = concat!(
        "# café\r\n",
        "include:\r\n",
        "  - project: 'group/sub/project'\r\n",
        "    ref: \"release/v1\" # keep me\r\n",
        "    file: ['/a.yml', '/b.yml']\r\n",
    );
    let root = project("gitlab-selected", &[(".gitlab-ci.yml", ci)]);
    let forge = Forge::new(&[(
        "/projects/group%2Fsub%2Fproject/repository/commits/release%2Fv1?stats=false",
        200,
        r#"{"id":"1111111111111111111111111111111111111111"}"#,
    )]);
    let expected = ci.replace(
        "\"release/v1\"",
        "\"1111111111111111111111111111111111111111\" # release/v1",
    );

    let preview = pin(&root, &forge);
    assert_eq!(stderr(&preview), "");
    assert_eq!(preview.status.code(), Some(0));
    assert!(
        stdout(&preview).contains(
            "+    ref: \"1111111111111111111111111111111111111111\" # release/v1 # keep me"
        )
    );
    assert_eq!(
        std::fs::read_to_string(root.join(".gitlab-ci.yml")).unwrap(),
        ci
    );
    assert!(!root.join(".gitlab-ci.yml.bkp").exists());

    let written = refpinner(&root, &forge, &["pin", "--write"]);
    assert_eq!(stderr(&written), "");
    assert_eq!(written.status.code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(root.join(".gitlab-ci.yml")).unwrap(),
        expected
    );
    assert_eq!(
        std::fs::read_to_string(root.join(".gitlab-ci.yml.bkp")).unwrap(),
        ci
    );
    let repeated = refpinner(&root, &forge, &["pin", "--write"]);
    assert_eq!(repeated.status.code(), Some(0));
    assert_eq!(stdout(&repeated), "");
    assert_eq!(forge.total(), 2);
}

#[test]
fn gitlab_missing_refs_use_default_branch_and_validate_insertions() {
    for (name, ci, expected) in [
        (
            "block",
            "include:\n  - project: group/project # keep\n    file: /a.yml\n",
            "include:\n  - project: group/project # keep\n    ref: 1111111111111111111111111111111111111111 # main\n    file: /a.yml\n",
        ),
        (
            "single-crlf",
            "include:\r\n    project: group/project\r\n    file: /a.yml",
            "include:\r\n    project: group/project\r\n    ref: 1111111111111111111111111111111111111111 # main\r\n    file: /a.yml",
        ),
        (
            "flow",
            "include: {project: group/project, file: /a.yml}\n",
            "include: {project: group/project, ref: 1111111111111111111111111111111111111111 # main\n          , file: /a.yml}\n",
        ),
    ] {
        let root = project(&format!("gitlab-default-{name}"), &[(".gitlab-ci.yml", ci)]);
        let forge = Forge::new(&[
            (
                "/projects/group%2Fproject",
                200,
                r#"{"default_branch":"main"}"#,
            ),
            (
                "/projects/group%2Fproject/repository/commits/main?stats=false",
                200,
                r#"{"id":"1111111111111111111111111111111111111111"}"#,
            ),
        ]);
        let preview = pin(&root, &forge);
        assert_eq!(stderr(&preview), "", "{name}");
        assert_eq!(preview.status.code(), Some(0), "{name}");
        assert!(stdout(&preview).contains("# main"), "{name}");
        assert_eq!(
            std::fs::read_to_string(root.join(".gitlab-ci.yml")).unwrap(),
            ci
        );
        let output = refpinner(&root, &forge, &["pin", "--write"]);
        assert_eq!(stderr(&output), "", "{name}");
        assert_eq!(output.status.code(), Some(0), "{name}");
        assert_eq!(
            std::fs::read_to_string(root.join(".gitlab-ci.yml")).unwrap(),
            expected,
            "{name}"
        );
        assert_eq!(
            std::fs::read_to_string(root.join(".gitlab-ci.yml.bkp")).unwrap(),
            ci
        );
        let lint = refpinner(&root, &forge, &["lint"]);
        assert_eq!(lint.status.code(), Some(0), "{name}: {}", stderr(&lint));
        assert!(
            stdout(&lint).contains("pinned group/project@1111111111111111111111111111111111111111")
        );
        assert_eq!(forge.total(), 4);
    }
}

#[test]
fn preview_pins_floating_tag_with_exact_version_and_leaves_file_unchanged() {
    let workflow = concat!(
        "jobs:\n",
        "  build:\n",
        "    steps:\n",
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n",
        "      - uses: actions/setup-node@v4 # install node\n",
        "      - uses: ./.github/actions/local\n",
    );
    let root = project("tag", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&setup_node());

    let output = pin(&root, &forge);

    assert_eq!(stderr(&output), "");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concat!(
            ".github/workflows/ci.yml:5:15: actions/setup-node@v4\n",
            "-      - uses: actions/setup-node@v4 # install node\n",
            "+      - uses: actions/setup-node@1111111111111111111111111111111111111111 # v4.2.1 (track: v4) # install node\n",
        )
    );
    assert_eq!(
        std::fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("read workflow"),
        workflow
    );
    assert!(
        forge
            .requests
            .lock()
            .expect("request log")
            .iter()
            .all(|path| path.starts_with("/repos/actions/setup-node/")),
        "existing pins must not be resolved"
    );
}

#[test]
fn repeated_reference_resolves_once_and_reports_each_location() {
    let workflow = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: actions/setup-node@v4\n",
        "  b:\n",
        "    steps:\n",
        "      - uses: actions/setup-node@v4\n",
    );
    let root = project(
        "repeated",
        &[
            (".github/workflows/a.yml", workflow),
            (".github/workflows/b.yml", workflow),
        ],
    );
    let forge = Forge::new(&setup_node());

    let output = pin(&root, &forge);

    assert_eq!(output.status.code(), Some(0));
    let out = stdout(&output);
    let locations: Vec<&str> = out
        .lines()
        .filter(|line| !line.starts_with(['-', '+']))
        .collect();
    assert_eq!(
        locations,
        [
            ".github/workflows/a.yml:4:15: actions/setup-node@v4",
            ".github/workflows/a.yml:7:15: actions/setup-node@v4",
            ".github/workflows/b.yml:4:15: actions/setup-node@v4",
            ".github/workflows/b.yml:7:15: actions/setup-node@v4",
        ]
    );
    assert_eq!(forge.count("/repos/actions/setup-node/git/ref/tags/v4"), 1);
    assert_eq!(forge.total(), 3);
}

#[test]
fn branch_keeps_its_track_and_exact_tag_keeps_its_version() {
    let workflow = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: owner/tool/sub@main\n",
        "      - uses: owner/tool@v1.2.3\n",
    );
    let root = project("branch", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&[
        (
            "/repos/owner/tool/git/ref/heads/main",
            200,
            r#"{"ref":"refs/heads/main","object":{"sha":"4444444444444444444444444444444444444444","type":"commit"}}"#,
        ),
        (
            "/repos/owner/tool/git/ref/tags/v1.2.3",
            200,
            r#"{"ref":"refs/tags/v1.2.3","object":{"sha":"5555555555555555555555555555555555555555","type":"commit"}}"#,
        ),
    ]);

    let output = pin(&root, &forge);

    assert_eq!(stderr(&output), "");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concat!(
            ".github/workflows/ci.yml:4:15: owner/tool/sub@main\n",
            "-      - uses: owner/tool/sub@main\n",
            "+      - uses: owner/tool/sub@4444444444444444444444444444444444444444 # main\n",
            ".github/workflows/ci.yml:5:15: owner/tool@v1.2.3\n",
            "-      - uses: owner/tool@v1.2.3\n",
            "+      - uses: owner/tool@5555555555555555555555555555555555555555 # v1.2.3\n",
        )
    );
}

#[test]
fn failed_resolution_is_reported_without_suppressing_other_references() {
    let workflow = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: missing/action@v1\n",
        "      - uses: broken/action@v1\n",
        "      - uses: actions/setup-node@v4\n",
    );
    let root = project("failure", &[(".github/workflows/ci.yml", workflow)]);
    let mut routes = setup_node();
    routes.push((
        "/repos/broken/action/git/ref/tags/v1",
        403,
        r#"{"message":"API rate limit exceeded"}"#,
    ));
    let forge = Forge::new(&routes);

    let output = pin(&root, &forge);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        concat!(
            "refpinner: .github/workflows/ci.yml:4:15: missing/action@v1: no tag or branch named v1 in missing/action\n",
            "refpinner: .github/workflows/ci.yml:5:15: broken/action@v1: GitHub API returned HTTP 403 for /repos/broken/action/git/ref/tags/v1\n",
        )
    );
    assert!(
        stdout(&output).starts_with(".github/workflows/ci.yml:6:15: actions/setup-node@v4\n"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn preview_preserves_quotes_line_endings_and_non_ascii_text() {
    let workflow = concat!(
        "# 日本語のコメント\r\n",
        "jobs:\r\n",
        "  a:\r\n",
        "    steps:\r\n",
        "      - name: \"ビルド 🚀\"\r\n",
        "        uses: \"actions/setup-node@v4\"  # ノード\r\n",
        "      - uses: 'actions/setup-node@v4'\r\n",
    );
    let root = project("encoding", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&setup_node());

    let output = pin(&root, &forge);

    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        concat!(
            ".github/workflows/ci.yml:6:15: actions/setup-node@v4\n",
            "-        uses: \"actions/setup-node@v4\"  # ノード\n",
            "+        uses: \"actions/setup-node@1111111111111111111111111111111111111111\" # v4.2.1 (track: v4)  # ノード\n",
            ".github/workflows/ci.yml:7:15: actions/setup-node@v4\n",
            "-      - uses: 'actions/setup-node@v4'\n",
            "+      - uses: 'actions/setup-node@1111111111111111111111111111111111111111' # v4.2.1 (track: v4)\n",
        )
    );
}

#[test]
fn floating_tag_without_a_matching_exact_version_keeps_only_its_track() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: owner/tool@v2\n";
    let root = project("no-exact", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&[
        (
            "/repos/owner/tool/git/ref/tags/v2",
            200,
            r#"{"ref":"refs/tags/v2","object":{"sha":"6666666666666666666666666666666666666666","type":"commit"}}"#,
        ),
        (
            "/repos/owner/tool/git/matching-refs/tags/v2.",
            200,
            r#"[{"ref":"refs/tags/v2.0.0","object":{"sha":"7777777777777777777777777777777777777777","type":"commit"}}]"#,
        ),
    ]);

    let output = pin(&root, &forge);

    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        concat!(
            ".github/workflows/ci.yml:4:15: owner/tool@v2\n",
            "-      - uses: owner/tool@v2\n",
            "+      - uses: owner/tool@6666666666666666666666666666666666666666 # v2\n",
        )
    );
}

#[test]
fn reference_spelled_with_escapes_is_reported_and_not_resolved() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: \"actions/setup-node@\\x764\"\n";
    let root = project("escape", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&setup_node());

    let output = pin(&root, &forge);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        "refpinner: .github/workflows/ci.yml:4:15: actions/setup-node@v4: cannot edit a reference with escapes or line breaks\n"
    );
    assert_eq!(forge.total(), 0);
}

#[test]
fn reference_that_would_change_the_api_path_is_rejected_without_a_request() {
    let workflow = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: ../evil@v1\n",
        "      - uses: owner/tool@../../../user\n",
    );
    let root = project("traversal", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&[]);

    let output = pin(&root, &forge);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        concat!(
            "refpinner: .github/workflows/ci.yml:4:15: ../evil@v1: ../evil is not an owner/repo action\n",
            "refpinner: .github/workflows/ci.yml:5:15: owner/tool@../../../user: ../../../user is not a valid Git ref name\n",
        )
    );
    assert_eq!(forge.total(), 0);
}

#[test]
fn reusable_workflows_and_composite_actions_are_previewed_and_warnings_are_not_resolved() {
    let workflow = concat!(
        "jobs:\n",
        "  call:\n",
        "    uses: actions/setup-node/.github/workflows/build.yml@v4\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: actions/setup-node@${{ matrix.ref }}\n",
    );
    let action = "runs:\n  using: composite\n  steps:\n    - uses: actions/setup-node@v4\n";
    let anchored = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - &step\n",
        "        uses: actions/setup-node@v4\n",
        "  b:\n",
        "    steps:\n",
        "      - *step\n",
    );
    let root = project(
        "kinds",
        &[
            (".github/workflows/ci.yml", workflow),
            (".github/workflows/anchored.yml", anchored),
            ("action.yml", action),
        ],
    );
    let forge = Forge::new(&setup_node());

    let output = pin(&root, &forge);

    assert_eq!(
        stderr(&output),
        "refpinner: .github/workflows/anchored.yml:5:15: actions/setup-node@v4: not edited because the file uses YAML anchors or aliases\n"
    );
    assert_eq!(output.status.code(), Some(2));
    let out = stdout(&output);
    let headers: Vec<&str> = out
        .lines()
        .filter(|line| !line.starts_with(['-', '+']))
        .collect();
    assert_eq!(
        headers,
        [
            ".github/workflows/anchored.yml:4:9: warning unsupported YAML anchor",
            ".github/workflows/anchored.yml:8:9: warning unsupported YAML alias",
            ".github/workflows/ci.yml:3:11: actions/setup-node/.github/workflows/build.yml@v4",
            ".github/workflows/ci.yml:6:15: warning unsupported dynamic reference actions/setup-node@${{ matrix.ref }}",
            "action.yml:4:13: actions/setup-node@v4",
        ]
    );
    assert!(out.contains(
        "+    uses: actions/setup-node/.github/workflows/build.yml@1111111111111111111111111111111111111111 # v4.2.1 (track: v4)\n"
    ));
    assert_eq!(forge.count("/repos/actions/setup-node/git/ref/tags/v4"), 1);
}

#[test]
fn unattended_write_pins_file_keeps_exact_backup_and_reports_it() {
    let workflow = concat!(
        "# 日本語\r\n",
        "jobs:\r\n",
        "  a:\r\n",
        "    steps:\r\n",
        "      - uses: \"actions/setup-node@v4\"  # node\r\n",
        "      - uses: owner/missing@v1\r\n",
    );
    let root = project("write", &[(".github/workflows/ci.yml", workflow)]);
    let forge = Forge::new(&setup_node());

    let output = refpinner(&root, &forge, &["pin", "--write"]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "refpinner: .github/workflows/ci.yml:6:15: owner/missing@v1: no tag or branch named v1 in owner/missing\n"
    );
    assert!(
        stdout(&output)
            .ends_with("wrote .github/workflows/ci.yml (backup .github/workflows/ci.yml.bkp)\n"),
        "{}",
        stdout(&output)
    );
    let path = root.join(".github/workflows/ci.yml");
    assert_eq!(
        std::fs::read_to_string(&path).expect("read workflow"),
        concat!(
            "# 日本語\r\n",
            "jobs:\r\n",
            "  a:\r\n",
            "    steps:\r\n",
            "      - uses: \"actions/setup-node@1111111111111111111111111111111111111111\" # v4.2.1 (track: v4)  # node\r\n",
            "      - uses: owner/missing@v1\r\n",
        )
    );
    assert_eq!(
        std::fs::read(root.join(".github/workflows/ci.yml.bkp")).expect("read backup"),
        workflow.as_bytes()
    );
}

#[test]
fn backup_takes_next_free_number_skips_symlinks_keeps_permissions_and_repeat_run_writes_nothing() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let root = project(
        "numbered",
        &[
            (".github/workflows/ci.yml", workflow),
            (".github/workflows/ci.yml.bkp", "older backup\n"),
        ],
    );
    let dir = root.join(".github/workflows");
    let target = root.join("outside.txt");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("ci.yml"), std::fs::Permissions::from_mode(0o640))
            .expect("set permissions");
        // A dangling symlink is still an occupied name and must not be followed.
        std::os::unix::fs::symlink(&target, dir.join("ci.yml.bkp2")).expect("symlink");
    }
    let expected = if cfg!(unix) {
        "ci.yml.bkp3"
    } else {
        "ci.yml.bkp2"
    };
    let forge = Forge::new(&setup_node());

    let output = refpinner(&root, &forge, &["pin", "--write"]);

    assert_eq!(stderr(&output), "");
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).ends_with(&format!(
            "wrote .github/workflows/ci.yml (backup .github/workflows/{expected})\n"
        )),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        std::fs::read_to_string(dir.join(expected)).expect("read backup"),
        workflow
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("ci.yml.bkp")).expect("read older backup"),
        "older backup\n"
    );
    assert!(!target.exists(), "backup must not follow the symlink");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["ci.yml", expected] {
            let mode = std::fs::metadata(dir.join(name))
                .expect("metadata")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o640, "{name}");
        }
    }

    let again = refpinner(&root, &forge, &["pin", "--write"]);

    assert_eq!(again.status.code(), Some(0));
    assert_eq!(stdout(&again), "");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("list workflows")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    let mut want = vec!["ci.yml", "ci.yml.bkp", expected];
    if cfg!(unix) {
        want.insert(2, "ci.yml.bkp2");
    }
    assert_eq!(names, want);
    #[cfg(unix)]
    std::fs::remove_file(dir.join("ci.yml.bkp2")).expect("remove test symlink");
}

/// A read-only directory makes the backup fail; root ignores directory permissions.
#[cfg(unix)]
#[test]
fn failed_backup_leaves_original_unchanged_and_other_files_are_written() {
    use std::os::unix::fs::PermissionsExt;
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let root = project(
        "readonly",
        &[
            (".github/workflows/ci.yml", workflow),
            (".github/actions/build/action.yml", workflow),
        ],
    );
    let locked = root.join(".github/actions/build");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).expect("lock");
    if std::fs::write(locked.join("probe"), "").is_ok() {
        return;
    }
    let forge = Forge::new(&setup_node());

    let output = refpinner(&root, &forge, &["pin", "--write"]);
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).expect("unlock");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).starts_with(
            "refpinner: .github/actions/build/action.yml: not written: cannot create backup: "
        ),
        "{}",
        stderr(&output)
    );
    assert_eq!(
        std::fs::read_to_string(locked.join("action.yml")).expect("read action"),
        workflow
    );
    assert!(
        stdout(&output)
            .ends_with("wrote .github/workflows/ci.yml (backup .github/workflows/ci.yml.bkp)\n"),
        "{}",
        stdout(&output)
    );
}

/// util-linux `script` gives refpinner a terminal; other platforms lack a portable pty.
#[cfg(target_os = "linux")]
#[test]
fn interactive_write_applies_only_the_selected_pins() {
    use std::process::Stdio;
    let workflow = concat!(
        "jobs:\n",
        "  a:\n",
        "    steps:\n",
        "      - uses: actions/setup-node@v4\n",
        "      - uses: owner/tool@v1.2.3\n",
    );
    let root = project("interactive", &[(".github/workflows/ci.yml", workflow)]);
    let mut routes = setup_node();
    routes.push((
        "/repos/owner/tool/git/ref/tags/v1.2.3",
        200,
        r#"{"ref":"refs/tags/v1.2.3","object":{"sha":"5555555555555555555555555555555555555555","type":"commit"}}"#,
    ));
    let forge = Forge::new(&routes);
    let command = format!("{} pin --write", env!("CARGO_BIN_EXE_refpinner"));
    let Ok(mut child) = Command::new("script")
        .args(["-qec", &command, "/dev/null"])
        .current_dir(&root)
        .env("REFPINNER_GITHUB_API_URL", &forge.url)
        .env_remove("HTTP_PROXY")
        .env_remove("http_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        return;
    };
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"n\ny\n")
        .expect("answer prompts");
    let output = child.wait_with_output().expect("run script");

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output).matches("apply this pin? [y/N]").count(), 2);
    assert_eq!(
        std::fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("read workflow"),
        concat!(
            "jobs:\n",
            "  a:\n",
            "    steps:\n",
            "      - uses: actions/setup-node@v4\n",
            "      - uses: owner/tool@5555555555555555555555555555555555555555 # v1.2.3\n",
        )
    );
}

#[test]
fn pin_discovers_nested_projects_and_skips_backups() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let root = project(
        "discover",
        &[
            ("team/app/.github/workflows/ci.yml", workflow),
            ("team/app/.github/workflows/ci.yml.bkp", workflow),
        ],
    );
    let forge = Forge::new(&setup_node());

    let output = refpinner(&root, &forge, &["pin", "--path", "team"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        concat!(
            "app/.github/workflows/ci.yml:4:15: actions/setup-node@v4\n",
            "-      - uses: actions/setup-node@v4\n",
            "+      - uses: actions/setup-node@1111111111111111111111111111111111111111 # v4.2.1 (track: v4)\n",
        )
    );
}

#[test]
fn empty_preview_succeeds() {
    let root = project("empty-preview", &[("README.md", "no CI here\n")]);
    let forge = Forge::new(&[]);

    let output = pin(&root, &forge);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
    assert_eq!(forge.total(), 0);
}

fn git_run(dir: &Path, args: &[&str]) {
    let mut git = Command::new("git");
    git.args(args).current_dir(dir);
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_COMMON_DIR",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ] {
        git.env_remove(key);
    }
    let output = git.output().expect("run git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn git_tracked_workflow_skips_backup_while_untracked_ignored_and_broken_markers_keep_backups() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let root = project(
        "git-backup",
        &[
            (".gitignore", ".github/workflows/ignored.yml\n"),
            (".github/workflows/tracked.yml", workflow),
            (".github/workflows/untracked.yml", workflow),
            (".github/workflows/ignored.yml", workflow),
        ],
    );
    git_run(&root, &["init", "-q"]);
    git_run(&root, &["add", ".github/workflows/tracked.yml"]);

    let forge = Forge::new(&setup_node());
    let output = refpinner(&root, &forge, &["pin", "--write"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("wrote .github/workflows/tracked.yml\n"),
        "{out}"
    );
    assert!(
        out.contains(
            "wrote .github/workflows/untracked.yml (backup .github/workflows/untracked.yml.bkp)\n"
        ),
        "{out}"
    );
    assert!(!root.join(".github/workflows/tracked.yml.bkp").exists());
    assert_eq!(
        std::fs::read_to_string(root.join(".github/workflows/untracked.yml.bkp"))
            .expect("read untracked backup"),
        workflow
    );

    // Gitignored file passed explicitly must still receive a backup.
    let ignored_out = refpinner(
        &root,
        &forge,
        &["pin", "--write", ".github/workflows/ignored.yml"],
    );
    assert_eq!(
        ignored_out.status.code(),
        Some(0),
        "{}",
        stderr(&ignored_out)
    );
    assert!(root.join(".github/workflows/ignored.yml.bkp").exists());

    // Real Git worktree (.git file) skips backup for tracked workflows.
    git_run(&root, &["config", "user.name", "Test"]);
    git_run(&root, &["config", "user.email", "test@example.com"]);
    git_run(&root, &["commit", "-q", "-m", "initial"]);
    let wt_dir = root.parent().expect("parent").join("git-backup-worktree");
    let _ = std::fs::remove_dir_all(&wt_dir);
    git_run(&root, &["worktree", "add", "-q", &wt_dir.to_string_lossy()]);
    std::fs::write(wt_dir.join(".github/workflows/tracked.yml"), workflow).expect("reset wt file");
    assert!(wt_dir.join(".git").is_file());
    let wt_out = refpinner(&wt_dir, &forge, &["pin", "--write"]);
    assert_eq!(wt_out.status.code(), Some(0), "{}", stderr(&wt_out));
    assert!(
        stdout(&wt_out).contains("wrote .github/workflows/tracked.yml\n"),
        "{}",
        stdout(&wt_out)
    );
    assert!(!wt_dir.join(".github/workflows/tracked.yml.bkp").exists());
    let _ = std::fs::remove_dir_all(&wt_dir);

    let broken = project(
        "git-broken",
        &[
            (".git/HEAD", "not a repo\n"),
            (".github/workflows/ci.yml", workflow),
        ],
    );
    let broken_output = refpinner(&broken, &forge, &["pin", "--write"]);
    assert_eq!(
        broken_output.status.code(),
        Some(0),
        "{}",
        stderr(&broken_output)
    );
    assert!(broken.join(".github/workflows/ci.yml.bkp").exists());
}

#[test]
fn mixed_nested_projects_and_explicit_files_decide_backups_per_file() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let root = project(
        "mixed-vcs",
        &[
            ("team/git-app/.github/workflows/ci.yml", workflow),
            ("team/plain-app/.github/workflows/ci.yml", workflow),
        ],
    );
    git_run(&root.join("team/git-app"), &["init", "-q"]);
    git_run(
        &root.join("team/git-app"),
        &["add", ".github/workflows/ci.yml"],
    );

    let forge = Forge::new(&setup_node());
    let scan_out = refpinner(&root, &forge, &["pin", "--write", "--path", "team"]);
    assert_eq!(scan_out.status.code(), Some(0), "{}", stderr(&scan_out));
    assert!(
        !root
            .join("team/git-app/.github/workflows/ci.yml.bkp")
            .exists()
    );
    assert!(
        root.join("team/plain-app/.github/workflows/ci.yml.bkp")
            .exists()
    );

    // Reset both files and verify explicit positional [FILES]... behave identically.
    std::fs::write(root.join("team/git-app/.github/workflows/ci.yml"), workflow)
        .expect("reset git-app");
    std::fs::write(
        root.join("team/plain-app/.github/workflows/ci.yml"),
        workflow,
    )
    .expect("reset plain-app");
    std::fs::remove_file(root.join("team/plain-app/.github/workflows/ci.yml.bkp"))
        .expect("remove old bkp");

    let explicit_out = refpinner(
        &root,
        &forge,
        &[
            "pin",
            "--write",
            "team/git-app/.github/workflows/ci.yml",
            "team/plain-app/.github/workflows/ci.yml",
        ],
    );
    assert_eq!(
        explicit_out.status.code(),
        Some(0),
        "{}",
        stderr(&explicit_out)
    );
    assert!(
        !root
            .join("team/git-app/.github/workflows/ci.yml.bkp")
            .exists()
    );
    assert!(
        root.join("team/plain-app/.github/workflows/ci.yml.bkp")
            .exists()
    );
}

#[cfg(unix)]
fn write_stub(bin_dir: &Path, name: &str, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(bin_dir).expect("create stub bin dir");
    let path = bin_dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).expect("write stub");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod stub");
}

#[cfg(unix)]
fn refpinner_with_path(
    dir: &Path,
    forge: &Forge,
    args: &[&str],
    path_env: &std::ffi::OsStr,
) -> Output {
    refpinner_command(dir, forge, args)
        .env("PATH", path_env)
        .output()
        .expect("run refpinner")
}

#[cfg(unix)]
#[test]
fn all_supported_vcs_markers_skip_backups_for_tracked_files_and_fallback_otherwise() {
    let workflow = "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n";
    let forge = Forge::new(&setup_node());
    let cases = [
        (
            "git-file",
            ".git",
            "gitdir: /tmp/worktree\n",
            "git",
            "exit 0",
        ),
        ("svn", ".svn", "", "svn", "exit 0"),
        (
            "jj",
            ".jj",
            "",
            "jj",
            "for arg in \"$@\"; do if [ \"$arg\" = \"--ignore-working-copy\" ]; then echo \".github/workflows/ci.yml\"; exit 0; fi; done; exit 1",
        ),
        ("hg", ".hg", "", "hg", "echo \"C .github/workflows/ci.yml\""),
        ("sl", ".sl", "", "sl", "echo \"C .github/workflows/ci.yml\""),
        (
            "bzr",
            ".bzr",
            "",
            "brz",
            "echo \".github/workflows/ci.yml\"",
        ),
        (
            "darcs",
            "_darcs",
            "",
            "darcs",
            "echo \"./.github/workflows/ci.yml\"",
        ),
        (
            "fossil",
            ".fslckout",
            "",
            "fossil",
            "echo \".github/workflows/ci.yml\"",
        ),
        (
            "fossil-win",
            "_FOSSIL_",
            "",
            "fossil",
            "echo \".github/workflows/ci.yml\"",
        ),
    ];

    for (name, marker, marker_body, bin_name, script) in cases {
        let root = project(
            &format!("vcs-{name}"),
            &[(".github/workflows/ci.yml", workflow)],
        );
        if [".svn", ".jj", ".hg", ".sl", ".bzr", "_darcs"].contains(&marker) {
            std::fs::create_dir_all(root.join(marker)).expect("create marker dir");
        } else {
            std::fs::write(root.join(marker), marker_body).expect("write marker file");
        }
        let bin_dir = root.join("bin");
        write_stub(&bin_dir, bin_name, script);

        let output = refpinner_with_path(&root, &forge, &["pin", "--write"], bin_dir.as_os_str());
        assert_eq!(output.status.code(), Some(0), "{name}: {}", stderr(&output));
        assert!(
            !root.join(".github/workflows/ci.yml.bkp").exists(),
            "{name} should skip backup: {}",
            stdout(&output)
        );
        assert!(
            stdout(&output).contains("wrote .github/workflows/ci.yml\n"),
            "{name}: {}",
            stdout(&output)
        );
    }

    // Missing VCS binary falls back to creating a backup.
    let missing_bin_repo = project("vcs-missing-bin", &[(".github/workflows/ci.yml", workflow)]);
    std::fs::create_dir_all(missing_bin_repo.join(".hg")).expect("create .hg");
    let empty_bin = missing_bin_repo.join("empty-bin");
    std::fs::create_dir_all(&empty_bin).expect("create empty bin");
    let output = refpinner_with_path(
        &missing_bin_repo,
        &forge,
        &["pin", "--write"],
        empty_bin.as_os_str(),
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        missing_bin_repo
            .join(".github/workflows/ci.yml.bkp")
            .exists()
    );

    // Nearest ancestor stops at inner marker; does not walk up to outer .git.
    let nested = project("vcs-nested", &[("sub/.github/workflows/ci.yml", workflow)]);
    std::fs::create_dir_all(nested.join(".git")).expect("outer .git");
    std::fs::create_dir_all(nested.join("sub/.hg")).expect("inner .hg");
    let nested_bin = nested.join("bin");
    write_stub(&nested_bin, "git", "exit 0");
    write_stub(&nested_bin, "hg", "exit 0"); // empty stdout => untracked
    let output = refpinner_with_path(
        &nested.join("sub"),
        &forge,
        &["pin", "--write"],
        nested_bin.as_os_str(),
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(nested.join("sub/.github/workflows/ci.yml.bkp").exists());

    // Colocated .jj + .git skips backup if either tracks the file.
    let colocated = project("vcs-colocated", &[(".github/workflows/ci.yml", workflow)]);
    std::fs::create_dir_all(colocated.join(".git")).expect("colocated .git");
    std::fs::create_dir_all(colocated.join(".jj")).expect("colocated .jj");
    let colocated_bin = colocated.join("bin");
    write_stub(&colocated_bin, "git", "exit 1");
    write_stub(&colocated_bin, "jj", "echo \".github/workflows/ci.yml\"");
    let output = refpinner_with_path(
        &colocated,
        &forge,
        &["pin", "--write"],
        colocated_bin.as_os_str(),
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!colocated.join(".github/workflows/ci.yml.bkp").exists());
}

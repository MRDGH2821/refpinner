# Getting started

This tutorial walks you through installing `refpinner`, checking a repository offline, previewing pins, applying them safely, and running your first update check.

## Prerequisites

- A repository containing at least one supported CI file (for example, `.github/workflows/ci.yml`, `.forgejo/workflows/ci.yml`, or `.gitlab-ci.yml`).
- Network access when you reach the `pin` and `update` steps (the initial `lint` step is offline).

## 1. Install refpinner

### mise (Packslip-verified)

```sh
mise use -g packslip:github.com/MRDGH2821/refpinner
```

Verified via [Packslip](https://packslip.dev/) (`packslip.sigstore.json`) using [mise](https://mise.jdx.dev/)'s `packslip` backend.

### Release archive or installer

Download the shell or PowerShell installer or platform archive from the [GitHub Releases](https://github.com/MRDGH2821/refpinner/releases) page. Prebuilt targets cover Linux (`x86_64` and `aarch64`, `gnu` and `musl`), macOS (`x86_64` and `aarch64`), and Windows (`x86_64` and `aarch64`).

### Cargo (from source)

```sh
cargo install --git https://github.com/MRDGH2821/refpinner
```

Confirm the installation:

```sh
refpinner --version
```

## 2. Lint your workflows offline

Run `refpinner lint` from the root of a repository:

```sh
refpinner lint
```

`refpinner lint` makes **no network calls**. It discovers supported CI files in the current folder (and subfolders up to two levels deep) and prints one line per reference:

```text
.github/workflows/ci.yml:10:15: unpinned actions/checkout@v4
.github/workflows/ci.yml:14:12: pinned docker://alpine:3.20@sha256:...
```

- Exit code `0`: every discovered reference is pinned.
- Exit code `1`: at least one reference is `unpinned`.
- Exit code `2`: no supported CI files were found (`refpinner: no supported CI files found in ...`), or a file could not be read.

## 3. Preview pins without changing files

Run `refpinner pin` to resolve unpinned references and preview the exact line diffs:

```sh
refpinner pin
```

Example preview output:

```text
.github/workflows/ci.yml:10:15: actions/checkout@v4
-      - uses: actions/checkout@v4
+      - uses: actions/checkout@<40-char-commit-sha> # v4.2.2 (track: v4)
```

Nothing is written to disk yet. Notice how `refpinner` appends a comment recording the resolved exact tag (`v4.2.2`) and the track (`v4`) so future updates know which version line to follow.

## 4. Apply pins (and backups when needed)

Pass `--write` to apply the pins:

```sh
refpinner pin --write
```

- **In an interactive terminal:** `refpinner` prompts `apply this pin? [y/N]` for each change. Anything other than `y` or `yes` skips that edit.
- **When stdin is not a terminal:** `refpinner` applies every resolved pin automatically.

Under the default `auto` backup policy, `refpinner` skips creating `.bkp` files when the modified file is tracked by an active supported VCS (such as Git, Subversion, Jujutsu, or Mercurial), since `git diff` (or your VCS equivalent) already shows the change.

When a file is untracked, outside a VCS repository, or when you pass `--backup`, `refpinner` saves the exact original bytes to a numbered sibling backup (`ci.yml.bkp`, `ci.yml.bkp2`, ...) first. Pass `--no-backup` to always skip backups.

Re-run `refpinner lint` to verify everything is now pinned and exits with `0`.

## 5. Check for updates later

Preview available updates within the current major version (the default `minor` limit):

```sh
refpinner update
```

To apply updates interactively:

```sh
refpinner update --write
```

In a terminal, `refpinner update --write` lists all available updates by number and lets you choose numbers (separated by spaces or commas), `all`, or `none`.

## Troubleshooting common errors

- **`refpinner: no supported CI files found in ...`:** Check that you are running inside the repository root or pass `--path PATH` or explicit file paths as positional arguments.
- **`GitHub API returned HTTP 403` / rate limits:** Configure authentication using [Manage credentials](../how-to/manage-credentials.md).
- **`Forgejo instance is unknown`:** Set `--forgejo-instance URL` when pinning reusable Forgejo workflows or `--forgejo-action-source self`. See [Forgejo and Gitea](../how-to/forgejo-and-gitea.md).

## Next steps

- [GitHub Actions guide](../how-to/github-actions.md)
- [Forgejo and Gitea guide](../how-to/forgejo-and-gitea.md)
- [GitLab CI guide](../how-to/gitlab-ci.md)
- [Configure projects](../how-to/configure-projects.md)

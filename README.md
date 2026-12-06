# Refpinner

[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/refs/heads/master/img/badge/black-badge.json)](https://github.com/copier-org/copier)

**Refpinner** is a local-first CLI for linting, pinning, and updating CI/CD dependencies across **GitHub Actions**, **Forgejo Actions**, **Gitea Actions**, and **GitLab CI**.

- **Offline by default:** `refpinner lint` makes no network calls unless you pass `--online`.
- **Safe previews & writes:** `pin` and `update` show line diffs first and only modify files with `--write`, verifying YAML AST invariants and saving numbered `.bkp` backups before replacing files.
- **Multi-platform:** Covers action/reusable-workflow commit SHAs, container image digests (`@sha256:...`), and GitLab project `include` refs.

## Install

```sh
# Verified download via mise (Packslip)
mise use -g packslip:github.com/MRDGH2821/refpinner

# Or from source with Cargo
cargo install --git https://github.com/MRDGH2821/refpinner
```

Prebuilt installers and archives for Linux, macOS, and Windows are published on [GitHub Releases](https://github.com/MRDGH2821/refpinner/releases).

## Quickstart

```sh
# 1. Check for unpinned references offline
refpinner lint

# 2. Preview commit/digest pins
refpinner pin

# 3. Apply pins (creates numbered .bkp backups)
refpinner pin --write

# 4. Preview updates within the current major version
refpinner update
```

## Documentation

End-user documentation lives in [`docs/src/`](./docs/src/index.md) and builds with [Zensical](https://zensical.org/):

- [Overview](docs/src/index.md)
- [Getting started tutorial](docs/src/tutorials/getting-started.md)
- How-to guides: [GitHub Actions](docs/src/how-to/github-actions.md), [Forgejo and Gitea](docs/src/how-to/forgejo-and-gitea.md), [GitLab CI](docs/src/how-to/gitlab-ci.md), [Configure projects](docs/src/how-to/configure-projects.md), [Manage credentials](docs/src/how-to/manage-credentials.md), [Run in CI](docs/src/how-to/run-in-ci.md)
- Reference: [CLI](docs/src/reference/cli.md), [Configuration](docs/src/reference/configuration.md), [Exit codes and JSON](docs/src/reference/exit-codes-and-json.md)
- Explanation: [How pinning works](docs/src/explanation/how-pinning-works.md), [Version updates](docs/src/explanation/version-updates.md)

To preview the documentation site locally:

```sh
mise run docs
```

## Releases

Multi-platform binaries ship via [cargo-dist](https://axodotdev.github.io/cargo-dist/) (`.github/workflows/release.yml`).
Push a version tag such as `v0.1.0` to build archives, shell/PowerShell installers, and a GitHub Release.
After announce, [packslip](https://packslip.dev/) signs `packslip.sigstore.json` so installers like `mise` can verify downloads (`mise use -g packslip:github.com/MRDGH2821/refpinner`).

Config lives in `dist-workspace.toml`. The release workflow is marked `allow-dirty = ["ci"]` so the same-repo reusable workflow path stays `./.github/workflows/packslip.yml`.

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup, checks, and the contribution workflow.

## Recommendations

### Configuration directory

If this project is a tool, CLI, or library that reads its own configuration,
support resolving it from a project-level `.config/` directory
(e.g. `.config/refpinner.toml`) alongside
any other locations you accept. It keeps consumers' repo roots tidy and follows
an emerging cross-ecosystem convention:

- <https://github.com/numtide/prj-spec> — project directory specification
- <https://dot-config.github.io/> — the `.config/` directory convention
- <https://github.com/pi0/config-dir> — reference implementation for resolving it

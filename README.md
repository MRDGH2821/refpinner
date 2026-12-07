# Refpinner

[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/refs/heads/master/img/badge/black-badge.json)](https://github.com/copier-org/copier)

**Refpinner** is a local-first CLI for linting, pinning, and updating CI/CD dependencies across **GitHub Actions**, **Forgejo Actions**, **Gitea Actions**, and **GitLab CI**.

- **Offline by default:** `refpinner lint` makes no network calls unless you pass `--online`.
- **Safe previews & writes:** `pin` and `update` show line diffs first and only modify files with `--write`, verifying YAML AST invariants and saving numbered `.bkp` backups for files not tracked by a supported VCS (configurable via `backup`, `--backup`, or `--no-backup`).
- **Multi-platform:** Covers action/reusable-workflow commit SHAs, container image digests (`@sha256:...`), and GitLab project `include` refs.

## Install

Verified download via [mise](https://mise.jdx.dev/) (Packslip):

```sh
mise use -g packslip:github.com/MRDGH2821/refpinner
```

Or from source with Cargo:

```sh
cargo install --git https://github.com/MRDGH2821/refpinner
```

Prebuilt installers and archives for Linux, macOS, and Windows are published on [GitHub Releases](https://github.com/MRDGH2821/refpinner/releases), with `packslip.sigstore.json` signatures verified by `mise`.

## Quickstart

```sh
# 1. Check for unpinned references offline
refpinner lint

# 2. Preview commit/digest pins
refpinner pin

# 3. Apply pins (skips .bkp for VCS-tracked files; pass --backup to force)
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

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup, checks, and the contribution workflow.

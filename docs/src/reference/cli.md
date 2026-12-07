# CLI reference

```text
refpinner [OPTIONS] <COMMAND>
```

## Global options

| Option                                            | Env var                           | Default                                                 | Description                                                                   |
| ------------------------------------------------- | --------------------------------- | ------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `--forgejo-instance <FORGEJO_INSTANCE>`           | `REFPINNER_FORGEJO_INSTANCE`      | —                                                       | Forgejo instance URL, used by reusable workflows and the `self` action source |
| `--forgejo-action-source <FORGEJO_ACTION_SOURCE>` | `REFPINNER_FORGEJO_ACTION_SOURCE` | `https://data.forgejo.org` (Forgejo) / `github` (Gitea) | Action source: `self`, `github`, or an HTTP(S) URL                            |
| `-h`, `--help`                                    | —                                 | —                                                       | Print help                                                                    |
| `-V`, `--version`                                 | —                                 | —                                                       | Print version                                                                 |

## Shared scan options

Available on `lint`, `pin`, `update`, and `config validate`:

| Argument / Option                | Env var                         | Default         | Description                                                                                                       |
| -------------------------------- | ------------------------------- | --------------- | ----------------------------------------------------------------------------------------------------------------- |
| `[FILES]...`                     | —                               | —               | Explicit files to read instead of discovering; ignore rules and exclusions do not apply (conflicts with `--path`) |
| `--config <CONFIG>`              | `REFPINNER_CONFIG`              | Auto-discovered | Read this TOML configuration instead of searching each project                                                    |
| `--path <PATH>`                  | `REFPINNER_PATH`                | `.`             | Folder in which to discover projects up to two levels below it (or a single CI file)                              |
| `--exclude <GLOB>`               | `REFPINNER_EXCLUDE`             | —               | Skip discovered paths matching this gitignore-style glob, relative to `--path` (comma-separated in env var)       |
| `--platform <PLATFORM>`          | `REFPINNER_PLATFORM`            | All configured  | Only scan this platform: `github`, `forgejo`, `gitea`, or `gitlab`                                                |
| `--scan-excluded`                | `REFPINNER_SCAN_EXCLUDED`       | `false`         | Include references and files excluded by configuration, for an exclusion audit                                    |
| `--no-symlink-warnings[=<BOOL>]` | `REFPINNER_NO_SYMLINK_WARNINGS` | `false`         | Suppress symlink warnings (`true` or `false`; requires `=` when passing a value)                                  |

## `refpinner lint`

Report pinned and unpinned references; with `--online`, verify pins over the network.

```text
refpinner lint [OPTIONS] [FILES]...
```

| Option             | Description                                                                      |
| ------------------ | -------------------------------------------------------------------------------- |
| `--online`         | Verify pins and annotations against forges and registries                        |
| `--json`           | Emit a JSON report on stdout instead of text lines                               |
| `--fail-on-update` | Treat available updates (reported during `--online`) as lint findings (exit `1`) |

## `refpinner pin`

Preview pins for unpinned references; edit files only with `--write`.

```text
refpinner pin [OPTIONS] [FILES]...
```

| Option        | Env var                   | Description                                                                                               |
| ------------- | ------------------------- | --------------------------------------------------------------------------------------------------------- |
| `--write`     | —                         | Apply the pins, saving a numbered `.bkp` backup when the file is not tracked by VCS                       |
| `--backup`    | `REFPINNER_BACKUP=always` | Always create numbered `.bkp` backups, even for VCS-tracked files (mutually exclusive with `--no-backup`) |
| `--no-backup` | `REFPINNER_BACKUP=never`  | Never create `.bkp` backups, even outside VCS repositories                                                |

## `refpinner update`

Preview updates of pinned references within version limits; edit files only with `--write`.

```text
refpinner update [OPTIONS] [FILES]...
```

| Option                    | Env var                        | Description                                                                                                      |
| ------------------------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------------- |
| `--major`                 | `REFPINNER_UPDATE_LIMIT=major` | Allow updates to a new major version, moving the track with it (mutually exclusive with `--minor` and `--patch`) |
| `--minor`                 | `REFPINNER_UPDATE_LIMIT=minor` | Stay within the current major version (built-in default)                                                         |
| `--patch`                 | `REFPINNER_UPDATE_LIMIT=patch` | Stay within the current minor version                                                                            |
| `--pre`                   | —                              | Admit all prereleases as well as stable releases (mutually exclusive with `--rc`)                                |
| `--rc`                    | —                              | Admit release candidates as well as stable releases                                                              |
| `--follow-default-branch` | —                              | Follow the default branch for pins without an annotation                                                         |
| `--offline`               | —                              | Fail immediately (`exit 2`), because updates need network access                                                 |
| `--write`                 | —                              | Apply the updates, saving a numbered `.bkp` backup when the file is not tracked by VCS                           |
| `--backup`                | `REFPINNER_BACKUP=always`      | Always create numbered `.bkp` backups, even for VCS-tracked files (mutually exclusive with `--no-backup`)        |
| `--no-backup`             | `REFPINNER_BACKUP=never`       | Never create `.bkp` backups, even outside VCS repositories                                                       |

## `refpinner config validate`

Validate discovered and inherited TOML files and patterns offline.

```text
refpinner config validate [OPTIONS] [FILES]...
```

Exits `0` if every discovered configuration loads and validates, or `2` on error.

## `refpinner credentials`

List, store, or remove host-scoped credentials without revealing tokens.

```text
refpinner credentials <COMMAND>
```

| Subcommand | Options                             | Description                                                                         |
| ---------- | ----------------------------------- | ----------------------------------------------------------------------------------- |
| `list`     | —                                   | List entries stored in the credentials file without revealing token values          |
| `store`    | `--host <HOST> --service <SERVICE>` | Prompt interactively to save a token (`github`, `gitlab`, `forgejo`, or `registry`) |
| `remove`   | `--host <HOST> --service <SERVICE>` | Remove a stored credential from keyring and credentials file                        |

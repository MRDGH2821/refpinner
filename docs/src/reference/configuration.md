# Configuration reference

## Config file discovery

For each discovered project, `refpinner` checks these paths in order and loads only the first existing file:

1. `refpinner.toml`
2. `.refpinner.toml`
3. `.config/refpinner.toml`
4. `.config/.refpinner.toml`
5. `.config/refpinner/config.toml`

Passing `--config PATH` (or setting `REFPINNER_CONFIG`) overrides discovery and applies that single file to every discovered project.

## Precedence

Explicit CLI options override environment variables, which override configuration file values, which override built-in defaults. For example, passing `--minor` overrides a configured `update_limit = "patch"`.

## TOML keys

Unknown fields are rejected (`deny_unknown_fields`).

| Key                     | Type                                               | Default                                                     | Description                                                                                                                                                                 |
| ----------------------- | -------------------------------------------------- | ----------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `extends`               | `string[]`                                         | `[]`                                                        | Parent config files, relative to the declaring file. Loaded in order; later parents override earlier ones, and the child overrides all parents. Lists replace parent lists. |
| `platforms`             | `("github" \| "forgejo" \| "gitea" \| "gitlab")[]` | All platforms                                               | Restrict which platforms are scanned.                                                                                                                                       |
| `exclude`               | `string[]`                                         | `[]`                                                        | Gitignore-style globs (relative to project root) to skip during discovery and GitLab local include resolution.                                                              |
| `files`                 | `{ path: string, platform: string }[]`             | `[]`                                                        | Additional files or globs to scan. Relative to the parent of `.config/` for `.config/` layouts, otherwise relative to the config file directory.                            |
| `suppress`              | `string[]`                                         | `[]`                                                        | Glob patterns matching warning messages to hide from output.                                                                                                                |
| `no_symlink_warnings`   | `bool`                                             | `false`                                                     | When `true`, suppress `skipped symlink` warnings.                                                                                                                           |
| `backup`                | `"auto" \| "always" \| "never"`                    | `"auto"`                                                    | Backup behavior for `--write`: `"auto"` skips `.bkp` for tracked VCS files, `"always"` always creates `.bkp`, and `"never"` never creates `.bkp`.                           |
| `references`            | `ReferenceRule[]`                                  | `[]`                                                        | Per-reference overrides matched against the reference name without `@revision`. Last match wins.                                                                            |
| `version_rules`         | `VersionRule[]`                                    | `[]`                                                        | Custom tag parsers matched against the image/action name without tag or `docker://`. Last match wins.                                                                       |
| `update_limit`          | `"major" \| "minor" \| "patch"`                    | `"minor"`                                                   | Default update limit for `refpinner update`.                                                                                                                                |
| `forgejo_instance`      | `string`                                           | —                                                           | Base URL for a Forgejo or Gitea instance.                                                                                                                                   |
| `forgejo_action_source` | `string`                                           | `"https://data.forgejo.org"` (Forgejo) / `"github"` (Gitea) | Shorthand action source: `"self"`, `"github"`, or an HTTP(S) URL.                                                                                                           |

### `ReferenceRule` table fields

| Field          | Type                            | Description                                                          |
| -------------- | ------------------------------- | -------------------------------------------------------------------- |
| `pattern`      | `string` (required)             | Glob pattern matched against the reference name without `@revision`. |
| `exclude`      | `bool`                          | Exclude matching references unless `--scan-excluded` is set.         |
| `suppress`     | `bool`                          | Suppress warning output for matching references.                     |
| `update_limit` | `"major" \| "minor" \| "patch"` | Override `update_limit` for matching references.                     |

### `VersionRule` table fields

| Field     | Type                | Description                                                                                    |
| --------- | ------------------- | ---------------------------------------------------------------------------------------------- |
| `pattern` | `string` (required) | Glob pattern matched against the image name without tag or `docker://`.                        |
| `glob`    | `string`            | Tag glob with `{name}` captures (mutually exclusive with `regex`).                             |
| `regex`   | `string`            | Tag regex with named captures; must include `(?P<major>...)` (mutually exclusive with `glob`). |

## Environment variables

| Variable                          | Purpose                                                                                    |
| --------------------------------- | ------------------------------------------------------------------------------------------ |
| `REFPINNER_CONFIG`                | Explicit config file path (`--config`)                                                     |
| `REFPINNER_PATH`                  | Scan root path (`--path`)                                                                  |
| `REFPINNER_EXCLUDE`               | Comma-separated exclusion globs (`--exclude`)                                              |
| `REFPINNER_PLATFORM`              | Single platform filter (`--platform`)                                                      |
| `REFPINNER_SCAN_EXCLUDED`         | Audit excluded files and references (`--scan-excluded`)                                    |
| `REFPINNER_NO_SYMLINK_WARNINGS`   | Suppress symlink warnings (`--no-symlink-warnings`)                                        |
| `REFPINNER_BACKUP`                | Backup policy for `--write`: `auto`, `always`, or `never`                                  |
| `REFPINNER_UPDATE_LIMIT`          | Update limit: `major`, `minor`, or `patch`                                                 |
| `REFPINNER_FORGEJO_INSTANCE`      | Forgejo/Gitea instance URL (`--forgejo-instance`)                                          |
| `REFPINNER_FORGEJO_ACTION_SOURCE` | Forgejo/Gitea shorthand action source (`--forgejo-action-source`)                          |
| `REFPINNER_FORGEJO_HOST`          | Host filter for `FORGEJO_TOKEN` / `GITEA_TOKEN` when `REFPINNER_FORGEJO_INSTANCE` is unset |
| `REFPINNER_GITHUB_API_URL`        | Override GitHub REST API base URL (default `https://api.github.com`)                       |
| `REFPINNER_GITLAB_API_URL`        | Override GitLab REST API base URL (default `https://gitlab.com/api/v4`)                    |
| `REFPINNER_REGISTRY_URL`          | Override OCI registry base URL for all registries                                          |
| `REFPINNER_REGISTRY_HOST`         | Host filter for `REFPINNER_REGISTRY_TOKEN`                                                 |
| `REFPINNER_REGISTRY_TOKEN`        | Registry credentials (`user:pass` or token)                                                |
| `REFPINNER_CREDENTIALS_FILE`      | Override path to `credentials.toml`                                                        |

Standard forge CLI variables (`GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN`, `GITHUB_ENTERPRISE_TOKEN`, `GITLAB_HOST`, `GL_HOST`, `GITLAB_URI`, `GITLAB_TOKEN`, `GITLAB_ACCESS_TOKEN`, `FORGEJO_TOKEN`, `GITEA_TOKEN`) are also read when matching the target host.

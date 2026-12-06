# Configure projects

`refpinner` reads local TOML configuration per project so teams can share defaults, exclude generated files, restrict platforms, or customize version-tag parsing.

## 1. Choose a config file location

In each discovered project, `refpinner` searches in this order and reads only the first existing file:

1. `refpinner.toml`
2. `.refpinner.toml`
3. `.config/refpinner.toml`
4. `.config/.refpinner.toml`
5. `.config/refpinner/config.toml`

To use a specific file for every discovered project instead of auto-discovery, pass `--config PATH` or set `REFPINNER_CONFIG`:

```sh
refpinner config validate --config .config/refpinner.toml
refpinner lint --config .config/refpinner.toml
```

Without an explicit `--config` / `REFPINNER_CONFIG`, nested projects use their own configuration and do **not** inherit a parent folder's config automatically.

## 2. Share base settings with `extends`

Use `extends` to compose shared configurations. Paths in `extends` are relative to the file that declares them:

```toml
extends = ["../shared/base.toml", "../shared/team.toml"]

update_limit = "patch"
```

- Parents load in `extends` order: later parents override earlier parents, and the child overrides all parents.
- List fields (`exclude`, `files`, `platforms`, `suppress`, `references`, `version_rules`) replace earlier lists completely, including when set to `[]`.

## 3. Add custom CI files and exclusions

```toml
platforms = ["github", "forgejo", "gitea", "gitlab"]
exclude = ["generated.yml", "vendor/"]
no_symlink_warnings = true
suppress = ["unsupported dynamic reference *"]
update_limit = "minor"

# Additional files bypass discovery ignores and file exclusions (except GitLab files).
files = [
  { path = "../ci/build.yml", platform = "github" },
  { path = ".gitlab/workflows/*.yml", platform = "gitlab" },
]
```

- For configs inside `.config/` or `.config/refpinner/`, paths in `files` resolve relative to the parent of `.config/` (the project root). For other config locations, `files` paths resolve relative to the config file's directory.

- `exclude` globs are relative to the project root.

- `suppress` patterns use glob syntax against warning text. Note that suppressing a YAML anchor/alias warning hides the warning output, but `pin --write` and `update --write` still refuse to edit files containing YAML anchors or aliases.

- Audit excluded files and references at any time with:

  ```sh
  refpinner lint --scan-excluded
  ```

## 4. Target specific references with `references`

Use `references` to override `exclude`, `suppress`, or `update_limit` for matching actions or images. Rules match the reference name **without** `@revision` using glob syntax, and the **last** matching rule wins:

```toml
references = [
  { pattern = "actions/*", update_limit = "patch" },
  { pattern = "owner/legacy", exclude = true },
  { pattern = "ghcr.io/org/internal-*", suppress = true },
]
```

## 5. Parse non-standard image tags with `version_rules`

When container images use tags that do not fit Docker-style `<version>-<variant>` parsing, define `version_rules`. Match the image name without a tag (or `docker://` prefix), such as `node` or `ghcr.io/owner/tool`. The last matching rule wins and replaces built-in tag parsing:

```toml
version_rules = [
  { pattern = "ghcr.io/owner/tool", glob = "v{major}.{minor}.{patch}-{os}" },
  { pattern = "node", regex = "^(?P<major>\\d+)\\.(?P<minor>\\d+)\\.(?P<patch>\\d+)-(?P<variant>[a-z]+)$" },
]
```

- Each rule must set **exactly one** of `glob` or `regex`.
- A `regex` must include a named `major` capture group.
- Optional recognized capture names are `minor`, `patch`, `prerelease`, and `suffix`; any other named capture becomes an independent version component (kept fixed during unattended updates).

## 6. Validate configuration offline

Validate every discovered and inherited config file before running `lint`, `pin`, or `update`:

```sh
refpinner config validate
```

Validation runs completely offline. Missing `extends` parents, inheritance cycles, invalid TOML, unknown fields, and invalid globs or regexes stop commands before any files are read or written. Error messages identify the failing file without echoing configuration values.

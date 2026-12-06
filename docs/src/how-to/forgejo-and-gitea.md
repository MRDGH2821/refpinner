# Forgejo and Gitea

`refpinner lint`, `pin`, and `update` support Forgejo and Gitea workflow steps, reusable workflows, composite actions, and container images.

## What gets discovered

Discovery includes:

- `.forgejo/workflows/` and `.gitea/workflows/`, including nested subfolders under `workflows/`.
- `action.yml` and `action.yaml` under `.forgejo/actions/` and `.gitea/actions/`.
- Root `action.yml` / `action.yaml` metadata, using the nearest `.forgejo`, `.gitea`, or `.github` marker (before `.git`) to pick the platform.

Explicit `.github` paths retain GitHub behavior even in repositories that also contain `.forgejo` or `.gitea` workflows.

## Configure shorthand action sources

A **shorthand reference** has no host prefix (such as `actions/checkout@v7`). By default:

- **Forgejo** shorthand resolves against `https://data.forgejo.org`.
- **Gitea** shorthand resolves against `https://github.com`.

Override this with `--forgejo-action-source` (or `REFPINNER_FORGEJO_ACTION_SOURCE`, or `forgejo_action_source` in `refpinner.toml`):

- `github` — resolve shorthand actions on `https://github.com`.
- `self` — resolve shorthand actions on your configured `--forgejo-instance`.
- An `http://` or `https://` URL — resolve shorthand actions on that custom host.

## Configure your Forgejo/Gitea instance for reusable workflows

Job-level reusable workflow shorthand always uses the Forgejo/Gitea instance itself rather than `--forgejo-action-source`. Set `--forgejo-instance` (or `REFPINNER_FORGEJO_INSTANCE`, or `forgejo_instance` in `refpinner.toml`):

```sh
refpinner pin --forgejo-instance https://codeberg.org --forgejo-action-source self
refpinner pin --write --forgejo-instance https://codeberg.org --forgejo-action-source self
refpinner update --forgejo-instance https://codeberg.org --forgejo-action-source self
```

Or save the settings in `refpinner.toml`:

```toml
forgejo_instance = "https://codeberg.org"
forgejo_action_source = "self"
```

If a reusable workflow shorthand or `forgejo_action_source = "self"` is resolved without an instance configured, `refpinner` fails with:

```text
Forgejo instance is unknown; set --forgejo-instance or REFPINNER_FORGEJO_INSTANCE
```

## Absolute action URLs and API rules

Absolute references such as `https://codeberg.org/team/repo@main` always use their stated host and scheme.

- GitHub sources use the GitHub REST API (`https://api.github.com`, or `REFPINNER_GITHUB_API_URL`).
- Other HTTP(S) action sources use `<scheme>://<authority>/api/v1`.
- API redirects (`max_redirects(0)`) are rejected instead of switching hosts or downgrading schemes.
- Action source URLs with embedded credentials, query strings, or fragments are rejected.

## Shared behavior

- `pin` and `update` preview changes unless you pass `--write`.
- `update --write` uses the same interactive selector in a terminal and applies all updates when stdin is not a terminal.
- Local `./` and `$/` references need no pin; remote reusable workflows are not fetched for recursive inspection.
- Dynamic `${{ }}` references and YAML anchors or aliases keep the same warnings and safe-write protections as GitHub workflows.

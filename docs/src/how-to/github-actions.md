# GitHub Actions

Use `refpinner` to pin and update GitHub Actions steps, reusable workflows, composite actions, and container images in `.github/workflows` and `.github/actions`.

## What gets scanned

By default, `refpinner` discovers:

- Workflow files at `.github/workflows/*.yml` and `.github/workflows/*.yaml` (including in projects up to two folders below `--path`).
- Composite or Docker action metadata named `action.yml` or `action.yaml` at a project root or anywhere under `.github/actions/`.

Inside each file, `refpinner` inspects:

- Step `uses:` and job-level reusable workflow `uses:` references.
- Job `container` (string or mapping `image`), `services.<name>.image`, `docker://...` step `uses:`, and Docker action `runs.image` when it starts with `docker://`.

Local references (`./...` and `$/...`) and local Dockerfiles need no pin and are skipped.

## Pin actions and container images

Preview all pins:

```sh
refpinner pin
```

Apply them:

```sh
refpinner pin --write
```

- Git actions are pinned to a 40-character commit SHA and annotated with a trailing comment (for example `# v4.2.2 (track: v4)` or `# main`).
- Container images keep their tag and gain a digest (`name:tag@sha256:...`). An omitted tag is written out as `:latest@sha256:...`.
- Existing quotes and trailing comments are preserved.

## Update pinned actions and images

By default, `refpinner update` stays within the current major version (`--minor`):

```sh
refpinner update
refpinner update --patch --write
refpinner update --major --write
```

To also include release candidates or all prereleases:

```sh
refpinner update --rc
refpinner update --pre
```

If an action was pinned manually without a trailing `# <version>` comment, `update` skips it with an error unless you opt in to following the repository's default branch:

```sh
refpinner update --follow-default-branch
```

## GitHub Enterprise Server and rate limits

To target a GitHub Enterprise Server API instead of `https://api.github.com`, set `REFPINNER_GITHUB_API_URL`:

```sh
export REFPINNER_GITHUB_API_URL="https://github.example.com/api/v3"
refpinner pin
```

If you hit unauthenticated rate limits or need access to private repositories, see [Manage credentials](manage-credentials.md). `refpinner` automatically checks `gh auth token --hostname <host>`, the system keyring, `GH_TOKEN`/`GITHUB_TOKEN` (or `GH_ENTERPRISE_TOKEN`/`GITHUB_ENTERPRISE_TOKEN` for other hosts), and its consented credential store.

## Limitations and warnings

- Dynamic `${{ ... }}` expressions in `uses:` or image strings emit a `warning` and are never edited.
- Files containing YAML anchors or aliases emit `unsupported YAML anchor` / `unsupported YAML alias` warnings. `lint` leaves them as warnings without failing, while `pin --write` and `update --write` refuse to edit references in files that use anchors or aliases so shared nodes cannot be corrupted.
- Inline comments that are not placed right after a plain or quoted scalar (for example, inline content following the scalar on the same line that is not a `#` comment) cause `cannot annotate a reference followed by other content`.

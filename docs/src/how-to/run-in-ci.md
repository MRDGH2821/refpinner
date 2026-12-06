# Run in CI

Use `refpinner lint` in CI pipelines to fail builds when unpinned references appear, verify existing pins online, or export structured JSON results.

## Offline lint check (recommended default)

`refpinner lint` makes **no network calls** by default:

```sh
refpinner lint
```

- Exits `0` when every discovered reference is pinned.
- Exits `1` when any reference is `unpinned`.
- Exits `2` when no supported CI files are found or a file/config fails to read or validate.
- Warnings (such as skipped symlinks, YAML anchors/aliases, or dynamic `${{ ... }}` / `$VAR` references) are printed without changing exit code `0`.

## Verify pins and check for updates online

Pass `--online` to verify pinned action SHAs and container image digests against forges and registries:

```sh
refpinner lint --online
```

- If an exact version tag (or container image tag) moved to a different commit or digest, `lint --online` reports `mismatch` and exits `1`.
- If an upstream host is unreachable or rate-limited, `lint --online` reports `incomplete` and exits `3` without stopping checks on remaining references.
- Available updates (including newer major versions) are reported as `update` without failing unless you also pass `--fail-on-update`:

```sh
refpinner lint --online --fail-on-update
```

## Emit a JSON report

Pass `--json` for machine-readable output:

```sh
refpinner lint --json
refpinner lint --online --json
```

See [Exit codes and JSON](../reference/exit-codes-and-json.md) for the exact `status`, `results`, and `warnings` fields.

## Validate configuration files in CI

Run offline configuration validation before or alongside linting:

```sh
refpinner config validate
```

## Example GitHub Actions step

```yaml
- name: Lint pinned CI references
  run: refpinner lint
```

For online verification in CI without hitting GitHub's anonymous rate limits, pass `GH_TOKEN` (for example `${{ secrets.GITHUB_TOKEN }}`):

```yaml
- env:
    GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
  name: Verify pinned CI references online
  run: refpinner lint --online
```

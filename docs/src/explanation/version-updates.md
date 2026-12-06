# Version updates

`refpinner update` updates pinned actions and container images conservatively so upgrades stay predictable and auditable.

## Update limits (`--major`, `--minor`, `--patch`)

`refpinner` defaults to `--minor` (stay within the current major version):

| Limit               | Allowed changes (from `v4.2.1`)                                                    |
| ------------------- | ---------------------------------------------------------------------------------- |
| `--patch`           | Same major and minor (`v4.2.1` -> `v4.2.10`, not `v4.3.0`)                         |
| `--minor` (default) | Same major (`v4.2.1` -> `v4.10.0`, not `v5.0.0`)                                   |
| `--major`           | Any higher version (`v4.2.1` -> `v5.0.0`), updating `(track: v4)` to `(track: v5)` |

### Precision matching

`refpinner` only compares versions with the same numeric precision (`v4.11` is not compared against `v4.10.0`). If a pin only has an abbreviated tag like `v4` and no exact version tag can be found at that commit, `--patch` refuses with an error because the minor version is unknown, while `--minor` and `--major` follow the floating `v4` tag directly.

## Tag movement safety

If an exact version tag (for example `v4.2.1`) or a comparable container image tag (for example `node:20.11.0-alpine`) now points to a **different** commit or digest than the one pinned in your workflow, `refpinner` stops with an error (`tag ... moved to ...; review it before updating`) instead of silently overwriting a mutated release tag.

For non-comparable floating/opaque tags (such as `alpine:latest` or `# main`), a new digest or commit is treated as the update itself.

## Prereleases (`--pre` and `--rc`)

By default, `refpinner update` only selects stable releases:

- An existing prerelease can advance within the **same** numeric version (for example `v4.2.1-beta.1` -> `v4.2.1-beta.2` -> `v4.2.1-rc.1` -> `v4.2.1`), but cannot jump to a newer version's prereleases without opting in.
- `--rc` admits release candidates (`rc`, `rc.1`, `rc1`, case-insensitive) in addition to stable releases.
- `--pre` admits all SemVer prereleases in addition to stable releases.
- `--pre` and `--rc` conflict with each other and still obey `--major`, `--minor`, and `--patch`.
- Build metadata (`+build.1`) does not change precedence, and metadata-only differences are not treated as updates.

## Container image tags and `version_rules`

By default, container image tags are split into a primary version plus optional frozen suffix (`-alpine`, `-slim`) or named versioned component (`-alpine3.19`):

- Upgrades keep the same frozen suffix and component names (`4.2.1-alpine` only upgrades to `*-alpine`).
- When both the primary version and a variant component change (or a tag uses a custom layout), `refpinner` reports an ambiguity error unless you add a `version_rules` entry in `refpinner.toml` or pin a concrete tag.
- With `version_rules`, named captures (`major`, optional `minor`, `patch`, `prerelease`, `suffix`, plus custom named groups) control parsing; custom named components stay fixed during unattended updates.

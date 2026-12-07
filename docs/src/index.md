# Refpinner

**Refpinner** is a local-first CLI tool for linting, pinning, and updating CI/CD dependencies across **GitHub Actions**, **Forgejo Actions**, **Gitea Actions**, and **GitLab CI**.

By default, `refpinner lint` runs completely offline with no network calls, and `pin` and `update` only preview changes unless you pass `--write`. Every write validates the edited YAML AST and saves the original file to a numbered backup (`.bkp`, `.bkp2`, ...) unless the file is tracked by a supported VCS (or overridden with `backup`, `--backup`, or `--no-backup`).

## Supported platforms and references

| Platform | Discovered files                                                                                         | What refpinner pins                                                                                        |
| -------- | -------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| GitHub   | `.github/workflows/*.{yml,yaml}`, `action.{yml,yaml}` at project root or under `.github/actions/**`      | Actions (`owner/repo@sha`), reusable workflows, job/service/Docker action container images (`@sha256:...`) |
| Forgejo  | `.forgejo/workflows/**/*.{yml,yaml}`, `action.{yml,yaml}` at project root or under `.forgejo/actions/**` | Shorthand and URL actions, reusable workflows, container images                                            |
| Gitea    | `.gitea/workflows/**/*.{yml,yaml}`, `action.{yml,yaml}` at project root or under `.gitea/actions/**`     | Shorthand and URL actions, reusable workflows, container images                                            |
| GitLab   | `.gitlab-ci.yml`, `.gitlab-ci.yaml`, local `include` targets, plus configured or explicit GitLab files   | Job/service container images (`image`, `services`), cross-project `include` entries (`project` + `ref`)    |

## Where to start

- **New to refpinner?** Follow [Getting started](tutorials/getting-started.md) to install the CLI, lint your workflows, and apply your first pins.
- **Need a specific setup?** Browse the [How-to guides](how-to/github-actions.md) for GitHub Actions, Forgejo/Gitea, GitLab CI, project configuration, credentials, and CI checks.
- **Looking up a flag or setting?** Check the [CLI reference](reference/cli.md), [Configuration reference](reference/configuration.md), and [Exit codes and JSON](reference/exit-codes-and-json.md).
- **Want to understand the design?** Read [How pinning works](explanation/how-pinning-works.md) and [Version updates](explanation/version-updates.md).

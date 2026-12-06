# Manage credentials

`refpinner` supports host-scoped credentials for private repositories, private container registries, and higher API rate limits across GitHub, GitLab, Forgejo/Gitea, and OCI registries.

Credentials are always scoped by `(host, service)` so a token for one host or service is never sent to another.

## Lookup order

For each `(host, service)`, `refpinner` looks up a token in this order:

1. **Authenticated CLI / credential helper**
   - `github`: `gh auth token --hostname <host>`
   - `gitlab`: `glab config get token --host <host>`
   - `registry`: Docker credential helper (`docker-credential-*`) for `<host>`
   - `forgejo`: no CLI lookup
2. **System keyring** (`refpinner:<service>` for `<host>`)
3. **Host-scoped environment variables**
4. **Consented credentials file** (`credentials.toml`)

If a stored or environment credential receives an `HTTP 401` or `HTTP 403` rejection (or `HTTP 401` from a registry token service), `refpinner` prints a warning and retries without authentication so public repositories can still succeed.

## Environment variables (recommended for CI)

| Service                                | Host matching rule                                                                                           | Token variables (in order)                             |
| -------------------------------------- | ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------ |
| `github` (`github.com` or `*.ghe.com`) | Automatic for `github.com` and `*.ghe.com`                                                                   | `GH_TOKEN`, `GITHUB_TOKEN`                             |
| `github` (other hosts)                 | Automatic for non-`github.com` / non-`*.ghe.com` hosts                                                       | `GH_ENTERPRISE_TOKEN`, `GITHUB_ENTERPRISE_TOKEN`       |
| `gitlab`                               | Matches `GITLAB_HOST`, `GL_HOST`, or `GITLAB_URI` (defaults to `gitlab.com` when unset)                      | `GITLAB_TOKEN`, `GITLAB_ACCESS_TOKEN`                  |
| `forgejo`                              | Matches `REFPINNER_FORGEJO_INSTANCE`, or `REFPINNER_FORGEJO_HOST` when `REFPINNER_FORGEJO_INSTANCE` is unset | `FORGEJO_TOKEN`, `GITEA_TOKEN`                         |
| `registry`                             | Matches `REFPINNER_REGISTRY_HOST`                                                                            | `REFPINNER_REGISTRY_TOKEN` (`user:pass` or bare token) |

Example for a Forgejo instance:

```sh
export REFPINNER_FORGEJO_INSTANCE="https://codeberg.org"
export FORGEJO_TOKEN="YOUR_FORGEJO_TOKEN"
refpinner pin --forgejo-action-source self
```

Example for a private container registry:

```sh
export REFPINNER_REGISTRY_HOST="ghcr.io"
export REFPINNER_REGISTRY_TOKEN="username:YOUR_TOKEN"
refpinner pin
```

## Store, list, and remove credentials locally

Valid `--service` values are `github`, `gitlab`, `forgejo`, and `registry`.

### Store a token interactively

```sh
refpinner credentials store --host codeberg.org --service forgejo
```

- `store` requires an interactive terminal; unattended runs fail with `credentials store requires an interactive terminal; unattended runs never save automatically`.
- You are prompted for confirmation (`[y/N]`) and then for the token.
- `refpinner` saves to the system keyring when available and falls back to the plaintext credentials file (`0600` permissions on Unix) at `$REFPINNER_CREDENTIALS_FILE`, `$XDG_CONFIG_HOME/refpinner/credentials.toml`, or `$HOME/.config/refpinner/credentials.toml`.

### List stored credentials

```sh
refpinner credentials list
```

Prints each entry from the credentials file as `<host> <service> <source>` without revealing token values.

### Remove a stored credential

```sh
refpinner credentials remove --host codeberg.org --service forgejo
```

Removes the entry from both the system keyring and the credentials file. If no entry exists in the credentials file, it exits with status `2` and prints `no stored credential for <host> (<service>)`.

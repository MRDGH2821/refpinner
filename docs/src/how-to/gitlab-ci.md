# GitLab CI

Use `refpinner` to lint and pin container images and cross-project `include` entries in GitLab CI pipelines, including local `include` files.

## What gets scanned

`refpinner` discovers `.gitlab-ci.yml` and `.gitlab-ci.yaml` automatically (at the scan root and in projects up to two folders below `--path`).

Custom GitLab CI paths are not auto-discovered by filename alone, because arbitrary `.yml` files can belong to other tools. To include custom GitLab CI files:

- Pass them explicitly as positional arguments (`refpinner lint ci/build.yml`), or
- Configure them under `files` in `refpinner.toml` with `platform = "gitlab"`.

When you supply a file explicitly, `refpinner` checks its YAML keys (`include`, `stages`, `workflow`, `default`, `image`, `before_script`, `after_script`, sequence `services`, or jobs with `script`, while rejecting files with a top-level `on` key) to recognize GitLab CI content.

## Local includes

`refpinner` recursively follows local `include` entries from `.gitlab-ci.yml` (both string entries like `include: "/ci/test.yml"` and mapping entries with `local:`, including glob wildcards):

- Paths resolve relative to the scanned project root.
- Paths starting with `http://` or `https://` are treated as remote includes (and emit an `unsupported remote include` warning) rather than local files.
- `exclude` patterns apply to included files too.
- Missing, inaccessible, or `$VARIABLE`-containing local includes emit warnings without failing `lint`.
- Symlinks and nested `.git` repositories are never followed when resolving local includes.

## Pinning images and project includes

Inside GitLab CI files, `refpinner` handles:

- **`image` and `services`:** Top-level (deprecated global), `default:`, and job-level `image` (string or `name:`) and `services` (list of strings or `name:` mappings). `variables:` mappings are ignored so a variable named `image` is not misread.
- **`include` with `project`:** Entries using `project:` are checked for a 40-character commit `ref:`.
  - If `ref:` is missing, `refpinner pin --write` resolves the project's `default_branch` via the GitLab API and inserts `ref: <40-char-sha> # <branch>` right after `project:`.
  - If `ref:` is a branch or tag, `refpinner pin --write` replaces it with the 40-character commit SHA and appends `# <original-ref>`.

Non-project `include` keys (`remote:`, `component:`, `template:`), `$` variables, and YAML anchors/aliases emit warnings without failing `lint`.

## Self-managed GitLab instances

By default, `refpinner` queries `https://gitlab.com/api/v4`. To point at a self-managed GitLab instance:

```sh
export REFPINNER_GITLAB_API_URL="https://gitlab.example.com/api/v4"
refpinner pin
```

For private GitLab repositories, see [Manage credentials](manage-credentials.md) for `glab` CLI, `GITLAB_TOKEN`/`GITLAB_ACCESS_TOKEN`, keyring, and credential-store options.

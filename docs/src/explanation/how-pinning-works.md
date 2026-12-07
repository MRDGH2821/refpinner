# How pinning works

`refpinner` is designed so pinning and updating CI dependencies never silently corrupts formatting, comments, quotes, or unrelated YAML nodes.

## What counts as pinned

- **GitHub, Forgejo, and Gitea actions & reusable workflows:** Pinned when the revision after `@` is a full 40-character hexadecimal Git commit SHA. Tags (`@v4`, `@v4.2.1`) and branch names (`@main`) are `unpinned`.
- **Container images:** Pinned when the image includes a `@sha256:<64-hex-chars>` digest. Bare tags (`alpine:3.20`) or untagged images (`alpine`) are `unpinned`.
- **GitLab project includes:** Pinned when `ref:` is a 40-character hexadecimal Git commit SHA.
- **Local references (`./...`, `$/...`) and local Dockerfiles:** Never resolved remotely and skipped by `lint` and `pin`.

## Comment annotations

Because a 40-character commit SHA does not show which tag or branch it came from, `refpinner pin` records the original revision in a trailing comment right after the value:

- If a floating tag resolves to a matching exact version tag (for example `v4` points to the same commit as `v4.2.2`), `refpinner` writes `# v4.2.2 (track: v4)`.
- If the revision is already an exact version tag (such as `v4.2.2`), it writes `# v4.2.2`.
- If the revision is a branch or non-version ref, it writes `# main`.
- Container images keep their tag inline as `name:tag@sha256:...` (or `:latest@sha256:...` when omitted), leaving any existing comment untouched.

During `refpinner update`, the first word of the trailing comment (plus optional `(track: <track>)`) tells `refpinner` whether to follow SemVer tags, a branch tip, or a floating track. Any extra notes after a version word (such as `# v4.2.2, checked 2026-11-10`) are preserved.

For non-version words like branch names, the annotation must end the line or precede another `#` comment so prose comments like `# build step` are not mistaken for branch names.

## Safe YAML replacement and backups

When you run `pin --write` or `update --write`:

1. **Exact span edits:** Only the targeted scalar values and trailing annotations are patched in memory; surrounding quotes, indentation, comments, and `\r\n` vs `\n` line endings remain intact.
2. **AST verification:** `refpinner` re-parses both the original and edited YAML token streams and aborts if any token outside the intended scalars (or newly inserted `ref:` key for GitLab includes) changed.
3. **File-change verification:** Before writing, `refpinner` verifies the file on disk still matches the bytes it originally read.
4. **Backup policy and numbered backups:** Under `auto` (default), if the nearest VCS marker
   (`.git`, `.svn`, `.jj`, `.hg`, `.sl`, `.bzr`, `_darcs`, `.fslckout`, `_FOSSIL_`) confirms via CLI
   that the file is tracked, `.bkp` is skipped. Otherwise, original bytes go to `<name>.bkp`
   (`create_new(true)`, no symlinks, matching permissions) before replacing the target.
   (`backup = "always"` / `--backup` and `"never"` / `--no-backup` skip VCS checks.)
5. **Anchor and alias safety:** Files containing YAML anchors (`&`) or aliases (`*`) are reported as warnings during `lint`, and `--write` refuses to modify them so shared YAML nodes cannot be silently diverged.

## Discovery boundaries and symlinks

- Project discovery walks at most two directories below `--path` so monorepos work without descending endlessly into dependency trees.
- Inside a Git repository, `git ls-files --cached` also surfaces tracked CI files at recognized paths while respecting Git repository boundaries.
- Symlinks are never followed during discovery, local GitLab include traversal, backup creation, or writes.

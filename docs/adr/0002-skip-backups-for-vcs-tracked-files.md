# Skip backups only for VCS-tracked files

`refpinner pin --write` and `refpinner update --write` skip creating numbered
`.bkp` backup files by default when the target file is actively tracked by a
supported VCS (`.git`, `.svn`, `.jj`, `.hg`, `.sl`, `.bzr`, `_darcs`, or Fossil
`.fslckout`/`_FOSSIL_`).

We use marker-first ancestor discovery followed by a read-only per-file VCS CLI
check (falling back to `.bkp` when untracked, ignored, broken, or missing the
VCS binary) rather than skipping backups on directory markers alone, because
untracked files and broken/fixture markers cannot be recovered via `diff`.
This automatic behavior can be overridden via `backup` (`auto` | `always` |
`never`) in configuration, `REFPINNER_BACKUP`, or `--backup` / `--no-backup`.

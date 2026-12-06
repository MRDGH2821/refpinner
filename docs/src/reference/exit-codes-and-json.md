# Exit codes and JSON

## Exit codes

### `refpinner lint`

| Code | Meaning                                                                                                                                   |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `0`  | All scanned references are pinned (warnings and available `--online` updates do not change exit `0` unless `--fail-on-update` is passed). |
| `1`  | At least one `unpinned` reference, an online `mismatch` (an exact tag or image tag moved), or an `update` when `--fail-on-update` is set. |
| `2`  | Scan or configuration error (for example, no supported CI files found, invalid TOML, or unreadable file).                                 |
| `3`  | Incomplete `--online` check (for example, unreachable host or API rate limit on at least one reference).                                  |

### `refpinner pin` and `refpinner update`

| Code | Meaning                                                                                                                  |
| ---- | ------------------------------------------------------------------------------------------------------------------------ |
| `0`  | All references resolved and any requested writes succeeded.                                                              |
| `2`  | At least one file, configuration, argument, or reference resolution/write error occurred (including `update --offline`). |

### `refpinner config validate` and `refpinner credentials`

| Code | Meaning                                                                                                          |
| ---- | ---------------------------------------------------------------------------------------------------------------- |
| `0`  | Operation succeeded.                                                                                             |
| `2`  | Validation error or credential error (invalid service, missing credential on `remove`, non-interactive `store`). |

## JSON output schema (`refpinner lint --json`)

`refpinner lint --json` prints a single JSON object to stdout:

```json
{
  "status": 1,
  "results": [
    {
      "file": ".github/workflows/ci.yml",
      "line": 10,
      "column": 15,
      "text": "actions/checkout@v4",
      "state": "unpinned"
    }
  ],
  "warnings": [
    {
      "file": ".github/workflows/link.yml",
      "message": "skipped symlink"
    }
  ]
}
```

### Top-level fields

| Field      | Type        | Description                                                                                                       |
| ---------- | ----------- | ----------------------------------------------------------------------------------------------------------------- |
| `status`   | `number`    | Exit code that `refpinner lint` returns (`0`, `1`, `2`, or `3`).                                                  |
| `results`  | `Finding[]` | Every discovered reference after `exclude` / `suppress` filtering.                                                |
| `warnings` | `Warning[]` | Discovery-level skip warnings (such as `skipped symlink`, `skipped backup`, or unresolved GitLab local includes). |

### `Finding` fields

| Field    | Type                | Description                                                                         |
| -------- | ------------------- | ----------------------------------------------------------------------------------- |
| `file`   | `string`            | Path relative to `--path`, always using `/` separators.                             |
| `line`   | `number`            | 1-based line number.                                                                |
| `column` | `number`            | 1-based character column.                                                           |
| `text`   | `string`            | Reference string, or warning text when `state` is `"warning"`.                      |
| `state`  | `string`            | `"pinned"`, `"unpinned"`, `"warning"`, `"update"`, `"mismatch"`, or `"incomplete"`. |
| `detail` | `string \| omitted` | Extra context for `--online` `"update"`, `"mismatch"`, or `"incomplete"` findings.  |

### `Warning` fields

| Field     | Type     | Description                                                |
| --------- | -------- | ---------------------------------------------------------- |
| `file`    | `string` | File or include path that triggered the discovery warning. |
| `message` | `string` | Description of why the file or include was skipped.        |

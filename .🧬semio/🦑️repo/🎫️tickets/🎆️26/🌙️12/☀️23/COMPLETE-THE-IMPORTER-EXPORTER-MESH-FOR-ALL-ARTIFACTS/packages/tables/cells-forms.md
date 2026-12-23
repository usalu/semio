# forms: table import/export (in progress, 2026-12-23)

## State

All code is written; nothing has been compiled or tested yet, so no cell is done. Waiting for the lock refresh (forms commands crate gained `base64_codec` and `…forms-archive-codecs`, forms editor crate gained `…forms-archive-codecs`).

| Cell | Import | Export |
|---|---|---|
| csv | written, untested | written, untested |
| tsv | written, untested | written, untested |
| xlsx | written, untested | written, untested |
| json | written (editor file import), untested | written (editor choice), untested |
| zip | written (editor file import), untested | written (editor choice), untested |

## Where (under `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`)

- Table logic and tests: `🚪️io/📊️tables/`.
- Leaves: `🚪️io/📥️import/…/{📊️csv,📑️tsv,📕️xlsx}`, `🚪️io/📤️export/…/{📊️csv,📑️tsv,📕️xlsx}`; registry `🚪️io/🦀️.rs`; mounts `🚪️io/🗜️archive-codecs/🦀️.rs`.
- Kinds constants: `🧬️schema/📸️snapshot/🦀️.rs`; read by `🔖️1/🦀️.rs` `artifact_kind()`.
- Editor: `✏️editor/🎮️commands/{📤️export-table,📥️import-table-request,📥️import-table-file}`, manifest, args bridge, retained commands, play app, results window.

## Decisions

- csv and tsv hold one table (definition or responses), xlsx both as the sheets `Questions` and `Responses`, json and zip the whole document.
- Import merges by id and never deletes. Responses are immutable: an existing id with other values is reported and skipped.
- The older `exportResponses` answer log stays: it keeps the label and kind of each submission, which the wide table cannot.
- Import file limit 2 MiB. At most 20 issues are spelled out in the notice, the rest are counted.

## Checks

- `python3 <ticket>/mesh-matrix.py | grep forms` (22:35): `📋️forms/🗿️artifacts/📋️forms: complete` (10 of 10 cells declared with a mounted leaf; static reading only).
- Nothing compiled, no test run. The forms lock was not refreshed as of 22:34. My queued io-mesh run was cancelled on the coordinator's instruction.

## Still to do (after the lock refresh)

1. One build at a time, `--lib` tests of `semio-s-artifact-forms-forms-archive-codecs` (tables: fixture, round trips, `csv` and `calamine` oracles), `…forms-tests-3` and `…forms-tests-2` (csv and xlsx leaf oracles), `…forms-forms` (editor, `import_table_file` test, retained-route laws).
2. Fix what the compiler and tests report; expected number text `85.0` in the fixture's `responsesGrid` is an assumption to verify.
3. Replace the state table with per-cell results, commands and outcomes; release the claim on `✏️s/🔌️plugins/📋️forms/` (agent `tables-forms`, still held).

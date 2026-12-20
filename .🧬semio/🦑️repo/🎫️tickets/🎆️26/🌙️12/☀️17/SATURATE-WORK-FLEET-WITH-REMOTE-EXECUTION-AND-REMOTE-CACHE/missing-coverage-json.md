# Missing coverage.json files in the change journal module

Module: `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/`

## Cause
`projection-cache.ts` imports `./🧬️schema/coverage.json` (reads `definitions.ProjectionPolicy.const.maximumRecordBytes`) and `🧪️tests/coverage.ts` imports `../🧬️schema/coverage.json` and `./coverage.json`. Neither file was ever committed, so every importer of `🟦️.ts` consumers of `readCoveredProjectionV1` (the graph owner's project-graph read) failed to load on fleet workers.

## Fix (schema-first)
- Added `🧬️schema/coverage.json`: Path, Scope, Name, Exclusions, RawExclusions, Epoch, Cursor, CoverageCase, FenceCase, ProjectionRecord, ProjectionPolicy (`maximumRecordBytes` 4194304, same bound as the vouch record).
- Added `🧪️tests/coverage.json`: 25 coverage vectors and 14 seal vectors (language-agnostic; the Rust `coverage.rs` test already `include_str!`s it with the same keys `coverage`/`seals`).
- Added oracle `coverage` command to `🧪️tests/🐍️.py` (independent Python model of `uncoveredChangePathV1` and `validProjectionFenceV1`) and a test in `🧪️tests/coverage.ts` that compares it with the vectors.
- `coverage.rs` is wired: `📝️workspace/🦀️.rs` mounts it as `journal_coverage` via `#[path]`; its tests consume the new vectors (not run here).

## Verification
`bun test ./🧪️tests/coverage.ts ./🧪️tests/🟦️.ts`: 15 pass, 0 fail. `repo test-file` was cancelled by the machine capacity queue (exit 130, memory pressure), not by a failure. `repo doctor --only=tools` with promote sealed snapshot 0451b8d16168.

## Other relative `.json` imports that do not exist
A scan of `🧰️framework` and `🏢️semio-tech` for static-looking `import ... "./x.json"` found 22 hits, none is a real missing file on the `repo run`/graph path: all are inside test files or `📜️script.ts` template strings that generate source into temporary directories (e.g. `./data.json`, `./policy.json`, `./🔣️.json` fixtures, `📜️script.ts` of the mcp rust package). Not individually verified; no other real top-level missing JSON import was found.

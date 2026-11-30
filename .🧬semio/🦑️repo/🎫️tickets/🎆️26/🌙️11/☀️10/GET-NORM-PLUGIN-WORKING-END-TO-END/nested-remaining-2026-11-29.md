# Nested norm workspaces, remaining run (interim, 2026-11-29 21:40)

| Workspace | State | Passed / Failed |
|---|---|---|
| bridge | green; gate fixed | 0 / 0 (binary workspace, no tests; exit 0) |
| iso16757 | three test-compile fixes applied; run `r4` queued at capacity gate (about 80 min) | pending |
| din18599 | cold-trait import fix applied; run `r2` compiling (about 96 min) | pending |
| en1997 | snapshot refusal fix applied; run `f1` running (about 190 min) | pending |
| en1995 | strength-class assertion fix applied; run `f3` queued | pending |
| en1990 | decode-call signature fix and test-support dev-dependency applied; run `f3` queued | pending |

## Fixes (none confirmed by a compile yet except the bridge)
- Bridge: `has_doc_tests` in `nested-suites.sh` skips `--doc` for binary-only workspaces.
- ISO 16757 and EN 1997 snapshot tests: `OriginalSnapshotRefusal` is a tuple struct over `String`; assertions use `error.0.contains("Canceled")` (the `JsonBorrowError` assertion keeps `.kind`).
- EN 1990 snapshot test: `decode_sqlite_snapshot_record_native` now takes `&mut` constructor, `native_owner` and `output`; call wrapped in `original_owners::with_decoding`.
- DIN 18599 diff unit test: imports `ColdDiffAlgebra`/`ColdMutation` for `diff`/`inverse`.
- EN 1990 and ISO 16757 mutations crates: `semio-os-store-test-support` added as dev-dependency (Cargo.toml and Cargo.lock).
- EN 1995 text snapshot test: `strength_class` compared with `StrengthClass::Gl28h`.

## Files changed
- `🗿️artifacts/📇️iso16757/.../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`, `📇️iso16757/.../🧬️mutations/📦️packages/🦀️rust/Cargo.toml`, `📇️iso16757/Cargo.lock`
- `🗿️artifacts/🌍️en1997/.../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🗿️artifacts/⚖️en1990/.../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`, `⚖️en1990/.../🧬️mutations/📦️packages/🦀️rust/Cargo.toml`, `⚖️en1990/Cargo.lock`
- `🗿️artifacts/⚡️din18599/.../🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🪵️en1995/.../🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`
- Ticket folder: `nested-suites.sh`, `nested-rem.sh`, `nested-rem-after-hold.sh`

## Remaining
The shared capacity gate. Logs: `🗑️generated/nested-par/<family>/`. Rerun with `nested-rem.sh <dir> <name> <tag>`.

## Status 21:40
The coordinator killed every nested run twice for the publication (and once for the lane-key bug) and set `publication-priority.hold`. No run has produced a compile result except the bridge. `nested-rem-after-hold.sh` (running) resubmits EN 1997 `f3`, DIN 18599 `r4`, ISO 16757 `r6`, EN 1990 `f5` and EN 1995 `f5` once the hold file disappears. `kill-run.sh <family> <tag>` kills a run tree. Static review of `semio_framework_value::` names used by the four families' sources found no missing items.

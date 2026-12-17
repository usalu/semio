# import5d report

## Task 1: two 5D unit-2 import tests

Root cause: not a framework or s5d regression. The test helper `finish_original_import` (`5d/…/✏️editor/🧪️tests/🔬️unit/🔌️in-port-and-lane-verbs/🦀️.rs`) returned `Ok(())` as soon as `advance_original_media_import` answered `Ok(true)`. A refused import (job fault from `puzzle5d_decode_import_fragment` / `puzzle5d_rewrite_import`) is not an `Err` of that call. The framework retains it in `OriginalMediaImport.terminal: Option<Result<(), ArtifactBoundedToolFault>>` (`🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:75`) and `advance_original_media_import` (`🎞️media-transfer/🦀️.rs:17`, unchanged against HEAD) completes with `Ok(true)`. Nothing in the helper read `terminal`.
- Checked and cleared: s5d typed conversions in `snapshot-import/🦀️.rs` (only row accessors changed; both refusals at lines 132 and 171 are intact), and the uncommitted framework diffs in `🪢️members/…/action-dispatch`, `render-surface`, `typed-command`, `🎞️media` (diagnostic `note_silent_gate` calls and a render loop only, none on the media-import path).
- Fix: the helper now maps `progress.terminal == Some(Err(fault))` to `Err(decode_typed_operation_fault_page(fault.as_bytes()).into())`.
- Result: both tests pass (`2 passed; 0 failed`).

## Task 2: stale `SnapshotReadRegistryHandle` import

Only one source file used it: `◻️2d/…/✏️editor/🧰️kit/🔗️create-node-source/🧪️tests.rs` (compiled into `text-inverse` via mirror). Import changed to `store::{SnapshotReadRegistryHandle, os_store::snapshot_read::SnapshotRead}`. No stale use in the 3D or 5D workspaces (grep over `✏️s`).

## Files changed
- `5d/…/✏️editor/🧪️tests/🔬️unit/🔌️in-port-and-lane-verbs/🦀️.rs`
- `2d/…/✏️editor/🧰️kit/🔗️create-node-source/🧪️tests.rs`
- `2d/…/🧬️schema/🧬️mutations/🔤️text/↩️inverse/📦️packages/🦀️rust/Cargo.toml`: the mirrored test also needs the `semio-framework-value-clone-source-testing` dev-dependency (second compile error, `semio_framework_value_clone_source_testing` missing). Added.
- `2d/Cargo.lock`: one line added for that dev-dependency (via `cargo metadata --offline`).

## Verification
- 5D unit-2 `--lib`: 112 passed, 0 failed (log was `🗑️generated/import5d/full.log`).
- 2D `cargo check -p semio-s-artifact-puzzle-2d-text-inverse --tests` on `◻️2d/Cargo.toml`: exit 0.

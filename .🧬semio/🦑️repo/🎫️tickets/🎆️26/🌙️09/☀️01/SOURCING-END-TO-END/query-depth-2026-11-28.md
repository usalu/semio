# Query Depth Overflow on `handle_action` (2026-11-28)

## Finding
- The overflow (`BinaryEditorApps` closure over `VcsArtifactApp<EditorApp<BinaryEditor>>`, `handle_action` future layout) no longer reproduces on the current tree. A peer's concurrent framework edits (async chain in `plugin-app-impl` and neighbours) removed it.
- A peer had added `#![recursion_limit = "256"]` to the mutations crate root (`semio-s-artifact-stdio-binary-mutations`, `🧬️mutations/📦️packages/🦀️rust/🦀️.rs`). It hid the problem and is not needed.

## Fix
- Removed that `recursion_limit` line (file above). `io-registry` already carries an older one, untouched.

## Verification (isolated `CARGO_TARGET_DIR=/Users/ueli/t/src-depth`, wasm32-wasip2, prototype)
- `cargo build -p semio-s-artifact-stdio-binary-mutations --lib` without the limit: Finished, no depth error (the failing mode was build/codegen, not check).
- `cargo check -j 2 ... -p semio-s-plugin-sourcing-slabs-component --lib`: Finished.
- `cargo test -p semio-plugin-reactor-app` natively: 5 passed, 0 failed.

## Open
- Layout depth of the `handle_action` future is still near the limit; if it regrows, box at the dispatch boundary (`dispatch_action_received`, already uses `Box::pin` at typing steps).
- Scripts: `depth-check.sh`, `depth-build.sh` in this folder; logs under `🗑️generated/depth-*.log`.

## Structural fix (second round, after the overflow returned in the hub editor-app and viewer-app)
- Cause: the layout of the `handle_action` future (enum delegate over `VcsArtifactApp::handle_action`) inlines the whole `dispatch_action` -> `dispatch_action_received` state machine, so its depth grows with every layer peers add.
- Fix: `dispatch_action` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` now awaits `Box::pin(self.dispatch_action_received(..))`. A boxed future's layout is a pointer, so the `handle_action` layout stops there and `dispatch_action_received` is laid out as its own bounded query. Behaviour is identical; the cost is one heap allocation per dispatched action (negligible next to the retained-turn work per action; not benchmarked). No `recursion_limit`.
- Verified: hub wasm32-wasip2 build `semio-hub-sourcing-component` (prototype profile, plain-cargo config, own target dir) finished in 20m59s, `semio-hub-sourcing-editor-app` and `-viewer-app` compiled with no depth error. `cargo test -p semio-plugin-reactor-app` 5 passed, 0 failed.
- Note: the hub build used `-j 3` via `depth-build.sh`, not `-j 2`.

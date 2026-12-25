# 🧺️ Split: `semio-renderer-wgpu-pending-raster` below `semio-renderer-wgpu-scene-state`

Not compiled or tested. Only the boundary counter ran (`measure.ts --stage`): 2 crates, 0 errors.

## Moved (seam: the pending raster registry reads no scene state; no parameter inversion needed)
- Module `🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/{🦀️,🪪️row,🪪️surface}.rs` (files stay, now mounted by the new root).
- From the old root: `SceneCell` and the six `PENDING_RASTER_*` statics with their wasm32 `thread_local!` twins.
- New crate: `🎯️targets/🧊️wgpu/🪣️pending-raster` (`🦀️.rs`, `📦️packages/🦀️rust/{Cargo.toml,📋️project.json}`).

## Numbers (worst row, bytes / lines)
- scene-state: 251321 / 4587 before, 141770 / 3142 after.
- pending-raster: 110143 / 1467.

## Visibility
- `SceneCell::new`: private -> `pub`; added `impl Default for SceneCell` (clippy `new_without_default`).
- `PendingRasterSurfaceRetirement::{new_boxed, close_step, terminal_is_empty}`: `pub(crate)` -> `pub` (used by scene surface retirement).
- No delegates. Old crate: `pub use semio_renderer_wgpu_pending_raster::*;`, so every `semio_renderer_wgpu_scene_state::…` path stays.

## Manifests
- scene-state drops thread-isolation, raster-decode, value-source-turn, ui-prepared, ui-wgpu-raster-index; `testkit` forwards `pending-raster/testkit`.
- scene-state dev-dependency `pending-raster` with `testkit` is REQUIRED: `SceneCell`'s `cfg!(test)` now sees the lower crate, so per-thread isolation in scene-state's own tests comes from the `isolated` feature.
- New crate dev-dependencies add `semio-framework-value` `testkit` (the row law uses `effect_fixture`).

## For the coordinator
- Add `…/🎯️targets/🧊️wgpu/🪣️pending-raster/📦️packages/🦀️rust` to members of `Cargo.toml` and `🧰️framework/Cargo.toml`; update `Cargo.lock` and build owners.
- Compiler fixtures staged: `🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/{🔣️.json,schema.json}` (new row, 99 -> 100). Other splits edit the same two files: merge the rows and set the count to the total.

## Found, not changed
- `🪣️pending-raster/🦀️.rs` mounts `#[cfg(test)] 🧪️tests/🦀️.rs`, which does not exist in the live tree or HEAD. Test builds of scene-state fail on it today; after the split the failure belongs to pending-raster's test build (and scene-state's tests build again).

## Checked
- Identifiers of the three moved files resolve through their own `use` lines or the new root; old root imports used only by the moved code are removed.
- `🧯️test-support/📜️repo-text` reads the moved file by its unchanged path.

## Unsure
- Compilation, clippy, wasm32 build, and whether `cargo test -p` of the new crate needs further test features.
- `edits` to live files are whole-file copies: apply only if the sha256 in `bases.txt` still matches, else re-run `split.py` (it rewrites tree and bases from the live tree and asserts every anchor).

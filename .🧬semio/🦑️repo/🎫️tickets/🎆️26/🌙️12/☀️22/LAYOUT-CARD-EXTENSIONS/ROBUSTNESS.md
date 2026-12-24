# 🛡️ Robustness lane (`risks`)

Closed early on 23 Dec 22:10 (usage limit). **Nothing here was compiled or run.** The only build waited for a cargo lane and was cancelled. The edits were reviewed by eye and pass a `rustfmt` parse.

## Done (unverified)

### Close hang
Nobody had fixed it. Both close rotations in `🧰️framework/…/🔌️plugin/🪟️window/🫧️transient/🦀️.rs` turned a child's `Blocked` into progress. `rotate_close` now forwards the wait once every open child has waited in a row (`partition_blocked`, `owner_blocked`).
- Test: `a_held_window_snapshot_blocks_the_registry_close_until_it_returns` in `…/🫧️transient/🧪️tests/🧪️transient-root`.
  `repo --language=en cargo --store=shared --configuration=prototype -- test --manifest-path Cargo.toml -p semio-plugin-tests-19`
- Run the same package's `retirementFairness` law in `🪟️retained-window-input`: it closes a paused partition and now sees `Blocked`.

### Page Drawing source under one-unit turns
Alias binding and staged projection are atomic multi-unit steps, so they state their demand instead of being split. A turn holding less waits.
- Framework: `ChildReadCursor::next_work_demand` (`advance` waits instead of refusing), `ChildReadSourceCustody::next_admit_work_demand`.
- Layout: `OriginalPageDrawingSource::work_demand(body)`, both `advance` paths wait below it, `LayoutRenderWork::work_demand` passes it on.
- Tests: `layout-engine` `drawing`; `layout-editor-tests` and `layout-viewer` `drawing`.

## Open
1. **Law for the source.** `E/🧪️tests/🔬️unit/page-drawing-source.rs` now funds turns in full, with the stated demand and one unit short, but is still compiled by no package. To mount it, add at the end of `E/⚙️engine/🎬️scene/🧵️drawing/📖️source/🦀️.rs`:
   `#[cfg(test)] #[path="../../../../🧪️tests/🔬️unit/page-drawing-source.rs"] mod tests;`
   It did not build against the registry retirement before this change, so expect compile fixes.
2. **Window-config stack (about 4.7 MiB of 8 MiB).** No code changed. The 82-frame chain is in `~/Library/Logs/DiagnosticReports/semio_s_artifact_layout_layout_editor_commands_tests-d101ded7dac-2026-12-23-022540.ips`: typed publication (`inline_interaction_and_latest_wins` → `stall_witness_and_unit_advance`), `ensure_original_partition` → `OriginalStoreGenesis` → `ArtifactStoreReplayInitializer`, then `original_construction_step` and `decode_state`. Frame sizes need a built binary (read the `sub sp` prologues); `semio-plugin-tests-19` mounts the window-config tests.

## Already covered
One render with a document background drawing and a page drawing: the second case of `🧪️tests/🧫️fixtures/🖍️drawing-render`, asserted in the viewer and both editor windows. It passed in the evening run of 23 Dec, before the changes above.

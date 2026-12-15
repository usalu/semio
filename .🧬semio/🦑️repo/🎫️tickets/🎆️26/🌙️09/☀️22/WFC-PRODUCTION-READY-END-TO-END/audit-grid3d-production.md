# 🧱️ WFC grid3d Production-Readiness Audit

Read-only audit. No source files were edited and no git command was run.

## Path aliases

- `ART` = `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/`
- `SUB` = `ART/🏅️standards/🔖️1/🪆️subsets/✳️any/`
- `ENG` = `✏️s/🔌️plugins/🀄️wfc/⚙️engine/⚙️engine/`
- `HOST` = `ART/🔨️modules/🏠️host/💡️inferences/🦀️.rs`
- `FILL` = `SUB/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs`
- `EDROOT` = `SUB/✏️editor/🦀️.rs`
- `GRIDWIN` = `SUB/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs`
- `PREVIEW` = `SUB/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs`
- `SNAP` = `SUB/🧬️schema/📸️snapshot/🔣️.json`
- `MUT` = `SUB/🧬️schema/🧬️mutations/`

## Summary

The grid3d artifact is structurally sound. The topology, solver, and fill-run cancellation are implemented, and there are no `todo!`, `unimplemented!`, `FIXME`, or `#[ignore]` markers in grid3d or its engine modules. The 256 unit tests cover the mutations, and all six directions including TOP and BOTTOM map to distinct stencil slots.

It is not production-ready for four reasons:

1. Grid size and tile count are uncapped at edit time, so a single resize can freeze the editor.
2. Tile geometry can be silently destroyed by a colour change.
3. Rules and tile labels cannot be edited after creation.
4. The fill and preview paths are O(cells x masked) or do full-grid work every tick.

## Schema field to mutation to UI matrix

| Schema field (`SNAP`) | Mutation (`MUT`) | Palette command (`GRIDWIN`) | Status |
| --- | --- | --- | --- |
| `seed` | `change-seed` | `changeSeed` | OK |
| `width`, `height`, `depth` | `resize-grid` | `resizeGrid` | OK but uncapped (B1) |
| `cellSizesX/Y/Z` | `change-cell-sizes` | `changeCellSizes` (number array, no max) | OK, UX minor (m1) |
| `periodicX/Y/Z` | `change-periodicity` | `changePeriodicity` | OK |
| `tiles[].id` | create / delete only | none to rename | MISSING rename (M2) |
| `tiles[].label` | `create-tile` only | none to edit | MISSING edit (M2) |
| `tiles[].weight` | `change-tile-weight` | `changeTileWeight` | OK |
| `tiles[].media.mesh.color` | `change-tile-media` | `changeTileColor` | OK, but drops mesh (B2) |
| `tiles[].media.mesh.positions/indices` | `change-tile-media` | none, hidden widget | MISSING authoring (M3) |
| `tiles[].media.meshChild` | `change-tile-media` | none | MISSING (M3) |
| `rules[].id`, `tileAId`, `tileBId`, `direction`, `allowed` | create / delete only | `createRule`, `deleteRule` | MISSING update (M1) |
| `pinned[]` | `pin-cell` (also modifies tile), `unpin-cell` | `pinCell`, `unpinCell`, `pickCell` | OK |
| `masked[]` | `mask-cell`, `unmask-cell` | `maskCell`, `unmaskCell` | OK |

Every one of the 14 mutation folders has a palette command. The gaps are field-level, not mutation-level.

## Blocker

**B1. Grid dimensions and tile count are uncapped at edit time.**
- `SNAP` (`"width"` at line 33) has no `maximum`. `MUT/📐️resize-grid/🔺️diff/🦀️.rs:8` rejects only zero.
- `MAX_GRID3D_CELLS = 262_144` is enforced only at solve in `HOST:151`.
- `GRIDWIN:270` renders one box instance per cell, so 1000x1000x1000 builds about 1e9 instance rows on the next render.
- Fix: in `resize-grid/🔺️diff/🦀️.rs`, return `fatal` when `w*h*d > MAX_GRID3D_CELLS`. Add the same check to `create-tile` (`MAX_GRID3D_TILES`) and `create-rule` (`MAX_GRID3D_RULES`). Put `maximum` on the schema properties.

**B2. Tile geometry is silently destroyed by a colour change.**
- `EDROOT:280-282`: `ChangeTileColor` keeps mesh positions only when the current media is `Mesh`. For `MeshChild` or any other media it falls back to `box_media(color)`, which discards the child reference without a warning.
- Fix: for `MeshChild` tiles, change only the colour through a dedicated mutation or return a refusal. Do not overwrite the media.

## Major

**M1. Rule update is missing.**
- `MUT/🚦️create-rule/🔺️diff/🦀️.rs:11` returns `mutation.duplicate-id` for an existing rule id.
- Toggling `allowed` or changing tiles or direction requires delete and recreate.
- Fix: add a `change-rule` mutation folder (id-keyed patch over `allowed`, `direction`, `tileAId`, `tileBId`) and a palette entry next to `GRIDWIN:99-100`.

**M2. Tile id and label cannot be changed.**
- `EDROOT:273-275` sets `label` only at creation. No `change-tile-label` or rename mutation exists.
- Fix: add `rename-tile` (id-keyed, cascades to rules and pins) and `change-tile-label`.

**M3. Mesh authoring is absent.**
- `SNAP:231-235` marks `positions` and `indices` as `widget: hidden`. `EDROOT:143-144` says the editor "has no mesh-authoring affordance".
- Only colour boxes can be authored, so the schema's `mesh` and `meshChild` geometry is not user-editable.
- Fix: add an import action (for example from the `s.stdio.semio` mesh child) and a mesh-child picker.

**M4. Undo and redo are not exposed for grid3d.**
- Inverse mutations exist only as schema folders (for example `MUT/🧱️create-tile/↩️inverse/🦀️.rs`). The grid3d palette does not declare undo or redo.
- The hub component `🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json` has `undo` entries, but I could not confirm that grid3d actions use them.
- Status: unverified. Fix: confirm the framework history covers every grid3d mutation, or add explicit undo and redo commands.

**M5. Multi-user presence is not implemented.**
- `EDROOT` imports `NoPresence` (line 31). The `👥️presence` folders and `🎮️commands` folders are `.empty.md` placeholders.
- Fix: implement presence for the grid editor, or document the single-user limit as an explicit decision.

**M6. The fill tool rebuilds the full grid payload every tick.**
- `FILL:396-398` `is_masked` does a linear scan of `snapshot.masked`. It is called once per cell in `payload_from_child` (`FILL:431-452`), `payload_from_commit` (`FILL:415`), and `empty_payload`.
- `FILL:541` calls `payload_from_child` after every batch of 48 flips, so each tick is O(cells x masked) plus a full allocation and encode.
- `FILL:567` clones up to 512 trace events per tick.
- Fix: precompute a bitset of masked cells in `new()`. Publish only the flipped cells as a delta, the same way the preview delta path is meant to work.

**M7. The preview rebuilds full instance JSON on every render.**
- `PREVIEW:88` calls `preview_instances_json`, and `PREVIEW:91` sets `instances_delta_json: None`.
- `SUB/🚪️io/📝️text/💡️inferences/🌐️scene-projection/🦀️.rs:9` defines `preview_instances_delta_json`, but nothing calls it.
- Fix: wire the delta into `PREVIEW:91` and remove the full rebuild on unchanged frames.

**M8. The grid window rebuilds all instances on every render.**
- `GRIDWIN:270` calls `grid_instances_json(document)`, which is O(cells) per render.
- Fix: publish grid instance deltas per mutation, or cache the instance JSON keyed by document revision.

**M9. The inference loops are O(cells x masked).**
- `HOST:373` `map_one` checks `snapshot.masked.iter().any(...)` for every cell.
- Fix: build a bitset once in `Grid3dInferenceJob::new`.

**M10. The entropy inference is expensive and may be unused.**
- `HOST:869-884`: `dep_input` and `compute` format a `cell_key` string and scan `pinned` and `masked` for every cell, and `shannon_entropy_over_tiles` is recomputed for every cell.
- I found no caller outside `HOST` for `Grid3dEntropy`.
- Fix: delete it if it has no consumer. Otherwise compute the entropy once per snapshot.

**M11. Production panic sites in the fill run.**
- `FILL:490`, `FILL:492`, and `FILL:499` use `expect("child")` in the run loop. The child is checked at `FILL:101` on entry, so these are invariants, but a violation panics the run.
- Other production `unwrap` and `expect` calls: 13 in `HOST` and 11 in `FILL`.
- Fix: return `FillRun::Fault` in place of `expect`.

**M12. English-only mutation messages.**
- 23 `MutationOutcome::fatal`, `error`, or `warning` sites have no German counterpart, in `MUT/*/🔺️diff/🦀️.rs` for resize-grid (3), change-cell-sizes (2), unmask-cell, change-tile-media, change-tile-weight (2), mask-cell (2), unpin-cell, create-rule (3), pin-cell (3), delete-rule, delete-tile, create-tile (3).
- Fix: route each message through a `LocalizedLabel` with en and de, following the palette labels in `GRIDWIN`.

**M13. Commands are placeholders.**
- `EDROOT` declares `🎮️commands`, `🎚️config`, and `🎬️actions` as empty placeholders. Only the palette in `GRIDWIN` is real.
- Fix: confirm the palette is the single source, and delete the empty folders.

## Minor

- **m1.** `GRIDWIN:169`: `changeCellSizes` takes a number array with no maximum and no per-axis helper.
- **m2.** `HOST:277-280`: a rule that references an unknown tile is silently skipped in the compile stage. `create-rule` rejects these, but a tile delete path could leave one behind. Fix: fault instead of skip.
- **m3.** `MUT/📐️resize-grid/🔺️diff/🦀️.rs:12-19`: shrinking refuses if any pin or mask is outside the new bounds, with no cascade. Fix: offer an explicit cascade or a dry-run preview.
- **m4.** `HOST:38` and `HOST:149-152`: `grid3d-inference-admission-exceeded` is a bare code with no localized text.
- **m5.** `ENG/🧊️grid-3d/🦀️.rs:39-51` and `ENG/🧱️solver-grid-3d/🦀️.rs`: engine `TopologyError` and `SolveError` reasons are English-only. They are developer-facing, but a user-facing path could surface them.
- **m6.** `FILL:~602`: `commit-fill` dispatches the whole payload as a JSON string. Fix: send a payload reference.
- **m7.** `FILL:~567`: the trace clone happens on every tick (see M6).

## Checked and OK

- **Six-direction adjacency, including vertical.** `SUB/🧬️schema/📸️snapshot/🦀.rs:139-159` maps TOP and BOTTOM to y+ and y-. The `GRIDWIN:192` select offers all six. The unit test `every_direction_maps_to_its_own_stencil_slot_and_its_own_opposite` covers it.
- **Masked cells do not leak placeholder tiles.** `ENG/🧱️solver-grid-3d/🦀️.rs:65-68` pins masked cells to `PatternId(0)`, but `HOST:373` skips them in `map_one`, so no output row is emitted.
- **Fill cancellation.** `FILL:484` and `FILL:731` honour `is_cancelled` before each step.
- **No stub markers.** There are no `todo!`, `unimplemented!`, `FIXME`, `XXX`, or `#[ignore]` markers in grid3d or its engine modules.
- **Labels in the schema.** Every `x-semio-ui` label in the grid3d JSON schemas has both `en` and `de`.
- **Pins.** Setting a pin on a cell that already has one modifies it, and `pin-cell` refuses masked cells.

## Ranked gaps

1. **B1** uncapped resize and tile count can freeze the editor (`SNAP:33`, `MUT/📐️resize-grid/🔺️diff/🦀️.rs:8`, `GRIDWIN:270`).
2. **B2** colour change silently destroys mesh-child geometry (`EDROOT:280-282`).
3. **M1** rules cannot be updated, only deleted and recreated (`MUT/🚦️create-rule/🔺️diff/🦀️.rs:11`).
4. **M2** tile id and label cannot be renamed (`EDROOT:273-275`).
5. **M3** mesh authoring is missing and the mesh fields are hidden (`SNAP:231-235`).
6. **M6** fill payload rebuilt per tick with O(cells x masked) (`FILL:396-398`, `FILL:541`).
7. **M7** preview rebuilds full instances, delta unused (`PREVIEW:91`, `SUB/🚪️io/📝️text/💡️inferences/🌐️scene-projection/🦀️.rs:9`).
8. **M12** 23 English-only mutation messages (`MUT/*/🔺️diff/🦀️.rs`).
9. **M5** multi-user presence is absent (`EDROOT:31`).
10. **M4** undo and redo are unverified for grid3d.

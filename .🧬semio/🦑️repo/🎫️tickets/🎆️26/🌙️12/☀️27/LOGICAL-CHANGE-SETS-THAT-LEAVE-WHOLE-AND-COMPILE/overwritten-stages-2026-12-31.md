# Mends for overwritten code, 2026-12-31

Stages below `~/.local/share/semio`, bases taken from live on 31 Dec about 06:15. Nothing on live was changed. Nothing was compiled or run: every "red" and "green" below is reasoned from the code.

| # | Stage | Sum (stage-sum.py) | Files | Rows | Tests (red on live, reasoned) | Rust crates | What no test covers |
|---|---|---|---|---|---|---|---|
| 1 | `table-origin-checks-return-stage` | `d3502e453c228d8ac5813688b43c6c76b52dffaed6556b91a8eb85d4a971617a` | 6 | 7, 8, 44 | table cell pick laws, table keyboard laws, facade/mounted layout laws, `fixed_columns_do_not_shift_the_scrolling_band` | `semio-ui-wgpu-events`, `semio-ui-wgpu-engine` | disabled table, row-action press, cell-value check, duplicate table key, outer scroll owner (none restored) |
| 2 | `lowpoly-zip-limit-returns-stage` | `aeefbc5ab1497fc446cacfee2c46adb7eab21f71fb7f97bdc0851729ca5f2e54` | 3 | 53 | `a_zip_that_unpacks_past_the_limit_is_refused`, fault vocabulary test | `semio-s-artifact-lowpoly-lowpoly-model`, `…-lowpoly-io` | the text of the new message in the editor |
| 3 | `disabled-colour-picker-lets-go-stage` | `21a4a3a7320d805447886dffc24c7e81b980daf58afbebcfd17a8b859ac91271` | 3 | 10 | `ColourPicker/🧪️tests/🧩️component`, row `disabled` | none | disabling while no drag runs (popover closes) |
| 4 | `glb-surface-releases-on-context-loss-stage` | `a561c49f4dbe0db51842957a381930bee888b97cd5d9a68d8ba6db3dbe4f4506` | 2 | 23 | `World3dHost/🧪️tests/🫥️context-loss` | none | the effect that calls the release on `webglcontextlost`, and the redraw on restore |
| 5 | `plugin-lifecycle-refuses-replaced-modules-stage` | `d518c4db0c817098150db0b89fcd00ab4d57c4418d531508c722616199cab9c7` | 4 | 4 | `group-overtaken.test.ts` (10 cases) | none | the wiring in `usePluginLifecycle` |
| 6 | `dxf-layer-names-stage` | `8a092eca71de26e93f1dc7b3521d6d008d3a3674642e7a119c01f6658dad0bd9` | 3 | 25 | DXF tests, `layers carry the authored layer name under their line class` | none | a drawing taken straight from the SVG writer; opening the file in a CAD program |
| 7 | `review-menu-request-returns-stage` | `f7a01047a685b0155e91f38a072518941cb6dec939216489efd6d997bcf707d7` | 1 | 48 | `surface-menu/🧪️tests/🔬️unit/review.test.ts` (existing) | none | opening the menu from a mounted review surface |

All bases equalled live after the last stage was built. Built nothing: row 47 (not lost), row 57 (already mended on live).

## 1. table-origin-checks-return

Crates that must compile: `semio-ui-wgpu-events`, `semio-ui-wgpu-engine`. No file of this stage changed on live in the last 6 hours.

Test files (all under `🧰️framework/🔨️modules/🖱️ui`):

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `🧪️tests/🔬️targets-wgpu-events-unit/📊️table-cell-pick-laws` `native_table_pointer_refuses_forged_origins_and_frozen_bands` | picks with a forged binding revision, surface, node, node key or domain (`frozen` already passes) | binding checked in `published_table_matches` |
| same, `native_frozen_pointer_uses_current_clipped_cells_and_contiguous_ranges` | `gap`: selects across unloaded rows; `stale`: goes on after a row key changed | range must be loaded; rows must carry their published keys |
| same, `native_table_drag_extends_and_stops_on_cancel_or_stale_origin` | `revision`: goes on | same binding check |
| same, `native_table_drag_does_not_transfer_across_remounts_or_revisions` | revision 1: the drag is carried into the new tree | no drag is carried over |
| `…/📊️table-keyboard-laws` (both) | key with forged binding or renamed row still moves and picks | same check in `focused_table_cell_key` |
| `🧪️tests/🔬️targets-wgpu-engine-unit/🖼️facade-frame-storm-and-mounted-layout-laws` `frozen_reveal_uncovers_rows_and_keeps_window_authority`, `find_reveal_moves_the_mounted_table_and_leaves_the_sibling_window_alone` | do not compile (`TableCellPick { operation }` does not exist), so the whole engine test module does not; behind that, `scope: "wrong"` reveals and the column request is wrong | the three `operation:` fields are removed from the laws; scope is checked; band columns give (49, 3) and (27, 1) |
| `🎯️targets/🧊️wgpu/⚙️engine/table-reveal.rs` `fixed_columns_do_not_shift_the_scrolling_band` | not there | back, over `band-reveal-fixture.tsv` |

Sources: the check texts are g1-m16's `table-pointer-route.rs` and g1-m11's keyboard file from `overwritten-texts`, joined into today's files (frozen picking by g1-m21 stays). Row keys, the loaded-range rule and "no drag across trees" are g1-m11's: the last is in his router file of 27 09:16, which g1-m21 overwrote on 28 13:57 (not among the judged rows).

Decisions to veto if wrong:
- `band-reveal.rs` is mounted again as the column rule, and g1-m21's `column_slice` with its test is removed. It returns the scrolling count where the table kit (`🪟️window-kits/📊️table`) reads the total including frozen columns, so with frozen columns the target column is never loaded.
- The drag is dropped on every router transfer, as before g1-m21's text; the web table also stops a drag on any new document state.

Not restored (no law, no red case): refusing a disabled table or a press on a row action, the keyboard's cell-value check, rejecting two tables with one key, scrolling an outer scroll owner on reveal.

Open: g1-m11 holds a newer unpublished design of these files (collected in `m11-unpublished-rest-2026-12-27`, `TableCellPick.operation`, asked about in `unsent/g1-m11.md`). This stage does not take it. If it is published later, it must be rebased onto this stage.

## 2. lowpoly-zip-limit-returns

Crates: `semio-s-artifact-lowpoly-lowpoly-model`, `semio-s-artifact-lowpoly-lowpoly-io` (and whatever links them). No file changed on live in the last 6 hours.

No other limit found: lowpoly calls `decode_zip` (unbounded), and the editor only bounds the picked file at 8 MiB (`LOWPOLY_MESH_FILE_RAW_BYTES`), which deflate can expand without bound. The stage uses `decode_zip_bounded` with 64 MiB and a new fault `lowpoly.media.archive-too-large` (English, German), because `MediaTooLarge` now speaks of faces.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `…/💠️lowpoly/…/✳️any/🚪️io/🧪️tests/🔬️unit/🦀️.rs` `a_zip_that_unpacks_past_the_limit_is_refused` (new) | 64 MiB + 1 is unpacked and refused for another reason (and the constant and fault do not exist) | refused with `MediaArchiveTooLarge` |
| `…/🧬️schema/⚠️faults/🧪️tests/🔬️unit/🦀️.rs` (existing) | green | still green: distinct code, both languages |

The new test has no language-agnostic vector and no third-party comparison; it allocates 64 MiB. `m11-lowpoly-stage` and `m11-unsent-stage` carry older or other texts of the same two sources; landing either over this stage removes the limit again.

## 3. disabled-colour-picker-lets-go

No crate. No file changed on live in the last 6 hours. g1-m15's text of 28 02:08 dropped the effect of g1-m21; it is joined into today's picker (`onCancel("frozen")` and close). `open && !disabled` of the old text is not taken: removing the popover in the same render can report `blur` first.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🧪️tests/🧩️component/🟦️.tsx`, new row `disabled` in `gesture.json` | disabling mid-drag keeps the sliders open and reports nothing | popover gone, one `onCancel("frozen")`, no pick, colour restored |

## 4. glb-surface-releases-on-context-loss

No crate. No file changed on live in the last 6 hours. No overlap: neither `solid-cut-whole-stage` (`b05d1852…`) nor `m10-refused-world3d-draw-stage` (`ebde378a…`) carries `glb-surface`; the latter carries `🎨️gltf-material/🟦️.test.ts`, so the new test has its own file. `retireWorldGlbSurfaceGpu` and the `watchWorldContext` effect are g1-m10's of 30 08:53, joined into g1-m21's later file.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `…/🌐️World3dHost/🧪️tests/🫥️context-loss/🟦️.test.ts` (new, `bun test`) | `retireWorldGlbSurfaceGpu` does not exist | releases the clone's textures and geometry only |

The effect that calls it from `GlbInstanceMesh` on `webglcontextlost` has no test (it needs a mounted three.js canvas). The new test has no language-agnostic vector.

## 5. plugin-lifecycle-refuses-replaced-modules

No crate. No file changed on live in the last 6 hours. The rule is g1-m11's `moduleCurrent`, moved to `group-overtaken.ts` and joined into g1-m21's `usePluginLifecycle`: `isSelectionCurrent` receives the acquired sources again, also through the two wrappers passed to the reload callbacks. Removal is not repeated: live already aborts a load or reload on `removed`.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `…/🏛️ShellHost/🚀️plugin-lifecycle/group-overtaken.test.ts` with `group-overtaken.cases.json` (new, `bun test`) | the module does not exist | 10 cases |

The wiring in the hook has no test: nothing renders `usePluginLifecycle` alone today. The cases have no third-party comparison. Not taken from g1-m11: keeping announcements between two group changes, refusing an unload of a re-announced module, resetting state on a catalog change.

## 6. dxf-layer-names

No crate. No file changed on live in the last 6 hours. Replaced on purpose? No reason is written anywhere I searched: g1-m18 wrote a new writer without a base (28 23:49), g1-m21 built on it (29 13:04) without layer names. The SVG writer still writes `data-layer`. Layers are now `<line class group>-<authored name>` (for example `visible-lines-Walls`), so line classes stay apart as today. The rest of the larger writer (hatches, polylines, lineweights) is not brought back.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `…/🖼️IconRenderHost/📤️export/📐️dxf/🧪️tests/🟦️.test.ts` with `🔣️.json` `layers` | the layer is named after the group id `visible-lines-layer-0` | `visible-lines-Walls & doors`; an unnamed path keeps `visible-lines` |

The new case has no third-party comparison.

## 7. review-menu-request-returns

No crate. No file changed on live in the last 6 hours. `reviewMenuRequestV1` is exported again and `useReviewMenu` of g1-m21 calls it; targeted hits stay as on live for every kind.

| Test | Red on live | Green on stage (reasoned) |
|---|---|---|
| `…/🗣️Interpreter/🖱️surface-menu/🧪️tests/🔬️unit/review.test.ts` (unchanged, `bun test`) | imports a function that does not exist | the three cases of `review.json` |

## Rows 47 and 57: nothing built

- 47: `readTopology` (`solid-exchange/topology.cjs`) already certifies poles, seam, trims and unused entities of a sphere before the reader looks at it. The judged report said otherwise and is corrected.
- 57: g1-m18's `🟦️.tsx` covers the current pane folds, and g1-m03 deleted the old test on 31 06:17.

## Not restored for lack of a red case

| What | Live file | What a user could notice |
|---|---|---|
| Refusing a disabled table and a press on a row action | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer-route.rs` | A press in a disabled table still selects; in a sideways-scrolled table a press on a row's action icon can also select the cell under it. |
| The keyboard's cell-value check | `…/🧊️wgpu/⚡️events/⌨️widget-keyboard-and-commit/🦀️.rs` | An arrow key leaves a cell whose editor still shows a value older than the published one, without any sign that it was outdated. |
| Rejecting two tables with one key | `…/🧊️wgpu/⚙️engine/table-reveal.rs` (`table_node`) | Go to cell or find can scroll the wrong one of the two tables. |
| Scrolling an outer scroll owner on reveal | `…/🧊️wgpu/⚙️engine/table-reveal.rs` | When the panel scrolls and the table does not, go to cell or find selects a cell that stays out of view. |

## Stages that would take the ZIP limit away again

`m11-lowpoly-stage` and `m11-unsent-stage` carry other texts of `🔀️exchange/🦀️.rs` and `⚠️faults/🦀️.rs`. Neither may land over `lowpoly-zip-limit-returns-stage`.

## Runs to add to the light line (not added)

1. `cargo test -p semio-ui-wgpu-events` (table cell pick laws, table keyboard laws, table pointer tests).
2. `cargo test -p semio-ui-wgpu-engine` (facade, frame and mounted layout laws; table reveal and viewport tests).
3. `cargo test -p semio-s-artifact-lowpoly-lowpoly-io` and `-p semio-s-artifact-lowpoly-lowpoly-model`.
4. The React component tests of `ui` for `🎨️ColourPicker/🧪️tests/🧩️component`.
5. `bun test` on `🌐️World3dHost/🧪️tests/🫥️context-loss` and `🎨️gltf-material`.
6. `bun test` on `🚀️plugin-lifecycle/group-overtaken.test.ts`, `group-entries.test.ts`, `group-action.test.ts`, `candidate-dependencies.test.ts`; a TypeScript check of the renderer for stages 4 and 5.
7. `bun test` on `🖼️IconRenderHost/📤️export/📐️dxf/🧪️tests` and `🖱️surface-menu/🧪️tests/🔬️unit/review.test.ts`; a TypeScript check of the renderer for stages 6 and 7.

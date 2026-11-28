# 🧭️ Draw Layers, Clipboard, Properties and Arrangement in the Browser (2026-11-28)

Scope: work packages WP2 (clipboard, layers, properties) and WP6 (arrangement, appearance) of `feature-matrix-2026-11-28.md`.
Driver: `journey-layers-arrange-28.mjs` (35 steps, `--locale en|de`, `--only <step prefix>`), run against the served editor on 6064 with
`PLAYWRIGHT_BROWSERS_PATH=<cache>/tools/ms-playwright repo tools exec --light bun -- journey-layers-arrange-28.mjs --serve http://127.0.0.1:6064/ --locale en --output <dir>`.
Helpers used while exploring: `discover-layers-28.mjs` (DOM dump) and `explorer-layers-28.mjs` (live eval server on 6190).

Observables per step: top-level layer count and selected count (status row), Layers panel tree (order, nesting level, `aria-selected`, dimmed rows),
Inspection field values read back after re-selecting another layer and back, painted pixels (orange wedge), notices, and four error classes counted as
failures: page errors, console errors, `typed-operation failed` / guest fault / worker error lines, `refused: dispatch-failed` warnings.
Counted separately (not failures): `interaction selection lost` diagnostics, `interactive-job.stale` refusals, guest linear memory diagnostic.

Final browser result (page reloads by peers between steps are detected and recovered, the document then restarts from the Demo):

| Locale | Passed | Failed |
|---|---|---|
| en | 33 of 35 (last full run) | 17b (intermittent, see 8), 34 (stale-state test race, passes alone, fixed in the script afterwards), 41 (needs restage) |
| de | 33 of 35 | 17b (intermittent, see 8), 41 (needs restage) |

## 📊 Result table

Legend for "browser result": PASS = observable effect asserted in en and de; FIXED-LIVE = fixed in TS and verified in the browser through the dev server;
NEEDS RESTAGE = fixed in Rust, verified natively only; OPEN = defect found, not fixed.

| Feature | Browser result | Root cause | Fix | Files |
|---|---|---|---|---|
| Layer pick and clear selection (row click, Clear Selection, status row, Inspection name) | PASS | - | - | - |
| Multi select (Meta/Ctrl click) | PASS | - | - | - |
| selectAll | PASS (selects the group and its three children: 4) | - | - | - |
| setSelectionMode single / multiple | PASS (single keeps the last pick, multiple keeps two) | - | - | - |
| setInteractionGranularity (strokes/stroke accepted, unknown id refused with `interaction.granularity-undeclared`) | PASS | - | - | - |
| Shift-click range select in the Layers tree | FIXED-LIVE (was: only the clicked row stayed selected) | The interpreter tree hard-coded `selectionMode="single"`, so `getTreeNextSelectionState` clamped every range to the clicked row and `treePickTargetsV1` (which expands a range host-side from the Tree's resolved selection) received one id | pick-bound trees now render with `selectionMode="multiple"`; new test `resolves a shift-click range pick over every row between the anchor and the clicked row` (not executed: the in-source vitest suites run 0 tests under `repo test-file`, runner not located); browser verified: shift range, replace, Meta toggle on and off, clear | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`, test `…/🗣️Interpreter/🧪️tests/🪟️tree-windows/🧬️window-data-and-granularity-picks/🟦️.tsx` |
| Inspector rename (patchLayer name) | PASS (row label and re-selected field) | - | - | - |
| Inspector opacity (setSelectedOpacity / patchLayers) | PASS (field persists, orange pixels drop below 30 percent at 0.5 and return at 1) | - | - | - |
| Inspector visible (toggleLayerVisible via patch) | PASS (pixels 0, row dimmed with `opacity-50`, restored) | - | - | - |
| Inspector blend mode, fill rule | PASS (values persist after re-select, row description shows the blend mode) | - | - | - |
| Inspector fill colour, stroke colour | PASS (value persists, teal repainted to the new colour) | - | - | - |
| Inspector stroke width, caps, joins, dash | PASS | - | - | - |
| Inspector transform x, y, scale x/y, rotation, shear | PASS | - | - | - |
| Fill enabled, stroke enabled | PASS (sequential edits) | - | - | - |
| Locked toggle | PASS (all fields except visible and locked are disabled, Arrange buttons disappear, unlock restores) | - | - | - |
| patchLayers on a multi selection (opacity on two layers) | PASS (both layers carry the value) | - | - | - |
| Two rapid successive Inspection edits (17b) | OPEN, intermittent in en and de: the second edit is refused with `patchLayers refused: dispatch-failed ... interactive-job.stale` and is lost (the UI notice reads "The document changed while this action was being applied, try again") | Strict optimistic commit validation: `CommitPolicy::for_verb` makes every verb except undo and redo `Strict`, so a commit whose base revision moved because the previous patch committed first is rejected instead of rebased. Lives in the job area owned by another agent | not changed. Suggested: rebase property patches (`patchLayer`, `patchLayers`, `setCamera`) on the live revision, or queue a second edit behind the in-flight one. `setCamera` showed the same refusal once during a colour edit | `🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🦀️.rs:150` |
| Arrange: duplicate, delete (Inspection buttons) | PASS (copy appears next to the original, delete removes it, selection cleared) | - | - | - |
| Arrange: z-order bring forward / backward / to front / to back | PASS (tree order asserted) | - | - | - |
| Arrange: group and ungroup (Inspection) | PASS (group nests the two layers, ungroup control offered for a group, all layers kept). Observation: grouping non-adjacent layers puts the group at the lowest member's position, so teal ended below red after group then ungroup | design | not changed | - |
| Arrange: align (Inspection right, top) | PASS (one layer moves horizontally only) | - | - | - |
| Arrange Selection form: all 6 align and 2 distribute operations | PASS (every operation moves at least one layer after the layers were perturbed) | - | - | - |
| Arrange Selection form: z-order, group, ungroup, duplicate, delete | PASS | - | - | - |
| combineBoolean union, intersection, subtract, exclude (Combine Boolean form) | PASS (boolean layer row with the operation as description appears selected, undo removes it). Operands stay listed as layers of the group | - | - | - |
| Copy, paste, cut with Mod+C/V/X | PASS (paste adds a top-level layer and selects it, cut removes it, undo twice restores) | - | - | - |
| Copy, cut, paste from the Actions pane | PASS | - | - | - |
| Clipboard paste of a different layer | PASS | - | - | - |
| Delete and Backspace keys, undo, redo | PASS. Observation: after undoing a delete the restored layer is not selected, so a following Backspace is a no-op | design | not changed | - |
| Undo and redo of an Inspection edit | PASS | - | - | - |
| addLayer from the Layers panel rows (rect, ellipse, line, polygon, text, group, path, boolean) | PASS (each adds one top-level layer and selects it) | - | - | - |
| Catalogue panel lists the layer kinds | PASS | - | - | - |
| moveLayer by dragging a layer row in the Layers panel | FAIL until restage (the dragged row never reorders) | The layers tree declared no `drop` binding and no tree-row reorder payload, so the interpreter never offered a drop and `moveLayer` was unreachable from any UI. `moveLayer`/`dropLayerKind` also named the target `targetRowId` while the tree dispatches `targetId`, and a nested group target arrives as a window path (`drawing-play-layers␟<group>`) | layers tree gets `.drop_action(moveLayer)`; every layer row carries `{"layerId": id}` under `TREE_ROW_REORDER_MIME` (replacing the unused `application/x-semio-drawing-layer-id`); `targetRowId` renamed `targetId` in manifest, commands and laws; `resolve_reorder_target` takes the last path segment. NEEDS RESTAGE. Laws: `layer_rows_are_reorder_sources_under_one_move_layer_drop_binding`, extended fixture `🔣️.json` (path target case) in `layer_drop_fixtures` | layers `🦀️.rs`, move-layer `🦀️.rs`, drop-layer-kind `🦀️.rs`, manifest `🦀️.rs`, `command-laws/🦀️.rs`, layers and move-layer unit tests, `move-layer/🧪️tests/🧫️fixtures/🔣️.json` (all under `✏️editor/`) |
| dropLayerKind (catalogue drag onto the layer tree) | OPEN, no UI route | The interpreter picks only the reorder handler when a tree has a reorder payload and the catalogue shares the dock tab group with the layers panel, so a catalogue drag cannot reach a layer tree drop | not changed (needs a drop handler that merges the catalogue mime with the reorder mime in `node-tree`) | `…/🧱️node-tree/🟦️.tsx` |
| Colour inputs warn `The specified value "" does not conform to the required format` (hundreds per session, whenever the Inspection shows a mixed or empty colour) | FIXED-LIVE (0 warnings in the final runs, was 204 in one run) | the colour input was fed an empty string | colour inputs fall back to `#000000` when the value is not `#rrggbb` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` |

## 🔎 Observations not fixed

- Duplicate and group create names in English only (`Orange Wedge copy`, `Group`) in the German UI: the suffix is stored document data (`clone_drawing_layer_node(.., " copy", ..)`, `🎛️edit-selection/🦀️.rs:50`, host rewrite `🪞️duplicate-rewrite/🦀️.rs:216`). Needs a locale-aware naming input.
- `selectAll` while the mode is Single logs `interaction selection lost reason=validate-state-pruned` (framework diagnostic through `eprintln`, the browser shows it as a console error); paste leaves a stale undeclared `vortex` mirror (`emblem-red`) that validation prunes and reports the same way. State is correct afterwards. Counted in `selectionLoss` of the report, not as failure.
- Re-enabling Fill or Stroke after disabling resets colour and width to defaults (`#000000`, 1) instead of the previous values.
- Guest linear memory crossed 60 percent of the 512 MB budget (about 324 MB) once during the 35-step session, reported once as a console error (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs:73`). Recorded in `guestMemory`; growth per operation not investigated.
- The Semio Emblem group collapsed on its own after an undo/paste sequence in one long run (rows vanished); the journey re-expands it and records `collapsedGroup`.
- The Layers panel rows have no visibility, lock or delete controls; those verbs are only reachable through Inspection, the Arrange Selection form and keys.
- The run environment: peers rebuild and restage the served bundle, so a mid-run page reload happens; the journey detects it (`framenavigated`) and restarts from the Demo.

## ✅ Native verification

`repo capacity run --memory=2200 --cpu=2 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-draw-drawing-editor-interaction-tests -p semio-s-artifact-draw-drawing-editor-commands-tests -- layer_rows_are_reorder_sources layer_drop_fixtures every_row_key domain_bound_rows`
NATIVE_RESULT_PLACEHOLDER

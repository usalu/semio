# 🧱️ wfc `grid3d` editor — production pass

All paths are under `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d`; `S` = `🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Implemented

- **Document**: new `restricted` cells beside pins and masks, mutations `restrict-cell` / `unrestrict-cell` with inverse, diff, cascades, text and binary grammars, SQLite table and fixtures.
- **Commands** (kebab-case, no aliases): `pin-cells`, `restrict-cells`, `release-cells`, `mask-cells`, `unmask-cells`, `keep-preview`, `collapse-selected`, `set-layer`, `next-layer`, `previous-layer`, `toggle-layer-ghost`, `select-layer`, `select-column`, `select-neighbours`. One batch is one tool transaction.
- **Selection**: one `cell` domain for both windows, the artifact tree and the inspector; hidden layers are excluded from actions.
- **Windows**: `🧱️grid` and `👁️preview` draw one volume (`S/🧬️schema/🌐️scene-internals/🧊️volume`): wire cages with a size for the candidate count, tile bodies, distinct shapes for masked, pinned, restricted, contradiction, active, wave and undone; per-axis layers with optional ghosts; above 4096 cells one z layer is drawn.
- **Run**: scoped collapse of the selection, bit-packed cell codes with active, wave, contradiction and undone marks.
- **Inspector**: Details tab `🔍️inspection` for cells, several cells, tiles, rules and the problem or run summary, English and German.

## Keyboard and pointer

- Arrows move along x and y, Alt+Up/Down along z, Shift extends; Mod+A selects all visible cells; 1–9 pins that candidate of the current cell; Shift+U or Delete/Backspace releases; Shift+Enter collapses the selection; Shift+K keeps the shown tiles (scheme shared by the five editors); PageUp/PageDown and G control layers. The 3D host offers no arrow keys of its own.
- Selection rectangle: Shift+drag (also Ctrl/Cmd+drag); with the Select or Lasso utility armed a plain drag draws it, otherwise a plain drag orbits (`world3dLeftPressOrbits`).

## Open

- The run payload replaces the whole state each tick (compact codes); only changed cells are **not** sent separately to the renderer.
- Inspector candidates prune one step to the six neighbours, not to a full propagation fixpoint.
- Selection runs through the host (`domain_id`, `domain_granularity_id`, `selection_json`) in both windows; an armed pin or mask utility takes clicks through the editor's own pick command instead.
- The candidate count is drawn as size; numbers are in instance labels, not in a `World3dAnnotationLayer`. Whether the host paints instance labels is unchecked.
- Checkpoint restore: only the host solver restores, always with the whole grid as scope (`with_scope(None)`). No `grid3d` caller passes a checkpoint and the editor's runs never resume, so there is no user-facing refusal notice and no selection-mismatch test here; a refusal surfaces as the inference fault with the engine's `wfc-checkpoint-*` code.
- No browser acceptance here: the coordinator builds and serves the component.

## Checks

To be filled from the final runs.

## Files

Changed or added: see the list below.

## Shared test causes: interim handover from the stand-in (2026-12-22, 22:11)

All grid3d edits were made between 22:06:48 and 22:07:13, before the queued check (pid 58763) got its grant at about 22:08:36. None after. Nothing here is compiled or run yet.

| Cause | Verdict |
| --- | --- |
| 1 window id in the start effect | Does not apply: `start_effect` already passes the dispatching window. |
| 2 tick counting | Does not apply: the fill tests compare the values inside the delivered ticks only. |
| 3 verbs and declarations | Every mutation kind has a verb. One test defect fixed: `every_declared_action_bridges_to_the_command_it_names` never visited the app-level `commit-fill`, so `bridged` would be one short of `GRID3D_RETAINED_TOOL_IDS`. |
| 4 failure reasons | Applied and fixed: the host inference now matches all three `WfcFailureKind` codes, records `failure` and has `failure()`. |
| 6 option labels | Applied and fixed: `change-solver` had no labels for `heuristic`, `restart.kind` and the `fixed`/`luby` condition. |
| 7 inference tests | The faulty cases did not exist here. Added failure cases (two decision levels for attempts exhausted). |

Files (below `🧱️grid3d`, `S` = `🏅️standards/🔖️1/🪆️subsets/✳️any`):

- `🔨️modules/🏠️host/💡️inferences/🦀️.rs` (cause 4)
- `S/🧬️schema/🧬️mutations/🎛️change-solver/🧬️schema/🔣️.json` (cause 6)
- `S/✏️editor/🧪️tests/🔬️unit/🦀️.rs` (cause 3). Reason for the test change: the action under test is declared in `definition.actions`, which the helper did not read.
- `🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` (new test `every_failure_case_reports_its_reason`)
- `🔨️modules/🏠️host/💡️inferences/🧪️tests/🧫️fixtures/🧯️failure-cases.json` (new)
- `🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🟦️.ts` (new oracle by exhaustive enumeration)

Still missing:

- A run of anything above. `repo test-file` on the new TypeScript oracle is queued in capacity (stand-in's background task); the other grid3d TypeScript tests were not run.
- The "Large documents" step of `production-contract.md`: not started, no patch exists for grid3d.
- Seen while reading, not changed: the fill tool reports every `SearchPulse::Unsatisfiable` as "the grid is unsatisfiable", also when the backtrack or attempt budget ran out (belongs to point 3 of "Large documents").

## Packed keep, paged scene, texts (applied while test run 30794 still waited)

Patches: `grid3d-keep-solution.patch`, `grid3d-paged-scene.patch` (dry run clean; not compiled before the run).

- `set-cell-pins {layout, first, pins}`: one 16-bit word per cell (tile index, `0xFFFE` unpin, `0xFFFF` leave), base64, at most 32,768 cells per row. A kept solution is one transaction (one undo step); 262,144 cells are 8 rows of about 87 KB each. `layout` is `WxHxD:<hash of tile ids>`; another layout is refused. Restrictions are left untouched (see the last section).
- Stale stored result: `wfc.grid3d.preview.stale` with EN/DE notice.
- The 4,096-item gate is gone: every listed route is admitted whatever the document's size. The 2 × 2,048 cell limit of the per-cell verbs stays.
- The three world bodies (editor preview, grid, viewer preview) send resource pages when the renderer receives them. The volume's own `RENDER_LIMIT` of 4,096 instances (one layer above it) is unchanged.
- Text audit: all grid3d rows taken over.
- Checks before compiling: Python mutation oracle 21 vectors / 21 kinds, 0 problems; all JSON parses. No TypeScript test covers the new code beyond the roster twin; TypeScript tests still to run.

## No drawing limit, example load as `replace-content` (applied while run 30794 still waited)

Patch: `grid3d-replace-content.patch`.

- `RENDER_LIMIT` (4,096) is removed from the volume, with the one-layer cut and the `slicedZ` status field. Every visible cell is drawn, and every hidden one as a ghost when ghosts are on. Above the limit the old code drew one `z` layer and said so only in the status JSON.
- Cost, not measured: at 262,144 cells each render still builds the whole instance list (tens of MB as JSON) and sends it as resource pages; a run additionally sends the changed cells. A renderer without page receiving gets the scene inline and cannot hold a large grid.
- Loading an example emits exactly one `replace-content` (the shared form of the contract), so one undo step from any document. `example_load_mutations` is gone. Binary tag 21. Invariants refuse duplicates, not order, because renaming a tile does not re-sort.
- Undo of a load carries the old content; the edit limit is 16 MiB. A grid with all 262,144 cells pinned is covered by a test; a document with long per-cell lists on top of that may be refused before anything changes.
- TypeScript after all changes: host inference 4 pass, SQLite 6, schema suite 25, fill 1 file pass (its test now uses the draft-07 validator the schema declares). Python mutation oracle: 22 vectors / 22 kinds.

## Run 30794 and re-reading (2026-12-23)

- Run 30794 stopped in the framework (`semio-ui-retained-tree-tree`, content store not mounted) before any wfc crate; the coordinator fixed it. Queued again (`test-2.log`).
- Re-reading the new Rust fixed: roster arrays still sized 20 in the mutation tests, the `set-cell-pins` fixture and keep test applying inverses front to back (the framework applies them last first), and imports left unused by removing `example_load_mutations`. These edits are in the tree only, not in the `.patch` files.

## Pins beside restrictions, first test results (2026-12-23)

- A cell may carry a pin and a restriction when the restriction allows the pinned tile. `pin-cell` refuses a tile the restriction lacks, `restrict-cell` refuses a row that lacks the pinned tile, and `set-cell-pins` neither lifts nor restores restrictions: its inverse is one packed row. Keeping a solution stays one undo step however many cells are restricted (test: all 262,144 restricted; keep, undo, redo). Manual pinning of a selection still releases restrictions first.
- The `delete-tile` inverse restores restrictions before pins.
- First full Rust run: 349 passed, 16 failed. Fixed: fixture paths, the commit envelope size (+40 bytes), expected cell codes, a masked-cell test on a pinned cell, the inspector panel test without a restricted cell (empty section), and missing `x-semio-ui` labels in the `replace-content` and `change-solver` schemas. Four "UI arena descendants remain borrowed" failures are assumed to follow from the empty section; a rerun has to confirm it.
- After the fixes: TypeScript schema suite 25 pass, fill 4 pass; Python mutation oracle 22 vectors / 22 kinds, 0 problems.
- Not yet compiled or run: the Rust test fixes and the pin/restriction change. The full run failed in `semio-framework-replication-history` (another edit in progress), then waited for memory, then was stopped at the coordinator's request until the new build tool and engine are in.
- The `.patch` files of this ticket are older than the tree.

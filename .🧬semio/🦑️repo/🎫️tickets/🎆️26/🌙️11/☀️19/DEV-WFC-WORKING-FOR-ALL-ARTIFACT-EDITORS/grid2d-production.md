# grid2d production (2026-12-22)

## Behaviour implemented
- One `cell` interaction domain (cells, tiles, rules) for both canvas windows, the tree and the inspector: click, additive/subtractive/invertive click, rectangle marquee, arrows, shift+arrows, mod+a. A pin is a separate mark, no longer a selection.
- New `restricted` document content beside pins and one `assign-cells` mutation for pin, restrict and release (one batch = one undo step).
- Commands `pin-cells`, `restrict-cells`, `release-cells`, `keep-preview`, `collapse-selected`, `toggle-mask-cells`, `pin-candidate-1..9`, `select-*`, `extend-*`, `select-all-cells`. Keys: 1-9, arrows, shift+arrows, mod+a, shift+u/delete/backspace (release), shift+enter (collapse selected), shift+k (keep preview), shift+m (mask).
- Shared board builder: tile media, candidate mosaic or count, pin/restriction/mask/contradiction/undone/wave/active/selection marks (all shapes, not colour alone); bitmap pixel budget falls back to swatches.
- Fill payload: compact candidate masks of narrowed cells only (count records past the mask ceiling), active cell, wave (max 256), contradiction, undone (max 128). Scoped collapse of the selection through the window config `runScope`.
- Inspector (Details tab): cell, several cells, tile (fields, allowed neighbours, rules), rule, problem and last solve; neighbours wrap on periodic axes; long texts are clipped.
- English and German for every new text.

## Fixtures and independent oracle
- `ANY/✏️editor/🧮️cells/🧪️tests/🧫️fixtures/🎞️cells.json` (domain records, wrapping neighbours, marquee) and `✋️hand/🧪️tests/🧫️fixtures/🎞️restrict.json`: replayed by Rust and by `🧮️cells/🧪️tests/🟦️.ts` (Node `Buffer`, set algebra, Ajv against the tick schema).

## Loading an example is one undo step

- New mutation `replace-content` (binary tag 19, proto field 20), contract "Replace content". `example_load_mutations` emits exactly it, or nothing when the document already holds the example. The old row-by-row batch refused documents with 64 tiles, or 32 tiles and all 16,384 cells masked.
- Refused whole (`mutation.invariant`) when the content breaks a document invariant; its inverse is one `replace-content` with what the document held.
- No command of its own: it is emitted only by `setActiveExample`, so the three editor tests that require one verb per mutation kind skip it.
- Patch: `grid2d-replace-content.patch` (applied), with the grid2d rows of `text-audit.md` (all 40 accepted; the refusal phrase for `unsatisfiable` also changed in the notice table and its fixture).
- Input labels added for `solver` and `restart` in `change-solver` and `replace-content` (found by grid3d's run; `history_edit_inputs_resolve` needs them).

Changed tests, one line each:
- `every_tool_job_id_…`, `the_grid_pane_declares_…`, the declared-verb test: skip `replace-content`, which has no verb by design.
- `switching_example_is_one_undoable_transaction_that_round_trips`: now asserts one step, and no step when the example is already held, instead of the old delete/create list.
- `every` mutation list: one more kind.
- New: `switching_example_from_the_largest_document_is_one_step`, the two `replace-content` fixture tests.

## A pin keeps the restriction (same rule as the graph editors)

- `pin-cell`, `pin-cells`, `keep-preview` and `assign-cells` leave a restriction in place and refuse a tile it excludes; `assign-cells` states pin and allowed tiles together. `replace-content` refuses a pin outside its restriction. New notice `wfc.grid2d.cell.tile-excluded`.
- Undo of `delete-tile` and `resize-grid` gives the affected cells back in one `assign-cells`, so pins and restrictions add no rows per cell. Keeping the largest fully restricted grid is one step (`keeping_the_largest_restricted_grid_is_one_step_that_undoes_and_redoes`).
- Toggling a candidate on a pinned cell still turns the pin into a restriction.

Changed tests, one line each:
- `pinning_a_restricted_cell_drops_the_restriction_and_inverts` became `…keeps_the_restriction…`: the rule changed.
- `a_refused_assignment_changes_nothing`: one more case, a pin its own restriction excludes.
- New: `a_pin_the_restriction_excludes_is_refused`, the largest-grid test, `pinning_keeps_the_restriction_and_refuses_an_excluded_tile` (fixtures `pins` in `🎞️restrict.json`, also replayed in TypeScript).
- Schema suite: every committed snapshot must allow its pinned tiles.

## Runs
RUNS_PLACEHOLDER

## Open
OPEN_PLACEHOLDER

## Files touched
`ANY` = `🏅️standards/🔖️1/🪆️subsets/✳️any`, relative to `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d`. Changed files of the folder per `git status` (includes the restrict-content codecs and fixtures):

```
Cargo.lock
🏅️standards/🔖️1/📦️packages/🦀️rust/🦀️.rs
🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json
ANY/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧬️schema/🔣️.json
ANY/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs
ANY/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/📌️panels/🗿️artifact/🦀️.rs
ANY/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🦀️.rs
ANY/✏️editor/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🪟️window/🦀️.rs
ANY/✏️editor/🪟️window/🧪️tests/🔬️unit/🦀️.rs
ANY/📚️examples/🏜️terrain/🦀️.rs
ANY/📚️examples/🚰️pipes/🦀️.rs
ANY/🔮️oracles/🔣️.json
ANY/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio
ANY/🚪️io/💾️binary/🧬️mutations/🛬️original/🦀️.rs
ANY/🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs
ANY/🚪️io/📝️text/📸️snapshot/🦀️.rs
ANY/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio
ANY/🚪️io/📝️text/🧬️mutations/🦀️.rs
ANY/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql
ANY/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts
ANY/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs
ANY/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts
ANY/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs
ANY/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json
ANY/🧪️tests/🔲️mutate-grid2d-1/🐍️.py
ANY/🧪️tests/🔲️mutate-grid2d-1/🥒️.feature
ANY/🧪️tests/🧩️mount-contract/🦀️.rs
ANY/🧪️tests/🧫️fixtures/🧬️mutations/⚖️change-tile-weight/⚖️biases/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/❌delete-rule/❌️forbids/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🌱️create-tile/🌱️inserts/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-solver/🎛️retunes-the-solve/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🎨️change-tile-media/🎨️redraws/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🎲️change-seed/🎲️reseeds/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/📌️pin-cell/📌️fixes/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/📍️unpin-cell/📍️releases/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/📏️change-cell-size/📏️widens-every-cell/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/📐️resize-grid/📐️shrinks/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/📛️change-tile-label/📛️relabels/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔀️change-rule/🔀️forbids/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️change-periodicity/🔁️wraps-the-x-axis/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔳️unmask-cell/🔳️puts/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🕳️mask-cell/🕳️cuts/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-tile/🗑️removes/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🚦️create-rule/🚦️lets/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🪞️change-tile-symmetry/🪞️classifies/🔺️diff/🔣️.json
ANY/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/🦀️.rs
ANY/🧬️schema/📦️packages/🦀️rust/🦀️.rs
ANY/🧬️schema/📸️snapshot/🔗️.graphql
ANY/🧬️schema/📸️snapshot/🔣️.json
ANY/🧬️schema/📸️snapshot/🛰️.proto
ANY/🧬️schema/📸️snapshot/🟦️.ts
ANY/🧬️schema/📸️snapshot/🦀️.rs
ANY/🧬️schema/🔺️diff/📦️packages/🦀️rust/🦀️.rs
ANY/🧬️schema/🔺️diff/🔗️.graphql
ANY/🧬️schema/🔺️diff/🔣️.json
ANY/🧬️schema/🔺️diff/🛰️.proto
ANY/🧬️schema/🔺️diff/🟦️.ts
ANY/🧬️schema/🔺️diff/🦀️.rs
ANY/🧬️schema/🧪️tests/🧩️suite/🟦️.ts
ANY/🧬️schema/🧪️tests/🧩️suite/🧰️support/🟦️.ts
ANY/🧬️schema/🧬️mutations/🌱️create-tile/📦️packages/🦀️rust/🦀️.rs
ANY/🧬️schema/🧬️mutations/🌱️create-tile/📦️packages/🦀️rust/🪞️mirror/🦀️.rs
ANY/🧬️schema/🧬️mutations/🌱️create-tile/🧪️tests/🔗️mirror.test.ts
ANY/🧬️schema/🧬️mutations/🎯️history-target/🦀️.rs
ANY/🧬️schema/🧬️mutations/📌️pin-cell/↩️inverse/🦀️.rs
ANY/🧬️schema/🧬️mutations/📌️pin-cell/🔺️diff/🦀️.rs
ANY/🧬️schema/🧬️mutations/📌️pin-cell/🦀️.rs
ANY/🧬️schema/🧬️mutations/📐️resize-grid/↩️inverse/🦀️.rs
ANY/🧬️schema/🧬️mutations/📐️resize-grid/🔺️diff/🦀️.rs
ANY/🧬️schema/🧬️mutations/📐️resize-grid/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/↩️inverse/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🔣️.json
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🔺️diff/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🧪️tests/⛔️refuses-a-repeated-tile/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🧪️tests/🔁️loads-another-document/🦀️.rs
ANY/🧬️schema/🧬️mutations/🔁️replace-content/🧬️schema/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/🎯️outcome/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/📸️snapshot/➡️after/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/📸️snapshot/⬅️before/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/⛔️refuses-a-repeated-tile/🦠️mutation/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/🎯️outcome/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/📸️snapshot/➡️after/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/📸️snapshot/⬅️before/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🔁️replace-content/🔁️loads-another-document/🦠️mutation/🔣️.json
ANY/🧬️schema/🧬️mutations/🔗️.graphql
ANY/🧬️schema/🧬️mutations/🔣️.json
ANY/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🦀️.rs
ANY/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust/🪞️mirror/🦀️.rs
ANY/🧬️schema/🧬️mutations/🗑️delete-tile/↩️inverse/🦀️.rs
ANY/🧬️schema/🧬️mutations/🗑️delete-tile/🔺️diff/🦀️.rs
ANY/🧬️schema/🧬️mutations/🗑️delete-tile/🦀️.rs
ANY/🧬️schema/🧬️mutations/🛰️.proto
ANY/🧬️schema/🧬️mutations/🟦️.ts
ANY/🧬️schema/🧬️mutations/🦀️.rs
ANY/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs
📦️packages/🟦️typescript/📜️script.ts
🔨️modules/🏠️host/💡️inferences/🦀️.rs
🦀️.rs
ANY/✏️editor/✋️hand/🦀️.rs
ANY/✏️editor/✋️hand/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/✋️hand/🧪️tests/🧫️fixtures/🎞️restrict.json
ANY/✏️editor/📌️panels/🔍️inspection/🦀️.rs
ANY/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🧩️board/🦀️.rs
ANY/✏️editor/🧮️cells/🦀️.rs
ANY/✏️editor/🧮️cells/🧪️tests/🔬️unit/🦀️.rs
ANY/✏️editor/🧮️cells/🧪️tests/🟦️.ts
ANY/✏️editor/🧮️cells/🧪️tests/🧫️fixtures/🎞️cells.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🖐️assign-cells/🖐️assigns/🎯️outcome/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🖐️assign-cells/🖐️assigns/📸️snapshot/➡️after/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🖐️assign-cells/🖐️assigns/📸️snapshot/⬅️before/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🖐️assign-cells/🖐️assigns/🔺️diff/🔣️.json
ANY/🧪️tests/🧫️fixtures/🧬️mutations/🖐️assign-cells/🖐️assigns/🦠️mutation/🔣️.json
ANY/🧬️schema/🧬️mutations/🌱️create-tile/🧪️tests/🔗️mirror.test.ts
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/↩️inverse/🦀️.rs
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/🔣️.json
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/🔺️diff/🦀️.rs
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/🦀️.rs
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/🧪️tests/🖐️assigns/🦀️.rs
ANY/🧬️schema/🧬️mutations/🖐️assign-cells/🧬️schema/🔣️.json
🔨️modules/🏠️host/💡️inferences/🧩️problem/🦀️.rs
```

## Failures of the first complete test run (321 passed, 27 failed)

Code that was wrong:

- `start_effect` dropped the window id, so the run did not name the window that started it (`the_solve_command_starts_the_fill_run`).
- `assign-cells` had no verb, so no one could trigger it (two declaration tests).
- The host inference job recognised only `wfc-unsatisfiable` as a child failure; the backtrack and attempt codes left as raw faults.
- Enum inputs in three mutation schemas had no `x-semio-ui.options` (`history_edit_inputs_resolve`).
- The artifact panel's solver section was closed by default although its four rows are the settings.
- The terrain example listed its pins out of row-major order, so loading it could not reproduce the document exactly (`switching_example…`).

Tests that were stale or wrong, and why:

- `declared_verb` helper: did not look at app-level actions, where `commit-fill` is declared (dispatched by the run, not by a person).
- Fifty-fifty layout: looked for the text `50`; the layout stores two sizes of `0.5`.
- `a_full_lane_step…`: compared the trace before and after the step that delivers a tick, but the solve happens in the step that stages it.
- Mounted preview: decided the cell the example already pins, so the live payload equalled the idle board.
- Artifact panel sample: an empty section stamps no window, so the sample now masks one cell.
- Attempts exhausted: a three-cell ring has one decision level, so the engine rightly proves it unsatisfiable; the case now has two levels.
- Scope refusal: resumed under a new operation id, which is refused as another input before the scope is looked at.

## Large documents (reference for the other editors)

- **Tick cost.** `cells::DomainRecords` keeps one candidate set per narrowed cell and the decided count. A tick calls `WfcJob::drain_changed` and updates only those cells; the list is built once at the start and on restart. Serialising the payload stays proportional to its bytes (at most about 140 KB at 128×128).
- **Stop early.** A backtrack or attempt limit settles the run as `Complete`, keeps the decided cells and names the limit.
- **Texts.** Every engine refusal code of the contract has an English and German notice (`🧫️refusals/🔣️.json`).
- **Budgets.** `headless_budget(cells, patterns)` replaces the fixed fuel and stock (`🧫️fixtures/🏋️budgets.json`).
- **Result size.** The cached solve is one little-endian `u16` tile index per cell (base64), bound to the source revision, so the largest grid stays below 65,536 bytes whatever the tile ids are. No parts are needed; `🧫️dispatch-envelope/🔣️.json` and `the_largest_grid_fits_one_completion_message` prove it. The former test `a_supported_control_grid_fits_the_completion_dispatch_envelope` asserted that the message exceeds 65,536 bytes, which is what changed.
- **Open.** A headless job that hits a budget still returns no partial result (`partial_assignment()` is empty after a failure).
- **Close during a solve.** `closing_mid_run_releases_the_job_and_dispatches_nothing` (job level, portable cases).
- **Tick ceiling.** With 49 to 112 tiles a 128×128 tick could exceed `TOOL_RUN_TICK_BYTES_MAX`, because the mask block ceiling was 256 KiB before base64. It is now 128 KiB (`MAXIMUM_MASK_BYTES`); `the_largest_grid_tick_fits_the_tick_ceiling` covers 16, 48, 112 and 4,096 tiles. The count-fallback test now allows a block equal to the ceiling. Tile ids long enough to overflow a tick still end with the too-large notice.
- **Stale result.** `commit-fill` for another revision is refused with `wfc-job-superseded` (EN/DE) instead of being dropped silently; the two completion tests now expect that refusal.
- **Tile cap.** The fill run refuses more than `MAX_GRID2D_TILES` (4,096); a constant assertion keeps that below the packed `0xFFFF`.
- **Notice codes.** Engine codes are no longer notice codes: `WFC_GRID2D_REFUSALS` (fill tool) maps each to `wfc.grid2d.refusal.<name>`, and the job, the stale result and the internal errors publish that. `validate-notices.ts` now reads the fill tool for grid2d too: 40 rows, 0 validator errors. The refusal fixture and its test gained the notice code.

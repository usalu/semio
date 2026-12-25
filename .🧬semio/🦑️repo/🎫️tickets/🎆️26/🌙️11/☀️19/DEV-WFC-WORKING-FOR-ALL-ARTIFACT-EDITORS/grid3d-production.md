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

- The run payload replaces the whole state each tick (compact codes). The preview window hands the changed cells to the renderer as an instance delta; the grid window does not.
- Inspector candidates check the six neighbours only, and say so.
- Selection runs through the host (`domain_id`, `domain_granularity_id`, `selection_json`) in both windows; an armed pin or mask utility takes clicks through the editor's own pick command instead.
- The candidate count is drawn as cube size. Instance labels are not painted on the canvas (see the follow-up section below).
- Checkpoint restore: only the host solver restores, always with the whole grid as scope (`with_scope(None)`). No `grid3d` caller passes a checkpoint and the editor's runs never resume, so there is no user-facing refusal notice and no selection-mismatch test here; a refusal surfaces as the inference fault with the engine's `wfc-checkpoint-*` code.
- No browser acceptance here: the coordinator builds and serves the component.

## Checks

Final runs, 23 December 2026:

- Rust (frozen framework copy, `wfc-frozen.sh`, run `20261223T162923872Z-77256-qqmqd7`): **379 passed, 0 failed, 2 ignored**. No compile check against the live shared tree yet.
- TypeScript (`repo test-file`): schema suite 25, host inference 4, SQLite 6, fill 4; all pass.
- Python mutation oracle: 22 vectors / 22 kinds, 0 problems (not rerun after the last Rust changes; no mutation data changed since).
- No browser acceptance and no component build here.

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

- A cell may carry a pin and a restriction when the restriction allows the pinned tile. Superseded in part by the pin rule below: pinning never changes a restriction. Keeping a solution stays one undo step however many cells are restricted (test: all 262,144 restricted; keep, undo, redo).
- The `delete-tile` inverse restores restrictions before pins.
- First full Rust run: 349 passed, 16 failed. Fixed: fixture paths, the commit envelope size (+40 bytes), expected cell codes, a masked-cell test on a pinned cell, the inspector panel test without a restricted cell (empty section), and missing `x-semio-ui` labels in the `replace-content` and `change-solver` schemas. Four "UI arena descendants remain borrowed" failures are assumed to follow from the empty section; a rerun has to confirm it.
- After the fixes: TypeScript schema suite 25 pass, fill 4 pass; Python mutation oracle 22 vectors / 22 kinds, 0 problems.
- Not yet compiled or run: the Rust test fixes and the pin/restriction change. The full run failed in `semio-framework-replication-history` (another edit in progress), then waited for memory, then was stopped at the coordinator's request until the new build tool and engine are in.
- The `.patch` files of this ticket are older than the tree.

## Final state (23 December 2026)

Replaces the older "not yet compiled or run" remarks above.

- **Pin rule** (shared by the five editors): a pin never changes or lifts a restriction, and releasing it leaves the restriction as it was. Pinning an excluded tile (click, digit key, pin commands, several cells) refuses the whole edit with `wfc.grid3d.pin.excluded`, which names the number of affected cells in English and German. The inspector lists an excluded tile as unavailable and offers no pin button. Restricting a pinned cell to other tiles still releases the pin; the rule does not cover that direction.
- **Host solve** (`s.wfc.grid3d.solve`): runs as a retained job over the document pack, names decided cells while it runs (partial result capped at 512 KiB of JSON; cells beyond the cap are not named), publishes checkpoints and can be cancelled at every stage, compiling included.
- **Headless solve**: publishes no previews or checkpoints and encodes result rows in chunks of about 8 KiB. The 8×8×8 law (at most 48 returns to the host) passes.
- **Panel tests** retire their UI trees; that, not the empty section, caused the "UI arena descendants remain borrowed" failures.

## Open beyond the list above

- The TypeScript, GraphQL and Protobuf mirrors describe the in-process request (`snapshot`, `checkpoint`), not the host request (`seed`, `checkpoint`).
- Ticks are capped, not split. Render cost of a large grid is not measured. A renderer without resource pages cannot hold a large grid. The 16 MiB edit limit bounds undo of very large documents.

## Follow-up (23 December, evening): tested

- **Checkpoints**: the engine now binds a checkpoint to the problem, not to the operation, so a later run may resume it. The resume test does (`later_run()`).
- **SQLite refusal**: `Cell x:y:z needs at least one allowed tile. / Zelle x:y:z braucht mindestens eine erlaubte Kachel.` in Rust and TypeScript (TypeScript file: 6 pass). Only `grid3d` has this message.
- **Candidate counts on the canvas**: by reading the code, the React world host uses an instance label only as the name in its keyboard instance list, and nothing in the native world renderer draws it. No label is relied on. The count shows as cube size, as a number in the inspector for a selected cell, and a new legend section "Reading the grid / Das Raster lesen" (shown with nothing selected) explains the shapes. Annotations were not used: they are capped at 512, a grid has up to 262,144 cells.
- **Inspector candidates**: the run payload stores a state and a count per cell, not the remaining tiles, and full propagation is a job over the whole grid, so it is not run for the panel. The list now says "possible next to its neighbours / neben den Nachbarn möglich"; during or after a collapse an extra row "Left in the collapse / Im Kollaps übrig" shows the search's propagated count.
- **Ignored tests**: `debug_emit_mutation_fixtures` and `debug_emit_example_assets` are generators that overwrite the committed fixtures and example assets; they are run by hand only, so a normal run cannot rewrite what it checks against.

Changed: `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`, `🟦️.ts` and both tests; `E/📌️panels/🔍️inspection/🦀️.rs` and its fixture.

## German for every refusal, and the last step of a solve (tested)

- Refusal and error texts in the snapshot schema, diff, text, binary, SQLite, mutation, transient, panel, fill and inference code now read "English / German" (184 places). Positional `{}` holes became `{0}`, `{1}` so both halves use the same arguments.
- Left English on purpose: the editor's own fault messages (each code has a localized notice) and the developer tools in `🏭️bridge`.
- Notices added for `wfc.grid3d.retained.route` and `app.command.unsupported` (21 → 23).
- Last step of a solve: marks use cell indices throughout, the same order as the solver's node ids. One gap fixed: the stored result dropped `conflict`, the cell the search failed at; it is kept now (new test `the_stored_result_names_the_cell_the_search_failed_at`). The wave, active and undone marks are still cleared on purpose once the run ends. The grid window shows the document only; the preview and the inspector show the collapse.
- After these edits: TypeScript host inference 4, SQLite 6, schema suite 25 pass. The mutation feature case reports "not exercised" without a Rust subject, so it did not run here.

## Bounded candidate lists (tested)

Checked after the wfc2d finding: the fill run stores a state and the full candidate count per cell (`domain_counts`), never a list, and the inspector computes candidates from all tiles. No tile is shown as ruled out because a list was cut. The one bounded list, a neighbour's "still supports" names (8), now ends "and n more / und n weitere"; a test covers a cell with 12 candidates in both languages.

## Contradiction taken back (tested)

A published step can carry the engine's contradiction mark after the cell already has candidates again. The inspector then read "Contradiction" next to a count, and the preview drew the three bars. Now `shown_states` splits the mark: bars and "Contradiction: no tile fits / Widerspruch: keine Kachel passt" only when none is left; otherwise the cell shows its state with the taken-back pyramid and "Contradicted, taken back · n possible again / Widerspruch, zurückgenommen · wieder n möglich". The carried cell window now centres on the failed cell first, so its count is always the collapse's. Two tests: every published step of an odd ring (always contradicts, for any seed) keeps mark and count consistent; the inspector wording in both cases and languages.

## Pins and restrictions under undo (tested)

Read every inverse. Delete tile restores restrictions before pins (the returned list is applied in reverse), and the mutations for resize, mask and restrict refuse instead of dropping. No pin-losing inverse found. (The editor's restrict and mask actions did drop pins before applying those mutations; see below.)

- Gap fixed: content replacement accepted a pin its own restriction excludes; it is now refused as a whole.
- Deleting a tile removes its pins and lifts single-tile restrictions (undo restores both); the tile's delete row now states both counts.
- New tests: delete/undo/redo of a tile pinned and restricted in many cells, whole-document compare; refused replacement.
- Open, not fixable inside grid3d: an inverse carries no expected current pin. If a second user re-pins a cell after my edit and I undo, my old value replaces theirs (or unpins it) without notice. A restriction of theirs that excludes my old pin does make that step refuse.

## Hand edits name only their cells (tested)

- Pin, restrict, release, mask and unmask emit one mutation per changed cell (at most 2048 cells); keep preview emits packed rows whose untouched cells are "keep", and their inverse names only the cells that moved. No hand edit writes the pin list. Keep solution stores the transient only.
- Fixed: restrict unpinned every target first, and mask unpinned and unrestricted it. Restrict now keeps an allowed pin and refuses the whole edit when a pin would be excluded (`wfc.grid3d.restrict.pinned`); mask refuses pinned or restricted cells (`wfc.grid3d.mask.held`). Release is the one action that lifts them.
- Test: A pins a selection (by hand and by keep preview), B pins elsewhere, A undoes and redoes; B's pins stay.
- Loading an example replaces the whole content on purpose; undoing it restores the whole earlier document, so a second user's later pins go with it. No narrower inverse is possible with `replace-content`.

## Undo and merging with several users, final rule (tested)

- Pin, unpin, restrict, unrestrict, mask and unmask: a stale target changes nothing and warns (`mutation.partial`, "1 of 1 cells skipped"), never `Error`, so no replica quarantines the edit; `Fatal` only for an invalid payload. A selection is many such operations, so the rest always applies.
- A restriction that names a deleted tile among known ones applies the known ones and warns.
- Packed pins (`set-cell-pins`): masked or excluded cells are skipped with one warning and the count; all of them stale is the same warning. A changed grid size or tile list skips the row as a whole and says to solve or select again.
- Keep preview writes one pin per cell (by position) up to 2048 changed cells, packed rows only beyond that.
- Strict in the command: pin and restrict refuse a selection with masked cells (`wfc.grid3d.cell.masked`), besides excluded tiles, pinned cells on restrict or mask, and the 2048 limit. Selections that include masked cells (select all, a layer) must leave them out now.
- Delete tile reports released pins and restrictions as `mutation.cascade`.
- Tests: packed row with each kind of stale cell and with resize, new tile and deleted tile; a second user's edits below and above a reverted step, undone and redone; the strict command. Delivery order does not enter: the result depends on log order only.
- Shared law `assert_undo_keeps_replicas_converged` is called for a dependent pair (lift a restriction, pin the freed cell) and an independent one.

## Final full run (23 December, 20:49 UTC)

`wfc-frozen.sh … 🧱️grid3d test --workspace --no-fail-fast`, run `20261223T204930387Z-58889-9ezomd`: 390 passed, 0 failed, 2 ignored (the two fixture emitters) in 22 test binaries. `lost-tests.py`: no test absent.

## Final run with import and export (24 December, `tree2`)

- Full run `20261224T004232249Z-61725-xenq4o`: 401 passed, 1 failed, 2 ignored in 22 test binaries. The failure was the action bridge test calling `exportMedia` without `format`.
- Fixed: `format` is declared required; the test takes required selects from the declaration and a small file for `importMediaFile`; a missing format is a refusal case in the action-arguments fixture. Added: undoing an import restores the document; every export loss has an English and German text. `media` tests no longer need `Debug` on `Emit`.
- Rerun of the editor and snapshot packages `20261224T013407573Z-29859-as2vhh`: 112 and 21 passed, 0 failed.
- `lost-tests.py`: one name absent, `io_declares_the_stdio_txt_channel_and_no_foreign_entries`, renamed to `io_declares_its_stdio_kinds_and_no_foreign_entries`.

## A refused file says why (24 December, written, not compiled)

Pattern of grid2d. `export_file` and `import_file` return the framework `Notice`; one `REFUSALS` table in `🚪️io/🔀️exchange` (English and German, what is wrong and what to do, `{places}`) feeds the exchange and the editor's fault notices. The fault is the reason's code with its places; its message holds both texts as data. A parser's finding is marked "Technical detail". The loss notice is unchanged.

| Code | When |
| --- | --- |
| `wfc.grid3d.export.format` | a format that is not offered |
| `wfc.grid3d.export.nothing-placed` | a mesh or picture with no placed cell |
| `wfc.grid3d.export.encoder` | a writer failed |
| `wfc.grid3d.export.too-large` | the file does not fit one download |
| `wfc.grid3d.import.extension` | neither .json nor .txt |
| `wfc.grid3d.import.encoding` | not UTF-8 |
| `wfc.grid3d.import.json` | unreadable JSON |
| `wfc.grid3d.import.text` | unreadable text, with the line |
| `wfc.grid3d.import.document` | another document schema |
| `wfc.grid3d.import.member` | a member the document cannot hold |

The former `wfc.grid3d.media.*` codes are gone. Cases: `refused` in the exchange fixture (one per import reason, checked in both languages and as data), the two export refusals in the unit test, and a law that every row fills its places in both languages. Encoder and size limit have no triggering case, only the law.

## The run as the mounted editor shows it (24 December, written, not compiled)

`✏️editor/🧪️tests/🎞️mounted-run`: six cases on an 8 × 8 × 6 blocks document opened by `importMediaFile`, driven by the tool-run actions and read through `render`: live preview with two differing intermediate states; pause and resume to the uninterrupted result; one step per command in window and inspector; cancel and restart; an edit during the run; a pin during a pause. The pin is taken from the run with the next seed, so respecting it differs from repeating the first result. No product code changed besides mounting the module.

Unconfirmed until the run: how far one host turn drives the job, that a step advances `completed` by exactly one, that an aborted run accepts a new start without dismissal, and that a paused run restarted by an edit computes nothing until resumed.

The cancel case also reads window and inspector while the run is still `aborting`. By reading, grid3d has no fault there: every reader goes through `select_fill_payload`, which refuses `Aborting` and `Aborted`, and the grid window reads no run.

wfc3d's fault (a preview folded ahead of the run) does not occur here by reading: grid3d keeps no fold or record of its own, and preview, inspector, keep and export all take `preview::shown_payload` from the run view. Added: keep during a pause pins as many cells as the preview's status says are decided; keep after cancel is refused as `nothing-shown` and changes nothing. How a retained refusal reaches a test (dispatch result, fault page or effect) is unconfirmed, so the case collects all three.

Changed while the chain run of 10:43 was compiling (so not in it): the mounted tests now send `builder.command` verbs by command address and declared actions by id (the first version sent all by id, which answers `interactive-job.unknown-key`). Added: every verb offered by keybindings, both windows and both panels is declared, and a command among them is `Migrated` and known to `command_from_action`. Missing arguments are accepted there; only `app.command.unsupported` fails.

## Solve and collapse during a paused run

Fault by reading: a start on a live lane is refused as busy (silent), and Collapse Selected beside a full Solve started a second run. Now one rule (`production-contract.md`, last section), written, not compiled:

- With a run of either fill tool live or paused, Solve and Collapse Selected start nothing: they leave the asked scope for that run (`request_scope`, keyed by instance and run) and resume it.
- The job searches anew inside the run only when the scope differs, holding every cell decided in its codes as fixed. The old engine job closes with the run.
- A contradiction with held cells ends with `held-contradiction`, which names them as the possible reason and offers a new solve (English and German). No mounted case for it.
- While a cancelled run is still closing: `wfc.grid3d.fill.closing`.
- There is one run tool, `fill`. The `collapse` tool, its definition and the window config field `collapse_cells` (with its mutation) are gone, so the run panel and toolbar offer no second start. Without a run, Solve and Collapse Selected plan what the next run searches (`plan_scope`); a panel start without a plan searches every cell, and a rebuilt job keeps the scope of its run. `collapse-selected` now publishes to the host only.
- Mounted cases: solving again during a pause, collapsing another selection, collapsing during a paused full solve, solving during a paused collapse. Mounted apps now get their own instance id.

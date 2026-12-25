# 🀄️ wfc2d production notes (2026-12-22)

## State

Source work written. **No wfc2d editor Rust has compiled or run yet**: every earlier attempt stopped in shared framework crates. A full `cargo test --no-fail-fast` of the wfc2d workspace is queued (waiting for build capacity) and will be the first compile. TypeScript and Python tests pass. No browser check by this session (the coordinator serves and accepts).

## Behaviour implemented

- One selection domain `slot` (slots with granularity `node`, edges `edge:<id>`) read by graph, preview, artifact tree and inspector. Preview click picks slots or edges; shift adds, ctrl/meta removes, both invert.
- Graph window: candidate counts, tile names, state icons (never colour alone), status rings, edges highlighted as the wave passes, captions sized to node width.
- Preview window: overlay for selection, state, wave and contradictions.
- Run: per-iteration ticks with open slots, active slot, wave, contradiction, undone choices and scope; large ticks travel in parts.
- Manual collapse on multi-selections: `pin-slots`, `restrict-slots`, `release-slots`, `keep-preview`, `collapse-selected-slots`, `select-neighbours`, `select-connected`; keys shift+enter/p/u/k/n/c; one batch is one undo step.
- New mutations: `restrict-slot` (per-slot `allowedTileIds`) and `set-slot-pins {layout, pins}`: keeping a solution is one packed mutation for up to 65,536 slots. A changed slot or tile list is refused.
- Finished result is one packed `SetSolve {sourceRevision, contradiction, cells}` (one `u16` per slot, 0xFFFF open) at any document size. A result for another revision is refused (`wfc2d.solve.job-superseded`); keeping a stale result is refused (`wfc2d.keep.stale`), both EN and DE.
- Tiles are capped at 65,534 (0xFFFE and 0xFFFF are reserved words).
- Search that runs out of backtracks or attempts settles as complete with a danger step and keeps the decided slots.
- Close releases solve memory; a mounted run is cancelled and retired.
- Inspector (Details tab): slots with selectable neighbour rows and supported candidates, edges, tiles, rules, run/problem summary, EN and DE.

## Tests run

| Run | Result |
| --- | --- |
| `bun test` over all wfc2d `🧪️` TypeScript files (17) | 203 pass, 0 fail |
| Python mutation oracle | 24 kinds, 0 divergences |
| `check-tool-declarations.py` (◻️2d) | 35 retained ids, 38 declared, none undeclared or duplicate |
| `repo cargo test` (wfc2d workspace) | queued, not run |

`validate-notices.ts` (◻️2d, repaired by the coordinator): 55 rows, 0 errors. The 43 wording replacements of `text-audit.md` are applied, plus four leftovers (change-solver label and heuristic title, two blank-id argument hints).

## Changed outside `◻️2d`

`✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️graph-fill-envelope/🔣️.json`: added `wfc2dOutputMaximumBytes`.

## Example loading

`setActiveExample` emits one artifact mutation `replace-content {content: {seed, solver, slots, edges, tiles, rules}}` (same name and form as wfc3d), so loading is one undo step; content already held is no edit. It declares one inverse row; the forward operation must fit one sync message (`sync_bounded`). `Effect::LoadDocument` is gone from this editor.

- Rust test (not yet run): load over a 65,536-slot document, undo, redo, equal snapshots, forward operation ≤ 258,048 bytes, one inverse row. It applies the mutation directly, not through the store.
- **Not proven:** the inverse carries the whole previous content (several MB at the largest size). The store checks only forward bytes at admission; whether history persistence and the undo path carry an inverse that large is untested.
- Built by `wfc2d-replace-content-build.py` (dry run clean, applied).

## Open

- Compile and run the Rust tests; fix what appears in wfc2d.
- Re-check `a_full_lane_step_publishes_many_collapses_in_one_tick` against the per-iteration ticks.
- No marquee on the preview: its canvas pans on left drag and the host does no selection there.
- Graph nodes cannot draw thumbnails or several lines, so the candidate strip is tile names in the caption.
- No context menu entries.
- `🥒️.feature` lacks `change-solver` rows.
- SQLite form exists for the snapshot only; wfc2d has no SQLite mutation lane, so `set-slot-pins` has none.

## Files

All under `◻️2d` (see `git status`). This round added `🧬️schema/🧬️mutations/🧲️set-slot-pins/**` and `🧪️tests/🧫️fixtures/🧬️mutations/🧲️set-slot-pins/**`.

## Review by reading (2026-12-23, during the first run)

- Fixed during the run (crate not yet built): the preview/fill test crate root lacked `collapse_view`, `schema` and `Wfc2dSnapshot` (compile errors).
- In `wfc2d-review-fixes.patch`, to apply after the run (dry run clean): `replace-content` and `set-slot-pins` are in opposite order in the text and binary enums, so their binary tags are swapped (a test failure); the mutation test adapter applies `?` to a non-`Result` (compiles only under `sut`).

## Added on 23 December, evening (review while waiting for the full run)

Supersedes anything above about test state: `check --workspace --all-targets` of wfc2d ran clean (841 parts, 0 errors) before these edits; TypeScript 215 pass, 0 fail (17 files). The edits below are not compiled yet.

- German added to the English-only texts in SQLite (Rust, TypeScript), snapshot schema, native text, binary files, diff and mutation decoding. Mutation outcome messages (`🧬️mutations/*/🔺️diff`) stay English, as in wfc3d.
- Notices added for `wfc2d.retained.route` and `wfc2d.solver.invalid`.
- Inspector: "Last step" says the signs in words (also for several slots), "Candidates from" says whether the list is propagated, and tiles beyond the 8 listed candidates are no longer shown as ruled out.
- Graph: a selected slot keeps its whole name.
- Edge highlight ids match the drawn edge ids (checked by a new test).

## Full run of 23 December, 19:53 (run 20261223T175341450Z-70925-ou07ne)

463 tests, 461 passed, 2 failed. Both fixed afterwards, not compiled:

- `deleting_a_tile_used_everywhere_…`: the undo pinned before it restored the restriction, which the pin rule refuses. Restrictions now come back first (Rust, TypeScript, Python).
- `a_whole_solve_grant_…`: 76 round trips against a limit of 48. The job itself still published previews on the path that only reads the result; it no longer does.

Test names absent from the run, none lost: 16 `solver_*` tests moved to `…::change_solver::tests_{retunes,rejects,noop}`; `completed_live_preview_…` is now `a_live_preview_shows_the_assignments_of_its_tick_and_never_its_trace`; `a_resumed_run_with_the_same_operation_…` is now `a_run_resumed_by_a_later_request_…`; the two `inverse_diffs_sum_…` cases of the refused packed edits were removed because a refused edit has no inverse.

Also written after that run started: the restored count beside a taken-back contradiction and the graph legend, with their tests.

## Shared packed form and multi-user rule (23 December, night)

- `set-slot-pins` and `set-slot-restrictions` have wfc3d's form and limits, `layout` included.
- Stale targets are skipped with `mutation.partial`; a restriction releases the pins it excludes (`mutation.cascade`); commands stay strict, now also the single-slot pin.
- TypeScript 217 pass, 0 fail; Python oracle 25 kinds, 0 divergences. None of this section's Rust is compiled; the last compiled run is 461 passed, 2 failed, from before it.
- Last round: a packed edit by position whose layout changed is now a `mutation.partial` no-op; insert kinds carry no position and keep id order on every replica, so they are unchanged; two `assert_undo_keeps_replicas_converged` pairs added (not compiled).

- Changed by a coordinator agent (live and `tree2`), for `usvg` in `🚪️io/🌉️hubs/🧪️tests/🔬️unit/🦀️.rs`: the `[dev-dependencies]` of `◻️2d/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml`, and `Cargo.lock`. Not compiled yet.

## Refused imports and exports say why (not compiled)

- Pattern taken from grid2d: `exchange` returns `Notice`; `REFUSALS` (22 codes `wfc2d.export.*` / `wfc2d.import.*`, English and German, `{places}`) feeds the fault (code, params, both texts as data) and the editor's fault notices, replacing `wfc2d.media.import` / `wfc2d.media.export`.
- Drawing hub: losses moved to `LOSSES` with one text per language; its errors use `REFUSALS`.
- Changed under `✳️any/`: `🚪️io/🔀️exchange/🦀️.rs` (+ its unit test and `🔣️board.json` `refused` cases), `🚪️io/🖼️picture/🦀️.rs`, `🚪️io/🌉️hubs/🦀️.rs` (+ test), the json deserializer, `✏️editor/🎮️commands/📤️media/🦀️.rs` (+ test), `✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs`.
- Not reached by a test case: `wfc2d.export.encoder`, `wfc2d.import.drawing`. The cases are checked by Rust only.
- After the first `tree2` check: the second copy of `a_contradiction_mark_fits_the_count_of_its_step` in the fill tool tests (mounted by the preview test package, which lacks inspector and graph) is removed; the copy in the inspector panel tests stays. Not compiled.
- Full run on `tree2`: `mount_contract::the_io_declaration_registers_the_native_languages` still demanded no foreign entries. It now demands, per direction, exactly the declared stdio kinds plus the drawing hub. Changed in the live project during the run; not run yet.

## Full run on `tree2` (24 December, run `20261224T035528058Z-17851-9lic7a`)
492 tests, 491 passed, 1 failed. The failure was the outdated `mount_contract::the_io_declaration_registers_the_native_languages` (105 passed, 1 failed in that program); corrected in the live project during the run and not run since.

`lost-tests.py`, every absent name accounted for:
- `hoisted_tests_1::completed_live_preview_…` → `a_live_preview_shows_…`; `hoisted_tests_3::a_resumed_run_…` → `a_run_resumed_by_a_later_request_…`.
- `io_declares_no_foreign_stdio_hops` → `io_declares_its_stdio_hops_the_hub_rows_and_a_native_codec`.
- 16 `solver_*` → `change_solver::tests_{retunes,rejects,noop}`.
- `set_slot_{pins,restrictions}::tests_refuses_a_changed_layout` (18 names): small edits now name their slots by id, so a changed layout cannot be written as a small case. The fixtures are replaced by `tests_skips_a_deleted_slot`; the positional form with a changed layout is checked in `tests_packed_pins`.
- Undo of an import (not compiled): `undoing_an_import_restores_the_document` (running editor, json and txt, one undo and one redo over a board with its own tiles, pins, restriction, layout, seed and solver) and `an_undone_import_beside_another_persons_edit_keeps_replicas_converged` (a dependent and an independent second edit), in `✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs`, package `semio-s-artifact-wfc-2d-v1`. A shown solution is not set up: it is local transient state, and `commit-fill` needs the store's revision.
- Mounted fill-run laws (not compiled): `✏️editor/🧪️tests/🎞️live-run/🦀️.rs`, mounted by the editor unit tests (main package `semio-s-artifact-wfc-2d`): live repaint of graph and preview, pause and resume against an uninterrupted run, single step in graph, preview and inspector, cancel and restart, edit during a pause, pin during a pause. 96-slot board opened through the import command; the host pump also dispatches `commit-fill`, which grid2d's pattern does not. Rust only, no fixture or third-party oracle.

## Shown and kept from one source (24 December, written, not compiled)

Faults found by reading (same design as wfc3d) and fixed:
- **The fold ran one tick ahead.** It folded a tick at publication; a paused view showed the next decision and the first step changed nothing. `Wfc2dFillFolds` now holds the newest tick aside until a reader holds its revision or the job publishes past it (wfc3d's form).
- **Keep and export read a second record** (`SHOWN` plus every published fold), so a cancelled run stayed keepable and a pause could pin one decision more than shown. That record is gone, with `Wfc2dSolveSession::commit/shown/is_stale`. Both commands now read `collapse_view::shown_assignments` over the run view captured at command admission and the stored solve of the revision, the source the windows render (grid2d's and grid3d's pattern).

Tests: the step law now asserts that graph, preview and inspector each gain exactly one decision, first step included; new `keeping_during_a_pause_pins_exactly_what_is_shown` and `keeping_after_a_cancel_pins_nothing`. `closing_an_instance_releases_its_solve_memory` no longer records a shown solve. To check in the run: the refusal arrives on the fault lane with its code in the bytes.
- After grid2d's run: `keep-preview` and `change-seed` in the live-run law are commands and now go by command address (the action route answers `interactive-job.unknown-key`). Added `every_action_the_windows_and_panels_offer_is_accepted_by_the_ui_dispatch` (grid2d's law, over selected slots, edge, tile and rule). Not compiled.
- First chain run: one compile error (`retained()` read a field `Wfc2dTransient` lacks; coordinator changed it to `.cells`). Reread module and retained route for borrow errors: none found. Empty `cells` means nothing retained on the contradiction-free 96-slot board. Not compiled since.
- After bitmap's run: the offered-verbs law skips framework-reserved verbs (`is_framework_reserved_action_id`) and dispatches `clearSelection` once. The second `delete-tile` row of both `mutate-wfc2d-1` outlines now has id `narrows-restrictions` (ids must be unique). Not compiled, oracle case not rerun.
- Pause and a new request: `solve` and `collapse-selected-slots` were silent no-ops while a run was live (start refused as busy). The start now carries a resume hop and the live job takes the newer request (`Wfc2dSolveSession::request`), keeping its run and tick revisions; the replaced engine job closes with the run. Changed document settings already restart the run. Added `a_new_request_during_a_pause_resumes_the_run_with_it`. A collapse of selected slots leaves the others open, as from idle. By reading only: a solve from the graph window uses that window's lane and may start a second run. Not compiled.
- Contract rule "A new request while a solve is running or paused" (24 December, written, not compiled): commands run in the preview window's lane (`wfc2d_run_window`, fixture and TS oracle extended); Collapse Selected on a live or paused run fixes the shown slots (`Wfc2dSolveSession::ask`/`take_held`); Solve only resumes an unscoped run and widens a scoped one keeping what is shown; `kept-contradiction` reason; `wfc2d.solve.closing` notice. Mounted cases replace the earlier pause case; the contradiction case is at job level. Open: a start by the toolbar or run panel takes the framework's window, so from the graph window it can still open a second run (rule 1 needs a framework lane per view).

## The graph scene was refused (`fixture-scene-pack`), 24.12.

- Product fault. The `wfc-graph` window built `interactionDomain` with empty `nodeTargetPrefix` and `edgeTargetPrefix`; the scene contract refuses empty prefixes, so every wfc2d graph scene, of any size, failed to decode.
- By reading: the React shell decodes with `decodeScenePackValue` without validation and would still draw the graph; Rust consumers of the scene (wgpu shell, test helpers) refuse the whole scene.
- Fix: slot selection targets are `slot:<id>` (tree, topology, inspector rows, selection effects), record ids in the scene are bare, the domain is `slot:` / `edge:` / `handle:`. Inside the editor slot ids stay bare (`editor_ids`, `target_of`).
- Tests: `a_large_boards_scene_decodes_and_names_its_selection_targets` (96 slots, no mounted app) with `✏️editor/🧪️tests/🧫️fixtures/🎯️graph-targets.json`; TypeScript/Ajv oracle ran, 3 passed. Rust not compiled yet.
- `🕸️graph/🧪️tests` (window unit tests) are not part of `-p semio-s-artifact-wfc-2d -p …-v1`; they are mounted by the `pin-slot` package's mirror.
- Framework: `decode_fixture_scene` drops the `PackError`, so the refusal reason is invisible.

## `slot:<id>` outside Rust, selection in all four places, 24.12.

- Browser scenario: wfc2d's `tree` is now `slot:{key}` in `wfc-browser-cases.json`; `treeKey` in `wfc-browser-acceptance.ts` uses the variant's `tree` (it used the preview's id). Graph (`data-selection-json`, raw ids) and preview (canvas) are unchanged. Witness test: 64 passed.
- Mounted case `a_pick_anywhere_is_shown_by_the_graph_the_preview_the_tree_and_the_inspector` (not compiled yet): graph, preview, tree and inspector neighbour row, one and several slots, edges. The harness now forwards `interactionSelect` effects. The tree's highlight itself is drawn by the shell; the case checks the shared selection and that each target has a row.
- The inspector lists pickable rows only for one slot's neighbours; the several-slot panel has none.
- wfc3d's graph window sets `slot:`, `edge:`, `port:`; grid3d has no graph window.

## Multiple selection by default, rectangle, 24.12.

- `modes` now starts with `Multiple` (the first is the default): Select All, the graph's marquee and Collapse Selected held one slot. Mounted case `select_all_holds_every_slot_of_the_board` (not compiled yet). Preview: plain click replaces, shift adds, Ctrl/Cmd removes, Ctrl/Cmd+Shift inverts (`wfc2d_merge`).
- Rectangle: the graph canvas draws its own marquee and publishes it as `pick`. The preview has none; more than the declaration is missing: a `localDrag: "rectangle"` meta layer, the drag's start in `canvasPointerUp` (the host sends end `worldX/Y` and a surface `path`), a rectangle pick, `SelectionMethod::Rectangle`, tests.

## Rectangle on the preview, and canvas verbs the shell never sent, 24.12.

- Found by reading: the preview's `canvasPointerDown/Move/Up` were app commands only. The React canvas host sends a pointer verb only when the window's action roster names it, so no click on the preview reached the editor in the browser. They are now actions of the preview window.
- Rectangle: a `localDrag: "rectangle"` meta layer; `canvasPointerUp` reads the drag from the host's two-corner `path`; every slot the rectangle touches is picked (slots only); `SelectionMethod::Rectangle`. Plain replaces, Shift adds, Ctrl/Cmd removes. Panning (middle, Space+drag) and wheel zoom stay the host's.
- The drag start needs the zoom: the preview window now takes `setCamera` (only from its own surface) into the config camera. The graph no longer reads that camera (it has its own viewport), so `change-camera` moves the preview only. Two preview windows share one camera.
- Tests (Rust not compiled): fixture `🧫️fixtures/🔲️rectangle.json` with `a_dragged_rectangle_picks_the_slots_it_touches` and a SQLite oracle; mounted `a_rectangle_on_the_preview_selects_exactly_the_slots_it_covers` (graph, preview, tree, inspector; also after zooming).
- Not done: `marquee` is still `null` for wfc2d in `wfc-browser-cases.json`.

## Three failures of run wfc2d-3, corrected 24.12. (not compiled)

- `select_all_…`: the mounted app was never closed; it, the pick case and the rectangle case now close it.
- `a_pick_anywhere_…`: the tree does list edges, but its sections are windowed (48 rows on first paint, the 96 slots take them all). The case now opens the Edges window as the host does on scrolling. A picked edge is not scrolled into view.
- `a_request_while_a_cancelled_run_closes_…`: the mounted case raced the abort, which finished before the request was evaluated. Replaced, as in grid2d, by a direct test of `wfc2d_closing_refusal` and the declared notice. No mounted test shows the notice arriving any more.
- The rectangle case read `localDrag` from the encoded body; it now reads the decoded layers.

## Zoomed preview (run wfc2d-4)

The web shell sends both screen (`x`, `y`, `path`) and world (`worldX`, `worldY`) positions; the preview geometry matches that. The zoomed release left the selection unchanged, which wrong coordinates cannot do here. Cause not determined: the case now waits for the published zoom, asserts no refusal, and adds a plain click. Not compiled, not run.

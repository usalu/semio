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

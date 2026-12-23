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

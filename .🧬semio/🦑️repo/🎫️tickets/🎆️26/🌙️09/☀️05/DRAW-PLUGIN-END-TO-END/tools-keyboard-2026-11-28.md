# Canvas tools and keyboard (WP3), 2026-11-28

Journey: `journey-tools-keyboard-28.mjs <en|de>` (run: `PLAYWRIGHT_BROWSERS_PATH=.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright repo tools exec --light bun -- <ticket>/journey-tools-keyboard-28.mjs en`). It boots the served editor (http://127.0.0.1:6064/), toggles utility groups, drives every WP3 utility and key, asserts layer count and selection from the window status row (en and de wording), canvas pixel digests, and zero page errors, `typed-operation failed`, guest/worker faults. Rows print `PASS`, `FAULT` (effect observed, but a fault was logged) or `FAIL` (no effect). Raw outputs were deleted after summarising here (rerun the journey to regenerate).

Served component: built before this session's fix (restage owned by another agent). Every browser row below was measured against it.

## Root cause 1 (blocks every gesture after the first): `drawing.gesture.saturated`

Every gesture after the first one in a session logged `canvasPointerMove|Down refused: dispatch-failed ... drawing.gesture.saturated`. The fixed gesture registry is direct mapped (`operation_id xor generation.rotl(17)) % 64`), the framework mints tool ids in one residue class, so each gesture's owner lands on the slot still held by the previous, cancelled owner. `DrawingInstanceOperationOwner::dispatch` swept for 128 iterations with a retained loan sized to the turn's remaining grant (page sized under a loaded host, `should_yield` true), the sweep makes no or too little progress (a 131072 byte owner releases page by page), and the unconditional `admit(...).map_err(saturated)` then faulted a gesture that was merely waiting for its predecessor to retire. Each fault drops one pointer event: the gesture that loses a down (pen click, polygon click) loses the vertex, and the one that loses a move still commits.

Fix: `admit_live` (new, `✏️editor/🖐️gesture-owners/🦀️.rs`) returns `Ok(false)` while a retiring owner still occupies the slot (dispatch then yields the turn: `Ok(None)`), and only answers `saturated` when nothing is retiring. Law: `drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring` (`✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs`). Needs restage.

Source budget note: the raw editor crate is capped at 262144 source bytes (`exceeds its source boundary before the compiler`); peer growth put it 512 bytes over while this fix was in. `🖐️gesture-owners/🦀️.rs` was compacted (`abandon` helper for the 13 repeated `cancel; active = None` pairs, `use` for repeated paths), net 24374 to 24190 bytes, so the crate builds again.

## Results (served component before the fix; settle 3 s between gestures; `sat` = `gesture.saturated` warnings)

| Feature | Browser result (en / de) | Root cause | Fix | Files |
|---|---|---|---|---|
| shapeRect drag | PASS, 1 to 2 layers, sat 0 (first gesture of a session) | none | none | none |
| shapeEllipse drag | layer commits (2 to 3), FAULT sat 1 | residue-class slot collision (root cause 1) | `admit_live` yields | `🖐️gesture-owners/🦀️.rs` |
| shapeLine drag | layer commits (3 to 4), FAULT sat 1 | same | same | same |
| pen click, click, click, Enter | commits in 2 of 3 runs, FAULT sat 2 to 3; a run that lost a vertex press committed nothing | same (a dropped press loses the vertex) | same | same |
| pen double-click commit | FAIL in every run (no layer), sat 3 to 5: the clicks that place the vertices are refused | same | same | same |
| shapePolygon click x4, Enter | commits in 2 of 3 runs (de: 4 to 5), FAULT sat 2 | same | same | same |
| pen Escape cancels draft, then Enter | no layer committed (correct), FAULT sat 2 to 3 | same | same | same |
| selectMarquee over all | selects (status `N layers · 8 selected`, selection counts descendants and points, not only top layers), FAULT sat 1 | same | same | same |
| selectLasso over all | selects, FAULT sat 1 | same | same | same |
| Escape | PASS, no fault, selection kept (Escape only cancels gesture state) | none | none | none |
| Arrow and Shift+Arrow nudge | PASS in the last en run (canvas digest changes, and returns after the inverse keys); two earlier runs: no change (nudge lost to saturated marquee) and `nudgeSelectionRightFast refused: interactive-job.stale` when 8 keys were sent back to back without a gap | stale refusal: each press is its own operation and a newer press supersedes the older one in flight; saturation otherwise | saturation fixed; stale on key repeat left as is (see open) | none |
| transformMove (Pan) drag | canvas changes, FAULT sat 1 | same | same | same |
| selectDirect pick | PASS | none | none | none |
| editNodes, booleanCombine, trace | utility arms (`aria-pressed=true`) and a click or drag does not fault beyond sat; no node, boolean or trace result is asserted yet (needs a prepared selection and a restage to be reliable) | same | same | same |
| Delete | removes the selection (en 4 to 1, de 5 to 1), FAULT sat 1; the rewritten test (draw, select, Delete) lost its rectangle to sat in the last en run | same | same | same |
| Backspace | removes the selection (en 7 to 6), FAULT sat 1 | same | same | same |
| mod+z, mod+shift+z | PASS in all runs (layer count restored, then removed again) | none | none | none |
| English and German status row | both locales parsed (`Ebenen`, `ausgewählt`), `language` asserted at boot | none | none | none |

Zero page errors, zero `typed-operation failed`, zero guest traps in every run; the only fault class is `drawing.gesture.saturated`.

## Native proof

`cargo test -p semio-s-artifact-draw-drawing-editor-tests-2 --lib gesture_operation_owner`: 12 passed, 0 failed (includes the new `drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring`, which fails on the old code because admission answered `saturated` for a starved turn, and the three older residue-class laws).

## Open

- Needs restage (Rust fix): then rerun `journey-tools-keyboard-28.mjs en` and `de`; every row should be PASS with sat 0.
- Rapid arrow key repeat can still be refused `interactive-job.stale` (superseded operation); the journey spaces keys 400 ms. A product decision (coalesce key repeats) is needed, not changed here.
- editNodes, booleanCombine and trace have no browser-observable assertion beyond arming; add them once a prepared selection fixture is available after the restage.

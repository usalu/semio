# Tools journey fixes 2 (en), 2026-11-30

Live: http://127.0.0.1:52240/?plugin=draw (fresh build 08:34). Runs under `repo capacity run --memory=1500`.

## 1. importImage then trace
- `drawing.trace.utility-changed` (en g31) was a journey bug: the preceding trace row left `trace` armed and `useUtility("trace")` is a toggle, so the click disarmed it (`armedBefore:true, pressed:false` reproduced with `SEMIO_ONLY="trace utility|importImage"`). `useUtility` is now idempotent (returns `"true"` without clicking when `aria-pressed` is already true); the row reports `armedBefore/pressed/armedAfter`.
- With that fixed the full run shows the real defect: `drawing.trace.job-lost` (+ the guest panic `original completion alias reached Drop`, as in g31 de). Cause: `DrawingInstanceOperationOwner::dispatch` abandons the retained gesture owner when the scene source identity moves between steps (an import's late publication), so the continuation lands on a fresh session without the retained `trace_pointer` job; `take_trace_pointer` returns `None`.
- Source fix (unverified, no rebuild): `canvas-pointer-down/🦀️.rs` — a continuation whose retained job is gone but that carries its press point restarts the trace at that point (`rebase_tool` + `TracePointerJob::new_operation`), same as the stale-base restart. Without a press point it still names `drawing.trace.job-lost`.
- Law: `an_abandoned_trace_continuation_is_a_named_fault_not_a_silent_nothing` (canvas-tool tests) now also asserts the job-lost restart and the named refusal without press point. NOT run (native runs: first killed by my 590s timeout mid-compile, second ran `inspector_` filter only).
- Guest panic: the drawing guest holds no completion alias (gesture jobs complete through `original.completion.complete`); the panic is raised by the framework `CompletionCell` Drop (`🛬️lifted/♻️retirement`) after a faulted continuation. Not root-caused: the fault path in `⚙️gesture-jobs` completes the cell with `Err`, and `Ok(None)` yields after `admit_live` returning false. Avoiding the Err in Drawing removes the trigger for this scenario but the framework drop path is still open and needs a native repro.

## 2. editPath simplify not reachable
- Not a journey bug. Probe (`SEMIO_PROBE=1`, `probe-windows.json`): the inspector section `drawing-inspector.path` has window `total=1, length=0` (host draws a 24px spacer), `drawing-inspector.nodes` has `total=7, length=2`. The cold-render first-paint budget (root fields 20 + arrange 7 + fill 1 rows) is spent before the path section; the host never requests the rows (scrolling to the bottom changes nothing), so the control is never materialised. The nodes list is cut the same way.
- Source fix (unverified): `📌️panels/🔍️properties/🦀️.rs` builds `drawing-inspector.path` as a fixed `section` (not a windowed section), so the simplify input is always present for a Path selection.
- Remaining framework issue: host does not request windows for on-screen zero-length/short containers in the inspector (nodes 2 of 7). Needs a separate look at the tree-windows observer.

## 3. deleteSelection from the command panel
- Rects moved to free space left of the demo art (x .3-.46, y .45-.52), marquee .28-.48 x .43-.54, requires exactly 2 selected; oracle `layers === b0` after execute. Passes live in isolation (`created:[true,true]`, selected 2, 1 -> after 1).

## Journey edits
`journey-tools-keyboard-28.mjs`: `useUtility` idempotent, importImage detail, deleteSelection setup, `SEMIO_PROBE` dumps in `inspectorReady`.

## Changed files
- ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🦀️.rs
- ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs
- ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs
- this ticket: journey-tools-keyboard-28.mjs

## Full runs
- en full run (live build without the source fixes): 17/26. importImage fails with `drawing.trace.job-lost` and then the guest panic `original completion alias reached Drop` (reactor.poll, retirement/🦀️.rs:42) kills the guest, so every later row (Delete, Backspace, editNodes Delete, editPath, editFill, deleteSelection, undo, redo) fails with `dispatch-failed`. The cascade is the panic, not those rows' setups (deleteSelection and editPath pass/diagnose in isolation).
- de full run: 24/26 (log t3-full-de.log). Only importImage and editPath fail; the guest survived, so rows after importImage pass. en and de differ only in whether the guest panic follows the job-lost refusal.
- Native law runs (both used): attempt 1 killed by my 590s timeout mid-compile; attempt 2 (tools3-2.txt) failed to compile semio-s-artifact-draw-drawing-editor-tool with E0308 in my restart closure (`new_operation` takes `&AppOperationContext`; I passed `operation.clone()`). Fixed afterwards by passing `operation` (already a reference); that fix and the laws are therefore unverified, no third run was allowed.

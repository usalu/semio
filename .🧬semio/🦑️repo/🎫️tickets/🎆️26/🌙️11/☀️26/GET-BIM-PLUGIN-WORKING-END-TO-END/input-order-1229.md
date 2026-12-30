# Input order under a busy program (2026-12-29)

## Cause
Clicks wait in the canvas pointer lane (one with the program, the rest held in the shell). Anything else was sent directly, past them. Escape, seeing no running gesture yet, took "cancel then disarm": `canvasEscape` waited behind the lane, `setActiveUtility ""` did not. The shell armed Select at once, so the waiting clicks were encoded with Select and drew nothing, silently. Found by reading; reproduced in a test with a slow program (old behaviour: the 20-chain law fails). 17b (6349) has the same key route. The release and refusal changes have no part.

Not the cause, checked by reading: the lane never drops a press (`drop()` only withholds a release; the queue merges moves only); `drop_ghosts` retires previews only. Stale-revision refusals were not examined further: fast chains without Escape store everything.

## Fix in NEXT
- `inInputOrderV1` (`🎯️input-ledger`): an input made while presses wait is sent after them. Used by `onActionStable` (surfaces, toolbars, double click, typed submit), by the key route's direct sends and by `onCommand`.
- Escape counts pending input as a running gesture, so it sends `canvasEscape` alone; the program disarms itself when nothing is open.
- A press in the 3D window that the program has not answered counts as pending too.
- "Your input is still being processed" (English, German) on the drawing and 3D surfaces while input waits.

## Tests
`ShellHost/🧪️tests/🚶️input-order` 4 pass (20 chains with Escape all stored in order; tool change, double click and command stay behind clicks); `Canvas2dHost/🧪️tests/⏳️pending-input` 2 pass. The tests drive the real lane and ordering functions with a modelled program and key route, not the mounted shell.

## Open
- Not run in a browser. Needs a release build and `site/many-edits-1229.mjs`.
- "One history row each" is not checked here.
- Callers that use the raw `onAction` (panel search items, footer buttons) are not ordered.

## Second pass
- Every other part of the shell now receives `onAction` through the ordered door; the funnel, host effects and programs keep the direct one. Notes of shell commands, space navigation and opening a kept document wait for the lanes too. This replaces the open point about panel search and footer buttons.
- `ShellHost/🧫️fixtures/🔣️input-sources.json` lists all 33 files that send to a program, with for whom; `🚶️input-order/🟠️sources.ts` fails on any new or moved send.
- One history row per wall: `gestures` app law `chains_ended_with_escape_write_one_wall_and_one_history_row_each_in_the_order_drawn` (real program, same sequence). Not yet run.
- Stale revision: a command overtaken by a newer document state is cancelled unapplied and rerun up to 8 times, in turn, so order holds. After the eighth rerun a person was told nothing: the operation fault subscription keeps `interactive-job.stale` quiet and the funnel skipped a person's faults. The funnel tells it now (`settledFaultIsToldHereV1`, 4 cases).
- Rust: the input-order fix is TypeScript only. NEXT also holds Rust changes made after build 18 (manifest index pages, `worldPointerCancel`, the release keeping the snap name), which need the full build.

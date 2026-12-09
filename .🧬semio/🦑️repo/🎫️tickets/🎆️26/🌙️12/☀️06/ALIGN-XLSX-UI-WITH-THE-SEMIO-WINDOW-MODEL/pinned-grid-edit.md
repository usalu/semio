# Pinned grid edit never commits: root cause and fix (2026-12-08)

## Cause

The commit draft of an input (`useCommitDraft` in `🧰️framework/.../🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`) is shared by every view of one draft target. The state kept a single `render` callback, the one of the instance mounted last, and set it to `null` when that instance unmounted.

Grid 1 and the pinned grid 2 both showed `Sheet2!A1` for a moment, because grid 1 followed the navigator to Sheet2 and then back to Sheet1. When grid 1 unmounted its cell, it cleared the callback that grid 2's still mounted cell had registered earlier. From then on `setDraft` changed `state.draft` but nothing re-rendered grid 2. React reset the controlled input to the old draft, so at Enter `field.value` was `""`. The commit then asked for `""`, equal to the committed value, and returned early. No operation was ever submitted, and no refusal appeared. A later render showed `data-draft-dirty="true"` with `value="Pinned"`.

Runtime traces (temporary `[lanedbg]` logs, removed) showed it:

- `setDraft ... "Pinned"` was followed 10 ms later by `enter ... field.value "" draft "" published ""`.
- The draft target `editor/18/xlsx-sheet-1-row-1/...` had 2 mounted instances and then 1 after grid 1 left Sheet2.
- The lane (`🎯️commit-lane`) was never reached for A1.

With one grid the state has one instance, so the flow worked by hand.

## Fix

`DraftState.render` became `renders: Set<() => void>`. Each mounted instance adds its own callback and removes it on unmount, and `update` calls all of them. A window that stays keeps re-rendering. No Rust change, so no rebuild is needed.

## Laws

- Fixture (language-agnostic): `🧪️tests/🧫️fixtures/♿️editable-controls/👯️shared-draft.json`.
- React law: `🧪️tests/♿️editable-controls/🟦️.tsx`, "keeps showing the typed draft in the window that stays after another window of the same draft target closes". It fails on the old code and passes now.
- Result: the whole editable-controls suite, `Tests 131 passed (131)`.

## Live result

Journey (en, `XLSX_COMMIT_WAIT_MS=60000`): steps 1 to 4 pass. `TIMING A1 commit settled after 1232 ms` and `PASS 4 window option: grid 2 pins another worksheet, grid 1 follows the navigator pinned Sheet2`.

## Next failure (different, named)

Step 5 fails: `the inline rename commits on blur (navigator lists ["Sheet1","Sheet2"], wanted ["Data","Sheet2"])`. The navigator rename box (`box.fill("Data")` then `blur`) does not commit. It is not investigated here.

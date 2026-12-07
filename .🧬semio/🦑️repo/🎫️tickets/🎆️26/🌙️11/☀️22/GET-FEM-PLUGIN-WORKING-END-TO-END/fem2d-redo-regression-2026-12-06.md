# FEM 2D redo regression (2026-12-06)

## Symptom
On the r7 and r8 wasm builds the 2D matrix failed `2d.hist.redo-shift`, `2d.hist.redo-y` and intermittently `2d.gumball.undo-step`. They passed on r5.

## Findings
- Isolated runs against the served editor: the first pass of `hist.redo-shift,hist.redo-y` passed redo-shift and failed redo-y (Ctrl+Y no effect after a successful Ctrl+Z). A single add/undo/redo cycle with any chord (probe `matrix-v3/redo-probe.mjs`, Ctrl+Y and Ctrl+Shift+Z, with and without a gap) always passed. The failure is a race: a redo pressed right after the undo, while the guest is still busy with the undo's follow-up work, is dropped.
- `2d.hist.redo-y` precondition failure ("addNode failed, 71687 ms") is the lane stall owned by the other agent (the addNode ran through the Command panel on a held lane). Not a redo defect and not a harness defect.
- Product regression (uncommitted history/clipboard-to-command move of 2026-12-06, 06:41): `undo`/`redo` stopped being app actions and became framework commands (`history_command_definitions`, `🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs`, bound by `try-build-definition/🦀️.rs`). The shell key handler `🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` sends a keybinding whose route is `command` straight to `onAction`, while the old action path went through `chainKeyDispatch(runAfterGestureLanesV1(...))`. Only copy, cut and paste were moved onto the chained path in that move. Undo and redo (and the history-verb fallback at the end of the handler) lost input ordering: no wait for the predecessor's settle, no barrier behind the canvas gesture lanes.
- Harness: no change needed. The assertions are untouched.

## Fix
`🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`: the non-clipboard command branch and the history-verb fallback now dispatch through `chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction(...)))`, so every bound command and history chord runs in press order and after the gesture lanes.

Test: `🏛️ShellHost/⛓️key-chain/🧪️tests/🟦️.ts` gained a source-level law ("every bound command and history chord dispatches through the chain, after the gesture lanes"). Its three assertions were checked with node against the source (bun does not pick the file up by name here; the repo runner owns it).

## Verification (served 2D editor on 6086, shell TS live)
- `node matrix-v3/run.mjs 2d --only hist.`: undo-key, redo-shift (12 -> 13), redo-y (13 -> 14), buttons, command-log, palette-undo-redo all PASS.
- `--only gumball.`: translate, guide-cleared and undo-step (commands 9 -> 0) PASS.
- Not reproduced reliably without the fix (the race is timing dependent), so the before/after evidence is one failing and several passing runs, not a guaranteed flip.

## Files
- Changed: `🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`, `🏛️ShellHost/⛓️key-chain/🧪️tests/🟦️.ts` (both under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`).
- Added in this ticket: `matrix-v3/redo-probe.mjs`, `matrix-v3/redo-probe2.mjs`.

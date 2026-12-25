# 🧾️ Node graph marks and drop rows

## State

The code is written. **Nothing has been compiled or tested.** Every run waited on the shared build lock behind other sessions. Only the styling generator ran to completion (`SEMIO_LANGUAGE=en repo run @semio-tech/ui-styling-tokens:generate`, exit 0).

## Changed

- Scene: `NodeGraphScene.marks`, `NodeGraphMark`, `NodeGraphMarkTone` in Rust and TypeScript, own lane `marks` (17 lanes), lane fixture, typed scene catalog, JSON Schema `🎬️scene/🧬️schema/🕸️node-graph-marks`, re-exports.
- Theme: `marks` in the styling tokens, generated `MARK_LIGHT`/`MARK_DARK`, `STYLING_MARK_PALETTES`, `--color-mark-<tone>`.
- DAG engine (React DAG, React Flow, wgpu): mark outlines, dashes, glyphs, hover text; `insert`, `insertWired`, `delete` edit variants behind `editRows`.
- Flow wasm: new operation 2615 `setMarksJson`.
- React: opted-in palette drop, wire drop and delete; marks sent to Flow sessions; labels in the accessible outline; story `Marks`.
- wgpu: marks and opt-in synced for both engines; palette drop, delete key, mark labels in the accessibility tree.
- Contract: `../graph-marks.md` (label joining, lane, cue table); gestures: `gestures.md`.

## Contrast against canvas ground and node fill

| Tone | Light | ratio | Dark | ratio |
|---|---|---|---|---|
| added | #1e6b2c | 5.56 / 5.46 | #7ee08a | 10.73 / 7.06 |
| removed | #a60009 | 6.76 / 6.64 | #ff8a90 | 7.72 / 5.08 |
| kept | #555f5d | 5.58 / 5.48 | #c4c4b9 | 9.92 / 6.53 |
| forbidden | #7a1fa2 | 6.97 / 6.85 | #d9a3ff | 8.83 / 5.81 |
| matched | #00695f | 5.57 / 5.47 | #34d1bf | 9.15 / 6.02 |
| focused | #1555b5 | 5.92 / 5.81 | #7fb4ff | 8.20 / 5.40 |
| muted | #70766f | 3.94 / 3.86 | #91968f | 5.78 / 3.81 |

Computed once with a script from the token hex values (ground `#f0ecdd`/`#eeeadb`, dark `#0c1c21`/`#2e3c3d`). The vitest suite repeats it from the generated palettes and has not run.

## Queued runs, logs in `../🗑️generated`

Run from the repository root; `T` is the ticket folder.

- `sh T/one-cargo.sh sh T/marks/verify-rust.sh` → `marks-test-scene.txt`, `marks-test-dag-host.txt`, `marks-test-dag-model.txt`, `marks-check-renderers.txt`, `marks-check-shell.txt`
- `sh T/one-cargo.sh repo run @semio-tech/ui-scene-js:test` → `marks-ts-scene.txt`
- `sh T/one-cargo.sh sh T/marks/verify-ts.sh` → `marks-ts-renderer-1..4.txt`

Delete the `marks-*` logs after reading them; other files in that folder belong to other sessions.

## Not verified or not covered

- No compile, test, type check or Storybook run. Rust risk points: the `RetireOwned` derives on the new mark types, borrows in `🏷️mark-paint`.
- No test for the wgpu drop, delete and accessibility paths or for Flow operation 2615.
- Flow wasm has to be rebuilt before React Flow graphs show marks; until then `setMarksJson` is unknown to the built module. The `.d.ts` was edited by hand (flat methods only, not the `interaction` group); it was not regenerated.
- `wire-drop` and palette handling in React have row-level tests only, no DOM test.
- The Python and C# styling outputs carry no mark palette.
- The server-side `DiagramGraphFallback` draws no marks. A terminal (TUI) graph renderer was not looked for.

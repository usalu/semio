# FEM TS boot breaks after the 22:55 bulk publish (2026-12-12)

Method: esbuild bundle of the fem entry (fem2d and fem3d defines; the viewer is a role of the same entry, `?role=viewer`) with node/asset imports external, reporting every "No matching export"; plus a browser reload. The 22:55 publish had overwritten five newer files with their older copies; the newer copies were in `C:/t/sync-backup-2026-12-11/` (not in `.cache/f/lost`, whose copies were the same old content). Originals of every changed file are in `C:/t/sync-backup-2026-12-11/agent11/`.

- `🗣️Interpreter/🔌️surface-bridge/🟦️.tsx`: `surfaceKindSceneFromLanes` missing (overwritten by the older file); restored the newer file (adds `surfaceKindSceneFromLanes`, `canvas2dSceneFromLanes` and `sceneFromLanes` imports).
- `🏛️ShellHost/🧱️built-node-stores/🟦️.ts`: `publishWindowBodiesV1` and `windowUiHeadsV1` missing (consumer `🔁️contributions-refresh` and `window-bodies.test.tsx` are newer); restored the newer file.
- `🐚️Shell/🗃️state-shapes/🟦️.ts`: `WindowUiHeadV1` type missing and `windowUiByWindowId` typed as `BuiltNode`; restored the newer file.
- `🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`: still read the body as a `BuiltNode`; restored the newer file (reads `windowUiByWindowId[id]?.store`).
- `🐚️Shell/🎛️shell-actions/🟦️.ts`: `SET_WINDOW_UI_BY_WINDOW_ID` payload type is now `Record<string, WindowUiHeadV1>` (the matching action type for the heads state).
- `🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx`: runtime break `treeWindowSchedulerRef.current.stamp is not a function` (the caller in `contributions-refresh` is newer). No older or newer copy of the scheduler exists, so `stamp()` and `markCovered(bodyKeys, stamp)` were implemented from the call site: a per-body change revision; a refresh that carried the state of a body at `stamp` drops that body's pending refresh, so no redundant partial refresh is fired.

Already fixed before this pass (not touched): base64 index re-export, lanes barrel `sceneOverlayLaneWire`, duplicate `sessionRef` in `dock-assembly`.

Checks: esbuild module-graph check reports 0 missing exports for fem2d, fem3d and the generic dev entry; vitest `window-bodies.test.tsx` 2/2 (jsdom). Browser: 6086 caption "Converged · 23 / 512 · Residual 5.639e-9"; 6087 caption "Case: dead" (the demo opens, no auto-run; the caption prefix is `Case:`); 6086 `?role=viewer` renders.
Note: the `Interpreter/🧪️tests/🚚️surface-scene-lanes` and tree-windows tests are harness-registered (`registerTests*`), not plain vitest files; not run here.

BOOTS

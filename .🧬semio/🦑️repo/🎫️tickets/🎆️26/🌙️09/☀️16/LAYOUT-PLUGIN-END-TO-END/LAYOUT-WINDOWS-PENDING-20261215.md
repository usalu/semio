# Layout windows stuck on the pending node (2026-12-15)

## Root cause
The shell state type `WindowUiState.windowUiByWindowId` (🐚️Shell/🗃️state-shapes) and the window host (🏛️ShellHost/📋️panel-hosting/🟠️mode-windows) had moved to store heads (`WindowUiHeadV1 = { store, activity }`, window body read as `windowUiByWindowId[id]?.store ?? <pending store>`). The publishing side was clobbered back to the old shape: `🔁️contributions-refresh` dispatched `windowUiBodiesV1(current, bodies)` (raw `BuiltNode`s) and `🧱️built-node-stores` had lost `publishWindowBodiesV1` and `windowUiHeadsV1`. A `BuiltNode` has no `.store`, so every window fell through to `builtNodeStoreFor("window:<id>", PENDING_WINDOW_UI_NODE)` and the real body (refresh responses did carry `layout.play.blueprint` / `layout.play.preview`) was never loaded into any store: the pending node (`data-ui-node-key="pending"`, `loading`) rendered forever. No request was unanswered and no reply was dropped; the guest, wire codec and intake were fine (hop spans: 12 patch installs and paints, 3 refreshes with 2 windows).

The pinned law `🧪️tests/🩺️window-fault` ("a window whose UI has not arrived renders its pending node") already required `publishWindowBodiesV1(builtNodeStoreCacheRef.current, pendingBodies)` and the `?.store` read.

## Changes
- `🧱️built-node-stores/🟦️.ts`: removed `windowUiBodiesV1` (and its `mergeRecordPreservingIdentity` import); added `publishWindowBodiesV1` (loads each body into store `window:<id>`, pending body for a window with no store, keeps the store content when the refresh omits the body) and `windowUiHeadsV1` (heads `{store, activity}` with head and record identity reuse).
- `🔁️contributions-refresh/🟦️.ts`: both dispatch sites publish via `publishWindowBodiesV1` then `windowUiHeadsV1`.
- `🔌️PluginRuntime/🪝️wire-codec/🟦️.ts`: removed the leftover `[g3d-probe turn-effects]` `console.warn`.
- `🧱️built-node-stores/window-bodies.test.tsx`: rewritten for the new functions (pending start and retention, head identity, only the changed store notified).
- Temporary instrumentation (a `CLAUDE-TMP` warn in contributions-refresh) was removed. `claude-layout-hop-spans.mjs` (ticket folder) dumps the page's `semio.hop.*` measures.

## Verification
- `repo test-file` window-bodies.test.tsx and 🧪️tests/🩺️window-fault: pass.
- `claude-layout-worker-trace.mjs`: windows went from `loading:0c` to `none:1c` (a canvas each) with no page, worker or network errors and no `g3d-probe` output.
- No dev-server restart needed (TS only, served fresh from disk).

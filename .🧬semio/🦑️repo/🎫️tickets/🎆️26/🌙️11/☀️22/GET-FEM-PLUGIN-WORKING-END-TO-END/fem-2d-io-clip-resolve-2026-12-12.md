# FEM 2D rows io.export, io.import-archive, clip.copy-paste, clip.cut-paste, res.resolve-after-edit (2026-12-12)

## Reproduction
- `run.mjs 2d --only io,clip,res.resolve` (boot 420 s): all rows PASS in isolation (export 1.3 KB archive, import round trip, copy/cut/paste, resolve-after-edit). No code path of export, clipboard or tree row selection is broken.
- `run.mjs 2d --only res,io,clip` (the h1212a order) reproduces all five failures exactly, so they are a cascade, not five bugs: `2d.res.play-pause` fails ("toggledOn=false stopped=false"), the Play toggle never reads pressed and its second click does not stop the clock (only Space does), and the running playback keeps the 2D app saturated. Every later row then waits for its command (execute 120 s, "no download event", "row not selectable", "elements unchanged"). `res.space-toggle`, `res.speed`, `res.loop`, `res.waveform`, `res.phase` fail the same way ("could not reach the paused precondition").
- The harness never reloaded after a failed row (only after a detected stall), so one broken row poisoned all the following ones.

## Fixes
1. Harness (root of the cascade): `matrix-v3/run.mjs` now reloads the page before the row that follows any failed row (`x.needsReload` on `res.pass === false`). Verified: `--only res.play-pause,...,io,clip` gives PASS for res.space-toggle (SLOW 931 ms), speed, loop, waveform, phase, resolve-after-edit, io.export, io.import-probe-json, io.import-archive, clip.copy-paste, clip.cut-paste.
2. Reverted TS files of the 22:55/22:56 bulk publish restored from `C:/t/sync-backup-2026-12-11` (the displaced copies carry the newer content; current copies of them are saved in `C:/t/sync-backup-2026-12-11/agent13/<repo-relative path>`):
   - `PluginRuntime/turn-settle` and `PluginRuntime/handle-ui-intake`: the 8 ms wall-time intake slice (`createUiIntakeSliceV1`, `PLUGIN_UI_INTAKE_SLICE_MS`); `handle-ui-intake/slice.test.ts` imports it and was failing to load. Without it one intake drive can hold the main thread (the starvation seen under playback).
   - `ui/contract/retained`: `scene/binding`, `scene`, `scene/typed`, `wire`, `surface`, `validation`, `operations` (batched `advanceProgramBatch` / `retainedBatchLimit` grants; `🔁️batch` already present).
   - `ui/elements/Surface/🟦️.tsx` (`useSyncExternalStore` for the active root), `Tree/value-controls/fit` (three-phase batched fit), `WindowChrome/shared-border.ts` and `.test.tsx` (batched placement, border offsets).
   - `Canvas2dHost/🟦️.tsx` and `Canvas2dHost/gumball` (`onGhost` / `canvas2dGumballGhost`; `layers-session` already has `setGestureGhost`, so the two were out of step).
   - `actor/page/🟦️.ts` and its shared-vectors test (DataView words).
   - Not restored on purpose: `scene/lanes`, `scene/lane-contract`, world3d scene-lane test, `packages/typescript` index (a later restore on 23:40 made them newer than the backups), and the `agent11` TS files (already restored) incl. `tree-windows`, whose `stamp`/`markCovered` are agent11's reconstruction from the call site (no other copy exists; making `markCovered` a no-op changed nothing in the Play toggle, reverted).
3. Tests: `bun test` handle-ui-intake (lease, rejection, acknowledgement order, slice), `retained/batch`, `actor/page`: 25 pass, 0 fail. vitest/jsdom (`matrix-v3/xc-vitest.config.mjs`) fit.test.tsx and shared-border.test.tsx: 59 pass. `matrix-v3/xc-play-console.mjs` is the console probe for the Play toggle.

## Open (not mine, not fixed)
- `2d.res.play-pause` still FAILS in 2D (3D passes): the Results Play toggle stays `aria-pressed=false` while the clock animates and a second press does not pause. The 2D playback transient-lane move (`📊️results/🫧️transient`, `set-result-animation`, `result-animation-tick`, `play-app-editor`, edited 02:00-02:23 by a peer) is in flight in the tree, and the live wasm (23:44) predates it; it needs the next wasm. Rust files displaced by the 22:42-23:02 publish (retirement, plugin job/reserved, scene doc, manifest view-model, hub fem composition, ...) were NOT restored: none is on the export, clipboard or tree-selection path (those rows pass with the live wasm), they need native tests and a wasm, and peers edited many of them afterwards. No Rust was changed, so no lane `C:\t\xc` was created.
- Generated output (`🗑️generated/xc*`) deleted.

READY (TS live)

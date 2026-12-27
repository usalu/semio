# World3dHost device dependency

The live `World3dHost` uses `useWorldCanvasDeviceV1` for the real `WorldCanvas` binding, the canvas remount key, and the localized shell GPU notice. The authored import was present, and its leaf file was absent on the local checkout and on `g1-m02` and `g1-m14` before editing. The older `w-v192r` page tree has neither the import nor the leaf. The peer agent responsible for drawing planes independently observed both missing replicas and had no matching device-hook implementation. The replacement is confined to the authored `🎮️canvas-device/🟦️.ts` path, its fixture and its tests.

The scene's real `onCanvasReady` supplies the HTML canvas to the hook. It listens for `webglcontextlost`, calls `preventDefault` so Chrome can restore the context, and publishes the shell's `gpu.unavailable` fault with the event detail and Retry. Restore clears the notice on the same renderer. The existing demand-frame invalidation handler resumes rendering. Explicit retry increments the JSX canvas key and drops the stale binding and fault. It has no document mutation path. A replacement canvas, scene removal and unmount detach the old listeners. Generation checks discard late callbacks from a previous retry. The existing fault boundary handles failures before a context is initialized.

The new fixture records the browser event names, fault and recovery expectations. A focused Vitest run first failed at the missing import (`20261226T173844433Z-24521-a0nogv`). The final implementation passed four tests using Testing Library and jsdom (`20261226T174043447Z-34740-2pcfq6`). They cover loss cancellation and same-canvas restore, manual retry and rejection of a late former binding, an independently replaced canvas, scene removal and unmount cleanup. The final live hook SHA-256 is `b51e9a7b9065b765e2c1791638c96e4734ca740d892533547275ed68e0f03ac2`.

```sh
SEMIO_LANGUAGE=en repo tools exec --light node -- node_modules/vitest/vitest.mjs run \
  --config "<ticket>/cad-canvas-device-vitest.config.ts"
```

This changes no host JSX, drawing-plane code, release checkout, or Pages artifact. The targeted test resolves the previously missing leaf and checks its lifecycle. The immediate post-edit mesh read of `g1-m02` still returned a missing file (`20261226T174118092Z-37759-o0yy7e`), so the verified bytes are in the live local checkout. The full CAD bundle and a GPU context-loss browser exercise were outside this scoped verification.

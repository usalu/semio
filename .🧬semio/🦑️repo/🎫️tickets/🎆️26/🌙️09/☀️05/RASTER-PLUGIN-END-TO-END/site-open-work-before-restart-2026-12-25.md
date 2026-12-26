# raster-site: state before the restart (2026-12-25 about 06:15)

Everything of mine is in the ticket. Nothing of value is only under /private/tmp (the test harness also lives in `site/acceptance-harness.js`; the fuller copy in the browser's IndexedDB on 6195 is disposable).

## Failed reopening of the 4 MP document (6195, for geometry)
Sequence: import 4000×3000 JPEG (6.4 MB, noisy) → Actions > Flatten Image → `input #6 flattenLayers refused: completion-unconfirmed (user window=raster-composite)` → next File > Export PNG → `typed-operation progress refresh failed Error: wasm trap: wasm \`unreachable\` instruction executed` (repeats) → screen "This plugin stopped. The document is safe up to the last saved change."

After a reload (about 3 minutes of "Loading document: N of N+8"), the first console lines, in order:
1. `PluginRuntime: plugin.actor-trapped — raster (raster#1): shard 0 worker fault [handler/turn] actor=raster#1 module=http://127.0.0.1:6195/…/bridge.js?v=…: original-turn.native-return-refused: authority (invalid-value)`
2. `input #2 setCompositeViewport refused: dispatch-failed (gesture window=raster-composite) — original-turn.native-return-refused: authority (invalid-value)`
3. `[os-shell] a document port could not be retired Error: original-turn.native-return-refused: authority (invalid-value)`

It surfaces after the document load band finishes, as the "Plugin Recovery" screen; the load itself reports no failure. A first attempt to Restart plugin only shows "Loading document: …" again; Export Document from that state wrote 573 bytes.
Stored then (from a comparable run): database `semio-static-store` v2, `documents` 1 row, key `folder:///semio/os/autosave/raster-s.raster.raster_1_editor\ns.raster.raster1*<id>`, 16 767 305 bytes; `meta` 1 row; `owners` 0; `blobs` 0. The broken state itself was wiped by a later run.

## Open
1. `routes.js`: `cancelled` route for geometry (a cancelled load must not set the copy aside) — being added now.
2. Copy laws (`site/routes.test.ts`, 11 cases) queued behind the memory warden, no result yet. Never run in a browser. geometry's page half is in l2n (06:03): test on the next bundle.
3. `notices-stay-on-l2n.patch`: dry run clean, not applied, not typechecked or compiled.
4. Limits page, source link, loader without "Try anyway" on missing WebGPU: parse-checked only, not packed or seen.
5. Acceptance after the restart: `after-the-restart-2026-12-25.md`.

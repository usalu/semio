# Layout activation mismatch and acceptance probe (2026-12-15)

## Root cause: `actor-lifecycle.activation-mismatch`
`ShardClient.startJob/stepJob/cancelJob/wakeTurn` (`🧰️framework/🔨️modules/🎭️actor/📮️shard-client`) take a captured `ShardActorActivationLease` (an object minted by `captureActorActivation`, checked with a private-field brand by `capturedActivationMatches`). Two callers still passed the bare `actorId` string, so every job start was refused with `actor-lifecycle.activation-mismatch` before reaching the worker:

- `🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`: `driveSpawnedJob`, `commitReservedToolJobWhileSerialized`, `cancelOwnedJob`.
- `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts`: `drainSpawnedJobs` port.

Found by patching `Error` in the page (`claude-layout-mismatch-stack.mjs`): the stack ended in `ShardClient.startJob <- commitReservedToolJobWhileSerialized`. The refusal surfaced as `noteShellCommand refused: dispatch-failed` because opening a panel dispatches the reserved `noteShellCommand`, whose reserved tool job is started through this path, and its refusal failed the whole input (toast "The input could not be delivered"). The worker (`shard-worker-source/message-handler`) and the shard client were consistent: only the two host callers were stale. The lost-version store only has the pre-lease callers, so nothing was missing to merge back.

Fix: the job drive captures the activation once at `startJob`, keeps it in `runningJobs` (now a `Map<key, lease>`), and uses the same lease for every `stepJob` and for `cancelJob`, so a re-activation between start and step is correctly refused. The wgpu port memoizes one lease per drain.

After the fix: no `activation-mismatch`, the Artifact tree lists the demo document (Demo.layout, Page 1, Page 2, frame-text-1, frame-image-1, frame-1).

## Probe changes (the product was right, the selectors were stale)
- DOM ids are `<surface>/<authored key>` (`🗣️Interpreter/🪪️stable-dom-ids`): the probe now matches `[id$="/key"]` and strips the surface prefix when reading ids.
- `addFrame` and `addPage` are Catalogue rows (`layout-catalogue.rect|text|image|page`), not Actions pane rows (`📌️panels/🛍️catalogue`). The exports are Command panel > Transfer rows (`#editor.exportPdf` etc.). The probe drives those; `deleteSelection` is the canvas context menu item "Delete (...)" (right click on the canvas with a selection), and `clearSelection` the Actions pane row.
- Page and frame ids are minted ids (`page-<hex>`, `frame-<hex>`), no counters (multi-user), so A7 accepts `page-*`.
- `data-active` on tabs is not the panel state; the probe now reads the panel body presence.
- Download wait raised from 90 s to 240 s (PNG export), global deadline 600 s to 1500 s, a main-thread watchdog (`[HANG]` with a CDP pause stack) added.

## "Target page, context or browser has been closed" at about 200 s
Not a Chromium crash: repeated runs with `DEBUG=pw:browser` show exit code 0 and no crash event, and `page.on("crash")` never fired. The closes seen were (a) the probe's own global deadline/`timeout` wrapper, or (b) my own `pkill` of stale probes. The machine was repeatedly saturated (load 7 to 8, other agents' builds), which stretches probe steps by 10x; with the old 90 s download wait and the stale tree selectors A3 sat in a loop until the 200 s budget closed the browser.

## Product findings
- PNG export of an A4 page takes about 2 minutes in headless Chromium (software row encoder in the guest, 800 KB output) and shows no progress, which conflicts with "progress and cancellation for all expensive operations". Not fixed here (needs Rust/wasm work and a restart).
- `Escape` does not clear the selection in the Blueprint window (`Clear Selection` in the Actions pane does).
- Unrelated pre-existing failure: `render-and-turn-drivers/🧪️tests` "failed instance opening disposes its registered timer owner" (missing import `completeWgpuDownload` from a peer refactor in `🧾️typed-operations-and-handle`).

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts`
- `...render-and-turn-drivers/🧪️tests/🟦️.ts` (stub client gets `captureActorActivation`)
- `...PluginRuntime/🚚️handle-turn-drive/job-activation.test.ts` (new: both callers hand a captured lease, never `actorId`)
- Ticket helpers: `claude-layout-acceptance.mjs`, `claude-layout-mismatch-stack.mjs`, `claude-layout-tree-dump.mjs`, `claude-layout-actions-dump.mjs`, `claude-layout-export-dump.mjs`, `claude-layout-add-frame-hang.mjs`, `claude-layout-png-trace.mjs`.

## Tests
- `repo test-file .../handle-turn-drive/job-activation.test.ts`: 2 pass.
- `repo test-file .../render-and-turn-drivers/🧪️tests/🟦️.ts`: 33 pass, 1 pre-existing unrelated fail (above).

## Dev server
No restart needed (TS only, served from disk).

## Final probe
Final run `🗑️generated/claude/acceptance-2026-12-15T13-19-33-838Z` (`report.json` there): **A1 to A11 all pass (pass=11 fail=0)**, no fault lines, no page errors.

| Step | Result |
| --- | --- |
| A1 boot, both windows with a canvas | pass |
| A2 tree lists page-1, page-2, frame-1, frame-text-1, frame-image-1 | pass |
| A3 add frame (Catalogue row) | pass |
| A4 undo | pass |
| A5 redo | pass |
| A6 inspector patchFrame + NaN refusal | pass |
| A7 add page, set active page | pass |
| A8 select, select all, clear, delete (canvas menu), undo | pass |
| A9 exports: PDF (3 pages), SVG, PNG (800 KB, about 2 min) | pass |
| A10 reload (observed) | pass: after reload the added frame and page are gone, only the demo document is back (no persistence of local edits in this lane) |
| A11 second tab + add frame in first tab | pass |

Further observations: clicking a frame row in the Artifact tree adds to the existing selection instead of replacing it (A8 `afterClick` held two frames); `Escape` did not clear the selection (the canvas menu "Clear Selection" did).

The step times grow 5 to 10 times under machine load (load average 7 to 8), a full run took 5 to 13 minutes.

# R150 guards browser reload while IFC edits are unsaved

The editor registers one browser navigation guard when the current model first receives an accepted edit. Publishing a replacement model or successfully saving the same edit generation to a local draft removes it. In-app Keep preserves it. Download starts an export, while the local draft status continues to track the last completed transaction.

The authenticated R149 comparison lost an edited sample name on Chromium reload. The same browser action in R150 preserved the changed name and Undo. After a successful IndexedDB save, reload proceeded normally and cleared the active in-memory view. The browser automation did not expose a native dialog handle for the intercepted reload. JSDOM directly verifies one listener on accepted edits, cancelled beforeunload dispatch, continued protection after Keep or Escape, and listener removal on confirmed model replacement. The red R149 run was `20261228T181111636Z-62904-lm3adh`, the authenticated R150 JSDOM run `20261228T181232695Z-64034-xcxztx` and the ordinary-source run `20261228T181542829Z-68849-5tp4km`.

The browser owns the warning and may suppress it, especially when an app or process terminates without an unload event. The listener is conditional so a clean editor uses the browser's normal navigation lifecycle. [MDN beforeunload documentation](https://developer.mozilla.org/en-US/docs/Web/API/Window/beforeunload_event)

Guarded source install `20261228T181530689Z-68544-j0441v` and strict TypeScript `20261228T181542830Z-68850-pyunt2` passed. Ordinary source matched the focused browser candidate in `20261228T181601272Z-69407-f3esvr`. Pages stage `20261228T181604815Z-69479-71raz9` and independent installed check `20261228T181608617Z-69553-6k4r1o` matched manifest `e0358f9e71188a39489daa303de5e29c6a1083d8df7c4f8c5a291d4dc02c89cf` and 6,363,837 bytes.

Crash recovery and failed-save/CAS navigation paths require separate acceptance. [Recovery design](./ifc-local-recovery-design-audit.md)

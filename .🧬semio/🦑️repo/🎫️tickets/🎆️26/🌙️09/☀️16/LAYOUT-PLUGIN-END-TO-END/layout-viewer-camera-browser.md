# Layout Viewer camera browser journey

`browser-react-viewer-camera.mjs` independently exercises the existing Linked Asset example on the real React canvas. It derives the exact blue from the authored PNG, finds its painted pixel bounds in the Viewer, uses a physical middle-button 70 × 45 px drag, and requires the blue bounds to move by that distance without changing size. A physical wheel event must then enlarge the same bounds; each gesture preserves published page-1 and remains visible after opening and closing Options. It compares the Editor Preview's default-camera chart bounds before and after the Viewer role, in coordinates relative to each canvas center.

This last check detects Viewer camera state leaking into the Editor's baseline; it does not prove a nondefault Editor camera survives destruction and reopening across the role switch. The source role-switch creates a new app and transfers document archive ownership, not a proven per-window config transfer. The journey is separate from the existing Page baseline and has bounded waits, console fault checks and ticket-generated screenshots/report. It assumes the named example and color remain visible at the initial camera, and has not run in Chromium.

```sh
PATH=/usr/local/bin:$PATH SEMIO_PROBE_URL='http://127.0.0.1:PORT/' SEMIO_PROBE_OUT=layout-react-viewer-camera repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/browser-react-viewer-camera.mjs'
```

No server, build or Chromium run was started by this task. A `repo tools exec node -- --check` syntax check was cancelled while waiting for machine capacity; no syntax verdict is claimed.

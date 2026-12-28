# Current browser acceptance coverage

The existing `tests/acceptance.mjs` uses Chromium and checks map and terrain selection, import, persistence and reload, buffering, undo and redo, viewer framing, typed coordinates, document lifecycle and terrain tools. It collects page errors and console errors. It does not collect every failed request, so the HTTP release check and actual user flows remain separate checks.

`tests/shell.mjs` covers the chosen language, blocked browser storage, two-tab edits, writer loss and the saved outbox, multiple widths, keyboard focus and Escape. `tests/touch.mjs` uses Chromium DevTools touch emulation at 390 × 844 for both editors and checks viewport overflow, pinch and pan. `offline.mjs` starts its own local server, imports and saves a document in each selected editor, disables networking and verifies the reopened document.

Use registered tools from the repository root with `T` set to this `site` folder, `P` to `/Users/ueli/Documents/gis.semio-tech.com` and `O` to the ticket root’s `🗑️generated/site`.

```sh
repo tools exec --light python -- -I "$T/serve.py" "$P" 7460
repo tools exec node -- "$T/tests/acceptance.mjs" http://localhost:7460
repo tools exec node -- "$T/tests/shell.mjs" http://localhost:7460
repo tools exec node -- "$T/tests/touch.mjs" http://localhost:7460
repo tools exec node -- "$T/offline.mjs" "$P" both "$O/offline-check" 40 chromium 7462 network
repo tools exec --light python -- -I "$T/tests/release-smoke.py" "$P" --channel 28
```

The first server runs in a separate managed session until the three browser checks finish. Use separate ports if occupied. Screenshots are optional and require an existing output directory.

`shared/REPORT.md` records 32 passing acceptance assertions and eight passing touch assertions on the other session’s delivered build, plus browser offline and shell interaction findings. The local Pages build was updated again at 03:24 UTC on December 28. Source inspection does not establish that each prior browser test ran against those exact bytes. The latest GIS descriptor declares channel 28. The standalone Stdio component is absent from the Pages checkout, so its independent activation and cache-presence check remain uncovered. Physical phone behavior, platform-specific keyboard input, and native WGPU remain outside the Chromium emulation check. Safari and Firefox interaction require their separate host-specific runners.

Read-only coverage audit. No browser process was started in this audit.

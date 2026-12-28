# Managed cross-browser smoke

`run-cross-browser.py` reuses the established ticket loopback server and canonical 86,112-byte Forest GLB. It runs `cross-browser-smoke.ts` separately in Chromium, Firefox and WebKit, setting `PLAYWRIGHT_BROWSERS_PATH` for its child processes to the repo-managed `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright` directory. Only Chromium receives the existing SwiftShader argument. Outputs are isolated under `🗑️generated/cross-browser/<engine>`.

From the workspace root, supply a fresh package directory:

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/run-cross-browser.py' '<package-directory>' --entry '<entry.html>' --asset-fallback '<catalog-assets-directory>'
```

Omit `--entry` for `index.html`, and omit `--asset-fallback` for a complete deployed package. Select a subset with repeated `--case chromium`, `--case firefox`, or `--case webkit`. The smoke waits for desktop boot and a decoded default preview, exports and parses the initial SVG, imports the Forest through the browser file chooser, requires an asset label, a changed decoded preview and visible canvas, and exports an SVG whose geometry differs. It also checks page errors and external HTTP(S) request origins. It does not replace the longer Chromium archive, PDF, PNG, keyboard, mobile, geometry, or batch acceptance.

The engine launch and filename fixture passed two schema-checked tests with 14 assertions, including independent SQLite launch-option checks (`20261227T110137272Z-48292-wz42jp`); the smoke passed standalone TypeScript checking (`20261227T110137272Z-48291-ushplw`). A real loopback server and mocked browser subprocesses verified all three runner routes and the managed path (`20261227T110037545Z-46552-lqtdr3`). The managed cache contains Chromium 1248, Firefox 1555 and WebKit 2370 (`20261227T110148176Z-48634-bqf90e`). No browser was launched by this work; all three real runtime outcomes await the fresh build.

A further read-only Playwright `executablePath()` check with the same managed environment confirmed that all three resolved paths exist beneath the repo cache (`20261227T110215288Z-49590-fw9wc5`); it did not launch a browser.

The Chromium configuration now uses `channel: "chromium"` as well as SwiftShader, matching the successful managed-host capability probe. Managed Firefox currently fails before page load; see [Firefox launch diagnosis](📝️firefox-launch-diagnosis.md). Firefox remains unverified.

## Managed WebKit old Pages harness diagnosis

Owned run `20261227T123439940Z-24985-yhpmjc` lasted 24.5 seconds and reported `waitForFunction: Target page, context or browser has been closed`, with no stage or browser-disconnect event in the log. The current harness has two `waitForFunction` calls, both after selecting the GLB and clicking Artifact: first waits for the model stem in body text; second waits for the changed preview image to decode. The error does not identify which call was active. Its generated `webkit/before.svg` has timestamp 12:34:46 UTC within the run and 2,716 bytes, consistent with reaching the pre-import export, but does not prove subsequent actions completed. No files in either user or system macOS DiagnosticReports directory had modification times within two minutes of this run (`20261227T123542747Z-27611-1fmuyu`). Absence of such a report does not determine why the target closed. This was the old Pages artifact, not the fresh release.

For a future owned run, log an explicit timestamped stage immediately before and after each wait and import action; attach page `crash` and `close`, context `close`, browser `disconnected`, `pageerror`, `console` and failed-request listeners before navigation, and print the buffered events on failure before cleanup. Include whether cleanup was already initiated and the response URL/status. This distinguishes the two waits and observed closure events without attributing a cause. No browser, application, source, or host setting was changed during this audit.

Python XML independently verified the old WebKit baseline default SVG at 256×256 with two primitives and SHA-256 `603dee682dda9a19b41a0dcb06d5b34724f3d3e3b5eabd66221f67aee4f04b8b` (`20261227T123548635Z-27819-bi5rz8`). The smoke now prints its exact stage and browser/page closure state on error and records the page crash event when emitted. TypeScript and existing managed-runner checks passed (`20261227T123713871Z-30757-dsqv7o`, `20261227T123700838Z-30270-ojmvza`). Its current release execution remains pending.

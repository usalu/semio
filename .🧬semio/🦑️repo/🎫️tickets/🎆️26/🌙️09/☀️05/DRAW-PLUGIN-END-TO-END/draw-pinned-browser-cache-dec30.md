# Pinned Pages acceptance browser cache — 2026-12-30

The Pages acceptance runner sets PLAYWRIGHT_BROWSERS_PATH to the repository cache .🧬semio/🦑️repo/⚡️cache/tools/ms-playwright for its smoke and journey subprocesses. That cache already contains installation-complete Chromium revision 1248, Chromium headless shell revision 1248, and WebKit revision 2370. No browser installation or repository/site changes were needed.

[The separate preflight module](check-pinned-browser-cache-dec30.mjs) launches the full Chromium channel using the Pages smoke launch arguments, the default Chromium headless shell used by other Playwright launch paths, and WebKit. Each opens an in-memory static page and asserts its DOM. It does not call clipboard APIs, emit clipboard gestures, access the release candidate, or run a build. Lightweight repo run 20261230T185602059Z-45106-n68pfv passed with Chromium 156.0.8078.4, Chromium headless shell 156.0.8078.4, and WebKit 27.2.

This confirms the browser executables launch and render basic content. It does not establish release candidate readiness or prove trusted clipboard gesture isolation.

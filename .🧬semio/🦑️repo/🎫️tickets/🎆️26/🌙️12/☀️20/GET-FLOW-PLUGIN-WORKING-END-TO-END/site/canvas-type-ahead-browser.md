# Canvas type-ahead: real Chrome focus check

One bounded Chrome test bundles the actual live `useCanvasTypeAheadV1` hook, its owner utility CSS and the existing neutral `escape.cases.json` into an isolated React host with a real canvas and an unrelated input. No production files were changed.

Run `20261229T215405133Z-10526-84ii7b` passed **1 test and 41 assertions** on installed Chrome. Real keyboard input tabs to the host, presses Enter, types `abc`, uses Backspace to leave `ab`, and presses Escape. The first Escape retains the text and visible kept alert while returning focus to the host. A second Escape from the host or retry button clears the text and hides the field. For the unrelated input, typing and Backspace affect only that input, and Escape reaches its own handler unprevented while the retained type-ahead remains intact; focusing the host and pressing Escape then clears it. Page errors and failed requests were checked, and the browser, loopback server and generated bundle were closed/removed in `finally`.

Reproduce from the workspace root:

```text
SEMIO_FLOW_TEST_BROWSER_CHANNEL=chrome repo tools exec --light bun -- test ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/canvas-type-ahead.browser.test.ts
```

This validates the hook in an isolated browser host; it is not the complete `Canvas2dHost`, a site candidate, IME composition, a real late-arriving editor or accessibility-technology validation. The owner and fixture hashes below were read immediately after the run from the shared tree, not retained as immutable build provenance.

- Browser test: `b85a1bf218dbe31e3d9c258f6fb23ad232eb4b1e9b157b6a77d3c1ac03e1f901`
- Hook source: `f8a8c8b1a1791d80d01d09d8d0f5b1c41ebf411e8fc38539dea35313aad3d89f`
- Escape fixture: `b693315b7dbc4c4e38f842777d6c99eb3f57d47dd5cfaafed0b26dfc53728248`

## Installed WebKit observation

Playwright WebKit 2370 was used from the existing repository browser cache; no browser provisioning or compiler was started. With native settings unchanged, the strict plain-Tab run failed at the retry button after the unrelated text input (`20261229T220125713Z-86931-y93xuh`). The operator trigger was confirmed visible before that Tab. This is a real focus-traversal observation in this host/browser configuration, not proof of its OS preference or of a full candidate failure.

A separately reported continuation preserved the native browser settings and tried Option+Tab when plain Tab skipped that button (returning focus to the unrelated input first). That route completed the isolated test: **1 pass, 41 assertions** (`20261229T220216094Z-95373-v75ovo`). It does not erase the strict plain-Tab failure. The harness defaults to its prior Chromium behavior; `SEMIO_FLOW_TEST_BROWSER_ENGINE=webkit` selects this optional observation and logs the fallback. No product source changed. These isolated desktop WebKit runs do not establish mobile, actual Safari settings, screen-reader behavior or full-candidate acceptance. Browser and server closed after each run.

Reproduce with `PLAYWRIGHT_BROWSERS_PATH=<repository>/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright SEMIO_FLOW_TEST_BROWSER_ENGINE=webkit repo tools exec --light bun -- test ./<ticket>/site/canvas-type-ahead.browser.test.ts`. Current modified harness SHA-256: `5bd8c5295e8e1a7c7aa7deab126f1c4cc2d009d8487e654915c4219258467a5e`.

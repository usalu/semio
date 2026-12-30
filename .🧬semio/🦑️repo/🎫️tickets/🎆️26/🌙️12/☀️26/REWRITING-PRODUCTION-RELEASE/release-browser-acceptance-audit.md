# Release browser acceptance audit

The release suite `✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts` defines 12 tests through `smoke`, which selects `test.skip` only when `REWRITING_RELEASE_URL` is absent or empty. There are no conditional skips inside those tests when the variable is set. Each browser context goes to that supplied URL. The suite does not establish that the URL serves the fresh candidate; acceptance must verify the candidate and server separately.

Ordinary editing, preview, history, document, navigation and language tests use the served application and real browser contexts without substituted preview responses. Three explicitly injected exceptional conditions are intentional: the packed-load test holds matching `.wasm.gz.<number>` requests and aborts them before retry; stylesheet recovery fulfills one stylesheet request with HTTP 500; the unsupported-JSPI test removes `WebAssembly.promising` in the page before navigation. The JavaScript-disabled test also configures a real browser context with JavaScript disabled. These cases are fault-injection tests, not evidence that the uninjected browser produced those failures.

The existing first test asserts initial exact visible `Finished after 1 step.`, `2 matches`, then `Finished after 0 steps.` after `getByRole(button, name: Apply to graph)` and after reload; it also checks `[data-ui-node-key="trinity-rewriting.after.status"]` has `aria-live=polite`. The scrub test verifies `Graph after rewriting` contains a changed node, scrubs to step zero with `Previous step`, asserts the changed node disappears and Apply is disabled, then restores it with `Next step` and checks Apply is enabled. These are existing real-page assertions, so no duplicate was added. Both engines use the same test body: Chromium by default, WebKit when `PLAYWRIGHT_RELEASE_ENGINE=webkit`. Engine support and actual generated preview results require execution against the verified compiled candidate, which was not available for this audit.

Discovery without a URL, run `20261227T070556700Z-72415-t10jgc`, reported 12 skipped, 0 passed and 0 failed; this is discovery, not acceptance. Use a leading `./` for the suite file: `REWRITING_RELEASE_URL=<verified-url> repo tools exec --light bun -- test ./✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts`. The earlier smoke-gap report’s command omitted `./` and is rejected by the current repo test operand guard. Run separately with Chromium and WebKit and retain the actual results and candidate identity.


## Cold preview and local browser preflight

The existing first release test now logs `coldPreviewReadyMs`, elapsed from navigation start until the exact visible `Finished after 1 step.` after the two-match assertion. Existing editor-ready, transfer, apply-to-saved and reload-to-restored-preview measurements and assertions are retained; there is no timing threshold. The 12 tests cover edit/apply, save and reload, mobile keyboard, cancelled download retry, undo/redo, graph and document transfer, independent document switching/history, scrub and match navigation, stylesheet recovery, and disabled/unsupported JavaScript. They do not prove every multiuser/offline case.

On the local host, a blank-page preflight (`20261227T081306269Z-53768-jz9l68`) launched stock Chrome 159.0.8154.113 and repository-cached Playwright WebKit 27.2; both reported `typeof WebAssembly.promising === function`. Stock Firefox 162.0.1 returned its version, and a separate headless launch with a fresh disposable profile emitted a WebDriver BiDi endpoint (`20261227T081330958Z-56368-ndi9eo`). The stock Firefox harness copies the app bundle on macOS; its isolated destination paths measured at most 222 characters (`20261227T081353567Z-58792-ld0cq4`). This launch check did not run that full copy-and-connect harness or any candidate site.

The default Bun environment had neither Playwright’s default Chromium executable nor its default WebKit executable installed. The repo-managed WebKit exists at `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright/webkit-2370/pw_run.sh`; using the absolute cache below is necessary for the Bun suite. Use a URL served only after verifying the exact candidate and its receipt:

```sh
REWRITING_RELEASE_URL=http://127.0.0.1:60842 PLAYWRIGHT_BROWSER_CHANNEL=chrome repo tools exec --light bun -- test ./✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts
REWRITING_RELEASE_URL=http://127.0.0.1:60842 PLAYWRIGHT_RELEASE_ENGINE=webkit PLAYWRIGHT_BROWSERS_PATH=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright repo tools exec --light bun -- test ./✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/REWRITING-PRODUCTION-RELEASE/🧪️firefox-release.ts VERIFIED_CANDIDATE_SITE_ROOT
```

No release URL was supplied to discovery run `20261227T081428643Z-63090-we5u8g`: it found 12 tests, all skipped, zero passed and zero failed. No candidate preview timing or browser acceptance is asserted.

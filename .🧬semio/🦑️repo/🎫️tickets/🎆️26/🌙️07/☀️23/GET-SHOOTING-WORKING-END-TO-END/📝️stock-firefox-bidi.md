# Stock Firefox BiDi fallback

The managed Playwright Firefox still fails during profile startup as documented in [Firefox launch diagnosis](📝️firefox-launch-diagnosis.md). The installed `/Applications/Firefox.app` 162.0.2 can instead start with a newly created ticket-local profile and an ephemeral loopback WebDriver BiDi listener. The client admits only Firefox's announced `127.0.0.1` listener, tears down its own browser and profile, and does not change global browser or OS settings.

The real blank loopback probe `20261227T111220290Z-72485-cxkpmr` established a secure context, WebGL2, BiDi navigation/evaluation, network and log subscriptions, and a valid PNG screenshot. The headless desktop viewport was 1366×683; WebGPU adapter availability was false. BiDi `setViewport` required privileged system access (`20261227T111137359Z-70792-nudg52`), so the smoke uses the normal viewport and does not request that privilege.

Once a fresh package exists, invoke from the workspace root:

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/run-firefox-bidi.py' '<package-directory>' --entry '<entry.html>' --asset-fallback '<catalog-assets-directory>'
```

Omit `--entry` for `index.html`, and omit `--asset-fallback` for a complete deployed package. This uses the existing loopback package server and checks HTTP success, secure same-origin desktop startup, File menu, Default Base Icon, visible canvas, a decoded nonempty preview, JavaScript errors, external requests, and a PNG screenshot saved under the ticket generated folder. It reports progress while waiting. This is a startup/preview smoke only: it does not claim picker, import, SVG, WebGPU or full Firefox release acceptance.

The listener admission fixture and independent Ajv/SQLite check passed 13 assertions (`20261227T111053856Z-69144-wk9e8r`). The Python runner's mocked browser launch and real loopback request passed (`20261227T111337206Z-75218-e28rlk`), and the probe/smoke/client TypeScript check passed (`20261227T111423844Z-76960-q90evf`). No Shooting page was opened during this work; real startup/preview acceptance remains pending.

The first old-Pages baseline exposed a harness locale mismatch: stock Firefox's fresh profile reported `navigator.language = "de"` (`20261227T114341107Z-86735-jl7y0q`), while the smoke expected English labels. The client now writes only `intl.accept_languages = en-US,en` and `intl.locale.requested = en-US` into its disposable profile, matching the existing Playwright acceptance locale; a focused test passed 14 assertions (`20261227T114423837Z-88746-wyelof`). A single authorized short old-Pages rerun passed (`20261227T114445067Z-89408-f5knmq`): English File menu and Default Base Icon, visible canvas, decoded 256×256 preview, same-origin HTTP 200 and PNG screenshot. Final TypeScript check passed `20261227T114505277Z-90088-tfd9mo`. This is evidence for the existing Pages artifact and harness only, not for the pending fresh build.

## Optional Forest import

The separate `run-firefox-bidi-import.py` selects the canonical 86,112-byte Forest through the normal File → Import 3D model picker, then checks the named asset and a visible, changed, decoded preview. It uses BiDi pointer actions, subscribes to `input.fileDialogOpened`, and passes that event's exact same-context, single-file element reference to `input.setFiles`; it does not replace the app's input, reading, or commands. The normal `run-firefox-bidi.py` remains startup-only. For the optional case, use the same arguments shown above with `run-firefox-bidi-import.py` instead.

The current app creates its file input detached, so normal DOM element lookup cannot find it. The [BiDi picker event](https://developer.mozilla.org/en-US/docs/Web/WebDriver/Reference/BiDi/Modules/input/fileDialogOpened) supplies its shared reference and [setFiles](https://developer.mozilla.org/en-US/docs/Web/WebDriver/Reference/BiDi/Modules/input/setFiles) accepts it. The installed Firefox 162.0.2 implementation exposes both commands; its node cache resolves the reference without testing attachment (`20261228T015616714Z-44445-m90riy`, `20261228T015623425Z-44695-nhuolr`, `20261228T015652895Z-47306-f3fua9`). This source inspection does not establish that the real picker, headless prompt handling, and app import complete successfully at runtime.

The language-neutral picker fixture and Ajv-backed routing/mock sequence passed seven assertions (`20261228T015931046Z-62824-xoejj5`); the existing runner check now verifies both optional and default routes with mocked launches (`20261228T015931037Z-62822-h4ys5c`); TypeScript passed (`20261228T015931045Z-62826-b7k060`). No browser or actual package was run for this extension. The fresh-release import result is pending, including the detached input's live BiDi behavior.

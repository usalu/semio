# Independent WGPU Host Feasibility

The WGPU server has a no-build `ServeScript.run` route, but its normal artifact input selection and configuration read ordinary live products and ordinary WGPU activation. The held products live under digest-scoped renderer and activation roots. `runWithPreparedCutV1` intentionally requires the actual received cut and issued control, and its held overlay execution root must match the server module. Its configuration obtains held fonts and renderer through scoped artifact capture and the held module/activation from that same cut. A ticket-only host passing a digest directly to `createPreparedWgpuConfigurationV1` would manufacture the very projection normally authorized by that received cut, rather than establish genuine cut custody.

Thus a direct independent host combining the two verified products is not established by existing public capabilities without bypassing the received-cut boundary or publishing new managed artifacts. The supported held launcher remains the valid path. The earlier WGPU browser baseline also observed that headless Chromium could remain blank while the desktop browser painted, so a headless failure would not independently establish a renderer regression. No server, Chromium or build was started.

## Explicit mixed integration host

A ticket-local test now invokes the ordinary WGPU ServeScript with a real issued process envelope and managed renderer/font artifact capture, listening on port 6161. It reads the live WGPU activation and ordinary renderer; it does not assert held-launch provenance. The headful Playwright smoke intercepts only the Raster module route and supplies the verified generation `74eb102e8bd9fd7a07a7d1e2` from the held `09574429cf4b` module directory, logging requested paths and bytes. A managed 1536 MB browser reservation is queued; no network or paint outcome is available yet.

The first ordinary server used an empty default composition and failed its graph; this was corrected to the live Raster composition and generated catalog. The corrected ordinary headful run reached shell ready and introspection but timed out after 120 seconds without either observed Raster document; no worker fault was recorded. The mixed headful run then requested the held receipt, descriptor, bridge, JavaScript and all three Wasm modules, including the 337,058,317-byte core. Its page/context closed before shell ready after roughly 170 seconds; no worker fault was captured and the cleanup needed cancellation. The closure cause is unknown. Neither run establishes paint or history behavior. The renderer and activation were ordinary live artifacts, not the held WGPU renderer or a held activation.


The eight observed substitutions below are SHA-256 hashes of the files read from the held Raster module directory after the run. The browser log recorded the same requested names and lengths; it did not independently hash response bytes. No other module route was substituted.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| 🧾️receipt.json | 632 | `1d0846be2119576a38a2b03fee3ebd8f605194072d875aa1ff78f8a3e79ad14b` |
| 🔣️.json | 239113 | `1e91d02d09b6c13e20a063f23526a9131d1e63f249f2365ac60b2f3e43a08b93` |
| 🌉️bridge.js | 59890 | `f4e7334ab417369366c4bd67d77968f58d006ddaa11724387329e2e9172c7dd0` |
| 🟨️.js | 8952 | `9291e19a6e67207dcb5644de7d04182fc719c704e2967c554444070525da1b8b` |
| semio_hub_raster_component.js | 808006 | `c877c1aaa66da9a3f960ae8bf355545476e23c95a14e9cc4224a5817a43808a7` |
| semio_hub_raster_component.core2.wasm | 1165 | `1ac663ba37c93afbda3dfc00ce7d7c4cde14196ffff5b6dc68b986b155dba6e1` |
| semio_hub_raster_component.core3.wasm | 524 | `265ddd7253724d8a7bdc66ca0ec92813a9d5b29f125ee4d954dcf14569c513cc` |
| semio_hub_raster_component.core.wasm | 337058317 | `5243a6426335fb4684a03a1d711e7561284635c2e389f597c906637cf3efc09c` |

The ticket-local 6161 host was stopped and its listener verified closed. The separate 6160 listener was also not accepting connections when checked; its process was not touched.

## Same-cut WGPU attempt

For cut `0f7873ce9f3799c44987688621f73582102bb1a64661cca2a8822d1dfc2eb5aa`, the test-only host computed the existing source-cut publication paths and requested normal managed artifact capture for the renderer and fonts. The renderer publication existed, but its canonical same-cut font publication `.cache/b/p/m/c/0f7873ce9f3799c44987688621f73582102bb1a64661cca2a8822d1dfc2eb5aa/infinite/prototype/fonts` did not exist. Artifact group capture refused ENOENT; the host never listened and the browser was not started. The font must first be published through its managed source-cut owner, or a separately verified already-published root supplied. No managed products were modified.

After the real managed font publication arrived, the ticket host captured the `0f7873ce…` renderer and font through normal artifact APIs and listened on port 6161. A 2048 MB headful browser fetched the same-cut Raster receipt, descriptor, bridge, JavaScript and all three Wasm modules (core 336,915,364 bytes). The live composition and activation/session remained mixed. Shell ready or error never appeared in 180 seconds; no worker fault was observed. Thus paint/history and full integration remain unverified. The ticket host was stopped and its port checked closed.

## Desktop IAB mixed same-cut observation

The root agent opened the ticket host in the desktop IAB. Its early test-only middleware served the same-cut Raster receipt, descriptor, bridge, JavaScript and all three Wasm modules; the renderer and fonts were captured from cut `0f7873ce9f3799c44987688621f73582102bb1a64661cca2a8822d1dfc2eb5aa` through managed artifact APIs, while composition and activation/session remained live. The desktop visibly painted the emblem in both Composite and Navigator. The real Example control switched both published document IDs to `emblem-study`. The Brush toggle stayed off and drags left the image key unchanged, so paint and history were not verified. A viewport change after initialization once produced `original-frame-failure`; reloading at a fixed desktop viewport recovered. The root agent closed the tab and restored the viewport. This observed desktop result is separate from the headful Playwright timeout above and is not a held-launch claim. The ticket-local host was stopped and port 6161 verified closed.

## Focused Composite Brush retest

The root agent opened the same mixed host at a fixed desktop viewport and observed visible Demo. Explicit selection and focus in Composite followed by one Brush click still left the accessibility checkbox Value at 0; no console error was observed. This is inconclusive for painting and does not verify paint or history. The tab was closed and the viewport restored. The ticket-local host was stopped and port 6161 verified closed.

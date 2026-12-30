# Packed WFC browser smoke

Set `candidate_pin` to the independently recorded 64-character SHA-256 of the specific publication receipt. The probe verifies and serves a private copy of that publication.

The dedicated-site probe serves an already published, packed WFC directory using the repository GitHub Pages stand-in. It checks all five authored links and examples in English and German at desktop and phone sizes, follows each, reloads it and opens its URL directly, and runs and finalizes Fill in each editor on desktop in both languages. Each final preview must paint multiple colors. The test requires real shell readiness, checks the embedded editor identity, and fails on page and resource failures.

Run from the repository root after producing a packed candidate or staging a verified release:

`SEMIO_LANGUAGE=en WFC_PACKED_RECEIPT_SHA256="$candidate_pin" repo tools exec --light bun -- "./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-packed-smoke.ts" <published-directory>`

The probe requires the dedicated site's publication manifest and a provisioned Chromium, Chrome, or WebKit. Chromium is the default. Pass `webkit` as the second argument to select WebKit. It prints each editor and viewport as it advances.

The runner resolves its imports and rejects a missing publication argument. The checkout contains only CNAME and README, so the real browser run and final Fill assertions still await the built site.

The probe also verifies every file's size and digest against the publication manifest and checks the localized 404 recovery page. The installed Playwright Chromium launches successfully (156.0.8078.4).

The separate [landing probe](wfc-landing-smoke.ts) passed through the Pages host in English and German at 390 px and 1280 px. It verifies all five illustrations and links, keyboard and touch navigation to the first editor page, and localized 404 recovery. It uses a minimal shell fixture and covers the real authored landing and recovery pages. The probe also ran axe with color contrast enabled and checked language switching and persistence after reload. All four scenarios passed. Run receipt: `20261226T151007181Z-1028-r0tzn0`.

WebKit also passed all four landing scenarios under run `20261226T151106038Z-4127-5277h3`. Playwright Firefox on this Mac failed to find its temporary profile before navigation under both Bun and Node, including when a ticket-owned temporary directory was used. Firefox page behavior has not been measured.

Both browsers also confirmed that opening an editor without JavaScript shows the instructional fallback and hides the loading status. With JavaScript enabled, the fixture shows the loading status. The latest WebKit run reported no page errors. Receipts: `20261226T153607204Z-90134-hkf9rb` and `20261226T153720372Z-94413-cmzu8i`.

The pinned promotion tests passed in `20261226T172846669Z-32653-i2q685`. The promotion command verifies the candidate receipt, rechecks its file digests during staging, and installs the tested generation without rebuilding.

## Publisher and acceptance review

The publisher retains older versioned assets in its receipt and checks the authored site budget against the new generation, while applying the host limit to the new plus retained files. The smoke previously compared the entire receipt against the site budget, which could reject a valid publication containing retained assets. It now excludes older declared release roots for the site-budget check while still verifying every listed file. The focused budget test passed in `20261226T215700648Z-63113-vo5e2l`. The present WFC declaration does not enable versioned assets, so this defect does not affect its current single-generation candidate.

The desktop fill checks use the same tool-run status and window identifiers as the WFC acceptance scenario. They do not run the full pause, resume, cancellation, authored-edit or persistence journey. Their screenshot color check establishes visible variation, not a semantic solution: chrome or overlays can contribute pixels. The run has not yet been exercised against a real packed artifact, including WebKit; panel opening, startup latency, cancellation errors during navigation, and WebKit rendering remain unverified and a failure needs inspection before being attributed to the product. Phone cases test landing, editor access, direct navigation and reload, but do not execute Fill.

## First-visit coverage

The packed browser probe now checks a fresh unsupported-language visit, verifies both authored languages are initially visible, selects German by keyboard and verifies persistence after reload. A separate fresh German context opens the Bitmap example URL directly and waits for the real shell. Every direct example route must respond 200. Navigation and readiness use the shared browser-case timeout. Bun parsed the runner (`20261227T011305565Z-96711-vmz4ew`). An independent jsdom run used the actual authored landing HTML and confirmed the two initial languages, German persistence and zero script errors (`20261227T011356882Z-97844-faoef2`). The direct real-shell test still requires the production candidate.

## Preview state witness

The packed browser smoke now takes a stable digest of the actual Bitmap, Grid2D and WFC2D canvas before Fill and requires a different stable digest after finalization. Grid3D and WFC3D must transition from an empty world projection to a populated projection whose solved count equals its total. All five retain the composited canvas color check so a projected state without painted content fails.

A WebKit fixture exercised the actual new helper code against a blank canvas, an independently PNG-decoded painted canvas, and empty, partial and solved world states in run `20261227T033342118Z-66972-vrlqnw`. That run later stalled when the local headless Chromium process first acquired the Canvas2D rendering context, even with its GPU disabled. It was interrupted after WebKit completed. The production package and full Chromium Fill journey remain untested.

The final WebKit helper fixture exited successfully (`20261227T034434992Z-84044-petm9b`). It also verified a navigation-independent timeout when a canvas read never settles so the test cannot hold the browser open indefinitely.

The packed smoke now exercises Fill and finalization on phone-width touch and desktop for every editor in both locales. A real WebKit harness fixture confirmed desktop activation and physical touch events through the exact shared Fill helper, including a changed painted preview (`20261227T040747573Z-48218-332agx`). This fixture verifies the probe. The corresponding WFC application journeys still need a production candidate.

Startup telemetry records elapsed shell time and Resource Timing transfer bytes seen by the page. Worker-only traffic is outside the window byte count.

The direct example route now has to display the localized label for the exact published example before Fill. The actual packed-smoke label table resolved all five authored examples in English and German (`20261227T041233944Z-82640-kg47l9`). The latest seven-file local acceptance regression selection passed 12 tests and 77 assertions covering step, pause/abort, graph History, Bitmap pin, dismissal, window activation and component receipts (`20261227T042200605Z-65914-ncqxxe`).

### Readiness and viewport checks

Elapsed time now ends at the readiness assertion, before the Resource Timing RPC. Each record marks whether the route opens the first editor in its browser context. Later editors can reuse shared resources, so their times and transfer counts measure navigation within the same context. The independent Chromium and WebKit worker transfer fixture and the bounded sampling lifetime are covered in [startup-transfer-probe.md](startup-transfer-probe.md). The packed runner also checks document-width overflow on every direct example before running Fill, allowing normal scrolling inside editor panels. Route and editor checks still await the actual built candidate.

### Full acceptance on the packed release

Run `SEMIO_LANGUAGE=en WFC_PACKED_RECEIPT_SHA256="$candidate_pin" repo tools exec --light bun -- "./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-packed-journey.ts" <published-directory>` after the packed smoke passes. Pass specific editor IDs after the directory to re-run only those variants. It serves the same static files and applies the framework's existing Chromium journey to the actual per-editor URL. The English and German suites exercise example switching, typed forms, undo/redo, solve controls (including cancellation), archive and reload evidence. Evidence is under `🗑️generated/pkg-journey`. Use the packed smoke alongside this journey for integrity, phone and WebKit checks.

The five scenario inputs passed independent Ajv validation and both-locale workflow expansion in `20261227T043908137Z-7385-ut1i4h`. The packed journey loaded through its argument guard in `20261227T043908137Z-7384-l7tm4o`. No browser result for the current package is available yet. The instrumentation and publication budget unit tests passed 3/3 in `20261227T043657828Z-4717-b927uy`.

The installed Playwright Chromium and WebKit can both read an exact authored pixel from Canvas 2D and exact green pixels from WebGL 2 and WebGL in a 390 by 844 touch context (`20261227T044327942Z-16213-qe293m`). This confirms the local headless paint backends for the upcoming probes. It does not measure WFC scene performance or mobile hardware.

Packed smoke verifies GitHub's 100 MiB per-file limit and 1 GB published Pages limit before browser startup. The total includes retained release assets and the publication receipt, while the application's separate 300 MB budget applies to the current release. [GitHub repository file limits](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github#file-size-limits), [GitHub Pages limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits).

The actual packed-smoke entrypoint and an independent SQLite calculation agreed on all three neutral GitHub size cases (`20261227T082135589Z-41050-8m2uyq`). Exactly 100 MiB progressed to route validation. A file one byte larger and a publication over 1 GB were both refused before opening a browser. These synthetically declared file sizes used only small receipt fixtures.

Packed smoke records elapsed time from the public Fill activation to a terminal status and from the finalized status to the checked painted preview. Preview time includes selecting its window and observing a stable image or solved world. These are interaction timings, separate from the cold-start probe.

Packed smoke, startup and axe resolve the repository-provisioned Playwright browser path before loading Playwright. The host can still supply its normal Playwright path override.


### Opt-in touch tablet

The existing default desktop 1280×800 and phone 390×844 matrix is preserved. `WFC_SMOKE_VIEWPORT=tablet` selects both 768×1024 portrait and 1024×768 landscape touch contexts; `tablet-portrait` and `tablet-landscape` select one. Tablet contexts provide touch while leaving Playwright mobile emulation off, and the shared example picker opens its mobile panel only when the picker is hidden. Touch navigation and Fill use actual `tap` calls. Browser reports identify each viewport. Firefox still omits unsupported `isMobile`.

For an exact new candidate, set the actual receipt hash and directory, then run:

```sh
SEMIO_LANGUAGE=en WFC_PACKED_RECEIPT_SHA256=<receipt-sha256> WFC_SMOKE_VIEWPORT=tablet repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-packed-smoke.ts' <candidate-directory> chromium
```

The tablet control used the then-current manifest and file checks. The portable viewport JSON and schema plus existing browser options passed two tests / 24 assertions with Ajv (`20261228T170532931Z-28721-z0nsw9`). A synthetic Chromium control passed both orientations with touch, the hidden-panel picker and panel cleanup (`20261228T170559602Z-30607-jsk6rs`). TypeScript syntax transpilation passed (`20261228T170628648Z-32917-kdo7zr`). These are harness controls, not actual WFC tablet acceptance; no WFC candidate or build was run. Actual tablet layout, touch controls, solved previews and both locales remain to be verified on a receipt-pinned candidate.

# Authored local site audit

`📜️audit-remodel-local-site.ts` consumes an explicit candidate, pinned `.semio-site.json` SHA-256, native core file, and report path. CLI:

```
repo tools exec --light bun -- <ticket>/📜️audit-remodel-local-site.ts <candidate> <receipt-sha256> <authenticated-native-core-file> <report>
```

The caller must separately authenticate and retain that native producer file. The auditor makes a streaming byte-length/SHA-256 comparison, and repeats it and the promotion-candidate validation after the scan; it does not prove producer provenance, Vite/source cohort, HTTP MIME, actual worker execution or browser success. No release marker is written. Keep the report outside the candidate so it does not change the pinned inventory.

The existing production `readSitePromotionCandidateV1` validates the receipt pin and each listed file. The auditor requires an exact regular-file roster, identifies the real local split or direct primary gzip core, checks each split chunk's content-addressed SHA/length and joined compressed SHA/length, and uses streaming Node zlib to compare the decoded bytes with the provided native core. It reports `candidateReceiptSha256`, `runtimeManifestSha256`, `core` (`path`, `format` = `gzip` or `split-gzip`, decoded `bytes`/`sha256`, `encodedBytes`), `bridge`, and `workers` (each with path, bytes, SHA-256). Duplicate identical content-addressed parts may appear more than once in order.

Test-first focused case initially failed for the missing auditor. `repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🧪️local-site-audit.test.ts'` now passes **1 test, 18 assertions**. It uses the actual local production packer with small split thresholds and independent Node zlib gzip, and covers unsplit and split, wrong pinned receipt or native core, unlisted file, changed part, re-pinned changed part at the old address, and re-pinned wrong encoded-core SHA. These are isolated fixtures, not a release candidate or browser test.

## Public worker capability export

The canonical hub-source schema module already defines `PLUGIN_MODULE_WORKER_CAPABILITY_V1` from `$defs.PluginModuleWorkerCapabilityV1.const`; the TypeScript package entry omitted its re-export while the OS registry capability imported that public name. Added the explicit re-export without duplicating the token. The actual ticket auditor test first failed on the missing export, then passed (1 test, 18 assertions). A separate direct public-entry check verified that the exported value equals the canonical JSON schema constant. No graph or production build was started.

## Actual Chromium route fixture

`🧪️site-route-browser.test.ts` packs the ticket synthetic gzip core through the production `packStaticSite`, serves each candidate through `servePagesV1`, and runs the actual `verifyAuthoredCoreRouteInPageV1` in Chrome using the existing playground Playwright configuration. Both unsplit and forced 11-byte split routes passed the installed route check, gzip stream decode, exact synthetic byte extent and SHA-256, HTTP MIME/encoding check, and expected split-part network observation. The governed run passed 1 test / 4 assertions in 4.59 s. An initial fixture run failed because it omitted the fallback 404 page requested for a favicon; the fixture now includes both and the rerun passed. The core is a synthetic byte vector, not a native producer or Remodel runtime; this is not a production candidate or full journey pass.

## Authored 404 browser fixture

The Chromium fixture now packs the actual `renderStartPageV1` with `notFound: true` and the live Remodel site JSON, then invokes the real `shell-not-found` journey step against a nested missing URL with `authoredManifest`. It checks the HTTP 404, sole root recovery link, live EN/DE alert switch, and reachable landing page for both synthetic direct and split candidates. The first governed run waited more than four minutes behind memory pressure and was cancelled before admission. A later governed retry was admitted and passed in Chrome: 1 test / 10 assertions, 5.56 s, with both nested requests returning 404 and the exact journey step validating the root link and distinct EN/DE alerts. This remains a synthetic packed-core fixture, not a production candidate or full Remodel journey.

## Synthetic split boot recovery

The actual production static-site packer and Pages server now also feed `runLocalRecoveryV1` in Chrome. The split fixture intercepts a real content-addressed part once with HTTP 500 in English, and separately corrupts one byte in German. For each, the helper verifies a real intercepted request, the localized boot failure alert and Retry button, navigation after Retry, and the loader disappearing. A tiny fixture-only module creates the expected `remodeling.media` marker after the real boot loader imports it; it does not represent Remodel or native readiness. The complete direct/split/404/recovery fixture passed 1 test / 16 assertions in 6.52 s after governed admission. No real candidate, production app, or native workflow was tested.

## Synthetic dedicated worker route

The production `packStaticSite` prepends its actual installed static routes to every bundled `.js`/`.mjs`, including the fixture dedicated module worker. The Chrome fixture clears the page context part caches, creates that worker, and has it fetch the same split gzip core through its own `__semioRoutes` and `fetch`, decompress it and return its exact byte count and SHA-256. A context network route observes at least one subsequent `/semio-parts/` request after the cache clear. The complete fixture passed 1 test / 18 assertions in 5.90 s through the governor, including prior recovery and 404 checks. This establishes the synthetic installed worker route only; it is not the actual Remodel worker, a native execution, or a release candidate proof.

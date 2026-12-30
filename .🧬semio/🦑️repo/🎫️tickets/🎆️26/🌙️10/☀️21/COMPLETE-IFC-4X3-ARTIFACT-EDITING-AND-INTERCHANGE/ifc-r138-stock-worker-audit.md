# R138 stock-browser worker audit and acceptance plan

Read-only source and receipt audit. No browser, package installation or source change was performed. The exact R138 manifest reported in ifc-edition-probe-v2-browser.md is b65ade48180d58baea10d6d062bde5e720635e6294231a679b82374e427a65ac, eight files, 6,338,923 bytes; verify the served bytes before any test.

## Actual contract and portability boundary

Every IFC open now invokes detectIfcEditionAsync on the original Blob before full UTF-8 decode (app.ts:1891–1907). edition.ts:206–229 constructs a same-origin URL to edition-worker.js with a version query and new Worker(url, {type: "module"}), then posts a request containing the Blob. This is a module worker receiving a structured-cloned Blob, not a worker constructed from a Blob URL. Its worker reads Blob.slice(...).arrayBuffer(), incrementally decodes with TextDecoder fatal/stream options, and returns typed progress and detection messages (edition.ts:180–199; edition-worker.ts:222–233). A browser must also support the used AbortSignal.throwIfAborted and the hosted content/security configuration must allow the module worker. The source establishes these dependencies; it does not establish that current Firefox or WebKit versions lack any of them.

This materially changes the minimum runtime path: module-worker creation, loading, message cloning or decoding failure now prevents even IFC4X3 opens. Constructor failure or worker error is not retried on the main thread. A non-abort failure additionally causes a complete fatal UTF-8 read before the error is surfaced (app.ts:1901–1905). Do not interpret that fallback read as a working worker fallback. The supported-browser policy or minimum versions are not established by this audit.

## Existing evidence

Progress is posted at most once per 75 ms for each of the byte-read and header-scan emitters (edition-worker.ts:43–48,224–227). The UI forwards current-operation updates and ignores superseded/aborted progress (app.ts:1559–1569). On AbortSignal, the client removes handlers, terminates its worker and rejects; success and failure also dispose the worker (edition.ts:212–228). The app only publishes a replacement after successful parsing and preparation (app.ts:1891–1931); cancellation is intended to keep the prior model.

The R138 real Chromium receipt documented in ifc-edition-probe-v2-browser.md exercised three long-header editions and genuine cancellation retaining IFC2X3, plus original-byte downloads. The neutral worker and JSDOM receipts stub the worker; they are not Firefox/WebKit thread evidence. The ticket stock Firefox R132 receipt predates R138. The recorded system WebKit R132 attempt was inconclusive in the host, not a WebKit product failure. This audit found no R138 stock Firefox or system WebKit success receipt.

## Exact Firefox acceptance plan — not yet implemented or run

Extend the existing ticket ifc-firefox-bidi-smoke.mjs with a separately named optional probe flag. Preserve all existing flag behavior and terminal release pins. Its existing snapshot function reads IFC_POC_TEST_DIR (default local Pages), verifies IFC_EXPECTED_MANIFEST_SHA256 against .ifc-poc.json and authenticates all eight assets before serving; the pinned R138 value is above. Its --check route validates the pin and binary without starting Firefox. Do not describe that preflight as the acceptance run.

The extension should consume explicit absolute paths to a baseline IFC and the independent long-header IFC under the ticket generated folder, and authenticate both with supplied SHA-256 values or a pinned fixture manifest. Use the existing 900,000-character legal-header/multibyte construction and independent WebIFC identity evidence from ifc-edition-probe-v1-browser.md; retain the exact bytes and record paths/hashes before admission. Reuse its isolated Firefox profile, loopback verified asset map, input.setFiles, event-correlated native download and post-run asset recheck. Keep the existing expected terminal manifest argument unchanged; do not silently substitute the current Pages digest.

1. Before input, attach a bounded DOM MutationObserver to the real status element and record actual localized detection progress, along with a monotonic event order. Load the baseline through input.setFiles and verify its selected identity and exact native export bytes.
2. Open the authenticated long-header IFC through input.setFiles. Require an actual edition-detect or edition-header status while opening and eventual correct edition; compare the entire native download with the source bytes. This exercises the shipped worker, structured clone and prefix decoding.
3. Return to baseline. Attach a fresh observer before replacement; on a newly observed detection-progress status, activate the real Cancel button. Require Cancel to occur while detection is still active, the cancelled status, retained baseline identity and byte-exact native baseline export. Observe the page through a bounded period for no late replacement.
4. Successfully open and export the same long-header fixture afterward to establish recovery. Log engine version, exact manifest, input hashes, observed phase and whether cancellation occurred during it.

If detection finishes before cancellation or no detection progress is observed, report the cancellation portion inconclusive, not passing. Adjust a legal fixture or use a deterministic release-gated test harness without replacing the real worker; a synthetic stub does not prove browser behavior. Do not require both progress messages: throttling and worker scheduling can legitimately skip an intermediate visible phase. The WK equivalent needs a separately validated host; the existing WK host does not prove Safari native chooser/download behavior. No launch occurs until the release owner grants admission.

## Source preimages

SHA-256 of current ordinary prototype source (receipt 20261228T162308524Z-81898-nokj15):
- edition.ts 4b5fa32633f33e2459ca7eec75b9906b5f4d7fa11ae82c2485705be3578b9343
- edition-worker.ts 4a9340d07f973651a5494042829b4065f98ac2202217c65d8940e5881e9f4ac1
- app.ts d3a6993b94d4c271fb26c39ce039557afbcfb092adce779c9da0edd70988b56f
- build.ts f42423b68a94316575812e6b45151b621e08a2fdcbdf18f033c6574e5ce9e996

## Optional Firefox implementation

The ticket-only official harness now accepts --header-probe and dynamically imports ifc-firefox-header-probe.mjs. Supply IFC_HEADER_PROBE_INPUT as an absolute, independently authenticated long-header IFC and IFC_HEADER_PROBE_SHA256 as its exact SHA-256; also set IFC_EXPECTED_MANIFEST_SHA256 to the desired exact release pin and IFC_POC_TEST_DIR when serving a pinned checkout. The baseline is the existing official opening fixture, authenticated before and after the main flow. The probe refuses identical fixture hashes, correlates native downloads, checks full bytes, records actual detection statuses, clicks enabled Cancel from the observation callback, checks Cancelled plus retained baseline export, then opens and exports the long fixture again. Missing observed status or missed cancel is reported as inconclusive rather than a pass. A detected status followed by consumed cancellation does not prove that the worker had not already entered its parser; the status is the observed boundary.

The small observer test passed 20261228T163151399Z-95515-f6fl7p; syntax preflight passed 20261228T163157279Z-95651-ol175d and 20261228T163157277Z-95652-uwjq3u. No actual browser launch was performed. These results do not prove browser behavior, complete fixture conformance, or Firefox support.

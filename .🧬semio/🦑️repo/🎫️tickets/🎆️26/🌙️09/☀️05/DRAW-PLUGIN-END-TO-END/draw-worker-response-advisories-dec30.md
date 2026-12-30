# Foreground asset delivery and worker advisories

The Draw service worker returns a verified foreground asset independently of cache-miss and stale-release notices. A browser stall in enumerating tabs previously held the response even after the bytes were ready. The same wait could delay a verified fetch failure and its recovery path. The current worker supplies the response through `respondWith` and registers separate event work through `waitUntil` so cache notices and update checks can finish after the response. Advisory tab discovery has a bounded wait, which also lets startup installation continue if the browser never supplies its tab list. Tab save acknowledgements still control whether a waiting update may activate. [Fetch response API](https://developer.mozilla.org/en-US/docs/Web/API/FetchEvent/respondWith) · [Worker event lifetime API](https://developer.mozilla.org/en-US/docs/Web/API/ExtendableEvent/waitUntil)

## Verification

- Three new focused cases failed in `20261230T032748367Z-5536-4b32uu` under stalled tab discovery. Current tests verify success and stale asset responses settle while discovery remains held, deferred notices still arrive after release, and installation completes when optional discovery never answers.
- The full startup and worker suites passed 140/140 in `20261230T033024243Z-490-ah1e03`.
- The controlled staging fixture verified source and startup receipts, promotion and installed bytes. Its packaged worker also handled a transient core 503 as a cache miss, repaired the fallback page and reported offline ready again in `20261230T033010835Z-92235-v99iia`. The current probe flagged the installed older preview's 503 behavior as stale in `20261230T032950194Z-79392-kiyuw8`. The fixture does not establish hardware or browser timing.
- The offline-module probe now rejects missing or incorrect cached and fetched JavaScript, and verifies import success. Eight scenarios passed an independent Ajv validation. [Offline module verification](draw-offline-module-oracle-dec30.md)
- Portable import withdraws Cancel at the non-abortable shell handoff and reports later failures. The mounted library suites passed 92/92. [Portable import verification](draw-portable-import-handoff-dec30.md)
- An opt-in version-pinned browser journey now measures low- and high-pressure brush widths on the same canvas. The pixel-oracle and missing-pin checks passed in controlled tests. Actual browser output and physical tablet input remain unverified. [Pen pressure acceptance](draw-pen-pressure-acceptance-dec30.md)

The exact native build, frontend build and Chromium sessions remained live in host admission at 03:30 UTC, with −1295 MB of admission headroom. The fixture promotion did not target the Pages folder.

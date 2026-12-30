# Portable archive page-read cancellation

The local-first Import Document path in `ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` opens the picked archive via `openPortableArchiveBlobV1`. Its paged Blob source awaited `slice(...).arrayBuffer()` before checking the task signal. When a Blob page read stalled, cancelling the task could not settle the import until that read completed.

Live `📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts` now races each owned page read with its signal, removes the abort listener on every outcome, preserves the abort reason, and checks again before exposing bytes. A cancellation before the scheduled read does not start `Blob.slice`. A later completion or rejection remains consumed by the race and cannot publish an archive. Browser Blob's underlying `arrayBuffer()` has no abort API, so the browser may finish that individual read in the background; the import task no longer waits for it.

The neutral `🌐️browser/🧪️tests/cancellation.json` supplies the held-page case. The real archive-opening test observed a timeout instead of cancellation before the change (20261228T143323320Z-96435-c0yf3g). Final browser-adapter suite passed 5 tests / 15 assertions (20261228T143424703Z-98290-lnflgp), including a delayed page with late rejection, listener removal on both paths, pre-start cancellation, exact byte range with Noble SHA-256, canonical archive round trip and a 367,772-byte content-tree round trip. This is a lightweight source-level test; no actual browser was launched.

No frozen B/Pages files, actor runtime, archive receipts, admission accounting or static reader were edited.

The frozen mirror preserves its existing archive stage and restore contracts. A follow-up showed that an explicit null abort reason was being replaced with a DOMException (`20261228T143530167Z-692-rvy1na`). Both adapters now preserve the signal reason verbatim. The complete adapter suites passed 6 tests / 16 assertions each in live `20261228T143553481Z-1524-3701q5` and frozen `20261228T143553443Z-1525-zx1kf8`.

Combined adjacent archive byte receipts, portable round trips, content custody and member-reference tests passed 19 live cases / 106 assertions (`20261228T143750675Z-5304-pj8seh`) and 10 frozen cases / 45 assertions (`20261228T143750676Z-5303-w8k7g7`). The newer member-reference module and two custody cases are live-only.

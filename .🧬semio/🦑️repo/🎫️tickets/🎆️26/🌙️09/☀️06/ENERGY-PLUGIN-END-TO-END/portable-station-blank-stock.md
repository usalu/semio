# Portable station blank-run stock

The React and WGPU paths use canvas/renderer-work/stock.json through rendererOriginalWorkStock. One actor tenure has 2^31 each for retained items/copy/capacity/release, 2^40 fuel and depth 1024. The aggregate kernel pool has 2^52 on those axes. OriginalStockSuccession requests replacement below 7/8 of its current tenure; the native actor allows succession between steps of a running job while output/input are unheld. This is a source trace, not a measured browser receipt.

Before this change an accepted 8 MiB file consisting of Denver (1,611,228 bytes, 8760 hourly records) plus 6,777,380 LF bytes made the scanner execute at least 6,777,380 blank-row parse steps. Each quoted at least 435 copied bytes even under conservative 32-bit type-size lower bounds, or at least 2,948,160,300 copied bytes, exceeding one 2^31-byte tenure; it also required at least 13,554,760 retained-item receipts. Succession may fund it, but actual turnover and time were not tested.

The mounted scanner now consumes contiguous LF and CRLF blank sequences directly from a bounded borrowed page, charges scan work and cursor metadata, and increments row/byte progress. It does not consume an incomplete CRLF or whitespace-only line, which continue through the existing line parser. The per-step fuel and copy grants still bound every turn, and cancellation remains between steps. This reduces receipt counts without relaxing input validation or changing summary semantics.

The neutral fixture includes LF, CRLF, incomplete and split sequences; Python's independent regex oracle passed all eight cases and checked an exact 8 MiB two-record fixture (20270101T084646825Z-45526-m308eg). Ajv validation and Rust grammar passed (20270101T084646796Z-45527-ky7s6d). Projected native laws exercise completion under 30,000 individual steps for this specific 8 MiB fixture and cancellation after 256 KiB. They have not been compiled or run. Actual 8760-record copy/work receipts, adversarial page fragmentation, 8 MiB source turnover, browser acceptance and release bundle execution remain unverified. No native session was started.

- 🌧️station-scan.rs: 3191912ad19d36c85d015884c9802ac5f8a96430aa1e7e23c51f49a12ccd7446
- 🌧️station-scan-test.rs: 19779b09fc7603ca5fb03e96aeff8f46d8721bf7e383572848a280483e6a3a3c
- 🌧️station-blank.json: 80cde991e0d5b9bd62eb911f8f4d7b7d58462178783301051f06ca206a1a263b
- 🌧️station-blank.schema.json: 2baa4ca634d2029d3456b4f4a510ee4061c424bfc6d338d200e5b2766b9eb324

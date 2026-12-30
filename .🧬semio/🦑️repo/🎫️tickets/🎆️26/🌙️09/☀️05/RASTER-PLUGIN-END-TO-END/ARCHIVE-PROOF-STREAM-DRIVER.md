# Ticket-owned archive proof stream driver

The typed port and driver are in site/archive-proof-stream.ts; focused tests are in site/archive-proof-stream.test.ts. The driver snapshots exact Uint8Array extents, sends ordered contiguous bounded slices, validates the retained identity and generation on every response, validates bounded sorted unique output across pages, and returns proof only after successful acknowledgement. Abort or failure requests cancellation, polls terminal and acknowledges; a cleanup failure is surfaced alongside the original error. Polling has a finite bound.

Neutral ready vectors are compared with an independent SQLite selection oracle. The tests additionally exercise sliced backing arrays, split frames, multi-page results, stale generation, malformed and oversized indices, cancellation after append and during pending poll, failed acknowledgement and an asynchronously blocked acknowledgement. The native semantic owner and real transport remain unimplemented; these tests establish host-driver behavior only and do not prove archive semantics.

Test-first red: receipt 20261229T121928161Z-864-cwbmef (driver absent). Final focused Bun green: 20261229T122038542Z-2382-zb76d1, 8 tests and 29 assertions. No native build, browser, download, shared product edit, protocol tag or pin change.

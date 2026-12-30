# Exact conditional browser document commit

The IndexedDB document owner now exposes a bounded compare-and-commit primitive. In one strict transaction it compares the complete prior head and exact archive bytes, rejects stale or newer-format data, and writes the new head and archive together. The call copies inputs before awaiting, accepts an AbortSignal, and limits both copies to 1 MiB using the schema policy. This is data-level concurrency protection; callers still must supply authenticated writer, source, root-roster and staged-holder custody before it can be used in a durable Checks protocol. No scoped page or candidate handoff is connected here.

Neutral cases and the SQLite oracle, concurrent writers, quota, cancellation, input mutation and head schema pass `20261228T103859978Z-84801-pp0t8l`. Real Chromium IndexedDB verifies stale bytes, concurrent writers, pre-cancellation and cancellation after the readwrite transaction opens (`20261228T103816436Z-70698-o0sgr1`). Existing browser folder protections pass 13/13 in `20261228T103915863Z-90662-9oorly`.

This primitive does not create durable page holders, commit a root roster, perform cross-database recovery, mount reopen reads, or prove that Checks survives actor retirement. The remaining boundary is in checks-browser-durable-custody.md.

The schema's integer bounds were aligned with JavaScript safe integers; the settled schema and tests pass `20261228T103949840Z-1773-d195ti`.

# Paged natural Open progress

`streamNaturalSourceV1` reports `(0, extent + 1)`, then bytes acknowledged after each page. After the last page it remains at `(extent, extent + 1)` while `complete` is pending; only an accepted completion reports `(extent + 1, extent + 1)`. The acknowledgement exposes phase, result and page index but no decode or publication work counter. The browser Task Manager transfer callback displays completed/total, so the receiver’s internal post-transfer progress is not exposed through this acknowledgement seam.

The sender uses 300,000 ms for page/control acknowledgement and 1,800,000 ms for complete. It extends the deadline by time spent in `yieldTurn`, so these are not simple wall-clock deadlines. Cancellation sends cancel after a loan is issued. Static reading only; no runtime validation.

The React sender now publishes an explicit indeterminate stage after all pages are acknowledged. The Task Manager says “Preparing document…” or “Dokument wird vorbereitet…” and retains Cancel. It publishes the final count only after the accepted complete acknowledgment. Four shared transfer vectors failed before the change and passed afterward, with the independent SQLite page oracle still agreeing. Both source suites passed 60/60 in `20261227T004119564Z-47773-e8rxvp`. No receiver work counter was added to the WIT acknowledgment.

# Draw raster retry and browser dependency recovery

Draw now retains a retry edge when a current Canvas requests uncovered detail and all mounted scene shells are occupied. The edge becomes runnable only when a free shell exists, then the live maintenance callback consumes it and asks the reactor to prepare again against the latest panes. Capacity waits create no runnable retry while the pool stays full. Clearing demand, admitting a newer revision, or closing the instance discards the old edge. A newer revision can reuse its own unstarted reservation.

The [framework route](draw-mounted-retry-route-dec30.md) and [scheduling audit](draw-detail-completion-repoll-dec30.md) record the live maintenance callback and its existing pending-effects signal. Draw publishes retry readiness to the framework's deferred maintenance scan, including when another live instance frees the slot.

## Verification

- The shared fixture validated six retry cases and seven assertions with SQLite in `20261230T083453598Z-85066-49kvd0`.
- Mounted native tests drive a published baseline, exhaust the pool, expose an empty shell, consume exactly one retry and advance the actual refinement. They also cover cancellation, closing and supersession. The editor and mounted Rust files parsed in `20261230T083453593Z-85067-qyeya2`. Native retry and selection tests were submitted together under `20261230T083508803Z-8700-jp0l2l` and remain pending.
- The [shared analytic section dispatcher](draw-analytic-section-import-dec30.md) restores the direct import with the existing cylinder and cone implementations. Focused geometry suites passed 16 tests and 2,946 assertions in `20261230T083337225Z-55637-2ea0qm`.
- The [mixed-tier renderer regression](draw-mixed-tier-browser-custody-dec30.md) subsequently passed with the real shared imports, one test and 12 assertions in `20261230T083344921Z-69590-msr16v`.
- Native and frontend release producers and pinned staging, browser and promotion watchers remain live. A new Pages candidate has not been installed.

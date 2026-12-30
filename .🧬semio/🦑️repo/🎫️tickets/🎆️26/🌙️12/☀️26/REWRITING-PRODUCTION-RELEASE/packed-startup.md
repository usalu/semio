# Packed startup cancellation and cache latency

The packed loader now registers its scoped cancellation listener before consulting the shared manifest. Cancelling one caller interrupts its wait without aborting the shared manifest request or invalidating its cache. A loader that never finds a packed entry does not publish a progress notice.

Cache opening, matching, and reading use the schema-owned 100 ms optional-read deadline (or the shorter stall policy), and cancellation interrupts those waits. Verified network parts remain authoritative. Cache writes and obsolete-cache pruning are detached from verified delivery and the Web Locks callback; concurrent outstanding writes are bounded by the configured parallel part count, and only one prune can be pending per loader. A stalled write can retain at most that bounded number of parts until the browser settles it. Streaming and collected compilation waits are interruptible even if the engine does not settle immediately; underlying browser operations may continue after cancellation.

The production loader is constructed once in the shard worker and lives for the worker realm; no production call to its close method was found, so close ownership was left unchanged.

The language-neutral JSON fixture describes the stalled stages. The dedicated packed suite uses the platform WebAssembly compiler and instance result as an independent oracle, alongside existing gzip, SHA-256, schema, integrity, cache and retry checks. The new manifest test failed before the change, then all 19 tests passed using the registered Bun runner. The repository typecheck was requested but waited for host capacity.

The generated native shard worker previously probed the browser packed manifest even when a native static route already owned the exact core. The worker now asks the installed route for that exact same-origin split file first. Unlisted same-origin cores and foreign cores still follow the ordinary packed probe. The generated-worker route, worker publication and native pack suites passed all 18 cases in `20261227T012702690Z-34832-gq8p9z` (89 assertions).

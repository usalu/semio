# Cancellable Go Overlay Observation

The ordinary managed Go tests and builds now use the same canonical scanner in bounded batches. Each checkpoint gives the event loop time to deliver cancellation, checks the issued lease deadline, and publishes progress for a long observation. No overlay file is allocated before the build plan settles. Go builds select only production overlays, while a test suite still includes its own tests.

The cancellation regression reproduced the synchronous planner returning before cancellation `20261216T125548494Z-22804-ujhina`. The current suite passed 15 tests and 161 assertions `20261216T130134597Z-30504-pli2yi`. It covered ordinary completion, cancellation and deadline, module replacements, suite and member parity, and a compiler-boundary custody test. The member test now exercises its ordinary entrypoint. The tooling lease test mounts the real planner and tooling functions.

On the ordinary launcher module, 25 alternating pairs gave identical package lists and 28 overlay rows `20261216T130209047Z-31182-syp9gf`. Median time was 16.50 ms for the held q7 scanner and 16.04 ms for the live cancellable scanner. The respective p95 values were 20.33 and 19.39 ms. This isolates planning. These changes are newer than q7.

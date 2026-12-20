# Process Artifact Digest Progress

The generic executable artifact digest emitted a progress row at every 4 MiB continuation. The live stock SDK run `.cache/f/runs/20261220T040446247Z-47570-dw02kl` showed approximately 280 rows in under a second across two launches.

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts` now emits at the first continuation and at most once per 1,000 ms thereafter, while preserving all 4 MiB yields and cancellation checks. The JSON fixture and `digest-progress.test.ts` exercise the actual digest implementation with modeled elapsed times, compare all read bytes to a Node SHA-256 digest, and check cancellation at the second continuation. The progress test failed before the change with unwanted 999 ms and 1,999 ms emissions; afterward both tests passed (8 assertions) using pinned Bun. No native build was started.

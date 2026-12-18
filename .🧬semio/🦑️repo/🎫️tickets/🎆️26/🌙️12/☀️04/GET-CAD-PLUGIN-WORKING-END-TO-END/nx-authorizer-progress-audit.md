# Nx authorizer progress audit

The authorizer snapshot plugin at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️snapshot/🟦️.ts:51` awaits a per-file `nx-authorizers:` progress publication for every esbuild file load. This is the repeated progress source in run 20261217T070413104Z-58154-ictefq. Each load also checks the resource lease before publication and after yielding continuation.

The existing tested precedent is `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts:57`: `cargoProvenanceProgressSinkV1` admits the first event and one per 1000 ms, also honoring its own recheck phase boundaries. Its adjacent tests at `🧪️tests/🟦️.ts:234` compare a neutral fixture with lodash throttle and check cancellation. This sink is synchronous and Cargo-specific; a shared neutral interval admission primitive with awaited asynchronous publishing is the clean reusable seam. Keep each file's lease checks and continuation yield, propagate publication errors, and do not throttle diagnostics or faults. Test first-event and bounded cadence, concurrent load behavior, propagated publication failure, cancellation during suppressed progress, and unchanged missing-file faults.

This was a bounded source-only audit. No build, source edit, or process control was performed.

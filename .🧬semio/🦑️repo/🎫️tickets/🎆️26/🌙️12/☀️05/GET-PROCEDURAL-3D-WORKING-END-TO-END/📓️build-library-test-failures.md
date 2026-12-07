# Build library test failures

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`. All four files pass after the changes below.

1. `🧭️invocation/🗓️schedule/🧪️tests/🎟️explicit-memory/🟦️.test.ts`: `scheduledInvocationEstimateV1` had no unit-sized floors. Added `unitCapacityFloorV1` in `🧭️invocation/🗓️schedule/🟦️.ts` (max of `unitGrantMegabytesV1` and `--memory`, as `🧭️run/🦀️.rs` does); limit is max(floor, learned forecast). No Rust change needed.
2. `🌡️host-capacity/🧹️disk-recovery/🧪️tests/🗑️staging/🟦️.ts`: the leaked-staging collector walked every temp entry. Now passes `candidate` (`selectTemporaryV1` on the entry) to `applyBoundV1` in `🔌️real/🟦️.ts`.
3. `🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts`: `reclaimImageIfQuiescentV1` moved to `♻️reset/🧰️maintenance/🟦️.ts`; test loaded the old file and stubbed `callerRepositoryRootV1`. Loader path and ports updated (`callerOriginalRootV1`, `requireNativeStorageRootCapabilityV1`).
4. `🌡️host-capacity/🧪️tests/🦀️cargo-scaling/🟦️.ts`: the two queued-fleet cases used `hostAvailableMegabytes: 2748` in `🧫️fixtures/🔣️.json`. The cargo orchestration reservation is now 1024 MB (`fleetControlMegabytes`), which does not fit above the 2048 MB floor at 2748 MB, so the fleet grant never admitted and the run timed out. Fixture raised to 3800 (equal to `fleetAvailableMegabytes`). Also injected `warden: () => "calm"` into the test's offload admission so it no longer reads the real host warden state.

Notes: no `--offload` flag exists on `repo typecheck`; the check runs on a fleet worker by default and `--local` forces local.

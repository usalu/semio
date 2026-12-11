# Admission Idle Queue

## Evidence

`🗑️generated/cutp-1.log`: 88 `although nothing runs` stalls (the `idle` wait text), 5,515 s of waiting in the log at the time of reading (the build total reported was 84 stalls, 6,857 s). Every one is followed by `asking the host to grow the grant by N MB` and `the memory grant grew ... after 0 s`. The wait was 30-40 s each time. Example: `semio_plugin_tool_run` needs 718 MB, budget 617 MB, grant 1652 MB, so the driver holds 1035 MB, and 718 + 1035 = 1753 MB is 101 MB above the grant. Across 269 growth asks the mean ask is 123 MB. Grants of 1634 MB occur 146 times. The needs seen are about 1755 MB at the median and 1891 MB at the 90th percentile.

## Root cause

All in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (TypeScript broker).

1. `rescueStalled` asks for the growth when the queue head fits the grant but not grant minus the driver's own memory (`nonCompiler()`). It returned at once while `now() - first.requestMs < waits.progressMilliseconds` (30 s), even with nothing running. The age gate is right while units run (they may free memory) and pure idle time with an empty broker. It was also only called from the 10 s timer.
2. The rescue growth used `ADMISSION_POLICY_V1.growth.overheadWaitMilliseconds`, ignoring the `growthPolicy` option of the broker.
3. A growth asked only for the exact missing difference, so the next unit missed the grant by a few dozen MB again: one growth per unit (269 asks). The grant is systematically too small by the driver's memory plus the units' estimates.

## Fix

- `rescueStalled` runs at the end of every `schedule()`; with nothing running the head asks at once (no age gate). The age gate stays only while units run. A rescue that did not grow is retried at most once per `progressMilliseconds`, so refusals do not spin.
- The rescue uses `growthPolicy.overheadWaitMilliseconds`.
- Growth is sized from observed estimates: new pure `observedGrantMegabytesV1` (`🏔️ceiling/🟦️.ts`, exported from the admission module) = driver memory + nearest-rank quantile of the estimates of the last units. `growParent` asks for that whole figure when the host has the room for it (`decideGrantGrowthV1` returns `grow` for it), else for the exact need as before. Policy in the schema `Policy.growth`: `observedQuantileBasisPoints: 9000`, `observedWindow: 64`.
- The initial grant itself comes from the host-capacity plan (unchanged); the sizing from observed estimates is done at growth time, which is when the broker first knows its units.
- Rust twin: `🛤️native/🛰️broker/🦀️.rs` has no driver overhead (`non_compiler_bytes` is 0) and no rescue or fixed-wait stall, so the idle stall cannot occur there and nothing changed.

## Tests

In `🧪️tests/⏳️waits/`:
- `observed-grant.json` plus `observed-oracle.py` (a counting algorithm, independent of the rank arithmetic) compared with `observedGrantMegabytesV1`.
- Broker: a unit with nothing running asks for growth at once although `progressMilliseconds` is 600 s.
- Broker: one growth ask equals the observed grant minus the grant, instead of two asks.

`repo test-file`: waits 13/13, overhead-livelock 3/3, deadlines, watchdog, artifact, available broker, sibling, cold-class, cold-external, job-slots broker-growth pass. `🧪️tests/🟦️.ts` is skipped on this machine (condition `cargo-orchestration-headroom`). Two failures were not caused by this change: `📈️growth` "partly paid native growth" (the test expects partial-payment handling the broker does not have) and `🪆️parent` "live parent reservation" (environment). `repo typecheck` reports 3 errors, all in other files (`🚛️beyond-host`, `🪜️incremental-growth`); none in touched files.

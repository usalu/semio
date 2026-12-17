# Fleet-first offload placement

## Problem
An ~80 min GIS build compiled all 805+ crates locally on a pressured 16 GB Mac while 6 workers x 10 slots idled: `SEMIO_OFFLOAD=distribute` offloads only a unit that would queue locally or exceed its grant.

## Design
- Schema first: `policy.fleetFirst` in `🚀️offload/🧬️schema/🔣️.json` (env `SEMIO_OFFLOAD_FLEET_FIRST=off` switches it off; `minimumIdleSlots` 1; `pressureLevels` warn/critical; `spareMegabytes` 4096; `peakMarginBasisPoints` 15000; `largeBuildUnits` 64; `buildIdleMilliseconds` 600000; `shipBytesPerSecond` 20 MB/s).
- Pure `fleetFirstPlacementV1` (`🚀️offload/🥇️fleet-first/🟦️.ts`), in order: no worker idle slot -> local `no-headroom`; trigger = pressure in levels, else spare < max(4096, peak x 1.5), else build units >= 64, none -> local `calm`; cost known and < round-trip overhead + ceil(inputBytes/shipRate) -> local `cheap`; else remote `fleet-first` on the worker with the largest idle fraction (ties: more idle slots, then origin). Unknown cost goes remote (it is measured).
- Gate: `offloadGateV1` has optional signal `fleetFirst`, asked after pin/fleet-required/expensive and before the local slot; true gives `{offload:true,queue:false,reason:"fleet-first"}` (not queued: headroom was advertised, so no idle machine falls back to local). Reason is logged by the existing `[unit-cache] offload-decision` line with `detail` `<trigger>:<worker>`.
- Wiring (`unit-cache/📜️script.ts`): `fleetFirstUnitV1` gathers build unit count (`noteBuildUnitV1`, append-only counter file in the cache root, reset after 10 min idle), memory (`localMemoryV1`, memoized sample), scheduler workers (`fleetWorkersV1`, others, not draining), recorded cost/overhead.
- Hook plumbing (native `repo cargo` hook) untouched.

## Files
- `🚀️offload/🧬️schema/🔣️.json`, `🚀️offload/🥇️fleet-first/🟦️.ts` (new), `🚀️offload/🟦️.ts` (exports), `🚀️offload/🚦️admission/🟦️.ts` (gate)
- `unit-cache/📜️script.ts` (signal + detail)
- Tests: `🧪️tests/🥇️fleet-first/{🔣️.json,🟦️.ts,🐍️.py}` (22 vectors + ~1000 generated combos vs Python oracle; counter; switch), `🧪️tests/🚪️gate/{🔣️.json,🟦️.ts,🐍️.py}` (5 vectors, exhaustive test gains the fleetFirst dimension), `🏁️placement/🧪️tests/offload-decision.json` (+1 line).

## Results (`repo test-file`)
| suite | before | after |
| --- | --- | --- |
| fleet-first | n/a | 4 pass |
| gate | 6 pass | 6 pass |
| placement | 2 pass | 2 pass |
| refused-unit | 12 pass | 12 pass |
| failure-event | 1 pass | 1 pass |
| offload `🧪️tests/🟦️.ts` | 42 pass, 1 fail | 42 pass, same 1 fail (host-probe critical pressure test, untouched) |

## Not proven / limits
- No cargo or build run; script.ts wiring is typechecked only by the tests importing it indirectly (not by a build). The first run shows `offload-decision ... "reason":"fleet-first"`. A sealed `repo rustc` wrapper needs rebuilding to pick this up.
- `inputBytes` is not known at gate time, so shipping cost is in the model/vectors but wired as unknown (0).
- Worker platform compatibility is not pre-filtered; an incompatible pick falls back locally through the existing `no-compatible-worker` path. The worker named in the log is the balanced preference; the scheduler still assigns the action.

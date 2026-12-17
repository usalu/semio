# Capacity Tuning for 16 GB / 256 GB Mac Mini M4 Workers

## Changes (before -> after)

| Area | Key | Before | After | Rationale |
|---|---|---|---|---|
| Warden tick | `dutyTightBasisPoints` | 2500 | 800 | Tight ticks (guarded host) cost 120 ms p95 at a 500 ms beat = 22-25% of a core. Wait is `cost*(10000-duty)/duty`: now about 1.4 s at 120 ms, about 8% of a core worst case. |
| Warden tick | `dutyCalmBasisPoints` | 500 | 300 | Calm ticks stretch to about 3.9 s at 120 ms, about 3% of a core. |
| Warden tick | `calmMilliseconds` / `tightMilliseconds` | 2000 / 500 | 3000 / 1000 | Base beats; the full `ps -A -ww` table dominates cost, so fewer reads per minute. Swap guard needs 10 s sustained (`swapSustainedSeconds`), unaffected. |
| Warden tick | `paceMaximumMilliseconds` | 5000 | 8000 | Cap must exceed the stretched calm wait; a slow tick is still never silent. |
| Warden swap read | `Swap.intervalMilliseconds` | 2000 | 4000 | Each read spawns `sysctl`/`df`; swap numbers move slowly. |
| Remote capability | `graph` `memoryMegabytes` (catalog, runtime copy) | 12288 | 6144 | A 12 GiB minimum is unsatisfiable next to a 4 GiB floor and the interactive reserve on 16 GB, so every graph op was declined or offloaded to g1-server only. Local class ceiling for `graph` is already 4096. |
| Remote capability | `cargo` (check) `memoryMegabytes` | 8192 | 6144 | Same; two heavy jobs no longer fit at once, one does, the rest queue instead of swapping. |
| Worker concurrency | `workers.localJobs.maximum` | 8 | 4 | 8 persistent workers at 512 MB plus tools starve a 16 GB host; 4 on 10 cores keeps CPU use high without swap. |
| Machine disk budget | `hostFreeFloorBytes` / `Percent` | 15 GiB / 6% | 24 GiB / 10% | Hard free floor on a 228 GiB volume rises from 13.7 to 22.8 GiB. |
| Machine disk budget | `hostReserveBytes` / `Percent` | 24 GiB / 10% | 48 GiB / 18% | GC starts while 41 GiB are still free: a worker keeps at least 40 GiB free. |
| Machine disk budget | `hostSharePercent` | 60 | 50 | All caches together at most 114 GiB of 228 GiB (was 137). |
| Image shards | `imageBudget.basisPoints` | 4500 | 3500 | Images of all shards at most 35% of the volume (about 80 GiB), was 45% (about 103 GiB). Updated in both schema copies (`shard/schema` and `image-shards/schema/shards.json`). |
| Image shards | `hostFloor.basisPoints` / max | 1000 / 32 GiB | 1750 / 64 GiB | Free bytes kept beside images scale with the volume: about 40 GiB on 228 GiB, bounded 16..64 GiB. |

All values stay shares of the host (RAM or volume) with absolute bounds, so other hosts scale.

## Evaluated and left unchanged

- Memory floor 20% (min 1536, max 4096 MB = 3277 MB on 16 GB). Raising it to 25%/5120 broke the stored followup oracle worlds and the gain over the existing interactive reserve (25%, 2-8 GB) and session cap (40%) is small. Fewer parallel heavy jobs come from the lower `localJobs` and the satisfiable minimums above.
- Warden swap ceilings (`memorySwapGuard/DangerBasisPoints` 2500/4000): lowering them would make the warden kill builds for swap that macOS never returns (the swap-leak case); admission-side swap ceiling (`swap.ceilingBasisPoints` 2500) kept.
- Cargo/Bazel: no `CARGO_BUILD_JOBS`, `.bazelrc` `--local_ram_resources` or jobs are set; Cargo parallelism comes from the repo jobserver and the capacity grants, so there is nothing hardcoded to derive.
- CAS `capBytes` 256 GiB: the effective cap is already derived from the role share and the host floor; the machine budget above now bounds it.
- `local-slot` offload declines: the gate (`offloadGateV1`) sends units to an idle fleet when `worth` is true (`fleet-idle`); the declines are cheap or unmeasured units that compile faster than the learned round trip overhead, and a free local slot is the right answer for them. A policy-only fix would trade latency for load; not changed. A follow-up could scale the worth test by memory pressure (swap in use) next to load per core.

## Tests

- Pass: warden pace, growth, pause-proof, swap-churn, runaway, healthy-paging, containment, memory-safety, injected-doors, out-of-memory-replay, shard volume budget-now, cache-gc dedupe-policy, operations requirements.
- Added assertions to the warden pace test: shipped duty shares at most 10% (tight) and 5% (calm) of a core.
- Failing, not caused by this ticket: `host-capacity/tests/followup.test.ts` (followup-33; a concurrent edit removed `estimates.installFloorMegabytes` from the build policy), `unit-cache/lane/pool/image/tests/birth-reclaim.test.ts` (concurrent edit: image schema lacks `ImageProtocol.reclaim.availability`), `warden/tests/victims-and-backpressure` (service-scope oracle, unrelated to these values).

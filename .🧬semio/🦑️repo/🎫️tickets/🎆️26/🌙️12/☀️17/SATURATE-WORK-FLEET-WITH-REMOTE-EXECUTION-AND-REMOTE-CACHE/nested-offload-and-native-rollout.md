# Nested unit offload from workers and the native `repo` rollout (2026-12-19, g1-server)

OFF = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/`, UC = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/`. G = `🗑️generated/nested/` (tool output, deleted with the ticket folder).

## 1. What the data said (replicated metrics rings, not a guess)

`ring-declines.py <origin>...` (ticket) sums the `exec.decline.*` series of the tier-0 ring that every worker publishes to `/Users/Shared/semio-store/v1/origins/<origin>/metrics/t0.ring` (the only per-worker view of the offload counters; `.cache` of a peer is `protected` for `mesh read`). Before the change, on workers that were building a play pass (last 300 one-second buckets):

| worker | units compiled | offloaded | decline `local-slot.fleet-idle` | decline `infrastructure` |
|---|---|---|---|---|
| g1-m03 | 56 | 10 | 50 | 1 |
| g1-m07 | 156 | 4 | 10 | 152 |
| g1-m11 | 308 | 1 | 298 | 14 |
| g1-m13 | 50 | 0 | 42 | 9 |
| g1-m14 | 59 | 1 | 44 | 15 |
| g1-m15 | 41 | 0 | 35 | 7 |

So two causes: (a) the gate said "a local slot is free, the fleet is idle, compile here" (`local-slot.fleet-idle`: the unit's recorded cost is below a round trip, so it stays local while a slot is free, whatever the memory or load of the worker); (b) the offers that were made often failed at the cache health step (`infrastructure`, the cache service answered HTTP 503 while it flapped). The scheduler confirmed it: during a running pass the `offloadedIn` counters of the other workers did not move over 60 s.

## 2. The policy change (schema first)

Schema `OFF🧬️schema/🔣️.json` `policy.fleetFirst` (new, required in `Policy`): `environment` `SEMIO_OFFLOAD_FLEET_FIRST` (`off` switches the rule off), `receivedEnvironment`/`received` (`SEMIO_OFFLOAD_RECEIVED=1`), `minimumIdleSlots` 1, `pressureLevels` warn and critical, `spareMegabytes` 8192, `peakMarginBasisPoints` 15000, `loadPerCore` 1, `contendedMinimumMilliseconds` 1000, `largeBuildUnits` 64, `shipBytesPerSecond` 20 000 000, `buildIdleMilliseconds` 300 000, `inFlightDirectory`.

Rule (`OFF🥇️fleet-first/🟦️.ts`, pure `fleetFirstPlacementV1`; finished from the half-landed module of 2026-12-15 whose schema block was missing):

1. A unit that this machine received from another machine never leaves again (`received`).
2. Fleet-first needs idle slots: the slots of workers with headroom that advertise the rustc offload format and the known linker, minus the units this machine already has on the fleet (claim files `offload-inflight/<pid>-<nonce>` in the unit cache root; dead processes do not count). That caps the fan-out of every machine by the free slots; the scheduler's own count is up to 15 s late, the claims close that gap.
3. Triggers, in order: memory pressure (warn, critical), spare memory below 8192 MB or the unit's peak times 1.5, load per core at or above 1 (all three: the machine is contended), a build that has started 64 units (calm machine, large build).
4. A unit goes unless it is cheap: on a contended machine only units with a recorded cost below 1000 ms stay (compiling here would wait for memory or cores anyway); in a calm large build a unit below the round trip plus shipping time stays in a free local slot beside the fleet. An unmeasured unit goes.
5. Gate (`OFF🚦️admission/🟦️.ts` `offloadGateV1`): new optional signal `fleetFirst`, asked after the expensive-final rules and before any local slot, new reason `fleet-first` (offered without queueing: no idle machine answers, the unit compiles here). Wired in `UC📜️core.ts` and `UC📜️script.ts` (`fleetFirstUnitV1`, claim taken and released around the offload).
6. Fan-out ceiling (`offloadFanOutJobsV1`): with the rule on (default) it no longer waits for pressure; it returns `min(fanOutJobs, cores, free fleet slots)` for `distribute` and `pin`, and nothing for a machine that only received its work.
7. Nested offload and ping-pong: a worker's `repo cargo` (the remote operation `cargo build`) runs the same wrapper, so it offloads its units like any machine. A unit that a worker receives is a bare rustc action in the sandbox and never has a wrapper; the executor additionally sets `SEMIO_OFFLOAD_RECEIVED=1` in the action environment (`🌐️remote-execution/👷️worker/🟦️.ts`), which the rule honours, so a request cannot ping-pong.
8. `FleetWorkerV1` carries `headroom` from the scheduler status (a worker that refuses for memory is no target).

## 3. Tests (language-agnostic vectors, independent Python model)

- `OFF🧪️tests/🥇️fleet-first/🔣️.json` (35 cases) + `🐍️.py` (independent model that reads the thresholds from the policy) + `🟦️.ts`: vectors, plus generated combinations (about 12 000 rows over pressure, spare, load, build size, in-flight, received, cost, input bytes, peak, worker sets) checked against the model; claim files; received detection; `fleetFirstUnitV1` against a faked scheduler status (headroom, draining, slots, format, received, off, cheap, in flight, calm). 7 pass.
- `OFF🧪️tests/🚪️gate/🔣️.json` (version 10, 52 cases) + `🐍️.py` + `🟦️.ts`: three new gate vectors and an exhaustive combination of the new signal with expensive, fits, slot, worth, host, fleet idle against the Python gate model. 8 pass.
- `OFF🧪️tests/🟦️.ts` fan-out test rewritten for the new ceiling (free slots cap, calm machine spreads, one slot left, rule off, received, unreachable scheduler). Passes. The six suites I ran (`🟦️.ts`, gate, finals, timeouts, unit-admission, eligible) show 87 pass and 5 failures that are not in my files (`⏱️timeouts` detail text `silent after attach`, 507 memo text); `tsc` over the touched files reports nothing in them.
- Third-party oracle: the cold build compiles the same crates with rustc and cargo; the unit receipts and the metrics rings name the worker.

Promotion: `SEMIO_REPO_SEAL=promote env -u ... repo doctor --only=tools --language=en` exit 0 twice (20:00 for the final policy; tries 1 to 3 of the first round lost the promotion lock to other agents or were blocked by another agent's half edit of `🧩️driver-stages`, `nested-promote-loop.sh` retries). Workers were asked with `repo fleet collect g1-m02 g1-m03 g1-m06 g1-m07 g1-m10 g1-m11 g1-m13 g1-m14 g1-m15 g1-m16 g1-m17 g1-m20 g1-m21 --what=implementation --no-wait` (requests valid 15 min, not all picked up while busy).

## 4. Verification

- Metrics ring of g1-m10 during a pass build at 20:10 to 20:12 (after the first promotion, before the final vectors): 61 of 75 units offloaded (81 %), `local-slot.fleet-idle` 9, against 3 of 38 before. Other workers that received units in the following 20 minutes: `offloadedIn` of g1-m01 +113, g1-m16 +94, g1-m21 +39, g1-m17 +14 (totals 287; a part is other agents' builds).
- The headline measurement (several other workers' `offloadedIn` growing during one clean cold pass build) is only partly demonstrated: my own `repo fleet run --on=<w> cargo build ...` runs were declined (`queue-timeout`: the workers are busy with other passes; `no-idle-machine`), failed on the known `Compiler partition custody refused: Unavailable(LeaseTransaction)` (g1-m17) or the cache health endpoint answered 503 at the time (g1-m10 probe 19:19), and g1-m20 was not ready. The scheduler also restarted twice during the session (18:13 and 18:25 UTC). Re-run: `repo fleet run --on=g1-m10 cargo build --configuration=release --target=wasm32-wasip2 --packages=semio-s-plugin-process-metal-component --output=<dir> ✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal` while `snap.sh`-style sampling of `repo remote-execution status` (field `offloadedIn` per worker) runs, and `python3 ring-declines.py g1-m10` afterwards.
- `fleet run --on=<worker> cargo build` is accepted by a rolled worker: g1-m10 printed `cargo build accepted by g1-m10.` (generation 2ad85c22abd3) and ran into the cargo gate, g1-m17 accepted (and later failed on the partition custody refusal). g1-m02, which showed `Unknown or repeated repository Cargo launch option: build`, now reports generation 2ad85c22abd3 in its readiness record; its two runs today were declined for the queue, not for the route.

## 5. Native `repo` rollout

Mechanism (found, not invented): the workers' native `repo` is produced by their own ready loop (stages `native` and `repo-mcp` run `repo run repo-mcp:install`), and since the green-generation work those stages first adopt the newest signed fleet receipt (`<store>/v1/fleet/green/darwin-arm64/*.json`, published by the machine that built, here g1-server at 19:11 as generation 2ad85c22abd3) whose contract digests match the checkout, and compile only when none matches (`⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation`, `readyGreenEnvironmentV1`). `fleet mesh call <origin> adopt` only delivers the TypeScript replica boot code, not the native binary. So rolling means making the stage run: `repo fleet collect <workers> --what=implementation` (promotes the sealed TypeScript so the ready loop's code is current) and letting the loop adopt the receipt. `restart-ready` on g1-m06 failed (`no new build agent lives 30 s after the end of 73023, 46547`) and was not repeated.

State at 20:20 (`python3 fleet-generations.py`, the generation each worker reports in `ready.json`):

| worker | generation | note |
|---|---|---|
| g1-m02, m03, m07, m10, m11, m14, m15, m17, m20 | 2ad85c22abd3 (newest receipt) | adopted by their ready loops, build route present |
| g1-m13 | c63366f6b977 | has the `cargo build` route, one receipt behind |
| g1-m06, m16, m18 | 80cb0e85e102, 96c2b1eb8478, 41120b42de25 (built on the machine, not in the kept receipts) | stage native `running` after the collect; no route proven. m06 and m16 are registered scheduler workers |
| g1-m08, m12 | 9b591e1e9f6f (12-17) | old; m08 in back-off `First run of stage dependencies`, m12 stage native running |
| g1-m04 (Linux), m05 (Windows), m01, m19, m21, m22, m09 | none or other host class | not on the darwin receipts: m04 `worker-status` waiting, m05/m01/m21/m22 stage native failing for setup reasons (image not mounted, `@iarna/toml` missing), m19 retired, m09 never enrolled |

Idle ones were rolled first; no worker running a build was interrupted (the collect request only promotes sealed code and was queued behind running work). Convergence of the remaining darwin workers (m06, m16, m18, m08, m12) depends on their stage `native` finishing; that is the setup faults of `worker-setup-failures.md` and `why-not-ready`, not the rollout mechanism. Re-check with `python3 fleet-generations.py`; to nudge a worker again: `repo fleet collect <worker> --what=implementation,implementation-refresh`.

## 6. Open

1. A clean end-to-end measurement of a cold pass with several receivers (section 4). The workers' own ready logs and `ring-declines.py` are the places to look; after the cache health flapping and the partition custody refusal are settled it is one command.
2. `fleetFirst` bounds (`spareMegabytes` 8192, `contendedMinimumMilliseconds` 1000, `largeBuildUnits` 64) are authored guesses from this data; tune with `ring-declines.py` after a clean run.
3. The pre-existing `Compiler partition custody refused: Unavailable(LeaseTransaction)` on g1-m17 and `queue-timeout` refusals (one pass per worker) still limit how many passes run at once.

Files: `OFF🧬️schema/🔣️.json`, `OFF🥇️fleet-first/🟦️.ts`, `OFF🚦️admission/🟦️.ts`, `OFF🟦️.ts`, `🌐️remote-execution/👷️worker/🟦️.ts`, `UC📜️core.ts`, `UC📜️script.ts`, tests `OFF🧪️tests/🥇️fleet-first/{🔣️.json,🐍️.py,🟦️.ts}`, `OFF🧪️tests/🚪️gate/{🔣️.json,🐍️.py,🟦️.ts}`, `OFF🧪️tests/🟦️.ts`; ticket inputs `ring-read.py`, `ring-declines.py`, `fleet-generations.py`, `native-probe.sh`, `nested-promote-loop.sh`.

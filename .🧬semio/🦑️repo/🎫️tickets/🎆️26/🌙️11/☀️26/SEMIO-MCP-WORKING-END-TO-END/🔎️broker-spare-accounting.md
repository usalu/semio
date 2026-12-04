# 🔎️ Broker Spare Accounting

Follow-up of `🔎️plan-ceiling-too-low.md` (section "Follow-ups"). Paths are relative to `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/` unless they start with `🧰️framework/`. 2026-12-03.

## Root cause

The host capacity broker computes `spare = available - floor - unrealized`, with `unrealized` = the reservation of every ramping grant minus what it already holds. Both terms were wrong for a 16 GB Mac that is mostly idle:

1. **`available` ignored reclaimable memory.** It was `free + max(inactive + speculative, file-backed + purgeable)`. The compressor's physical pages (4.5 GB in the log) were counted nowhere, although the kernel evicts them to swap on demand, while `memory_pressure` (79 % free) counts them. So `5254 MB available (swap 4.8 GB, compressed 4.5 GB)` was a floor of what the host can give, not what it can give.
2. **`unrealized` charged the whole reservation of a ramping grant for the whole ramp** (`keptHostMegabytesV1`: full reservation until `rampMilliseconds` has passed). A command that has run 18 s of a 60 s ramp was charged for memory it will reach only at the end. Two or three such grants made `4337 MB reserved but not yet resident` and `-1548 MB spare above the 2048 MB floor`. The ramp time is already learned per class (`📐️estimates`, `peakAtMilliseconds` quantile), but it was only used as a cut-off, not as a curve.
3. **A waiting graph-plan growth lost against new quiet requests.** The plan growth of a measured plan (a grant whose tree already holds memory, "growing: wants 1 job, 7536 MB, since 127 s") ranked by its priority class, and `barred` lets a quiet request (`!(quiet&&quietLeft>0)`) pass the barrier of a blocked head. Every 512 MB quiet request that fit took the room the growth was draining for, so the plan worker stayed stopped, the graph read stalled and builds ran with 1 of 8 jobs.

The three effects compound: the broker under-counted what the host has, over-counted what its own grants will take in the next seconds, and spent the little spare on the smallest requests.

## Fix

Policy (authored, `🧬️schema/🔣️.json` `Policy.memory`, values in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`; absent fields keep the old behaviour, so the neutral SQL-oracle policy is unchanged):

- `compressedReclaimBasisPoints: 5000`: the share of the **physical pages the compressor occupies** that count as available. Not the uncompressed size it stores and not the swap in use (both are out of memory already), so nothing is counted twice. Only while the host pressure is normal, so a squeezed host never lends memory it is about to need. The raw kernel figure still drives the pressure levels.
- `rampLookaheadMilliseconds: 30000`: the **measured ramp**. A ramping grant is charged against the spare for `max(0, ceil(reservation * min(age + lookahead, ramp) / ramp) - held)`, with `ramp` its class's learned `rampMilliseconds`. It is capped by the old charge, reaches the whole reservation at `ramp - lookahead`, is zero past the ramp, and is zero for a grant that runs ahead of its schedule. The budget side (`committed`, a promise per session) is unchanged: only the physical spare uses the curve.

Code (TypeScript and the native Rust evaluator, kept in lock-step):

| Concern | TypeScript | Rust |
|---|---|---|
| available | `📡️sampling/🟦️.ts` `reduceHostSampleV1` | `📡️sampling/🦀️.rs` `reduce` |
| measured ramp | `📏️decision/🟦️.ts` `decideHostCapacityV1` (`aheadOf`, `unrealizedOf`) | `📏️decision/💳️charge/🦀️.rs` `Charge::unrealized` |
| priority | `📏️decision/🟦️.ts` `hostMeasuredPlanGrowthV1`, `orderHostWaitersV1`, `planGrowthWaits` | `📏️decision/🎫️queue/🦀️.rs` `order`, `plan_growth_waits` |

Priority: a measured plan growth (upgrade or grow of a `graph-plan` grant whose tree holds memory) takes the rank of the best new quiet request and a tier before everything else of that rank; while it waits for memory that can drain, no **new** quiet request starts (`queue-order`), while a quiet grant that grows itself is never held back. An unmeasured plan holds nobody back.

## Tests (hermetic; the host is injected, the real one is never read)

`🧪️tests/🏞️broker-spare/` (10 tests, 51 expectations, pass):

- `📋️cases.json`: language-agnostic fixture replaying the logged numbers (5254 MB kernel-available / 4572 MB compressed / 4847 MB swap; 4837 MB with 4337 MB reserved but not yet resident at 18 s of a 60 s ramp; live 5629 MB / 2882 MB) plus the edge cases (warn pressure, derived warn, cap at total, no counter, first second, half resident, ahead of schedule, learned 240 s ramp, inside the look-ahead, past the ramp, two grants).
- `🐍️oracle.py`: independent plain-integer Python oracle (standard library only) of available and of the ramp charge; the TypeScript test compares every figure with it. The measured-ramp case replays the logged `-1548 MB` exactly with the old policy.
- `🟦️.ts`: sampling, ramp series (2000, 2667, 3334, 4000, 4000, 4000, 0 MB over the ramp), the logged host admits a 1.5 GB request that waited under `memory` before, priority order and verdicts (measured growth first and quiet request `wait:queue-order`; unmeasured plan: quiet admitted; growth that fits: both admitted; a quiet grant growing itself is not held back).
- `📏️decision/🧪️tests/native-cases.json`: two scenarios added (measured ramp, measured growth versus quiet) so the native evaluator is compared with the TypeScript decision when `SEMIO_NATIVE_CAPACITY_EVALUATOR` is set.

Results: `🏞️broker-spare` 10 pass; `🧪️tests/🟦️.ts` and `📏️decision/🧪️tests/🟦️.ts` pass (native test skipped without the evaluator); `repo typecheck` of the three touched files passes. The whole host-capacity tree (99 files): 665 pass, 7 skip, 11 fail. None of the failures is in the touched code: five need the managed `SEMIO_TEST_PYTHON_BINARY` (lanes, cargo-grant, reservations), four sit in gate and warden files others are editing (`🔐️ledger-update` de_DE warning, `🧷️foreign-row` grant format fingerprint, `🪟️windows`, `🌤️followup`, warden fixtures). They were not re-run on a pre-change tree.

Not verified: the Rust changes are desk-checked against the TypeScript and could not be compiled here. `repo run @semio-tech/repo-cli-rs:build` stopped at the graph read (`Private Nx engine import missing: ./🧬️schema/🔣️.json` in the revision loader, an area others are editing) and later waited an expected 3600 s for host capacity; `repo tools exec cargo` is refused outside the launcher. The installed `repo` binary is therefore still the old one.

## Live check (real host, read-only)

`repo capacity status --details` is read-only. It runs the native, old binary, so for the "after" the same real snapshot is evaluated by the TypeScript path (`broker-spare-live.ts` in this folder: reads the real `vm_stat`, `sysctl` and the real gate directory without reclaiming and without writing, and evaluates it with the policy before and after the fix). Same inputs, so the difference is the accounting alone.

| Moment | Before | After |
|---|---|---|
| Starved: 1 waiting (`memory`), 4 grants | 6431 MB available, 6582 MB unrealized, **-2199 MB spare** | 7635 MB available (+1204 = 50 % of 2408 MB compressed), 3375 MB unrealized, **+2212 MB spare** |
| Busy, 6 grants | 7024 MB available, 2629 MB unrealized, +2347 MB spare | 8020 MB available, 1391 MB unrealized, +4581 MB spare |
| Calm, 5 grants | 5992 MB available, 2304 MB unrealized, +1640 MB spare | 6963 MB available, 1283 MB unrealized, +3632 MB spare |

`repo capacity status --details` before the change, same session (old binary): `5629 MB available (floor 2048, -275 MB spare)`, `7813 MB available (-2519 MB spare, 6 running, 1 waiting)`, `6350 MB available (-2308 MB spare, 3 waiting)`; `repo tools exec bun` itself waited with `-1510 MB spare = 6997 MB available - 2048 MB floor - 3846 MB reserved but not yet resident`. Those are the logged symptoms; the native snapshots could not be re-evaluated (old binary), the TypeScript rows above are the same-instant comparison.

Replay of the logged numbers (oracle, injected host): `-1548 MB` spare becomes `+1605 MB` (available 4837 to 7123 MB, unrealized 4337 to 3470 MB); two ramping grants (3600 MB at 18 s, 2048 MB at 5 s of a 120 s ramp) go from `-2142 MB` to `+2314 MB`.

## Risks and follow-ups

- Overcommit window: a ramping grant is charged less than its reservation until `ramp - 30 s`, so two grants admitted close together can both reach their peaks into the same spare. The charge rises with age and the floor and the budget (unchanged) still bound it; `rampLookaheadMilliseconds` is the lever (raise it to be more conservative).
- Reclaiming the compressor costs swap traffic. The 50 % share, the normal-pressure condition and the existing swap stop (`hostSwapStopV1`) bound it; `compressedReclaimBasisPoints: 0` switches it off.
- After a rebuild of the `repo` binary run `repo capacity status --details` again and run the native parity test with `SEMIO_NATIVE_CAPACITY_EVALUATOR` set.
- Linux and Windows have no compressed counter in the sample, so they are unchanged (the field is only read when the counter exists).

Changed files: `🧬️schema/🔣️.json`, `📏️decision/🟦️.ts`, `📏️decision/💳️charge/🦀️.rs`, `📏️decision/🎫️queue/🦀️.rs`, `📏️decision/🧪️tests/native-cases.json`, `📡️sampling/🟦️.ts`, `📡️sampling/🦀️.rs`, `🧪️tests/🏞️broker-spare/` (new), `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`, ticket `broker-spare-live.ts` (new).

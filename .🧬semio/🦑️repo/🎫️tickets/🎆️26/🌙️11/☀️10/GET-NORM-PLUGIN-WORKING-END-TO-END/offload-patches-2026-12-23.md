# 🚀️ Offload patches of 2026-12-23

| patch (`.patch` / `.reverse.patch`) | applied (local) | takes effect |
| --- | --- | --- |
| `offload-queued-second-ask` | 00:59:02 | cargo sessions started afterwards (the compiler wrapper is sealed per session) |
| `offload-schema-wasm-floor` | 00:59:19 | immediately (declaration only; reader: `offloadDeadlineMillisecondsV1`) |
| `placement-recovery-units-stay-placeable` | 00:59:19 | **not yet**: the scheduler gets it only once publication runs again, which is on hold and is the user's decision. Do not expect fewer recovery refusals before that. |

- CORRECTION (see the last section): the queued second ask was never in effect in fleet builds, and the unit-key comparison for it was empty.
- Queued second ask: only after a first `no-idle-machine`; 30 s with no free local slot, 120 s when local admission would wait for memory; once, never in a loop.
- It does not cover `queue-timeout` (offer accepted, no worker claims it within about 8 s), which dominated from 00:15 on.

## Cause of `queue-timeout` (patch `offload-preparation-window`, NOT applied)

- The client's 8 s `queueMilliseconds` starts at the scheduler's first row, `CACHE_CHECK`, so it covers the server's preparation (reading the input tree, checking and leasing every blob), not the wait for a machine.
- Live status: queue wait p50 0 ms, p90 1 ms, max 1.27 s (512 samples). Timed-out units: median 416 MB inputs against 74 MB for all runs.
- A given-up operation that is not yet executing is excluded from dispatch and cancelled after the 5 s linger, so there is no late result to fetch.
- Patch: preparation has its own bound (`queueMaximumMilliseconds`, 30 s); the queue limit starts at `QUEUED`. Not measured: the preparation time itself, and whether 30 s covers the largest units.
- Pre-existing test failure, same on the live tree: `⏱️timeouts` "a cache with observed fleet response delay still opens an offload session".

## Release renewal check (`twinj-release-renew.py check`, 01:08 local)

Stage 1 live; `capacity-second-build-and-lean-start` still applies; `hub-loss-rust-vector` and `twin-cases-wirejson` present; `tooling-slot-stage1b` and `tooling-slot-stage2-native` pending. The script pins the dashboard to `a4148354808d`; the live dashboard has 38 uncommitted entries that a clone leaves out. No clone without a go.

## Applied 01:17:13 local: `offload-preparation-window` and `offload-preparation-record`

- Unit key identical before and after (both patches), in a booked run.
- The record patch adds `preparationMilliseconds` (first `CACHE_CHECK` to `QUEUED`/`EXECUTING`) and, on declined rows, `bytesShipped` to `offload.jsonl`. A unit given up while preparing has no preparation time (its `detail` is `prepare`).
- Stop rule: after at least 20 units with more than 200 MB of input, revert both window and report if fewer than half are taken within the 30 s; then consider declining at once units whose input size makes success unlikely.

## Cause of the pre-existing test failure (no fix now)

`cacheHealth.delayMilliseconds` in `⏱️timeouts/🔣️.json` is 10500 ms, but `policy.limits.cacheHealthAttemptMilliseconds` cuts each health attempt at 8000 ms. No attempt can see the answer, so the probe ends in `timeout` after its 15 s.

## Proposal for after the publication hold: memoise verified input trees on the server

Preparation reads every directory node of an action and checks and leases every blob, again for each unit although most of the tree is shared between units. Keep, by directory digest, the flattened blob list of an already verified subtree, and skip the existence check for blobs whose lease is still long enough. Measure with `preparationMilliseconds` before and after. No work on it now.

## Measurement after 01:17 (sessions with the new wrapper, until 01:39)

| input size | rows | taken | preparation p50 / p90 / max (ms) |
| --- | --- | --- | --- |
| 0-50 MB | 28 | 4 (22 path-dependent output, 2 no idle machine) | 2725 / 3992 / 4889 |
| 50-100 MB | 136 | 136 | 1680 / 3719 / 5192 |
| 100-200 MB | 58 | 56 | 2037 / 6504 / 7472 |
| over 200 MB | 32 | 31 | 3236 / 12677 / 13848 (200-400 MB) |

- Stop rule passed: 31 of 32 units over 200 MB taken. The patches stay.
- 10 units were prepared for more than 8 s; the old limit would have given them up.
- One `queue-timeout` (224 MB, prepared in under 1 s, then waited for a machine). Sessions still on older seals had 69 `queue-timeout` rows and 6 runs in the same window; they ran other units.
- The queued second ask did not fire because it never ran (patched file not loaded by the fleet wrapper; see the last section).

## EN 1995 large run: what compiled on this Mac (started 01:31:19, snapshot 01:49:08, still running)

Source: `x/p24983.jsonl` (compile events) joined with `x/offload.jsonl`. 379 units compiled: 303 on the fleet (4128 unit-seconds), 76 here (632 unit-seconds). Seconds are summed per unit and overlap in wall time.

| reason | units here | local compile s | vain offer s | safe to fix without publication |
| --- | --- | --- | --- | --- |
| deadline 30 000 ms (`infrastructure`) | 4 | 203 | 185 | yes, client only |
| `no-idle-machine` | 24 | 256 | 126 | partly |
| `queue-timeout` | 5 | 85 | 67 | not yet worth it |
| gate kept it (cheap, median 1.4 s) | 38 | 69 | 0 | nothing to fix |
| `not-portable` (mutation derive reads checkout files) | 5 | 20 | 0 | no, derive change |

Not seen so far in this run: path-dependent output, linking and test binaries, proc macros, build scripts, refused version. The wasm floor only raises a deadline. Units the gate keeps have no row in `offload.jsonl`, so their reason is inferred from the missing row.

1. **Deadline.** `semio_os_kernel`, `semio_plugin_window_config_contract`, `semio_os_store_member_open_store`, `semio_s_plugin_norm_structural_scene`: stopped on the worker after 30 s, then 44 to 62 s here. Their recorded cost is 2 to 4 s, so the deadline is the floor (`max(30 s, 2 x cost)`). The cost is recorded per crate name only, so a cheap variant of a crate (check, lib) sets the deadline of an expensive one (probably the test harness; the event log does not say which variant). Fix: record the cost per unit profile as the memory peak already is, and after a deadline raise it to at least the deadline. No unit key changes.
2. **No idle machine.** Some declines name 2 or 3 compatible of 16 or 17 workers (the others serve recovery only; the applied placement patch needs publication), some that no machine has headroom. The queued second ask did not fire: a local slot was free and memory did not wait. Client-only option: also ask once more in the queue when the unit's recorded cost is above the typical wait. It can lose time (median local compile 9 s), so it needs the cost record of point 1 first.
3. **Queue timeout.** Five units after preparation; too few to choose a longer wait.

### The 22 units with path-dependent output

None of them is from EN 1995: they are test binaries of `semio-framework-capacity-decision` (lane `p93ecc`): allowance, background_class, backing_model, charge, format_rollout, growth_first, head_growth, install_priority, lane_loan, lane_scale, light_lane, loan_hold, never_fits, persistent_holder, rebuild_wait, semio_framework_capacity_decision, service_rebuild, starvation, starvation_snapshot, top_mark, unreachable_head, wait_eta. The path is really there, not assumed: the client searches the returned bytes for the worker's root and found it. Locally built binaries of the same tests hold the source directory (`env!("CARGO_MANIFEST_DIR")`, used by 22 files under `host-capacity`), the debug map and library paths; the worker strips the debug map (`-oso_prefix`), so the compiled-in manifest directory is the likely carrier (the returned binary is discarded, so which string matched is not recorded). Declining them on the worker's result is right. Client-only saving: remember the verdict per crate and profile and do not offer such a unit again (5 to 9 s each).


## Correction: the queued second ask was never in effect

The fleet wrapper loads `unit-cache/📜️script.ts` (sealed wrapper `39240db747f0de84` execs that file). I patched `unit-cache/📜️core.ts`, which only `📜️local.ts` imports (`SEMIO_UNIT_CACHE_REMOTE=off`). Consequences: the second ask never ran in a fleet build; the key comparison for it compiled with the unchanged `📜️script.ts` before and after, so it proved nothing. The new exports in `🚀️offload` are loaded but unused.

Rule from now on: every proof names the file the sealed wrapper loads (its import closure from `📜️script.ts`) and shows that this file differs before and after.

Patches of 12-22 and 12-23 checked against the fleet import closure (853 TypeScript/JSON files; local closure 858):

| Patch | In the closure | Only in `core.ts` side |
| --- | --- | --- |
| offload-queued-second-ask | offload schema, policy, `🟦️.ts` (unused) | yes: `📜️core.ts`, the only caller |
| offload-preparation-window | `🔌️client/🟦️.ts` | no |
| offload-preparation-record | schema, policy, `🟦️.ts` | no |
| offload-schema-wasm-floor | schema | no |
| placement-recovery-units-stay-placeable | not in the wrapper (scheduler side) | no |
| lane-gc (a78abc0ec974c6bad) | ledger texts, lane pool placement and image | no |
| capacity-lean-offload-start, capacity-second-build-*, warden-*, tooling-slot-*, queue-fields, growth-first | their TypeScript/JSON files are in the closure | no |
| all other patches | not loaded by the wrapper (Rust, norm, tests, other tools) | no |

Among all patch files in this ticket only `offload-queued-second-ask` names `core.ts`, `script.ts` or their fleet modules.

## Patch `offload-deadline-by-variant` (applied 2026-12-23 02:46:25)

- Compile times are recorded per crate and variant (`check`, `build`, `test` plus profile key with target) in `c/<crate>.cost`. An unrecorded variant takes the largest known time of the crate.
- A remote deadline hit raises the expected time of that variant to at least the limit; the first measured compile after it replaces the value. Deadline bound: 900 s, linked 1200 s.
- A unit without a record that finds no free local slot is offered at once. `unmeasuredWaitMilliseconds` and the reason `unmeasured` are removed.
- Proof: the fleet wrapper loads `unit-cache/📜️script.ts` and the `🚀️offload` modules, all changed. Key `fb34c4f307a0…` published by the live wrapper and hit by the patched one; in fresh cache roots the live wrapper writes `c/k`, the patched one `c/k.cost`.
- Tests: gate 8/8, offload 47/47, unit-cost 8/8, finals 5/5, fleet-first 7/7, cost-scope 3/3, timeouts 32/33 (cache-delay case fails on live too). Some cluster tests and one leaks test fail under load on live too.
- First run after applying: the old `c/<crate>` records are not read. Until a crate compiled once: deadline 90 s (linked 1200 s), no preparation budget; linked units use the family seed.
- EN 1996 estimate for the removed wait (about 500 units, 12 in parallel): the wait only occurred with no free slot and no idle worker. Worst case 625 s; with the 8 % share of refused offers seen on EN 1995 about 50 s. After: no wait, refused offers about 17 s wall.

## Path-dependent verdict per unit key: not built

`x/offload.jsonl` from 12-21 to 12-23: 69 `path-dependent-output` events with 68 distinct unit keys (54 crates). A memo per unit key would have saved one offer. A memo per crate and variant with an expiry would have saved about 15.

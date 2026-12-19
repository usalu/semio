# Offload regression while the engines-check runs compile (2026-12-19, g1-server)

X = `.cache/b/r/m/u/x/` (unit-cache wrapper receipts: `offload.jsonl` = one row per offload attempt, `p<lane>.jsonl` = one row per unit event, `miss` rows say `offloaded:<worker>` in `reason` when the fleet compiled the unit). Join of a local `miss` to the attempt that preceded it: same `pid` and `crate` (the `key` of the two files differs). Script: `🗑️generated/regress/stats.py`.

## 1. Result

| Window (UTC, all lanes on g1-server) | Units compiled | Offloaded | Local |
|---|---|---|---|
| last 180 min before this report | 3341 | 2661 (80 %) | 680 |
| last 60 min | 950 | 739 (78 %) | 211 |
| last 25 min | 515 | 428 (83 %) | 87 |
| fresh cold small check of this report (lane `pf775d`, plain store, 2 crates, about 150 units, 4 m 52 s, unique `--cfg`) | 161 | 160 (99.4 %) | 1 (+ 8 build-script runs, local by design) |

So the wrapper, the gate and the plain store are not what declines units: a cold run on the same machine, same plain store, same binaries offloads 99 %. The loss in the three engines-check runs is episodic and comes from the infrastructure under the offload (cache and scheduler sidecars, worker memory), not from eligibility. The 30 `rustc` seen locally were mostly the `bun ... unit-cache script.ts rustc` wrappers of units that are being offloaded (4 of them were alive when I looked, no real `rustc` process).

## 2. Why the local units were local (180 min, 680 units, receipts)

| Count | Share of all units | Reason | Cause |
|---|---|---|---|
| 563 | 17 % | `offload-local-fallback: infrastructure` | see section 3 |
| 52 | 1.6 % | `declined: not-portable` | proc-macro `derive` crates whose inputs no compile has recorded yet, build scripts (`spawns-process`, `host-probing`, env): by design |
| 20 | 0.6 % | `path-dependent-output` | proc-macro dylib embeds its path: by design |
| 18 | 0.5 % | `no-idle-machine` | `The machine has no headroom: memory` (workers refuse for memory, scheduler `refused ... memory, cool-down 10s` 347 times since 18:00Z, retried on another worker 380 times) |
| 12 + 12 | 0.7 % | `incomplete-inputs`, `queue-timeout` | first compile of a unit has to record its inputs; queue wait over the load scaled limit |
| 3 | 0.1 % | no receipt (silent gate decision) | `local-slot`, `cheap`, `unmeasured` counters have not moved since 22:28Z / 19:08Z: the gate is not declining |

Not causes (checked): plain store versus partition (units of the plain store lanes offload at 74 to 99 %, and `remote-hit` rows show the cross-lane cache works), standalone workspace `--manifest-path` (lane `pe7085`: 82 %), wasm32 target flags (no `worker-policy` row since 10:25), cache `401` (no row).

## 3. The 563 `infrastructure` fallbacks (time of the receipts, UTC, ten minute buckets)

| Detail | Count | When | Cause |
|---|---|---|---|
| `Content store answered 507` | 266 | 21:05 to 22:15 | the cache host store refused writes: `The partition has 74.18 GiB free with a hard reserve of 74.11 GiB`, the cap in force fell from 60 to 27 GiB, holders `pin remote-cache-live-<pid>` 13 GiB (one per cache process; during a restart the old and the new process both hold one) and `native-fallback/u` 12 GiB (`build-cache.log` 21:51 to 22:31, 1591 refused writes). Ended 22:31 without a code change of mine |
| `Content store answered 503` | 120 | 23:25 to 23:45 | cache restart 23:40:23 (successor lists the index again, 24 000 entries, `event loop stalled for 7803 ms, 531 files open`) and the five minute index refresh |
| `offer preparation` (30 s limit of `offloadOfferBudgetV1` = `timeouts.uploadMilliseconds`, receipts `plan` or `upload` phase 30003 ms) | 207 | bursts 21:50 (72 in 10 min) and 22:50 (74) | both bursts begin right after a cache restart (21:48:17 and 22:46:13): the offer waits 30 s for the cache health probe or the upload, then the unit compiles here after having lost 30 s |
| `deadline 30000 ms` (execute phase) | 68 | 21:30 to 22:10, 23:30 | the scheduler restarted 22:28, 22:42, 22:58, 23:33, 23:54 (12 restarts since 14:46; each `cancelled 47`, workers `worker-left/joined`), running actions were lost |
| cache health `503` | 24 | 21:50, 22:50 | same restarts |
| `output-blob-missing-or-digest-mismatch` | 8 | scattered | worker returned an output that the store no longer has (eviction under the 507 cap) |

Restart cadence of the sidecars today (`.cache/f/sidecars/build-*.log`, `code changed, restarting`): cache 55, scheduler 40, agent 46 in total, cache 6 times between 21:00 and 23:40. The trigger is any edit in the import closure of the sidecar (the lists in the log contain `shared-worktree/...`, `native-build/storage/...`, `host-capacity/decision`, `language/error`, `remote-execution/...`); edits outside the own scope already wait 6 h (`🛰️sidecar/🧬️schema/🔣️.json` `scope.foreign`, in force since 23:48), edits of the own scope still restart the cache within 5 to 10 minutes and the scheduler within 2 minutes (`quietMilliseconds` 300000 and 120 s). Every restart of the cache costs 1 to 2 minutes of 503 and index scan; every scheduler restart cancels 43 queued and 4 running actions.

Remote execution counters (`repo remote-execution status`, since the restart 23:33Z): `failed 40` are actions whose `rustc` exited non-zero, that is real errors of the tree under edit by other agents (`E0432 unresolved import semio_framework_pixels_raster` in `flow-native.txt`) and first compiles of `incomplete-inputs` units; `cancelled 47` = the scheduler restart; `refused 32` and `retried 42` are worker memory refusals answered by another worker (no loss). The 8 executing of about 170 slots is the units in flight: the three runs were in the proc-macro, build-script and long link tail (`semio_plugin_actor_host` 190 s local), where the dependency graph, not the fleet, bounds the width.

## 4. Fixes

Shipped:
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/♻️retirement/🧬️schema/🔣️.json` `Idle.const.retainedResourcePrefixes` (`native-fixed-image:`, `native-storage-mapping:`), `🔒️leases/🟦️.ts` (`ResourceLeaseRetirementLimitsV1.retainedResourcePrefixes`, honoured only by the idle sweep, not by exact retirement), `♻️retirement/🧹️sweep/🟦️.ts` passes the schema list. Test `♻️retirement/🧹️sweep/🧪️tests/🟦️.ts` "custody rows of a mounted image survive every sweep while any other idle resource retires" with the Python oracle modes `resources` and `prefixes` in `🐍️.py` reading the sqlite rows and the schema independently: passes (`repo test-file`, 1 passed). Promoted: `SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en` exit 0 at the first try. No Rust change, so no `repo-mcp:install`.

Not shipped (and why):
- The infrastructure bursts have no single code defect to remove: they follow restarts of the cache and scheduler sidecars that other agents (and this ticket) cause by editing the sidecar closure, plus a disk reserve that the host sat on. Options with the evidence above, ordered by value: (1) scheduler restart must not cancel queued actions (they should be re-queued from the journal, `restored 2, resumed 1` shows the journal exists), (2) the offer preparation should wait for a restarting cache (503 answers `retry-after`) instead of spending 30 s and compiling locally, (3) own-scope restart quiet period 120 and 300 s to 30 min while a fleet build holds leases, (4) a cache successor must not take connections (`reusePort`) before its index is read. Each is a behaviour change of a shared sidecar that other agents edit right now, so I did not touch them without a vector first.

## 5. Why `repo cargo` says the compiler partition is unavailable

`repo cargo` (Rust launcher, `⌨️command/🦀️cargo/🛤️session/🦀️.rs`) calls `with_mounted_compiler_partition` (`🔒️custody/request.rs`), which reads the lease rows `native-fixed-image:<.cache/b/r>` and `native-storage-mapping:<sha256(.cache/b/r/m)>` existing-only (`QueueRegistration::try_publish_reader` requires the named database) and then checks the mount; on a refusal in the list `absentReasons` of `🛟️native-fallback/🧬️schema/🔣️.json` it prints the notice and runs on the plain store (which is `.cache/b/r/m`, a case-sensitive mounted image, so the build itself is not degraded). The refusal reason is not printed.
Facts today: `.cache/b/r/m` is mounted (apfs, `fixed.dmg` attached), `image.json` of `r` and `l` valid, boot session unchanged, row `native-fixed-image:.../r` exists, row `native-storage-mapping:c88f37b2...` (the one of `r`) does not exist while the mapping rows of `d`, `o`, `t` do (the idle sweep retires every row after 60 s of idle under pressure, 900 s otherwise). I created that row by hand once (copy of the image row, resource text changed): the notice stayed, so the missing row is not the only refusal; the next candidates are `directory-attachment` (ancestry and mount checks of `image.json` against the attached volume) and `identity`. Not quick: it needs the reason in the notice (`sessionNotice` with `{reason}`, Rust launcher rebuild, about an hour of `repo run repo-mcp:install` at this load) or the funded-lane adoption in Rust that `darwin-lane-adoption.md` lists as open. The hand made row was removed again. The retention shipped above stops the sweep from deleting the rows once something creates them; it does not by itself make the notice go away.

## 6. Open

- Reason of the partition refusal (needs the Rust notice with the reason).
- The four sidecar restart measures of section 4.
- The cold check used `--target-dir 🗑️generated/regress/target-a`; delete the folder (and `.cache` runs it names) when the ticket closes.

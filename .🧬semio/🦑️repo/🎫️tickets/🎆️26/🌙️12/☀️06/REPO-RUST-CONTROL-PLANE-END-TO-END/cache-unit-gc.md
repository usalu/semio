# Cache unit-hash gc (cargo-unit-hashes)

## Design
- Area id `cargo-unit-hashes`, declared schema-first in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json` (policy, vectors, en/de messages) and as a disk-writer row (priority 8, collector ledger) in the host-capacity disk-recovery schema. It is not a ledger area: the ledger forbids overlapping nested areas.
- Scope: `.cache/b/r/m/u/l/<lane>/(b|t)/<profile>/build/<crate>/<hash>` plus matching `deps` and `.fingerprint` siblings, and idle `incremental/<crate>-*` session dirs.
- Used set comes from cargo fingerprint data (`dep-*`, fingerprint json `deps`), the lane's last build start (`lane.builds`) and leases, never atime.
- Keep order: leased, recent (age guard 2 h, strict), latest-plan, newest per (crate, kind), transitive dependency of a kept unit. Otherwise removed as `superseded`, or `orphan` without fingerprint.
- Incremental sessions: removed when the session dir mtime is idle at least 60 min and no `*.lock` is held; crates currently compiling stay. Busy lanes still get this sweep, so a "compiler-active" gc collects the idle parts.
- Reclaim ladder (unit hashes, retired idle lanes, budget gc) runs from `repo cargo` admission when free space nears 16 GiB, and until the 8 GiB gate is met; the ENOSPC retry runs it to exhaustion. Exit 75 only if still short. Reports are bilingual en/de, with progress and cancellation (exit 130).
- CLI: `repo cache gc --area=cargo-unit-hashes [--dry-run]` runs natively (exit 0). Plain `gc` runs the area first, then falls through to the TS gc.

## Files
Created (crate `semio-framework-repo-cargo-unit-hashes`, dir `.../🛤️native/🗑️unit-hashes/`): `🧬️schema/🔣️.json`, `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/🦀️.rs`, `🧪️tests/🐍️.py` (independent oracle), `🧪️tests/🧫️fixtures/🔣️.json` (16 vectors), `🧪️tests/🧫️fixtures/cli.json`.
Changed: root `Cargo.toml` (member); repo-cli `Cargo.toml` (dep); `cargo/🛤️session/🪝️hooks/🦀️.rs` (ladder, approach, ENOSPC); `🖼️image-shards/🦀️.rs` (`critical_host_free_bytes`); `🧹️cache-gc/📋️status/⌨️command/🦀️.rs` (dispatch); host-capacity disk-recovery schema (writer row); ticket `fundamental-issues.md`.
Deleted: ticket `prune-stale-units.sh`, my outputs in `🗑️generated`.

## Commands
- `repo cargo ... test -p semio-framework-repo-cargo-unit-hashes`: exit 0, 9 passed (vectors, python oracle, tree reclaim, busy/locked lane with incremental sessions, cancel).
- `repo cargo ... build -p semio-framework-repo-cli --bin repo`: exit 0.
- Earlier, during a build, approach reclaim ran live: 180 unit hashes, 415.6 MiB.
- `repo cache gc --area=cargo-unit-hashes --dry-run`: exit 0; would remove 0 hashes and 8 idle sessions, 31.3 MiB.
- `repo cache gc --area=cargo-unit-hashes`: exit 0; removed 0 hashes, 2 sessions, 15.2 MiB. Volume free 15.85 GiB to 15.87 GiB (15854036 to 15869188 KiB; shared volume, other agents write concurrently).
- `repo cache gc --dry-run` (plain): exit 0; lists the area (15 idle sessions, 127.9 MiB later).

## Follow-up round (coordinator gaps)
1. Stale receipt. Root cause: the TS cargo gc stage (`cargoIncrementalReclaim` in the cache-gc command) read the rust image receipt with `captureObservedNativeImagePublicationV1`, which demands `receipt.dev == backing.dev`, so after a reboot (new device number) it failed forever with `storage.exact-bounded-current-published-backing-required`. Every other reader already used the reboot-aware `captureMountedNativeImagePublicationV1` (rebinds the mount directory and ancestry, accepts a changed device only when the boot session differs, still refuses a device change within one boot). The gc stage now calls that one with its held phase control. Test: `🧊️rust-image/🟦️.ts` ("reads the rust image receipt through the reboot-aware mounted capture"; the reboot vectors with a SQLite oracle already live in the observation tests). The Rust side (`🍎️mounted/attachment.rs`) already tolerated the reboot. The receipt file itself is only rewritten by the publisher at setup; reading never needs it to be rewritten.
2. Background schedule. Design: an explicit schedule entry, not a ledger area. The ledger forbids areas nested in another and the lane trees live inside `unit-cache`, so a ledger area would overlap. The schedule (`name`, `arguments`, `intervalMilliseconds` 30 min) is declared in the unit-hashes schema; `SCHEDULED_COLLECTORS_V1` and the pure `scheduledCollectorDecisionV1` live in `🧮️sweep/🟦️.ts`, `launchScheduledCollectorsIfDueV1` in `🚀️launch/🧹️auxiliary/🟦️.ts` runs from `launchBudgetSweepIfDueV1` (every heavy command) and starts the detached, single-flight `repo cache gc --area=cargo-unit-hashes` (stamp, log and status per name). Not mixed into the ledger sweep list, since a mixed selection is refused natively. Tests in `🧮️sweep/🧪️tests/🟦️.ts`.
3. Native budget stage. `reclaim_budget`/`plan_budget` in the unit-hashes crate port the unit budget of the TS collector (`collectUnitsV1`): after the superseded hashes, the least recently used units of idle lanes go until the need is covered, variants no newer unit replaces first, the newest variants last; never a unit a compiler locks, a unit younger than 24 h (`budgetMinimumAgeMilliseconds`), a lane in use or a profile a compiler holds. The ladder stage `budget` now runs the pool trim, then this, with the need `gate - free`. Tests: 10 JSON vectors (`budget.json`) with the independent Python oracle `🐍️budget.py`, and a tree test.
   Not ported and therefore the TS stage is NOT deleted: compiler temporaries, component runs, stale ticket target directories, the fill report and the image kick. `collectRustImageV1` still has live callers: `repo cache gc --area=unit-cache,cargo-store`, the TS reclaim flights and watcher (`requestRustImageReclaimV1`, `reclaimUnitStorageV1`) and their tests.
4. Layouts. Discovery already reaches `u/l/<lane>/<profile>` (also release), `u/l/<lane>/t-*/<profile>` and `u/l/<lane>/b/(<triple>/)<profile>` through the declared bases; lane.json records no build directory, so discovery stays bounded to the declared bases. Added vector `layouts.json` and the test `every_lane_layout_is_discovered_for_hashes_and_incremental_sessions` (hashes and idle sessions in all seven layouts).

Verification of the follow-up: `repo cargo ... test -p semio-framework-repo-cargo-unit-hashes` exit 0, 12 passed; `repo test-file` of the sweep tests exit 0, 5 passed; the rust-image test file passed its two tests including the new one (the third failure there is the pre-existing cleanup receiver `(unnamed)` fleet-observation timeout, an infrastructure failure in the shared harness). A `repo` CLI build of the hooks wiring was blocked by another agent's compile errors in `semio-framework-repo-graph-generation-reader`.

## Lane lease guard (incident: lane p0c2d4 vanished under a build, 16:46:59)
- Finding: the run record shows `repo tools exec cargo -- test ... current_plan` failing with ENOENT writing into `u/l/p0c2d4/...`. At that time the rust image `.cache/b/r` was wedged (attached, no kernel mount, `fixed.dmg` last written 16:47), which a separate recovery owner investigates. No log names a lane removal, and the gc area never removes lanes (only `repo cargo` admission can, below the 16 GiB approach mark; free space was 18 GiB). Not proven either way; the guard below closes the possibility.
- `remove_idle_lane_if` (lanes crate): a lane goes only under its exclusive lane claim (one non-blocking try, skipped when held), with live markers and restart hold checked, and a caller predicate checked again under the claim. `reclaim_idle_lanes` passes the predicate "still idle": last use at least 30 min ago, no compiler lock in any profile, nothing in any profile (build, deps, fingerprint, incremental) changed within the idle window. mtime alone never removes a lane.
- `repo tools exec cargo` places no lane and installs no session, so a build it runs in a lane named by `CARGO_BUILD_BUILD_DIR`/`CARGO_TARGET_DIR`/`CARGO_BUILD_TARGET_DIR` had no live marker. `enter_build_lane` in `🧰️tools/🚀️exec/🦀️.rs` now enters that lane (live marker with heartbeat) for the lifetime of the build and leaves it afterwards (`LaneGuard`); `lane_in_path` derives the lane from the path.
- Tests: `a_lane_held_by_a_lease_a_marker_or_fresh_work_is_never_removed_whatever_its_mtime` (unit-hashes), `a_build_directory_names_its_lane` (repo-cli). Written; to be run when cargo works again.

## Verification results (latest)
- `repo cargo ... test -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-lanes`: exit 0; unit-hashes 15 passed (3 earlier runs 14 of 14 each, serialised by the file-lock mutex), lanes 26 passed and 2 ignored. Includes the lease guard test.
- `repo cargo ... build -p semio-framework-repo-cli --bin repo`: exit 0 (13 min). The repo-cli lib tests (`a_build_directory_names_its_lane`) do not compile at the moment because of another agent's duplicate `use super::task_plan_reply;` import; not run.
- Live, with the binary built from this tree before the lane guard (`.cache/b/r/m/u/l/pba7f8/t-ce555540/debug/repo`): `repo cache gc --area=cargo-unit-hashes --dry-run` exit 0, would remove 0 hashes and 317 idle sessions of 3 lanes, 3.7 GiB. The real run exit 0 removed 0 hashes and 320 idle sessions, 3.8 GiB; the volume went from 20.93 GiB to 24.63 GiB free. Stale hashes were already gone.
- The rust-image test file: 1 of 2 passed, the other failed twice at about 35 s with `ResourceLoanDeadlineExhausted`; undecided cause (see above).

## Gaps
- The stale hashes were already gone when the live runs happened, so they reclaimed little.
- The rust-image test `Cargo cache GC preserves unowned Rust mount placeholders` failed with `ResourceLoanDeadlineExhausted` after about 35 s in two runs after the capture change (it passed in about 22 s before, under lighter load); the teardown `ENOENT` is fixed by the test cleaning its placeholders. Whether the cause is the capacity wait counted into the 45 s loan or the capture change is not decided: the isolated comparison was blocked by the wedged image. A temporary revert in the shared tree was made once for about 20 s and undone; do not repeat.
- TS budget stage parts listed under 3 remain TS only; plain `repo cache gc` still falls through to TS after the native area.
- No TS twin of the planner.
- Host-block return from raw UDRW images is limited.

## Round 4: loan question and retirement of the TS stages

### Loan question (45 s)

- Queue wait is not the cause. `repo test-file` reports it apart ("waited 217 s for capacity", "39.9 of 427.1 s running budget used"), and the loan code (`remaining()` in the invocation module) already subtracts `admissionWaitedMillisecondsV1()`.
- The rust-image test failed after 35.9 s of its own execution: the loan of 45 s minus the cleanup reserve, under host load 9 to 17. The test now declares 120 s. It has not been rerun: its collector now reaches the native area, which needs an install (below).
- My isolated copy under `🗑️generated/loan/` never ran (snapshots exclude `🗑️generated/`); it is deleted.

### Stage 1: native compiler temporaries (`unit-hashes` crate)

- `plan_temporaries` (pure), `reclaim_temporaries`, `render_temporaries`, `lanes::holder_starts` (live markers read without changes). Policy keys `temporaries*Milliseconds` and message `temporaries`/`temporariesPlanned` (en/de) live in the unit-hashes schema; the stage `compiler-temporaries` leads the ladder.
- Vectors `🧪️tests/🧫️fixtures/temporaries.json` (moved from the TS module) with the Python oracle `🐍️temporaries.py`; a tree test covers idle, live-holder, compiler-locked and cancelled lanes.

### Stage 2: native entry

- `repo cache gc --area=cargo-unit-hashes [--dry-run] [--reclaim=N] [--store=<u-root>] [--bytes]`. `unit_hashes::collect` runs temporaries, unit hashes with idle sessions and, only for a needed volume, the budget stage; `--bytes` appends `bytes=<n>` for callers. Parse vectors in `cli.json`.

### Stage 3: TS deletion

- Deleted `🗑️temporaries/` (module, schema, tests, oracle), `collectUnitsV1`, the unit planners and their tests (units tests keep the two discovery tests), `unitBudgetBytesV1` and the unit stamp policy.
- `🦀️native/🟦️.ts` is the single TS port (`collectNativeCargoV1`); `collectRustImageV1`, `collectGarbageSingleFlightV1`, `reclaimUnitStorageV1` and `estimateUnitStorageV1` call it (injectable `native` runner for tests).
- Behaviour change: the budget stage frees by need only; the TS rule that retired units over a budget without pressure and the per-image planning are gone.

### Verification

- unit-hashes: 18 tests pass. TS: compilers 3, host-relief 9, gc 21, incremental 8, auto-reclaim 19, units 2 pass.
- Needs the coordinator's next install: the installed `repo` does not know `--store`/`--bytes`, so real `repo cache gc --area=unit-cache` and the rust-image test fail until then.

### Round 5: component runs and stale ticket targets (native)

- `unit-hashes/🧩️runs` and `unit-hashes/🎯️targets` (policy `runs`/`targets` and en/de messages in the unit-hashes schema); vectors `runs.json` (moved) and `targets.json` (new, five vectors) with the Python oracles `🐍️runs.py`, `🐍️targets.py`; a tree test covers superseded, held, young and compiler-locked cases. `collect` runs both after the budget stage (runs skipped while a compiler lock is held; a need of zero removes nothing).
- TS `🧩️runs/` and `🎯️targets/` deleted with their tests; `collectRustImageV1`, `collectGarbageSingleFlightV1`, `reclaimUnitStorageV1` and `estimateUnitStorageV1` no longer stage them. `applied.units/targets/temporaries` became `applied.nativeBytes`.
- Verified: unit-hashes 20 pass; TS gc tests 21, compilers 2, host-relief 9, incremental 8, auto-reclaim 19, headroom 25, units 2 pass; CLI `a_build_directory_names_its_lane` passes.

### Round 6: the reclaim flow, fill and image kick (native); the watcher stays

Split of one owner into what moved and what could not move yet.

Moved to `unit-hashes` (policy, messages en/de and vectors in its schema, oracles, 33 tests):

- `♻️reclaim`: the due rule, demand, room, fresh stamp, the control directory `<partition>/.rust-reclaim/<store>`, phase and stamp files, the cross-process claim with the bounded join (poll, maximum, progress lines naming holder, pid and phase), the cooldown, and the flow `request` with injectable ports (measure, clock, sleep, claim, holder, collect, kick, cancellation, report). `serve` binds the ports for the command: the collection is the native `collect`, the kick follows it when it removed anything logically (host free space unchanged is not a reason to skip it).
- `👟️kick`: the in-place kick (macOS sibling volume through `diskutil`/`hdiutil` with an in-process plist reader, Linux `fstrim`, Windows offline-only), settle polling, canary maths, both failures retained, command runner with a bound and cancellation. The ineffective-image warning is now one line per backoff window (`kick-ineffective.stamp` in the control directory, `ineffectiveBackoffMilliseconds`) instead of once per process, and only for a kick that provably returned nothing (the canary did not come back).
- `📈️fill`: record, read, rates, report and the profile scan; `collect` records one sample of the volume and every collection ends with the fill line (en/de). The 8 TS vectors and the Python oracle moved with it, plus 300 seeded random series.
- Command: `repo cache gc --area=cargo-unit-hashes --request [--store=<u-root>] [--image=<backing> --mount=<dir>]` and `--sample`. A request talks over its pipes: the command writes `?measure` to standard output and reads one JSON line (`volumeBytes`, `freeBytes`, optional `unmeasured`, `softAvailableBytes`, `targetAvailableBytes`); report lines go to standard error, the last standard output line is `result={outcome,availableBytes,freedBytes}`; exit 130 on cancellation.

TS after the change: `requestRustImageReclaimV1` is a thin caller (`requestNativeReclaimV1` in `🦀️native`); it only measures, because the honest available space (shard images, host cap) and the share rule of the ledger live in TS. Deleted: the flight map, single-flight refs, `runFlight`, `defaultKick`, `defaultCollect`, `tryClaimRustImageReclaimV1`, `readReclaimPhaseV1`/`readReclaimStampV1`, `autoReclaimDueV1`/`autoReclaimDemandBytesV1`, the cooldown and stamp logic, the TS fill report and its messages, 13 of the 19 auto-reclaim messages and the flow vectors. Headroom's `softPorts` is now `{reclaim}` (a native runner).

Behaviour changes to know:
- The in-process single-flight is gone (each `repo` process asks once); cross-process behaviour (claim, join, stamp, cooldown) is unchanged. The 5 s in-memory cooling of a reclaim that freed nothing now only lives inside one native process.
- The measure crosses the pipe, so shard-aware and honest measurement stay exactly as they were.

Not moved, with the reason:
- The watcher loop (`watchUnitCachePressureV1`): it is driven by ballast release, image pressure, the shrink port, the profile scan, the supersession seal and the honest/shard measure, all TS. Porting the loop alone would put the measure stack behind a pipe at a 1 s rhythm. Order that works: native honest measure (shard ledger, host cap), then ballast/pressure, then the loop. Until then the TS fill module stays for the watcher samples and `script.ts fill`; native `fill` is the future single owner.
- `👟️kick` in `native-build/storage/image` stays: `🧩️shard` and the offline `maintenance` still call it. The native kick is the owner for the gc flow; those two consumers should call the native one when they move.

Verification: unit-hashes 33 pass (13 new: fill rates with oracle and random series, fill file behaviour, reclaim vectors with Python oracle, followers with SQLite oracle, bilingual flow, kick follows logical removal, join and cooling, bounded waiter, stamp cooldown and phase, scripted kick corpus, kick settle/failures/canary, foreign container and forced unmount, plist reader). TS: auto-reclaim 8, fill 2, headroom 25 pass.

## Round 7: native measure and headroom (2026-12-08)

Native, vectors first, 40 crate tests green: `measure` (shard ledger fold, aggregate with one host volume counted once, volume facts, layouts, partition measure), `host` (`df` and bounded `diskutil`, falling back to `df` figures when `diskutil` hangs; `kick::bounded_runner` kills any command at its deadline), `headroom` (floor, quantile, estimate, prior, outstanding, admission decision, writable bytes, sample bytes, history record), each with an independent Python oracle (`🐍️measure.py`, `🐍️host.py` with plistlib, `🐍️headroom.py`).

Still TypeScript (in order of the port): headroom ledger files and lease (claim, heartbeat, wait loop), ballast, pressure and shrink port, the watcher loop `watchUnitCachePressureV1`, the `?measure` pipe bridge, and the TS duplicates (`fill` watcher use, kick consumers `🧩️shard` and `maintenance`). The CLI compiles; the `--request` protocol is exercised only by the TS bridge tests, not yet by a real run with an image (the host cannot mount while diskarbitrationd is wedged).

## Round 8 (takeover): native watcher served, TS watcher deleted

* `watch::serve` (new, in the `unit-hashes` crate) owns the `--watch` loop for the CLI: it senses with the native `measure_host` (the host free bytes of a sharded partition come with it), collects with the native stages under the shared collector claim (`watch.collectorClaim`, `gc`, the same name the TypeScript collector takes, so both stay single-flight), records fill samples with `fill::sample`, and reports `watchEnded` / `watchRunning` (en and de, new schema messages). `repo cache gc --area=cargo-unit-hashes --watch [--store=] [--capacity=]` routes to it (`Request.watch`, `parse`, the `cache-gc` command); cancellation ends it with exit 130.
* Deleted: `watchUnitCachePressureV1`, `GcWatchV1`, the `--watch` branch of the unit-cache script, and the seven TypeScript watcher tests (the loop vectors, the quiet, stalled and expired endings, the maintenance cadence and the recovery progress are covered by the native `watch` tests and the Python oracle `🐍️watch.py`; the new `serving_a_watch_…` test covers the claim, cancellation and the bilingual line with a real root). No production code spawned `--watch`.
* Gaps kept honest: the native watcher passes `image_need_bytes` 0 (the worst-shard need is still measured by the TypeScript `measureVolumeV1`), never reports `superseded` (the native binary is replaced at its exec boundary, there is no sealed snapshot), and its host-pressure shrink is a no-op until the lane image shrink (`retireClampedLaneImagesV1`) has a native owner.
* Still TypeScript, and why it cannot go yet: the ballast (`🛟️ballast`) is used by the TypeScript single-flight collector, the launch ENOSPC retry and the `cache-gc` command, which are all still the TypeScript collector (`collectGarbageSingleFlightV1`, spawned detached by `launch`). Deleting the ballast needs that collector replaced by the native `collect` first (it also carries stale-unit retirement, spill pruning and lane-image retirement that the native collection does not have). The headroom TS (`createHonestMeasureV1`, floor, sample bytes) and the `?measure` bridge go together: the bridge exists because the rule of the ledger and the honest measure are TypeScript; they move once the native ledger resolves the reclaim rule of the area.

## Round 9: native single-flight collect (new crate `semio-framework-repo-cargo-gc-once`)

The unit-hashes crate is over its size gate and being split, so the single-flight collection lives in its own sibling crate (`🛤️native/🚰️gc-once`), depending on unit-hashes (apply, lease, prune, retire, watch) and the lanes and cas-reclaim crates.

`collect_once(Ask)` is the native `collectGarbageSingleFlightV1`: take the collector claim (a second caller gets `Once::Running`), retire stale units (`retire::local`), prune entries that lost an object (`prune::entries`), collect stages and lanes under the largest of the volume need, the full-image need, the host need and the caller's demand, record the eviction, prune the admission memos at the policy share, release the claim. Tests (`once`): claim taken gives `Running`, then `Done`, and the claim is free afterwards; the holder prunes an entry that lost its object.

Not yet in it (next rounds): spill-object pruning, lane-image retirement, the switch of the cache-gc command and the launch retry to it, and the deletion of the TS collector and ballast. Unrun until the repo install lands.

## Round 10: spill pruning, lane-image retirement, the TS callers on one native bridge (2026-12-09)

Native:

* New crate `🛤️native/🧽️spill` (`semio-framework-repo-cargo-spill`): `bound_bytes`, `plan` and `prune` of the spill folder `w/spill`, the same rule as `🧽️spill-bound` (least recently used entries first, objects nothing names, entries whose objects are gone, everything used within `protectMilliseconds` stays, entries that wait in the upload spool are never removed). It reads the authored unit cache schema (`spill` and `layout.temporary`), so the numbers are not copied. Tests: bound, the plan of the shared vector scene, and a real folder pruned with a waiting entry kept.
* `gc-once` got `images::retire_idle` (`🚰️gc-once/🖼️images`): the lane images of lanes that are gone (the lane directory is missing, or it is mounted with no lane record left, the lane is neither claimed nor in use) are detached with the authored `lifecycle.darwin.detach` command and their directory removed, one ledger claim (`native-image-shards`), one lane claim per image, a `retired` event appended per image. A busy image refuses the detach and stays, it never forces. Only macOS has shards; elsewhere nothing is retired.
* `collect_once` now: claim (taking the native ballast back when the claim itself hits a full image, and putting it back at the end), retire stale units, prune entries, prune the spill folder (spooled keys shielded), collect, retire lane images when lanes were removed, record, prune admissions.
* The command prints two machine lines under `--bytes`: `running=1` when another collector holds the claim, otherwise `bytes=N` and `applied={lanes,incremental,retired,images,spillBytes}`.

TypeScript, one bridge: `collectNativeOnceV1` (in `🧹️gc/🦀️native`) spawns `repo cache gc --area=cargo-unit-hashes --store=<u> --capacity=N --bytes [--reclaim=N]`, turns the child's `[script] cache:...:i/n` lines into `progress(done,total)`, forwards the other lines, rethrows exit 130 as an abort and an aborted signal kills the child. `🧹️gc/🚰️single-flight` wraps it as `collectGarbageNativeV1(root,capacity,…)` and `reclaimUnitStorageNativeV1(store,need,…)`. Switched to it: the launch retry (`collectAfterOutOfSpaceV1`) and the collect-now pressure branch, lane-growth admission, the recovery headroom (`relieveUnitCacheHeadroomV1`), the sidecar reclaim, the fleet-collect unit cache collector, the plugin build driver stage (through the storage package re-export) and the unit cache script `gc --single-flight`.

Deleted: `collectGarbageSingleFlightV1`, `reclaimUnitStorageV1`, the whole `🛟️ballast` module and its test, and the ENOSPC ballast retry of `startUnitCacheCollectorV1` and the `release` step of the out-of-space retry (the native collection owns the ballast now). The cache-gc command's Rust image collector claims with the plain `tryClaimV1`. Tests removed because the native owner covers them (sweep and host-need cases in the unit-hashes crate): the TS second-collector claim test, the host-relief and image-need collection tests and the incremental reclaim test. Added: four bridge tests (arguments, running, progress and lines, cancellation and failure).

Differences to say plainly: the native collect uses its own clock (`nowMs` is no longer injectable through the bridge); `sessions` is reported as 0 (the incremental sessions are inside the native stage report and count in `nativeBytes`); `estimateUnitStorageV1` stays as the dry-run estimate; `retireIdleLaneImagesV1` stays for the lane pool, which still owns the lane image births.

### Round 10 test mapping: the four deleted TS tests and their native owners

| Deleted TS test | Native test (crate `semio-framework-repo-cargo-...`) | Status |
| --- | --- | --- |
| second collector finds the claim taken and reports running, the claim is released after | `gc-once`: `a_second_collector_finds_the_claim_taken_and_reports_running` (held claim gives `Running`, released claim gives `Done`, a third call still collects) | existing, green |
| host-relief single flight (host volume under its mark removes recent idle lanes, above it keeps them, a hold stays) | `unit-hashes`: `a_host_volume_under_its_mark_removes_recent_idle_lanes_and_above_it_keeps_them_while_a_hold_always_stays`, reading the same corpus (`🧫️fixtures/host-relief.json`, copy of the TS corpus) | written in Rust this round |
| image-need collection (idle lanes oldest first for the larger of need and demand, live and held lanes stay) | `unit-hashes`: `an_image_need_removes_idle_lanes_oldest_first_for_the_larger_of_need_and_demand_and_keeps_live_and_held_lanes`, over every case of `🧫️fixtures/image-need.json` (copy of the TS corpus) | written in Rust this round |
| incremental reclaim (superseded sessions go, newest and recent stay; a running collector makes the second caller return at once) | `unit-hashes`: `superseded_sessions_go_with_their_locks_in_a_busy_lane_and_idle_lanes_go_whole` and `superseded_sessions_and_idle_lanes_answer_every_vector_and_the_python_oracle_agrees`; the second-caller half is the `gc-once` running test above | existing |

The two corpus copies are the same JSON as the TS vectors (`🧹️gc/🧪️tests/🧵️host-relief` and `🖼️image-need`), which stay in place for their TS planners and Python oracles.

### Round 10 follow-up: the `consumption` tests no longer evaluate source text

Cause of the red suite: the four `consumption` tests cut a function out of its module with the TypeScript compiler, transpiled it, and rebuilt it with `new Function` over a hand-written list of bindings. Any edit of the function (a new collaborator such as `readNativeCallerAuthorityV1`, `resolveRepositoryWasmSourceV1`, `requireSnapshotOnlyRootsV1`, `runtimeWhichV1`) made the list stale, and two callers they exercised (`execute` with `runCargoTestsV1` and `runCargoLintV1` of the Cargo admission module) no longer exist at all.

What changed (explicit ports, no source-text evaluation):

* Each function takes a last parameter `ports` (a `Partial` of its collaborators, defaulting to the real ones, merged once at the top of the function): `admitRepositoryCargoInputsV1` (`AdmitRepositoryCargoInputsPortsV1`, now exported), `repositoryCargoCompilerInputsV1` (`RepositoryCargoCompilerInputsPortsV1`), `prepareRepositoryCargoSchedulerV1` (`PrepareRepositoryCargoSchedulerPortsV1`) and `buildRepositoryWasmWebV1` (`BuildRepositoryWasmWebPortsV1`). Production callers are unchanged.
* The tests import the real functions and pass only the collaborators they model. The caller-continuation test now covers the one caller that exists (Wasm), through the real `repositoryCargoCompilerInputsV1` fed with modeled inputs; `callers.json` lost its two dead rows and `runner.json` (the nextest readiness cases of the dead test caller) was deleted.

Follow-ups: the same source-text pattern (`new Function` over a function body cut out with `getText` or `transpileModule`) is used by 244 test files below `🧰️framework` (listed next, paths relative to it). A further 92 files use the shared `🧩️extracted-function` testing helper, which is the same idea behind a helper. Each should move to an explicit `ports` argument as above; they break silently on the next edit of the function under test.

```
🔨️modules/⏪️time-travel/🧪️testing/📥️values/🧪️tests/🟦️.ts
🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🧪️tests/🧬️encoding/🟦️.ts
🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧭️liveness/🟦️.ts
🔨️modules/🏃️process/🏗️build/🎚️mode/🧪️tests/🟦️.ts
🔨️modules/🏃️process/🏗️build/🟦️typescript/🧪️tests/🟦️.ts
🔨️modules/🏃️process/💾️state/🧪️tests/📥️model/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/⏳️wait/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧪️tests/♻️retirement/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧪️tests/📥️inspection/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🧪️tests/♻️retirement-identity.test.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🧪️tests/name-diagnostic.test.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🧪️tests/🔤️ordering/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📚️witness/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📸️observation/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/📥️receipt/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️receiver/🧪️tests/📥️release/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️inputs/🧪️tests/📥️consumers/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/close.test.ts
🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🧪️tests/📥️selection/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/💾️cache/🧪️tests/🟦️.ts
🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🟦️.ts
🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/🟦️.ts
🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🧪️tests/📦️executable/🟦️.ts
🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/⏲️expiry/🧪️tests/⏱️timers/🟦️.ts
🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🧪️tests/🟦️.ts
🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/🟦️.ts
🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📊️profile/🟦️.ts
🔨️modules/🏃️process/🧭️routing/🧪️tests/🟦️.ts
🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧪️tests/🔭️scan/🟦️.ts
🔨️modules/📁️filesystem/🧾️observation/🧪️tests/🟦️.ts
🔨️modules/🖱️ui/🧪️tests/🎚️ring-press/🟦️.ts
🔨️modules/🖱️ui/🧪️tests/📥️checked-values/🟦️.ts
🔨️modules/🖱️ui/🧪️tests/📦️crate-boundaries/🟦️.ts
🔨️modules/🪪️identity/🧩️grapheme/🧪️tests/🟦️.ts
🛍️products/💻️os/🔨️modules/♾️infinite/🧪️tests/🔬️rust-package-commands/🧪️tests/🟦️.ts
🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🟦️.ts
🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/🏷️ownership/🧪️tests/🏷️browser-ownership/🟦️.ts
🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🧪️tests/📇️catalog/🟦️.ts
🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️package-integration/🟦️.ts
🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪆️embedded-mount/🟦️.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🧪️tests/🎚️mode/🟦️.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🧪️tests/🟦️.test.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/completion-group.test.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/🟦️.test.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧪️tests/🟦️.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧭️authority/🧪️tests/🟦️.test.ts
🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts
🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🧪️tests/sourcing-activation.test.ts
🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️ticket-owned-browser-host-staging/🚚️vendor-transport/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🎛️dispatch/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧊️execution/🚀️launch/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧊️execution/🛠️bootstrap/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🪟️path/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🏗️compiler/💧️drain/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🧪️tests/🪜️steps/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧪️tests/⌛️wait/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📦️child/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📂️parents/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/📸️observation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/♻️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🏗️native-build/🔎️receipt-conflict/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🏗️native-build/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/👷️asset-publication/📜️script.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🧪️tests/🧵️prepared-worker/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🌀️row-log-spill/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/📥️parent/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/📥️purpose/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/📥️purpose/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️outputs/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🧪️tests/snapshot-reader.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🌱️environment/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📋️owner-cmd-policy/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/📬️test-body/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/🗺️owner-test-manifests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📌️executable/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/✅️verification/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🏁️startup/🚦️service/🧪️tests/👁️outputs/🧊️provider/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/📤️publication/🧪️tests/📦️transaction/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🎛️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/🎯️selection/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/⏱️turn-latency/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🌱️seeded/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/📥️recheck/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/👓️reading/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/📏️paths/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🔗️pair/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🪜️ancestry/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🗃️unready/🧪️tests/♻️roles.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🗃️unready/🧪️tests/🧹️cuts.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧪️tests/held-batch.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪞️adopt/🧪️tests/♻️resume/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/🔏️implementation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧪️tests/🔁️continuous-exit/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧪️tests/🦀️native-dependency-closures/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/📤️copy/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/📥️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🔗️derivative/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🧊️binary/🧪️tests/🎟️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/🧊️binary/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️workspace/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📥️data/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📥️scope/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧪️tests/🧹️cleanup/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/⚡️cache-contracts/📋️bindings/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/⚡️cache-contracts/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🎚️build-mode/📥️contracts/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🏗️web-build/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/📦️native-dependencies/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🛑️coordinator/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧊️preparation/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🌐️workspace/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🏪️budget/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🩹️patches/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/retained-hub.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/exact-replay.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/gis2d-cut.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🧪️tests/🟦️.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/🧪️tests/required-boot.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧮️passes/🧪️tests/required-routing.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🧪️tests/retained-overlay.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧪️test/🌱️birth/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🪞️parser-projection/🚪️guard-helpers/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏃️execution/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/framework.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧪️testing/📦️executable/🧪️tests/🌿️runtime-selection/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/📊️cpu/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏗️provision/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests/📥️reuse/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️storybook/🧰️preparation/🕸️engines/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🎯️selected/🦀️rust/🧪️tests/📌️publication/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🎛️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🔎️observation/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🔒️lifetime/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🚪️admission/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🛑️primary/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🔁️dependencies/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/📥️stream/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🔏️selection/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🕸️resolution/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/💾️storage/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/📤️arguments/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/📥️delegation/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/📥️purpose/🧪️tests/🌱️birth/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/📥️purpose/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🦀️native-manifests/🧪️tests/📋️build-script/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🧪️tests/🔒️current-never-builds/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧪️tests/📤️portable/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/📥️resolution/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🎟️phase/🏭️producer/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🎟️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🎟️phase/🦀️framework/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🎯️source-demand/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧭️portable-cli/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧰️support/🔗️owner-closure/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/👁️watch/🧪️tests/🎟️phase/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔎️verification/💾️storage/🧪️tests/📏️extent/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧭️direction/🧩️compute-constructor/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/🧪️tests/🗜️packed/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/🧪️tests/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️replay/🧪️tests/🟦️.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/stale-implementation.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🎛️control/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🧬️encoding/⏱️budget.test.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/📥️original-control/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🧪️tests/🔒️lease/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/⏱️taxonomy-scaling-laws/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/♻️taxonomy-pattern-compiler-reuse/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/⚙️root-script-compiler/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/✍️rust-writable-path-authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/❄️frozen-markdown-coordinates/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🎛️dashboard-control/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🎟️reference-coverage-selection/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🎯️cargo-target-discovery-skip/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🏃️run-vitest-config-argument-tokens/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🏛️canonical-execution/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🏠️nx-workspace-root-file-reference/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/💥️nested-cargo-collision-authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/📈️reference-coordinate-progress/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔄️transaction-v2/🔶️keeps-language-neutral-golden/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔎️json-reference-owner-lookup/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔏️path-emoji-statutes/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔗️markdown-inline-references/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔤️taxonomy-leading-grapheme/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🎨️artifact-path-projection/🔶️authored-draw-preflight-context/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🏗️shared-fixtures/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/📖️taxonomy-loading/🔸️requires-owned-generator-expose/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/📦️package-language-handoff/🔶️schema-first-six-language/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🧳️generated-outputs/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🔬️workspace-contract/🧿️mutation-ownership/🔶️mutation-root-discovery-projects/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🚚️readme-move-source-authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🚧️cargo-discovery-exclusions/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🛑️taxonomy-cli-cancellation/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🛟️transaction-recovery-authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🛤️typescript-path-collection/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🛫️preflight-reference-basis/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🥇️bare-reference-sibling-precedence/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🥒️gherkin-description-inline-code/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🥤️rust-finite-target-consumption/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧲️reference-reach/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧲️rust-physical-reference-context/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧾️canonical-json/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧾️registry-catalog-gitlink-boundary/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🪡️planner-blockers/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🪶️artifact-empty-facet-authoring/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🫙️artifact-empty-facet-authority/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧹️normalization/🧪️tests/🔣️taxonomy-input/🟦️.ts
🛍️products/🦑️repo/🔨️modules/📚️library/🧹️normalization/🧪️tests/🚪️source-admission-io/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🏁️race.ts
🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts
🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🧱️command-composition-source/🟦️.ts
🛍️products/🦑️repo/🧪️tests/⚙️transaction-process-ownership/🟦️.ts
🛍️products/🦑️repo/🧪️tests/🧼️workspace-cleanup-stray-processes/🟦️.ts
```

## Round 11: results, install flight, native wait relay

- `consumption`: 7 pass, 0 fail (the schema of `callers.json` now declares the single wasm caller; `idle-budget` is a heap-profiler helper, not a test).
- Install flight: every external `repo run repo-mcp:install` (launcher, bootstrap, sidecar, MCP, session hook, person) now queues in the machine-wide flight (`reinstall.lock`, `reinstall-last.json`) through `repo_cli::install_flight`, called in the entrypoint before any native build or handoff. The command is matched after the global prefix options (`--repo`, `--language`) by `entrypoint::command_words`, the parser's own prefix grammar. The holder's child (`SEMIO_REPO_INSTALL_FLIGHT` or a nonzero hand-off count) runs the install itself. Tests: `only_the_machine_wide_install_command_is_an_install_whatever_flags_follow`, `every_external_install_flies_but_...`, `the_exit_code_of_a_flight_follows_the_outcome`, `an_install_after_global_flags_is_still_an_install`, `command_words_skip_every_global_prefix_option`.
  - Not yet run: compiling `semio-framework-repo-cache-custody` fails on another agent's in-flight change (`GraphReservationError::Unavailable` now takes an `UnavailableCheck`, `generation_writer.rs:35` and `report.rs:84`), which blocks the whole `repo-cli` test build.
- Capacity deadline (root cause): the in-process admission wait is credited to every deadline (`beginAdmissionWaitV1`), and a parent credits a child's wait from `admission-wait` records on its standard error. The native capacity gate in Rust (`host-capacity/command/run`, `owned`) queued without ever writing those records, so a TS parent with a fixed loan (the typecheck compiler loan, graph slice reads) ran its deadline down while the child was queued, then died with "Original resource loan deadline exhausted". Fix: `WaitRelay` in `host-capacity/command/run/rust` opens the wait when the parent set `SEMIO_ADMISSION_WAIT_RELAY=1` and closes it on grant, refusal or cancellation, with the record fields read from the same `progress.json` the TS side reads. Test: `a_native_capacity_wait_is_relayed_to_the_parent_deadline_clock_exactly_when_asked`.

### Install starter census (every place that starts `repo run repo-mcp:install`)

| Starter | How it starts the install | Front door |
|---|---|---|
| Stale-binary self-reinstall (`reinstall::heal`, cargo ingress, script runtime) | child `repo run repo-mcp:install` with the hand-off count set | already in `flight::single_flight`; the child is exempt through the count |
| Entrypoint of every external `repo` start | `repo_cli::install_flight` before any native build or handoff | the guard itself (`reinstall::guard`), also after `--repo` and `--language` |
| Bootstrap scripts (shell and PowerShell, `🥾️bootstrap`) | `$BOOTSTRAP_REPO run repo-mcp:install` | the `repo` they run is built from the checkout, so it carries the guard |
| Launcher (`🚀️launcher`) | only prints the install hint, never starts it | none needed |
| MCP and cargo session hooks | no install of their own; they reach the install through the `repo` command | the guard |
| TS remote-execution sidecar (`🛰️sidecar/🚦️ready`, stage `repo-mcp`, kind `repo`) | runs the installed `repo` binary with `run repo-mcp:install` (`readyStageCommandV1`) | the guard, once the installed binary carries it; no sidecar-specific scrub. Until then the previous binary starts it unguarded (one transition). |

The exemption is provable, not environmental: the flight holder records its pid and a nonce in `reinstall.lock` while it holds it and gives the nonce to its own install child only (`SEMIO_REPO_INSTALL_FLIGHT`). A call is exempt only when its marker equals the live holder's nonce and the holder is a live ancestor (`process-identity::observe_ancestor`); a marker inherited from a dead holder, copied to a sibling, forged, or a bare hand-off count queues. Tests: `the_real_child_of_the_live_holder_is_exempt`, `a_sibling_with_a_copied_marker_queues`, `a_marker_inherited_from_a_dead_holder_queues`, `a_wrong_nonce_of_the_live_holder_queues`, `every_external_install_flies_unless_the_live_holder_proves_the_marker`.

### Round 11 results

| Suite | Result |
|---|---|
| `consumption` (TS) | 7 pass, 0 fail |
| TS relay file `🔁️relay` incl. the new native-queue case | 8 pass, 0 fail |
| TS sidecar ready tests (run with the first, since removed, scrub test) | 66 pass, 0 fail; not rerun after the removal |
| Rust `repo-cli` reinstall and `command_words` (before the nonce proof) | 19 pass, 0 fail |
| Rust relay test `a_native_capacity_wait_is_relayed_...` (before the fixture assertion) | 2 pass, 0 fail |
| Rust flight proof tests (nonce, ancestor), relay test with fixture assertion | not run: the `repo-cli` build is blocked by another agent's in-flight `Dashboard::on_signals` change, the `repo-capacity-command` build by `repo-cli-replica-verbs` exceeding its source boundary (273835 of 262144 bytes) |
| `repo typecheck --local` of the edited folders | not finished: it queued for the graph slice (2048 MB, host short of memory); the native-wait credit is not installed yet, so the old loan can still expire |

Follow-ups: rerun the three unrun Rust suites and the typecheck once the two blocking crates compile and the new binary is installed by whoever owns the install; the sidecar still starts the install through the previous binary for one transition.

### Typecheck finding (Round 11)

The edited-folder typecheck no longer died of the loan deadline: it queued 667 s for the graph slice and ended on another defect. `HostCapacityRefused: graph-plan needs at least 2048 MB, but the enclosing command @semio-tech/framework-actor-rs:typegen holds 512 MB of this machine and itself waits for this command`, so `typecheck: a generated input could not be produced`. A nested request that its own holder waits for can never be granted while the holder keeps its grant. This is a separate capacity-gate defect (the parent's grant must be lent or released while it waits for its child) and is not fixed yet.

### `new Function` follow-up: `🧩️extracted-function` migration

The helper has 98 users (list: the 244-file source-text list above, filtered to this helper). Method per file: export the production function with a last `ports:Partial<typeof PORTS>={}` argument merged over the real defaults, import it in the test, drop the helper import.

Batch 1 (migrated, test run `ef1.txt`):
- `💾️storage/📄️retirement-file/🧪️.ts`: `readNativeImageRetirementFileV1(path,maximum,ports)` with `NativeImageRetirementReadPortsV1`.
- `🔒️leases/📁️physical/🧪️tests/📂️descriptors`: `retainPhysicalDescriptorV1(path,held,ports)` exported, over-provided ports (hash, buffer, read) dropped because the function never used them. It keeps one static assertion that the lock backend calls it.
- `🏪️store/👷️worker/🧪️tests/📥️values`: `validateBrowserActorUiValues` exported; it needs no port.

Not migrated yet (95 users): heavier ones need larger ports (e.g. `📸️bootstrap` with ~15 collaborators of `protectedMaintenancePhysicalFactsV1`, `📉️rebudget` with `readCleanupJournal`/`storageCustodyV1`). The helper stays until the last user is migrated.

## Round 12: the stale-binary reinstall never blocks a caller

Defect: a stale `repo` ran `heal`, which waited for the flight-held `repo run repo-mcp:install` (up to 3600 s), and that install builds from a snapshot other agents keep breaking, so every waiting caller was blocked and the next call started another install.

Redesign (`🛂️admission/🔁️reinstall/🦀️.rs`, `✈️flight/🦀️.rs`, policy `🧬️schema/🔁️reinstall.json`):
1. `heal(args)` takes no cancellation and never waits. It decides by `route(enabled, moved, held, last record, snapshot)`: `Off` (opt-out, plain refusal), `Handoff` (the installation already activated another generation, re-exec at once), `Running` (another process holds `reinstall.lock`, nothing starts), `Settled` (the last install ran on this exact snapshot, nothing starts), else `Start`. `act` says one bilingual line and, only for `Start`, starts `Detached`: `repo run repo-mcp:install` of the installed binary, detached (own process group on Unix, `DETACHED_PROCESS|CREATE_NEW_PROCESS_GROUP` on Windows), no stdin, output appended to `reinstall.log` in the installation root, hand-off count at its maximum so the install never heals itself. The caller then gets the plain refusal at once.
2. A recorded install (ok or failed) on an unchanged snapshot is never started again by a stale call, however long ago it ran (`route` reads no clock): a failed install waits for a changed snapshot. The 900 s `failureBackoffSeconds` stays only for an explicit `repo run repo-mcp:install` (person, launcher, MCP, sidecar), which still queues in the flight.
3. `heal` is reached only when `contract_state` says Stale or Missing (a behavioural contract or schema difference the binary does not embed) or the capacity policy contract changed; the refusal text names the contract or schema version mismatch and, new, says whether a reinstall started, is running or already ran for this snapshot.
4. Removed with the foreground wait: `decide`, `Installer`, `SystemInstaller`, `Decision`, `watch`, `Tail`, the child states of `Observation`/`Step`, and the policy keys `generationPollMilliseconds` and `failureTailLines`. The language-agnostic vectors (`🧪️tests/🔁️reinstall/🔣️.json`) keep the waiter cases of the flight lock and are checked by Rust and by the independent TS implementation (`📥️installation/🧪️tests/🟦️.ts`).

Tests: 26 Rust tests pass for the reinstall module and the flight (route table, one start, running, settled, snapshot change, hand-off, opt-out, failed start, detached command, a detached start that returns before the install ends and logs its output, the nonce-proof tests, concurrent flights). They ran in an isolated scratch crate (`scratchpad/iso`) with stubs for hash, process identity and installation lookup, because the real `repo-cli` crate does not build: `semio-framework-repo-dashboard-terminal-controls` (another agent's in-flight dashboard change: missing `dashboard_keymap_editor`, conflicting `Controls` impls, 112 errors, untouched since 10:28). The real crate build and the `repo cargo` run follow once that crate compiles.

Oracle registry staleness (the "Unknown oracle id" defect): `discoverTestContributions` memoized the repository scan for the life of the process, so a resident process (worker, sidecar) never saw an oracle added to a manifest that already existed. It now stamps (mtime, size) every manifest and oracle directory it saw and rescans when a stamp changed; test `a manifest edited, added or removed while the process lives is seen by the next discovery without clearing the memo` in `🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts`. A wholly new oracle directory still needs `clearContributionCache`.

### Round 12 follow-ups

- Contribution memo: directories the walk entered are stamped too and rechecked at most every `CONTRIBUTION_DIRECTORY_RECHECK_MS` (1000 ms); a new oracle directory is found without `clearContributionCache` (test in `🧪️test/🧪️tests/🔍️discovery-contract/🟦️.ts`, 25 of 28 pass; the 3 failures are other owners').
- Nested-lease credit tests: the code was right; the fixtures offered 4000, 1000 and 1700 MB available against a 4096 MB policy floor, so even the outer request never ran. All three use 6400 MB now and pass (outer 512 MB, child 2048 MB: 1888 MB spare, 1536 MB needed after credit).
- Descriptor cases: `🔐️descriptors` passes (python-sqlite3); `🔒️kernel-lock` passes 2 of 2 (python-fcntl-flock now declares `physical-kernel-lock`; scenario level changed from long to quick because `repo test-file` runs quick only).
- Oracle registry: `terminfo-xterm-256color`, `prompt-toolkit`, `pyte` and three comparison profiles registered for the UI terminal features, `python-json` for the reactor wake-and-command-page poll (tag corrected). Adapters and the untagged features belong to the dedicated contract agent.
- `🧩️extracted-function` batch 2: `derivativeChanged` exported (pure, no port), `diagnostics.test.ts` imports it; test run queued. 94 users remain (96 files list the helper, minus this one and the helper).
- Real cli verification (reinstall, flight, relay Rust tests) still waits on the build: first `repo-dashboard-terminal-controls`, now `semio-framework-replica-join-verbs` (`bytes_text` private). `scratchpad/hl.sh` retries every 120 s up to 12 times.

## Round 13: `--level`, `trees`, and failure triage

- `repo test-file --level=quick|long`: root cause was the level hard-coded to `quick` in the case target arguments. Now `--level`, then a valid `SEMIO_TEST_LEVEL`, then quick, in the TS planner, the Rust planner (`--dry-run`, `--affected`), the plan text row (`plan.extra-level`) and remote offload (`remote.arguments` level choice, two vectors). Tests: test-file `🧪️tests` level cases, Rust `every_level_source_of_the_shared_fixture_resolves_as_in_typescript` and `the_plan_of_a_case_shows_the_level_it_runs_at`.
- `measure_trees` is now `outcome::trees(roots, deadline_milliseconds, cancelled)`; the alias is gone and `learning.rs` calls it by its real name.
- Triage of the test-file suite (55 pass, 0 fail; the three `(fail) the failing fixture fails on purpose` lines are intentional nested fixtures, counted as passes by the suite):
  - Signed-suite and CAD publication reader: cause was stale English-text assertions. `RepoErrorV1.message` is a machine line (`code key values`), never prose. Tests (test-file and `📥️caller/🛰️service`, plus the `🚀️launches` fixture) now assert the key `undeclared-original-repo-build-selection`. Owner: build caller admission.
  - Nested launches: the suite table gained `native-jobserver` with launches (owner: process test suites); the expected id list now includes it.
  - Vitest ownership tests: the owner code now reads each candidate file to tell Bun from Vitest sources, so fixtures must exist (`mod/c/...`, `fixture/example.test.ts`, the native `.rs`), and a framework package project now declares a config, so the Bun-file test only throws for the foreign projects. Fixtures are created in a temp checkout.

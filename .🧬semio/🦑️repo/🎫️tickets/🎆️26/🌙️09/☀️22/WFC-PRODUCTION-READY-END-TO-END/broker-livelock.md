# Cargo broker livelock (2026-12-14)

## Evidence
- Brokers 56254 and 58546 (`repo cargo`) spun at ~94% CPU for 40 min to 2h50m; wrapper children (`repo rustc`) idle in `Broker::connect` reader (`recvfrom`), no real rustc. Broker had ~14 threads only (2 waiters each), so no thread explosion.
- `sample` of 58546: hot thread is `serve` -> `Shared::schedule` -> `warden_state` (open/read/parse `state.json`, serde_json Value drops) in every waiter thread; the other `serve` threads sit in `Condvar::wait_timeout`.
- The warden state file (`~/Library/Caches/semio/host-capacity/warden/state.json`) was 2h old (stale), so `warden_state` returned `None`, although `repo capacity status` prints "no warden is running".
- 9.8 GB were free, `running_units == 0`, so only strict/physical-room waiters can be held.

## Root causes
1. Notify storm: `Shared::schedule` ended with `changed.notify_all()` unconditionally and every waiter calls `schedule` after each wake (holds mode). Each schedule woke all waiters, each of which scheduled again: a perpetual ping-pong with a state.json read + parse and a host memory call per round (the 94% CPU), also starving the accept loop and the heartbeat.
2. Deadlock in the availability law with an absent warden: `waited-out` and `alone` require `wardenLevel == calm`; a missing/stale warden gave `None`, so a unit whose estimate exceeded the free memory minus margin and unrealized share (or a strict/idle unit beyond `stallMilliseconds`, which does not rescue strict units) was never admitted, 'available' forever.

## Fix (`🛰️broker/🦀️.rs`)
- `schedule` returns whether it started a unit and notifies only then.
- New pure `effective_warden`: absent or stale warden counts as calm (it holds nothing).
- Tests (`🛰️broker/🧪️tests/🦀️.rs`): `a_missing_or_stale_warden_is_calm_so_an_idle_unit_can_wait_out_its_bound`, `scheduling_wakes_the_waiters_only_when_it_started_a_unit`. Shared availability corpus is unchanged (the law itself stays equal to the TypeScript reference; the Rust caller maps the absent warden).

## Actions
- Killed exact PIDs 56254, 56467, 56841, 56909, 56910 (58546 and wrappers 60217/60218 had already exited).

## Reinstall
The installed `repo` binary carries the old broker; the fix is live only after a rebuild/reinstall. Self-reinstall previously failed with "Undeclared original Repo build selection"; not attempted, installed binary untouched.

## Update after the fleet join
- Broker fix re-applied (`schedule` = `reschedule` + notify; waiter poll uses `reschedule`; `effective_warden`). Broker crate: 28 of 29 pass; `growing::a_waiter_whose_shared_growth_is_returned_is_refused_and_can_rebook` fails identically with the old waiter behaviour (cause open). Test helper `scratch()` now uses `/tmp` for long temp paths (fixed 14 SUN_LEN failures).
- Capacity gate: with nothing of ours running, the front waiter that waited past `overrideAfterMilliseconds` now starts alone at its minimum jobs even when memory is short, if no warden pause, not elastic/quiet and its least fits the available memory without the floor (`📏️decision/🟦️.ts`, `🎫️queue/🦀️.rs`, SQL oracle, scenarios in `native-cases.json`). TS decision tests (4) and the Rust decision crate tests pass; native-evaluator parity (`SEMIO_NATIVE_CAPACITY_EVALUATOR`) not run.
- Install: `repo run repo-mcp:install` publishes a new generation under `~/.local/share/semio/repo/g/` (old generations kept); not run, installed binary untouched.

## Final state
- Failing test cause: the fleet merge dropped the parent-memory refusal block from the waiter loop of `serve` (a waiting unit whose shared grant shrank was never refused). Restored; broker crate now 29 of 29 pass.
- Install: `repo run repo-mcp:install` (a 590 s `timeout` cancelled the first attempt; it needs to queue and build, run it without a timeout) activated generation 50ac5ad4… (previous 65af92e6… kept under `~/.local/share/semio/repo/g/`; rollback = restore `current.json` of that generation). `repo capacity status` works and `repo cargo --parallelism=1 -- check -p semio-framework-repo-cargo-broker` exits 0. A copy of the old `~/.local/bin/repo` seed is in the session scratchpad (`repo.backup`); the seed itself was not changed by the install.
- The installed generation was built before the parent-memory block was restored, so it contains the livelock and capacity-gate fixes but not that restored refusal block; a later reinstall picks it up.

## Capacity gate starvation (2026-12-15)
- Override condition: the front-waiter idle override (and the shrunk override) now counts only working grants (`hostWorkingGrantV1`: not `interactive-service`, not `quiet`; lent grants were already outside `active`). TS decision (`📏️decision/🟦️.ts`, merged onto the lane-charge version with `hostChargeViewV1`), Rust queue (`working_others`) and the SQL oracle (working count, drained-room bound) agree; scenarios in `📏️decision/🧪️tests/native-cases.json` plus a test in `📏️decision/🧪️tests/🟦️.ts`. TS: decision 15/15, lane-charge 7/7, idle-grant pass. Rust decision crate tests: not run (the gate refused cargo for memory; retry once memory frees).
- Install: the first reinstall failed on compiler-image headroom (rust image full; reclaimed by the coordinator), a later one on a missing workspace manifest of `🧰️js-runtime/📦️packages/🦀️rust` (another session). Generation 507447229c28 (05:32) is active; 1ac5bbc9 and 65af92e6 are kept for rollback.
- Open: with only the resident service running, waiters wanting 6.6 and 7.3 GB stay queued for minutes. They exceed the drained room (available + observed - floor, about 3.9 GB, because other applications hold the rest), so the memory override (bounded by `min(available, drainedRoom, drainedBudget)`, added by another session) never fires. Dipping below the floor, as agreed, means bounding the memory override by `availableMegabytes` alone; not changed here.

## Update 2026-12-15: install landed, Rust decision tests, long-running self-install investigation

### State
- The install landed (retry-loop attempt 5): generation `1185bba7...` is active; `507447...`, `1ac5bb...` and `65af92...` are kept for rollback. `repo capacity status` works and admits waiters.
- The Rust host-capacity decision tests ran after the install: exit 0, no failures.
- Open: a 7.3 GB cargo waiter cannot be admitted while other programs hold memory. The other session's drained-memory bound was deliberately kept (coordinator decision).

### Long `repo run repo-mcp:install` holding a 2580 MB `run` grant (runs 47226 12:55-14:09, 17968 14:09-15:03)
Evidence (run logs in `.cache/f/runs/20261215T125539036Z-47226-xs8xxg` and `...140939788Z-17968-o6xh0a`):
- Trigger: both are explicit `repo run repo-mcp:install` invocations (`run.json` command), not the background flight (the flight starts a install with the same command, but is rate limited by `automaticMinimumIntervalSeconds` 900 and `failureBackoffSeconds` 900; the source snapshot of the replica changes constantly, so a new snapshot is eligible every 15 min, and every explicit caller queues on `reinstall.lock` up to `maximumWaitSeconds` 3600).
- Both runs were admitted at once with `run: 8 job(s), 2580 MB reserved`, sized at 14% of the default from 15 earlier runs of the class (nested `run` calls are sized 46% of a single earlier run).
- The inner cargo plans `1 of 10 cores` ("the memory the machine admission reserved carries only this many rustc units"), so the whole workspace (~592 units, 333 compiled after 3200 s in run 2) is built on ONE core. That is slow, not idle: run 1 produced 574 artifacts in 3000 s and then none for 1200 s (final big units on one core, or a stall) before it was killed; run 2 was still progressing (333 units) when it was killed.
- The bun tree is at ~0% CPU by construction: the work runs in `repo cargo` / `rustc` children outside the bun subtree, so "bun at 0% CPU" does not show idleness. I could not prove a nested wait (no inner request was queued in the ledger at the time; `queue/` holds only the current waiters; the only artefact left is `growth-reservations/d7af...-q04dbd1.json`, an image growth reservation of 1.3 GB owned by pid 18695, a child of the second install, at 15:14 after it was killed).
- The existing flight watcher (`✈️flight` `judge_holder`) reports `Queued` for an install whose tree stands in the capacity queue and `Stalled` for one with no CPU gain over `stallSeconds` 300; it only tells waiters, it never releases the grant of the holder.

### Conclusion and proposal (not implemented: no direct evidence of the nested wait, and the replica is churning)
1. A `run` grant sized from history at 14% starves its own nested cargo to one core: the install should book its minimum from the declared class `repo-mcp:install` (not the 14% history of other `run` targets) or ask `cargo` for its own grant; otherwise it holds 2580 MB for ~70 min.
2. When the flight watcher reports `Stalled`/`Queued` for more than `stallSeconds`, the holder should lend its grant (`lentSinceMs`) so the queue moves, and the explicit caller should be given the record instead of installing again.
3. Self-reinstall already coalesces (one flight lock, one record per snapshot); the churn of the snapshot is what makes it retry every 15 min: raise the snapshot key to the closure manifest of the binary only (`closureManifest`) so unrelated churn does not trigger installs.
These need a ledger capture while an install idles (`repo capacity status` plus `queue/*.json` and the bun/cargo tree CPU) to be test-driven; none of this was changed.

### Implemented 2026-12-15: install floor and closure snapshot
- Proposal 1: `estimates.installFloorMegabytes` (4096, schema `🧬️schema/🔣️.json`, `🔣️policy.json`, type in `📏️decision/🟦️.ts`) is a plan floor of `repo run repo-mcp:install` in `🌡️host-capacity/🟦️.ts` (`planFloor`), so earlier runs of other classes cannot size the install down to 2580 MB. Test: `🌡️host-capacity/🧪️tests/🟦️.ts` ("the install of the repo binary is booked at its own floor ...") passes.
- Proposal 3: `flight::snapshot` hashes only the closure of the installed binary (`closure`: cli manifest module directories, path dependencies, `closureExtra`), the whole root when the manifest is absent. Test `the_snapshot_ignores_edits_outside_the_closure_of_the_binary_and_follows_those_inside` in `✈️flight/🧪️tests/🦀️.rs`.
- TS host-capacity test file: 24 pass, 4 fail (heavy invocation reduced grant, explicit capacity command waits, floor scales with machine memory, optional disk recovery). Verified NOT mine: on a copy of the framework tree in the scratchpad with only my floor change removed, the same 4 tests fail identically (Expected 2 jobs / Received 1 etc.). They belong to another session's changes.

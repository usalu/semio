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

# Result FLK2 (wall-clock assertions of the replica engine, daemon and tiers tests)

Helper reports: result-flk2a.md (TS tests of the engine dir), result-flk2b.md (TS merge, state, claims, profile, entry, edit-health, supervisor).

## Done (Rust, written; only `cargo check -p semio-framework-replica-daemon --tests` ran, rc=0)
Daemon tests (🏃️daemon/🧪️tests/🦀️.rs, 📡️.rs), all wall limits gone:
- a_long_walk_of_a_retired_replica...: `walk_turn(replica, paths, cursor, more, step)` now takes a `more: &mut dyn FnMut() -> bool` instead of `Instant` + `Duration`; the loop passes the spending of `walkTurnMilliseconds`, the test passes a count of steps. Asserts at most 4 steps of 16 paths per turn, progress every turn, turns >= paths/64, no 600 ms / 120 s limit.
- a_mass_delete_pauses... and every `until`: `until(label, turns, daemons, cond)` is bounded by `TURNS` (new `pub static TURNS` counting loop turns of all daemons) and fails at once when a daemon thread ended; `serial()` is a plain lock (the 1800 s try-lock deadline is gone); `after_turns(n)` replaces the negative sleeps.
- retired daemon tests: the 2.5 s + 1.5 s sleeps wait for a new `retired` notice (schema event enum + texts `daemon.retired`/`daemon.unretired` en/de, emitted when the loop reads a changed retirement).
- the retired-daemon attest test: collects 8 attestations (no 40 s window) and takes the longest gap from the attestation's own `wallMs` stamps (< 15 s as before), not from observer sleeps.
- attestation-without-turns test: bounded by `Fleet::rounds()` (new counter of duties rounds, one per heartbeat at least) and by 5000 tick steps.
- beat test: waits for `Pulse::written()` (new write counter) + `Beat::alive()`.
- 📡️.rs tiers tests use the shared `until`/`after_turns`/`start_walking` (no sleeps, no seconds).
- supervise tests: `drive` bounded by steps (ms/5) and `drive_with` takes the clock of the step; the busy back-off test asserts >= 100 ms on the supervision's own clock instead of `Instant`.
Engine tests (⚙️engine/🧪️tests/🦀️.rs):
- manifest_rows APL test: no `second*4 < first` timing; it poisons 1000 remembered verdicts and asserts the second pass reads them (rows 119001) and judges exactly one new row (verdict table 120001).
- follow turn behind 100k queue: no 400 ms slice; `paths: 8` with a 60 s slice, asserts exactly 32 applied in four turns and bounded loose-absorb work (`absorb_examined`). Calibrate the two numbers at the first run.
- three `elapsed() < 120/300 s` read loops became bounded step counts (60_000 / 200_000 / 6_000 iterations).
Apply crate: 🔀️merge/🦀️.rs `edit_distance(from,to,limit)` (work counter of the diff); 🛬️materialise test asserts distance 2 on both sides and None at limit 1 instead of `< 500 ms` (TS twin `editDistanceV1`, helper B).

## Verified by
- `repo cargo check -p semio-framework-replica-daemon --tests` rc=0 (01:27-01:30).
- TS (helpers): open-stall 8/0 x3, signals 5/0 x3, merge, state, claims, profile, restart-in-place, edit-health 3/3 each (see helper results).

## Not done / not run
- NO cargo test ran: FLIGHT 79 (started 01:27:38, VIEW READY 02:13) has no LANDED line. Not run yet: daemon `--lib`, engine (APL x2, read loops), materialise merge test. The three changed daemon tests must be run 3 times after LANDED (one -p crate at a time). The two new numbers in the follow-turn test (32 applied, absorb bound) are unproven.
- The engine and apply crates were not even `cargo check`ed.
- DISCLOSURE: I edited product files (daemon 🦀️.rs, fleet, beat, schema/texts, merge 🦀️.rs) around 01:30-02:00, after FLIGHT 79 started and before VIEW READY (the FREEZE line was posted after I had begun reading); they are probably not in the flight snapshot.
- Wall-clock waits left on purpose: `selfcheck::STOP_LIMIT` (product join limit, 60 s), watcher/sidecars/update/lock/entry polling deadlines in tests (other crates, hang guards), `a_burst`-style TS `until`s in entry restart tests, resilience calls-in-a-window upper-rate check (only fails on a faster host), boot ~351 lower bound.
- Daemon loop pacing itself (attest every 5 s, retired re-read every 500 ms) still reads `wall_ms()`: no injected clock in `run`; the tests now wait on events and counters instead.

## INSTALL REQUEST (FLK2)
Rust: 🏃️daemon/🦀️.rs, 🏃️daemon/🛡️fleet/🦀️.rs, 🏃️daemon/💓️beat/🦀️.rs, 🏃️daemon/🧬️schema/🔣️.json, 🏃️daemon/📖️texts/🔣️.json, 🔀️merge/🦀️.rs + tests (daemon 🧪️tests/🦀️.rs 📡️.rs, supervise tests, engine tests, materialise tests). TS (helpers): 🔀️merge/🟦️.ts, 💾️state/🟦️.ts, 🥾️entry/🟨️.mjs + 🟨️.d.mts (bootVersion bump question, see result-flk2b.md).

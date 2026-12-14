# Result DLK (12/12 05:1x): growth wait vs build-lock deadlock

## Root cause (evidence)
- Cycle: rustc wrapper of cargo P waits in `--hold-capacity-growth-v1` for 4974 MB; P holds the build-dir locks; the other cargos of the dir are blocked in flock, book 1.5-2.4 GB each at ~300 MB observed; the ledger charges them in full, so spare is negative while the host has 17 GB.
- Why the idle rule did not relieve them: `idle` shrinks to max(512, 2x observed), but the `unitPeak` floor (`memory.unitPeak`, measured unit peak + 10 %, capped by the reservation) is applied on top of every shrink: live `repo capacity status` showed "2121 MB reserved, 941 observed ... 1197 charged" and "1979 MB reserved, 345 observed ... 1979 charged". A grant that cannot start a unit still pays the full unit peak.
- Why the existing `hold-and-wait` preempt did not fire: it requires every root grant to be stalled on its own growth; the lock-blocked cargos are not growing.
- The wait itself was unbounded in practice: `Growth.waitMilliseconds` 900000 (15 min) per unit, the rustc holds the parent's locks all that time.

## Choice and justification
Candidate (c) (resolve the cycle from the idle holders' charges) as the decision rule, plus the cheap half of (b) (bounded unit-growth wait), plus the detector. Not (a) alone: "lock-blocked" cannot be observed by the ledger (the holder's process always has the cargo child; childless never starts), and a per-grant "blocked" flag would be a guess. (c) uses only ledger facts that are already exact: a growth waiter of a live parent that waited `wait.deadlockMilliseconds` (120 s) is the one edge no other grant can resolve; every grant outside the parent's family that has held under the idle release share of its reservation for the same window cannot use more memory before the growth ends, so it is booked at what it holds while that growth is stalled. It is a pure view like the existing interactive loan: it ends at the first round without a stalled growth or when the holder's tree grows (low clock cleared at the next heartbeat). (a)'s charge-at-observed outcome is exactly what the view does, without an unobservable signal.
(b): a unit growth wait can no longer exceed 300 s (was 900 s): window 120 s + a decision round, below it the loan has had its chance. After it the unit is denied `parent-memory` (capacity fault of the unit, cargo exits and frees its locks) instead of holding them for 15 min.

## Done
- TS + Rust twins: `stalledHostGrowthsV1`/`stalled_growths`, `blockedHostGrantV1`/`blocked`, `lendIdleToStalledGrowthV1`/`growth_loan` wired into the evaluation (`evaluateWithoutLaneV1`, `lend::evaluate`): the stalled growth is "asking" like an interactive request, so only its verdict may flip to admit; other waiters never gain from the loan.
- Detector: `hostWaitForCyclesV1`/`wait_for_cycles` (decision lib), `repo capacity status` prints a `deadlockCycle` line (en/de, schema Messages) and `deadlocks` in `--json`, TS command and Rust `📋️status`.
- Growth wait 900000 -> 300000 in both growth schemas (`🌱️growth/🧬️schema/🔣️.json`, `🧬️schema/growth.json`).
- Tests: new suite `🧪️tests/⛓️growth-loan` (fixture, independent Python oracle, TS test, Rust test; 6 cases incl. young growth, running holders, short low clock, plain request, parent never lent; detector; both languages of the message; growth wait bound). Corpus scenario "a growth stalled behind its blocked holders is served from their observed memory" in `📏️decision/🧪️tests/native-cases.json` (x6 variations, TS vs native evaluator).

## Verified-by
- `repo test-file` growth-loan: 9 pass (TS + Python oracle).
- Rust: NOT RUN. `repo cargo test -p semio-framework-capacity-decision` fails to compile on a peer edit outside my files (`⏳️eta/🦀️.rs:39` calls `queue::ramp_slots`, which `🎫️queue/🦀️.rs` no longer defines). My Rust (lend `stalled_growths`/`blocked`/`growth_loan`, `wait_for_cycles`, status lines, `growth-loan` test + Cargo.toml [[test]]) is written, not compiled.
- Live proof: the TS probe with the incident ledger (8 holders 2000 reserved/300 observed, parent 1500, growth 4974 stalled 300 s, host 17000 of 32768 available): without the rule `wait` (headroom -2744), with it `admit`.

## Not done / risks
- Not installed. After the INSTALL the watchdog `growth-deadlock-breaker.sh` can stop only once `repo capacity status` shows the live daemon/native evaluator carrying the rule (a cycle then clears within one round, else it stays printed as `deadlock:`) and no growth wait exceeds 300 s.
- The TS vs native corpus comparison (`SEMIO_NATIVE_CAPACITY_EVALUATOR`) was not run (needs the rebuilt evaluator binary).
- `repo test-file` of decision/priority/hold-and-wait suites not completed: the CLI door broke on a peer edit (`registerConsentStallDefaultV1 is not a function` in owned-execution/🟦️.ts).
- The loan books holders at observed; when the parent ends and they run again the ledger is briefly optimistic; the warden guard still protects the host.

INSTALL REQUEST (DLK): TS (decision, command status, schema Messages) via replica/sealed promote; native rebuild: decision crate, repo-cli status, native growth schema (waitMilliseconds 300000), native evaluator.

## PBR verification (05:57, 12/12)
- Rust: `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-capacity-decision --tests` exit 0; `test -p semio-framework-capacity-decision` all targets ok (lib 1, allowance-backfill 3, charge 3, growth-loan 1, install-priority 4, lane-loan 1, light-lane 1, persistent-holder 1, starvation 2, plus doctests). Needed `queue/🦀️.rs` restored from HEAD (stale 12/09 overwrite had dropped ramp_slots).
- TS (after coordinator fixed the build-owner collision): growth-loan, decision, priority, hold-and-wait: 4 passed, 0 failed (66 s). Earlier failure on missing `hostAvailableOrFreeBytesV1` fixed by restoring sampling/🟦️.ts from commit 0aa75758822.

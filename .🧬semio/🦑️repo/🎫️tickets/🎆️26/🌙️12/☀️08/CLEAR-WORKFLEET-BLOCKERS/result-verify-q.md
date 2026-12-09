# Result verify-q

## 3. step-overdue (11 of 22 failing): FIXED, 22/22 pass
Not load, not capacity-f. Deterministic and pre-existing. I instrumented `run` and printed the result of the stage:
`spawnFailed:true`, tail `no repo binary below <fake home>` after ~5 s (the 5 s is the test's wait loop, then ENOENT on `running.json`).
Cause: `readyRepoBinaryV1` (`🚦️ready/🟦️.ts`) only accepts a `repo` whose `--version` names a launcher at least `minimumLauncher`
(`🚀️launcher/🔖️current/🔣️.json`, currently 1.1.0; a bootstrap seed never qualifies). The fake `repo` scripts written by `fakeHome` in
`🧪️tests/🪜️step-overdue/🟦️.ts` answered nothing to `--version`, so no wrapper was ever launched. The wording change of capacity-f is not involved
(the "sent no signal" vanished test failed identically before the wording change).
Fix (test only, no production change): `fakeHome` inserts after the shebang `[ "$1" = "--version" ] && { echo "repo launcher <minimumLauncher>"; exit 0; }`
(same pattern as the existing line 356 of `🚦️ready/🧪️tests/🟦️.ts`), `minimumLauncher` imported from the launcher policy JSON.
No fixed wait was needed: running.json appears immediately once the launcher check passes. Temporary debug print was removed.
Verification: `repo test-file .../🚦️ready/🧪️tests/🪜️step-overdue/🟦️.ts` -> 22 pass, 0 fail (223 s).

## 1+2. Rust compile/test: NOT RUN, `repo cargo` ingress refuses
Every `repo cargo` call (CLI and MCP, any crate, even `check -p semio-framework-hash`, `--fresh-lane`) ends after ~3.5 s with
"Repository Cargo cannot start natively: the registered Cargo tool, the launcher, the registry or the working directory was refused before any
capacity decision" (exit 2; the capacity refusal text is empty, so it is thrown before `tool_admission`, i.e. `try_light_exec` returned None
in `⌨️command/🦀️cargo/🦀️.rs:114`). `repo tools exec cargo -- --version/metadata` works; a differing env (TMPDIR, CARGO_*) does not reproduce it.
It worked for the coordinator at 13:36 and for peers up to ~14:00 (store-r1 batch1 produced 1.5 MB of compile output); from ~14:02 it fails for
everyone (store-r1 `batch3.txt`/`batch4.txt` show the same refusal). Once at 13:56 the host guard instead refused with 7.3 GiB free on `.cache/b/r/m` (critical <8 GiB), now 16 GiB.
Failed calls also leak lanes ("15 of 32 lanes held", growing). Needs the coordinator/disk-o/mcp lane: find what changed ~14:00 (candidates: workspace namespace `Drifted` via
`prepare_workspace`, the `Cargo.toml` member additions at 13:58, or a pin/registry change); I could not instrument the 236 MB binary.

Static review instead (no compile): crates `semio-framework-capacity-decision` (queue `🎫️queue/🦀️.rs`, run-slots rule), `semio-framework-capacity-run-request`
(`🧭️run/policy.rs` line 134, test `run_operations_carry_the_reduced_start_...`), `semio-framework-repo-fleet-status-reader-signals` (`🏛️sealed/🦀️.rs`, crate via `#[path]` in `📊️signals/🦀️.rs`).
Types and helper calls check out against the trait/API definitions (`Value::has/optional/text`, `Request::booking -> Result<u64>`, `Json::as_bool`, `entries` return tuple consumed consistently in `read`),
no error found, but this is NOT compiler proof. Rerun when cargo is healthy:
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --tests -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-repo-fleet-status-reader-signals`
then `test -p <crate>`; native-vs-TS parity: `SEMIO_NATIVE_CAPACITY_EVALUATOR=<built evaluator> repo test-file` on `📏️decision/🧪️tests` (not run).

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🪜️step-overdue/🟦️.ts`

## Round 5: Rust items after the reinstall (2026-12-08, one cargo call at a time)

Passing:
- custody test (`custody_is_lost_only_after_the_custody_window_not_after_the_lock_wait`) and `semio-framework-capacity-ledger`: 35 pass.
- `semio-framework-capacity-decision`: compiles; the lib has 0 tests (its tests live in `capacity-run-request`).
- `semio-framework-capacity-run-request`: 14/14 pass after fixture updates.
- `semio-framework-repo-fleet-status-reader-signals`: 4/4 pass (promote-p sealed reader).
- `check -p semio-framework-repo-cli --tests`: exit 0 (cargo-t's exec `needs_workspace` gate and script-runtime typed refusals compile; only unused-import warnings from peers).

Fixed (cause: a peer raised `memory.floorBasisPoints` 1250 -> 2000 in `🔣️policy.json`, and capacity-f's `minimumMegabytes` 2304 for run/run-many/affected; the fixtures still carried the old numbers):
- `host-capacity/🎫️gate/🚪️selection/🧪️tests/plan-policy.json`: run-many `minimum` 3584 -> 2304; show `booked` 2964 -> 2862 (4500 - 20% of 8192).
- `host-capacity/📏️decision/🧭️run/🧪️tests/cargo-tools.json`: `request`/`one`/`preferred` of all 8 cases re-derived from the real output (floor 2048 -> 3276 on 16384 MB, preferredJobs 3 -> 2 where the floor binds, high-learned per-job 4096 -> 3745); `prepared.json`: plan floor 2048 -> 3276 for the 16384 MB rows.
- `capacity-run-admission` `policy_sized`: 4/4 pass.

Still failing in `semio-framework-capacity-run-admission` (17 pass, 3 fail), all in a peer's uncommitted in-flight work, not caused by capacity-f or the custody change:
- `retained_scheduler_reserve_and_unapplied_idle_loans_stay_effective`: row "a quiet grant defers a request that only fits by reclaiming a loan" (new `loanOnly` row in `decisions.json`) expects `loan`, gets `admit`. `pick` now treats `competing_ownership` as loaned, but `evaluate_unloaned` still admits the same jobs/memory, so the lend/queue decision does not yet distinguish a quiet grant.
- `cancelled_native_request_conserves_the_active_shared_upgrade` (`🧪️tests/🦀️.rs:265`): expects `Wait::Loan` then Cancelled; same `loaned` path, same root cause.
- `stress::many_concurrent_processes_pass_the_gate_while_a_peer_reclaims_silent_rows` (new `stress.rs`): "a live row was reclaimed" (waiter rows reclaimed while their owners are alive).
Files in play (peer-modified, not mine): `🎫️gate/🚪️selection/policy.rs` (`loaned`, `without_vanished`), `🧪️tests/{stress.rs,vanished.json,decisions.json}`. The owner needs to finish the quiet-grant branch in `📏️decision` (lend/queue) or relax the rows.

NOT RUN: native-vs-TS parity. `cargo build -p semio-framework-host-capacity-tests --bin host-capacity-evaluator` was refused twice by the compiler broker ("compiler needs 4096 MiB but its parent memory grant allows 2048 MiB", host load ~40, 5 running): "NOT RUN (capacity, retry later)", no compile error. Next: build that bin when the host is calm, then `SEMIO_NATIVE_CAPACITY_EVALUATOR=<bin> repo test-file host-capacity/📏️decision/🧪️tests/🟦️.ts`. Note the parity fixture `native-cases.json` was also edited by a peer today.

## Round 6: quiet-grant / upgrade `loaned` path finished (claimed `🎫️gate/🚪️selection/` and `📏️decision/`)

`capacity-run-admission`: 21/21 pass (was 17/21), assertions untouched.

Semantics inferred from `decisions.json`, `vanished.json`, `stress.rs`, the HEAD version of `try_wait` (which answered `Wait::Loan` unconditionally on any competing ownership) and the TS twin (which has no unloaned view; `evaluate_unloaned` is Rust-only, TS has `evaluatePaidGraphHostCapacityV1` for the paid graph):
- A request waits `Loan` only when the loaned view admits something the physical view does not, or when a queued transition (upgrade, growth, rebuild, holder, inherit, lent request) is ahead of it.
- `📏️decision/🦀️.rs`: new `physical()`; `evaluate_unloaned` now charges a quiet forecast grant its whole reservation like a retained grant (the quiet idle shrink exists only in the loaned view). This fixes "a quiet grant defers a request that only fits by reclaiming a loan"; the rows "quiet/lent grant does not block a request that fits beside it" still admit.
- `🎫️gate/🚪️selection/policy.rs`: new `transition_ahead(roster)` (the waiter half of `competing_ownership`); `pick` answers `Wait::Loan` when it holds or the physical view differs. Fixes `cancelled_native_request_conserves_the_active_shared_upgrade`.
- `stress::many_concurrent...` passes with the existing `keep_waiter` heartbeat and `without_vanished` (it was failing only because the earlier run predated them being compiled in).
Coordination with key-u (non-resident b74464 reservation): key-u owns `💳️charge`, `🤲️lend`, TS `📏️decision/🟦️.ts` and the new `memory.unobserved` window (null-observed grants shrink to a keep after a declared age); I own `policy.rs` and `evaluate_unloaned`/`physical`. The loaned view inherits key-u's shrink through `charged`, the physical view keeps the full reservation, so a waiting request is admitted via the loaned view and `pick` converts it to `Loan` only if the physical view disagrees. Not yet re-run together with key-u's charge change (their cargo runs were queued).
Caveat: two real-host tests (`real_host_decision...`, `real_policy_run_holds...`) hit `Deadline` once under host load 50 / swap warn; they pass on a calmer host (in the final run).

Parity run: build of `host-capacity-evaluator` waits for the repo install (reinstall in progress); retry pending.

Parity retry: `repo cargo build` of the evaluator waited 1400+ s for the repo install (someone else reinstalling), not for the broker; stopped. Still NOT RUN; run `repo cargo ... build -p semio-framework-host-capacity-tests --bin host-capacity-evaluator` then `SEMIO_NATIVE_CAPACITY_EVALUATOR=<bin> repo test-file .../📏️decision/🧪️tests/🟦️.ts` once the install is done.

## Round 7: after key-u's install (parity + re-run against `memory.unobserved`)

- Evaluator built (key-u's growth port admitted it; no broker refusal). First parity run found a real native-vs-TS divergence: scenario "a session-limited request is admitted when the competing session's request cannot use the free memory". TS `sessionLimited` (headable) counts a competing session only if its least request fits `min(roomObserved, roomBudget)`; Rust `headable` passed `room = None` to `competitors`. Fixed in `📏️decision/🎫️queue/🦀️.rs` (headable now passes `Some(b.observed.min(b.budget))`). Parity then passes locally: 4 pass, 0 fail (the native test is `skipIf` without the env var, so a run on a fleet worker only shows 3 tests: `repo test-file` has no force-local flag; rerun until the line says "ran HERE").
- `capacity-run-request` 14/14, `capacity-decision` 0 tests (compiles), `fleet-status-reader-signals` earlier 4/4.
- `capacity-run-admission` against key-u's charge change: 21 pass, 1 fail. The failing row is NEW (added to `🎫️gate/🚪️selection/🧪️tests/decisions.json` at 21:43 by an unidentified lane, no claim): "a new request that fits is admitted while an upgrade that cannot fit waits" (held quiet 512 MB run grant, upgrade waiter with `minimumMegabytes` 9000 on 9000 available, new 256 MB request; expects admit, gets `memory`). Cause: the upgrade is admitted at 4 jobs / 5556 MB by the plain fits loop (`need(4)=2048+4*877 <= room`), which ignores `minimumMegabytes`, so it takes the whole room before the new request. The fix is a queue semantics decision (an upgrade whose `minimumMegabytes` cannot be met must not be admitted at fewer jobs while it is not alone, in both `🎫️queue/🦀️.rs` and TS `decideHostCapacityV1`). I tried making the override path yield to a later fitting waiter: it is not the path that admits, so I reverted that edit (no change left in `📏️decision`). Needs its author or the coordinator.
- Real-host tests (`real_host_decision...`, `real_policy_run_holds...`) hit `Deadline` under host load ~53 in one run, pass in another: environmental.

## Round 8: `minimumMegabytes` is a hard floor (coordinator decision), parity vector, TS decision tests

- Rust `📏️decision/🎫️queue/🦀️.rs`: new `allotted(candidate)` = `minimum` unset or `need(candidate) >= minimum`; the plain fits loop and `memory_fits` require it. TS `decideHostCapacityV1` (`📏️decision/🟦️.ts`): identical `allotted(jobs)` in the candidate loop and `memoryFits`. An upgrade with `minimumMegabytes` 9000 on 5724 MB of room now waits and later waiters that fit proceed; the override path is unchanged.
- Shared parity vector in `📏️decision/🧪️tests/native-cases.json`: "an upgrade below its own minimum waits and a new request that fits proceeds". Native-vs-TS parity: 4 pass, 0 fail with the rebuilt evaluator, run "HERE" (repeated `repo test-file` until the output shows no "ran on <worker>"). A force-local `repo test-file` option was NOT added: it spans the operations catalogue, the Rust command, the test-file runner, both help fixtures and the generated runtime JSON, so it is not cheap; the repeat-until-local workaround stays.
- `capacity-run-admission`: 22/22 on two consecutive full runs. The remaining flake was in `stress.rs`: the reclaimer read the boot anchor before scanning grants, so it could judge a grant written after the anchor was reconciled against the stale anchor. It now reads the anchor after reading each grant (the only race-free order, because the gate reconciles the anchor before writing a grant); assertions unchanged.
- TS decision tests (52 files that import `decideHostCapacityV1`/`evaluateHostCapacityV1` under `host-capacity/🧪️tests`): all `.ts` suites pass except `🚦️starvation`, which failed 3 tests before my change too: the uncommitted session-room clause (`competitors` only counts a waiting session whose least request fits the free room, in TS and now in Rust; its vector "a session-limited request is admitted when the competing session's request cannot use the free memory") contradicts tests whose competitor (9000 MB) could never use the room. Rewrote those three scenarios so the competitor fits the room but cannot be admitted (it is blocked by an `exclusiveKey` held by another grant), keeping the contract assertions: 8/8 pass.
- Still failing, not investigated: 5 `🥒️.feature` repo-case suites in `host-capacity/🧪️tests` (`🧾️blockers`, `🤫️quiet`, `🕰️stale-sample`, `🌤️followup`, `🔼️upgrade`; 100-170 s each, failing before and after, `🌤️followup` lacks `@mode-*` tags as noted earlier).

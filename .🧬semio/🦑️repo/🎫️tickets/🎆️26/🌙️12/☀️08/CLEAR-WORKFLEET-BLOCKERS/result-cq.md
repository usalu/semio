# result-cq: capacity admission is measurement-based (lane CQ, 2026-12-10)

## Findings (3 samples of `repo capacity status --json`, scratch in `🗑️generated/cq/`)
- g1-server (32 GB, 10 cores): 11 grants reserved 23372 MB while their trees held 3761 MB. Four cargo wrappers were never measured (their tree is credited to another grant) and were charged their whole reservation for their whole life.
- Why waiters waited: (1) unmeasured/overlap-credited grants charged in full (`unobserved` window was 15 min); (2) `rampIdleKeepMegabytes` 3072 kept far more than cargo wrappers peak at (430-700 MB); (3) ramp slots were a constant 2 regardless of host size (7 fit on 32 GB), giving the "learned reservations still growing" hold; (4) one aged 5888 MB graph-read `command` at the head of the line (legitimately measured peak); (5) four cargo wrappers blocked at 0 % CPU (likely the cargo build-dir lock) hold grants 8-45 min (hold-and-wait); (6) test-file also waits in the separate promotion queue (baseline run-slots test: 8:41 wall).
- Status had no ETA nor who-waits-on-whom.

## Done
- Charge: grants never measured after `unobserved.afterMilliseconds` (now 300000) are charged the unobserved bound in committed/kept/blockers and no longer hold a ramp slot (`hostIdleAtGateV1`); ramp-idle keep 3072 -> 1024; ramping grants with a learned class curve are sized by the curve after the idle window. TS (`📏️decision/🟦️.ts`) and Rust twin (`💳️charge`, `🎫️queue`, `🧾️blockers`).
- Ramp slots scale with the host (`hostRampSlotsV1`, 32 GB -> 7; Rust `queue::ramp_slots`).
- ETA and attribution: `📏️decision/⏳️eta/{🟦️.ts,🦀️.rs}`; `repo capacity status` JSON gets `queue` (per waiter: reason, short MB, eta, basis, releasedBy, blockers) and a `waitReport` line per waiter, en+de (Messages in schema, status schema `WaitReport`).
- Replay of the recorded decisions with old vs new code and policy: committed 18.8 GB -> ~13.4-13.8 GB; headroom -1455/-35/-222 MB -> +378/+651/-222 MB; one waiter of sample 2 is admitted that waited before. The remaining blocker is the 5888 MB head-of-line graph-read booking.
- No x-contract change by CQ. My schema edits are `Messages` and prose only. A diff of the contract definitions against git HEAD shows exactly one changed one, `Evaluation` (+ optional `chargedMegabytes`, `laneMegabytes`), written by someone else at 04:42; that is what stales the installed binary.

## Verified by
- bun, run: `🧪️tests/⏳️wait-eta` (4, Python oracle, en+de), `🧪️tests/🎢️ramp-slots` (5, Python oracle + live-sample fixture), `🚪️gate` (41), `🪨️unit-peak` (6, oracle fixed to read 1024), `💤️idle-grant` (8, contrast availability 7000 -> 6500 because the shrunk keep now frees more), plus the other ~60 host-capacity bun suites pass.
- Pre-existing / not mine, still failing: `⚖️fair-admission` (2) and `🚦️starvation` (1): shipped `wait.headOfLineMilliseconds` is 1800000 vs aging 300000 in HEAD policy; `🔁️reexec` protocol names; `👻️orphan` pipe test.

## Not done / written, not run
- Rust: `⏳️eta/🦀️.rs`, charge/queue/blockers edits, status `wait_line`/`queue`, the new `[[test]]` twins `wait-eta` and `ramp-slots` are **written, not compiled or run**: every `repo cargo` is refused on the stale contract until the reinstall lands. After IN2's install run `repo cargo -- test -p semio-framework-capacity-decision` and the repo-fleet-status-readers/status tests.
- Native status parity test (`⌨️command/📋️status/🧪️tests`, skipped without `SEMIO_NATIVE_CAPACITY_CLI`) and `native-cases.json` entries for ramp slots: not added.
- sqlite oracle (`🔮️sqlite`) still reads `policy.memory.maximumRamping` in SQL: not switched to `hostRampSlotsV1`.
- Head-of-line graph-read booking (5888 MB) and cargo wrappers blocked on the build-dir lock (hold-and-wait): follow-ups. Promotion-queue wait for test-file untouched.
- Coordinator's long-term ask (a contract bump must never block a running fleet: installed binary serves with its embedded contract on a versioned ledger file, new contract takes over atomically at install): not started.
- Queue-wait after measurement on the live host is not possible until install; the replay above is the offline measure.

## Addendum: a contract bump never blocks a running fleet (coordinator task)
Done (Rust, **written, not compiled or run**: `repo cargo` is refused until the install, which is the very problem; desk-checked every symbol):
- `🌡️host-capacity/⌨️command/📜️contract/🦀️.rs`: `served(root)` = the checkout policy when this binary reads its contract, else the policy and schema it embeds (sealed copy); `stale(root)` says which. Every admission site (`tool_admission`, `repo capacity run` worker, supervisor, inherited grants, status, idle) now uses `served`, so none refuses for `contractChanged` any more.
- `⌨️command/🦀️cargo/🦀️.rs`: a stale contract only starts/continues the background reinstall (`heal`) and the call runs; `policy_admitted` is removed (its refusal path is gone). The three background-install lines (en+de, `🔁️reinstall/🦀️.rs`) now say the call is served with the embedded contract.
- The compiler-ingress guard needs no change: it only demands the launcher, and `repo cargo` now serves.
- Tests updated/added: `📜️contract/🧪️tests` (`stale`/`served`, embedded pointer), run tests (marker text kept, new served-root test). The strict `of()` stays for the contract-classification tests.
- Coexistence: grant rows already carry their contract version as `Protocol.grantFormat` in the `<id>.format` sidecar; a row of another format is counted conservatively as a `ForeignGrant` (older/newer) by the other ledger, never refused; a live row of a NEWER format still hands an old binary off to the active generation (`binaryOutdated`), which is the one refusal that truly depends on the new contract. Memory of the other side is also counted through the shared host sample.
- Deviation, on purpose: the ledger directory is NOT keyed by a contract hash. Ten-plus consumers (agent-sessions usage, kill-record, doctor rules, cache-gc, handover, warden, TS gate) resolve `host-capacity` themselves and one test pins the name; the per-row format key above already separates versions. TS twin: the TS gate always runs from the checkout and has no stale state, so there is nothing to mirror.
- Not done: no live proof (needs the install); no TS/fixture test of the served path.

INSTALL REQUEST (CQ): one `repo run repo-mcp:install` after IN2 confirms the tree compiles with `repo cargo -- check -p semio-framework-repo-capacity-command` (first compile of all CQ Rust edits: decision/eta, charge, queue, blockers, status, contract/served, cargo ingress).

## Addendum 2: after the install (generation 80beca077db0)
Verified by running:
- `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-framework-capacity-decision -p semio-framework-repo-capacity-command`: exit 0, 12 test binaries ok (incl. `wait-eta`, `ramp-slots` Rust twins, contract `served/stale`, run tests). First run showed one failure: the Rust ramp-slots twin used the shipped policy with its `lightLane`, which admits the small asker through the light lane; fixed by removing `lightLane` in that test (as the TS twin does).
- `repo cargo -- check -p semio-framework-repo-cli --tests`: exit 0 after re-applying two CQ edits that a stale write-back had wiped (cargo ingress `contract_stale` call; the three reinstall texts). The other CQ edits were verified present.
- A stale contract no longer refuses `repo cargo`: this very test run was served by the freshly installed binary while the tree moved on; the refusal path (`policy_admitted`) is gone and `served()/stale()` are unit-tested. I did NOT flip the shared schema to provoke a live stale state (it would stale peers if the install lacks the change).
- TS: fixed `🔁️reexec` (reads the argv variable name from the native `reinstall.json`, no contract change), `🚦️starvation` (shipped head of line 1800 s must lie between aging and the reduced start), `🧪️tests/📏️decision` (light lane off for the session-cap test), `🪨️unit-peak` oracle, `💤️idle-grant` fixture, `🚪️gate`. Added two scenarios to `native-cases.json` (unmeasured cargo wrappers; ramp slot on 32 GB). The sqlite oracle already used the scaled slot count.
- Native status parity: the live `repo capacity status --json` `queue` (native Rust) equals `hostWaitReportsV1` on the same snapshot in labels, blockers, releasedBy, basis, short and need; only the wait/ETA clock differs by under 1 s (3 of 3 samples). The skip-guarded fixture test (`SEMIO_NATIVE_CAPACITY_CLI`) cannot pass on this live host: the native binary also reads the real kill and drift records, which the test's temporary directory does not isolate.

Live queue wait before/after (g1-server, 3 samples after the install, `🗑️generated/cq/live*.json`):
- before (04:20): waits of 10-40 min reported by lanes; 11 grants reserved 23372 MB vs 3761 MB observed, headroom -1455/-35/-222 MB.
- after (06:00): 12 grants reserved 17013 MB, observed ~2000 MB, headroom +1203/+1084/+605 MB; waiters 4 -> 3 -> 2, longest wait 184-220 s with an ETA and the blocking grant named (about 7 min); no waiter has waited more than 4 min.

Still failing, not mine: `⚖️fair-admission` (peer's untracked test; it asserts head of line <= aging while the shipped policy is 1800 s vs 300 s), `👻️orphan` (bun 1.3.14 reports no EPIPE on a destroyed stdout pipe within 400 ms, a runtime behaviour).

# Capacity Deadlock Fix (section 6 of graph-service-outages)

## Cause

`repo run <target>` held a grant for the outer `run` and one for the target. Its inner cargo and nx admissions queued at the machine budget behind those same two grants. Every holder waited for an admission and every admission waited for a holder. Nothing acted on the passed wait limit (300 s), so the wait lasted 13 h.

## What changed

1. **Nested lease** (`hostNestedLeaseV1`, gate). A request that would wait for `memory` or `queue-order` and has a live ancestor grant draws from the free part of that grant. The free part is the reservation times `wait.nestedLeaseBasisPoints`, less the leases already drawn. The lease is written as an ordinary grant row with the new field `nestedIn: <ancestor id>`.
   - The machine budget does not charge such a row: `evaluateHostCapacityV1`, `decideHostCapacityV1`, the drained and possible-memory sums, and the Rust `evaluate*` entry points skip it.
   - Its memory is part of the ancestor's process tree, so nothing is counted twice.
   - Exclusive-key requests never lease.
   - A request the grant cannot carry still waits, and `ancestorHolds` still refuses it when no wait can serve it.
   - The gate writes a bilingual line (`nestedLease`).
2. **Deadlock refusal** (`resolveHostWaitDeadlockV1`, gate). Once the waiter itself is past the wait limit, the gate checks every running grant (not lent, not leased).
   - If each one has a waiting admission in its process tree (strict ancestry of the waiter's pid), and every such waiter is past the limit, the youngest waiter is the victim.
   - The victim throws `capacityDeadlock`. This is a `HostCapacityRefusedV1` with `exitCode` 75, from the new `Protocol.retryableExitCode` and `Protocol.retryableRefusals`, with an en/de message.
   - Its holder fails and releases, and the next round refuses the next youngest if the deadlock persists.
   - A running holder that is not waiting, or a holder of another application (pid <= 0), keeps the wait going.
   - A holder pid is matched against a waiter's strict ancestors only. A single process that holds many grants and also asks for more (the resident service) is therefore never mistaken for a deadlock.
3. **Schema first.**
   - New policy field `wait.nestedLeaseBasisPoints` (optional), set to 10000 in the shipped `🔣️policy.json`.
   - New optional `Grant.nestedIn`, so `Protocol.grantFormat` is raised from 6 to 7. The foreign-row fixture records the new fingerprint, and its rows move to formats 7 and 8.
   - New messages `nestedLease` and `capacityDeadlock` (en/de).
   - New protocol constants `retryableExitCode` (75) and `retryableRefusals` (`capacityDeadlock`).
4. **Rust twin.** `📏️decision/🦀️.rs` skips `nestedIn` rows in the three evaluate entry points. Not compiled. The Rust gate admission loop does not exist as a twin (admission is TypeScript), so no lease or deadlock logic is ported there.

## Tests

- New `🧪️tests/🪆️nested-lease/🟦️.ts` (26 tests), `🐍️.py` (independent Python model) and `🧫️fixtures/🔣️.json` (10 lease cases, 9 deadlock cases, replayable by any language). The tests cover:
  - the pure rules, each compared against the fixture and the Python model;
  - bilingual texts and the schema exit constants;
  - gate integration: a nested request is admitted as a lease (`nestedIn` recorded), a too-large nested request is still refused as before, deadlocked waiters are refused youngest first with exit 75 in both languages, and a non-ancestor holder keeps the wait going.
- `bun test` on the whole host-capacity tests directory plus the gate status tests: 527 pass. The 4 failures are not from this change:
  - quiet, followup and lend fail on a `trace` field missing in their stored worlds;
  - a fourth failure disappeared after the foreign-row fixture update.
- The product test `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🛟️unsatisfiable/🟦️.ts` fails 7 of 13 on numbers. The cause is the uncommitted peer change `floorBasisPoints` 1250 to 2000 in `🔣️policy.json`, not this fix.

## Files

- Schema and policy: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`.
- Decision: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`; `📏️decision/🦀️.rs`.
- Gate: `🎫️gate/🟦️.ts`; `🎫️gate/📋️contract/🟦️.ts` (new port `ancestryOf`).
- Tests: `🧪️tests/🪆️nested-lease/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`; `🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json`.

## Follow-up (main session): the CLI boundary uses the refusal's exit code

`reportRepoErrorV1` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts` used to take the exit status from the per-class `TypedRefusals` table (`host-capacity` → 1). The refusal's own `exitCode` (75 for `capacityDeadlock`) was ignored, so the retry wrappers never saw the retryable code.

The boundary now uses a numeric `error.exitCode` when the typed refusal carries one, and falls back to the class status otherwise.

New test: `📣️progress/🧪️tests/🔁️retryable-exit/🟦️.ts`, 3 pass. It covers:
- a direct refusal;
- a refusal wrapped as a cause;
- the default for a non-retryable refusal.

The existing `🏷️typed-refusals` and `🪟️wrapped-refusal` tests still pass (23/23).


## 2026-12-08 Host-capacity test sweep after nested leases, cargo bound and floor change

### Root causes (all stale tests; production code was correct)
- `🎫️gate/🧪️tests/shared-writer.test.ts`: asserted `nlink===0` on an fstat taken before the owner file was unlinked. Now fstat after the unlink.
- `🎫️gate/🌱️growth-worker/🧪️tests/🟦️.test.ts` (existing fixed scope, full receipt, smaller physical booking): the stderr diagnostic line and the stdout ready frame travel on separate streams; the attest step became async, so the ready frame beat the readline delivery. The test now waits for the diagnostic before writing the frame.
- `🧪️tests/🌤️followup`, `🧪️tests/🤲️lend`: admit decisions now carry `trace` (grant decision trace); fixtures and Python oracles decide verdict, reason, megabytes only. Both tests strip `trace` as `🔼️upgrade` already does (including the SQLite oracle side in lend).
- `🧪️tests/🤝️handover`, `🧪️tests/🧭️liveness`: strict Ajv rejected the new root annotation `x-contract` of `🧬️schema/🔣️.json`; both register the keyword.
- `🧪️tests/🟦️.ts` (message placeholders): `capacityDeadlock` uses `{limit}`; the values table lacked `limit`.

### Files changed
- 🎫️gate/🧪️tests/shared-writer.test.ts
- 🎫️gate/🌱️growth-worker/🧪️tests/🟦️.test.ts
- 🧪️tests/🌤️followup/🟦️.ts
- 🧪️tests/🤲️lend/🟦️.ts
- 🧪️tests/🤝️handover/🟦️.ts
- 🧪️tests/🧭️liveness/🟦️.ts
- 🧪️tests/🟦️.ts

No schema, Rust or production TS change; the Rust twins are unchanged and not built.

### Per-file results (bun, one file at a time, relative to host-capacity/)
- ./🍏️native-footprint/🧪️tests/🟦️.ts: 5 pass, 0 fail
- ./🎫️gate/🌱️growth-worker/🧪️tests/🟦️.test.ts: 19 pass, 0 fail
- ./🎫️gate/📖️status/🧪️tests/publication.test.ts: 0 pass, 0 fail
- ./🎫️gate/📖️status/🧪️tests/🟦️.ts: 1 pass, 0 fail
- ./🎫️gate/🧪️tests/shared-writer.test.ts: 2 pass, 0 fail
- ./📏️decision/💳️charge/🧪️tests/🟦️.test.ts: 1 pass, 0 fail
- ./📏️decision/🧪️tests/🟦️.ts: 2 pass, 0 fail
- ./📐️estimates/✍️outcome/🧪️tests/🟦️.ts: 14 pass, 0 fail
- ./📡️sampling/📈️overhead/🧪️tests/🟦️.ts: 1 pass, 0 fail
- ./🙋️asks/🧪️tests/🟦️.ts: 6 pass, 0 fail
- ./🛡️warden/⏯️resume/🧪️tests/🟦️.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/⏱️overhead/🟦️.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/⏲️pace/🟦️.test.ts: 6 pass, 0 fail
- ./🛡️warden/🧪️tests/⏸️pause-proof/🟦️.test.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🌱️claim-growth/🟦️.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🌲️tree/🟦️.test.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/🏎️match/🟦️.test.ts: 9 pass, 0 fail
- ./🛡️warden/🧪️tests/🏷️pause-role-backoff/🟦️.test.ts: 7 pass, 0 fail
- ./🛡️warden/🧪️tests/📈️growth/🟦️.test.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/📖️state-skew/🟦️.test.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/📣️notice/🟦️.test.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🖥️interactive-service/🟦️.ts: 3 pass, 0 fail
- ./🛡️warden/🧪️tests/🗜️unowned-compressed/🟦️.test.ts: 4 pass, 0 fail
- ./🛡️warden/🧪️tests/🚨️swap-churn/🟦️.test.ts: 4 pass, 0 fail
- ./🛡️warden/🧪️tests/🚪️door-capture/door-root.test.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/🚪️door-capture/🟦️.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🛟️grant-shelter/🟦️.test.ts: 6 pass, 0 fail
- ./🛡️warden/🧪️tests/🛡️grant-covers-life/🟦️.ts: 4 pass, 0 fail
- ./🛡️warden/🧪️tests/🟦️.ts: 82 pass, 0 fail
- ./🛡️warden/🧪️tests/🤝️handover/🟦️.test.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🦺️victims-and-backpressure/🟦️.test.ts: 9 pass, 0 fail
- ./🛡️warden/🧪️tests/🧘️healthy-paging/🟦️.test.ts: 2 pass, 0 fail
- ./🛡️warden/🧪️tests/🧬️sources/🟦️.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🧮️alarm-ownership/🟦️.test.ts: 3 pass, 0 fail
- ./🛡️warden/🧪️tests/🧯️out-of-memory-replay/panic-2026-12-06.test.ts: 5 pass, 0 fail
- ./🛡️warden/🧪️tests/🧯️out-of-memory-replay/🟦️.test.ts: 4 pass, 0 fail
- ./🛡️warden/🧪️tests/🧱️containment/🟦️.test.ts: 9 pass, 0 fail
- ./🛡️warden/🧪️tests/🧱️shared-floor/🟦️.ts: 1 pass, 0 fail
- ./🛡️warden/🧪️tests/🩻️system-daemons/🟦️.test.ts: 3 pass, 0 fail
- ./🛡️warden/🧪️tests/🪓️memory-safety/protected.test.ts: 3 pass, 0 fail
- ./🛡️warden/🧪️tests/🪓️memory-safety/🟦️.test.ts: 7 pass, 0 fail
- ./🛤️lanes/🚪️admission/🧪️tests/🟦️.ts: 7 pass, 0 fail
- ./🛤️lanes/🧪️tests/🟦️.ts: 6 pass, 0 fail
- ./🦀️cargo-grant/🧪️tests/🎻️orchestration/🟦️.ts: 4 pass, 0 fail
- ./🦀️cargo-grant/🧪️tests/🧊️frozen.test.ts: 1 pass, 0 fail
- ./🧪️tests/⏱️observation-order/🟦️.test.ts: 1 pass, 0 fail
- ./🧪️tests/♻️pid-reuse/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/⚓️boot-anchor/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/⛓️hold-and-wait/🚪️gate/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/⛓️hold-and-wait/🟦️.ts: 17 pass, 0 fail
- ./🧪️tests/🌤️followup/🟦️.ts: 11 pass, 0 fail
- ./🧪️tests/🌱️growing-holder/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🎓️taught-command/🟦️.ts: 1 pass, 0 fail
- ./🧪️tests/🎚️elastic-reservation/🟦️.ts: 8 pass, 0 fail
- ./🧪️tests/🎟️retained.test.ts: 1 pass, 0 fail
- ./🧪️tests/🏞️broker-spare/🟦️.ts: 10 pass, 0 fail
- ./🧪️tests/🏡️graph-paid/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/👁️descendants/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/👁️observed-tree/🟦️.test.ts: 6 pass, 0 fail
- ./🧪️tests/👻️orphan/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/💤️idle-grant/🟦️.ts: 8 pass, 0 fail
- ./🧪️tests/💿️leaked-images/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/📂️roster/🟦️.ts: 6 pass, 0 fail
- ./🧪️tests/📉️elastic-curve/📌️pin.test.ts: 1 pass, 0 fail
- ./🧪️tests/📉️elastic-curve/🚪️gate/🟦️.ts: 1 pass, 0 fail
- ./🧪️tests/📉️elastic-curve/🟦️.ts: 10 pass, 0 fail
- ./🧪️tests/📉️plan-decline/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/📌️plan-booking/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/📌️policy/🟦️.ts: 0 pass, 0 fail
- ./🧪️tests/📐️estimates/🟦️.ts: 16 pass, 0 fail
- ./🧪️tests/📐️scaling/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/📡️sampling/🐧️linux/🟦️.ts: 8 pass, 0 fail
- ./🧪️tests/📡️sampling/🟦️.ts: 14 pass, 0 fail
- ./🧪️tests/📣️need/🟦️.ts: 6 pass, 0 fail
- ./🧪️tests/🔋️available/🟦️.ts: 17 pass, 0 fail
- ./🧪️tests/🔏️fence/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🔐️ledger-update.test.ts: 4 pass, 0 fail
- ./🧪️tests/🔑️exclusive-key/🟦️.ts: 1 pass, 0 fail
- ./🧪️tests/🔒️acquire/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🔓️release/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🔬️footprint/🟦️.ts: 12 pass, 0 fail
- ./🧪️tests/🔮️sqlite/🟦️.ts: 0 pass, 0 fail
- ./🧪️tests/🔼️upgrade/🌱️grow/🟦️.ts: 9 pass, 0 fail
- ./🧪️tests/🔼️upgrade/👥️agents/🟦️.ts: 13 pass, 0 fail
- ./🧪️tests/🔼️upgrade/🚪️gate/🟦️.ts: 12 pass, 0 fail
- ./🧪️tests/🔼️upgrade/🟦️.ts: 11 pass, 0 fail
- ./🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🕰️stale-sample/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🖥️service-first/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🗜️runtime/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/🚉️gate-need/🟦️.test.ts: 6 pass, 0 fail
- ./🧪️tests/🚏️idle-reservation/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🚑️priority/🟦️.ts: 10 pass, 0 fail
- ./🧪️tests/🚦️roster-retry/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🚦️starvation/🌊️interactive-stream/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🚦️starvation/🟦️.ts: 8 pass, 0 fail
- ./🧪️tests/🚦️starvation/🪨️unachievable-head/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/🚧️growth-barrier/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🚧️head-of-line/🟦️.ts: 11 pass, 0 fail
- ./🧪️tests/🚪️gate/lock-owner.test.ts: 1 pass, 0 fail
- ./🧪️tests/🚪️gate/🟦️.ts: 35 pass, 0 fail
- ./🧪️tests/🛋️reserve/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🛡️warden-hold/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/🟦️.ts: 31 pass, 0 fail
- ./🧪️tests/🤝️handover/📜️child/🟦️.ts: 0 pass, 0 fail
- ./🧪️tests/🤝️handover/🟦️.ts: 9 pass, 0 fail
- ./🧪️tests/🤫️quiet/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🤲️lend/🚪️gate/🟦️.ts: 1 pass, 0 fail
- ./🧪️tests/🤲️lend/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🥇️essential/🟦️.ts: 9 pass, 0 fail
- ./🧪️tests/🦀️cargo-grant/lock-command.test.ts: 1 pass, 0 fail
- ./🧪️tests/🦀️cargo-grant/🟦️.ts: 18 pass, 0 fail
- ./🧪️tests/🧊️retained-bound/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🧭️liveness/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🧮️overcommit/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🧯️progress/🟦️.ts: 6 pass, 0 fail
- ./🧪️tests/🧱️settled-read/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🧳️lent-backfill/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🧷️shipped-policy/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🧹️stray-grant-files/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🧺️unmanaged/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🧾️blockers/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🧾️grant-record/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🪂️backfill/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🪂️easy-backfill/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🪂️partial-start/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🪆️nested-lease/🟦️.ts: 26 pass, 0 fail
- ./🧪️tests/🪑️foreign-accounting/🟦️.ts: 3 pass, 0 fail
- ./🧪️tests/🪑️head-yield/🟦️.ts: 4 pass, 0 fail
- ./🧪️tests/🪓️memory-safety/🟦️.test.ts: 3 pass, 0 fail
- ./🧪️tests/🪜️phases/🚪️gate/🟦️.ts: 13 pass, 0 fail
- ./🧪️tests/🪜️phases/🟦️.ts: 14 pass, 0 fail
- ./🧪️tests/🪞️own-plan/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🪟️windows/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🪢️ancestors/🟦️.ts: 9 pass, 0 fail
- ./🧪️tests/🪢️in-place-growth/🟦️.ts: 8 pass, 0 fail
- ./🧪️tests/🪢️own-pid-growth/🟦️.ts: 7 pass, 0 fail
- ./🧪️tests/🪤️foreign-row/🟦️.ts: 6 pass, 0 fail
- ./🧪️tests/🪧️wait-notice/🟦️.ts: 16 pass, 0 fail
- ./🧪️tests/🪪️queued-since/🟦️.ts: 2 pass, 0 fail
- ./🧪️tests/🪶️graph-read-precedence/🟦️.ts: 5 pass, 0 fail
- ./🧪️tests/🪶️light-first/🟦️.ts: 2 pass, 0 fail
- ./🧾️reservations/🧪️tests/🟦️.ts: 5 pass, 0 fail
- ./🩻️system-daemons/🧪️tests/🟦️.ts: 6 pass, 0 fail
- ./🪟️native-memory/🧪️tests/🟦️.ts: 5 pass, 0 fail

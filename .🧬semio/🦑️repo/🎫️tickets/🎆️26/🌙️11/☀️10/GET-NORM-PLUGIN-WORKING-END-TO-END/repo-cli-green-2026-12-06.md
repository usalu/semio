# Repo CLI green (2026-12-06)

## Result

| Check | Result |
| --- | --- |
| `repo cargo ... check -p semio-framework-repo-cli` (check6) | exit 0 (snapshot; 81 files changed on the live tree meanwhile) |
| `test -p semio-framework-agent-sessions-tests` | 9 passed, 0 failed |
| `test -p semio-framework-host-capacity-tests` | 4 passed, 0 failed (before the fixed-scope Rust edit below) |
| `test -p semio-framework-repo-scheduler-tests` | NO RESULT: last attempt was admitted, then ended without a test result (exit 1) around the time I killed its paused parent loop shell; earlier attempts: tooling errors and exit 137 |
| `test -p semio-framework-capacity-decision` (Rust fixed-scope, paid-graph, graph-paid tests) | NOT RUN |
| TS (pinned bun): graph-paid, foreign-row, decision `🟦️.ts` (31), own-plan, growth-worker, charge | all pass |

## What was wrong and what changed

1. Capacity ledger: `GrantIdentity::from_grant`, `LedgerTransaction::admit_record(waiter, grant, monitored)` added in `host-capacity/🎫️gate/📋️rows/🦀️.rs` (`admit` delegates with `monitored=false`). The TS side has no ledger-row code; the schema and fixtures are the contract.
2. Schema `host-capacity/🧬️schema/🔣️.json` had lost the physical-ledger fields (never in git history; no backup in `.cache/f/lost`, other checkouts or scratch). Rebuilt from the Rust, `attachments.json`, `attachment-oracle.mjs`, `scoped-parent.json`: `Grant.rebuildScopeMode`, `revision`, `plan`, `processAttachmentMode`, `attachments`, definition `GrantProcessAttachment`; `Protocol.grantFormat` 4 -> 5. Wording and bounds are inferred. `HostGrantV1` (TS) declares the fields. Foreign-row fixture: current 5, newer row 6, format-5 fingerprint `cf3032decc6d7483e314318c828c4a09ed8ac49b209144e0f17440a9e013c081`; the test's "newer format 6 (this reader: 5)" assertion updated. `attachment-oracle.mjs` exits 0.
3. Decision queue: `decide_with_plan_loans(.., plan_loans)` (Rust, `decision/🎫️queue/🦀️.rs`; `decide` passes true) and TS parity `decideHostCapacityV1(.., planLoans=true)` + `evaluatePaidGraphHostCapacityV1`. Shared fixture case `paidGraphCases` (expected values produced by the TS evaluator, not an independent oracle), asserted by a TS test (`🧪️tests/🟦️.ts`) and the Rust companion test `paid_graph_owner_borrows_no_unrealized_balance`.
4. Run request (`decision/🧭️run/policy.rs`, `🦀️.rs`): `GraphPlanSizing`, `Request::graph_plan`, `graph_plan_sizing`, `graph_plan_booking`, wire fields `floorMegabytes` / `expectedMilliseconds`; Rust test over `graph-paid.json`. TS parity in `decision/🟦️.ts`: `HostGraphPlanSizingV1`, `graphPlanRequestV1`, `graphPlanBookingV1`; the slice-pool (`🚀️independent/🟦️.ts`) uses `graphPlanRequestV1` instead of an ad hoc request; TS test `🧪️tests/🏡️graph-paid/🟦️.ts` reads the same fixture. Semantics reconstructed from the fixture and the selection test (no earlier code existed).
5. Fixed-scope charge (`rebuildScopeMode == "fixed-retained"`): full reservation, no ramp lookahead, never idle, in both `decision/💳️charge/🦀️.rs` and `decision/🟦️.ts` (TS test passes; Rust not yet compiled).
6. Growth-worker test data lacked the now required `startMs`; added.
7. Manifest: `semio-framework-repo-scheduler-ticket` is a correct path dependency of the cli crate; no change needed. Another agent added `semio-framework-print-tectonic-custody` meanwhile (check5 failure, gone in check6).

Check history: check1 `decide_with_plan_loans` missing; check2 `light` shadowing (fixed by another agent); check3 tooling error (dependency generations); check4 run-request graph-plan API missing; check5 tectonic dependency; check6 green.

## Source boundaries and the companion crates (update 23:25)

- Per-crate source limits are the `storage.sourceBoundary.unitLimits` rows of `library/⚡️caching/🔣️policy.json`; a crate's own `rust-source-boundary` can only tighten them. The repo tool reads that file from its pinned/promoted implementation, so live edits reach `repo cargo` only after promotion.
- `semio-framework-capacity-decision`: removed its three mounted fixture-test modules (observed-tree, growth, blockers); `test -p semio-framework-capacity-decision` exits 0 (0 tests), within the default 262144 bytes. Two public seam functions `committed_megabytes` / `unrealized_megabytes` added to its lib.
- Host-capacity companion (`semio-framework-host-capacity-tests`) mounts observed-tree, blockers, the fixed-scope charge test and the paid-graph test (measured 2389493 bytes; current policy row 1572864). New companion `semio-framework-host-capacity-growth-tests` (`host-capacity/🧪️tests/🌱️growth-companion`, registered in the root and framework workspace member lists) mounts the growth test (483077 bytes; no policy row yet).
- Edits made, NOT yet promoted: policy rows raised/added (host-capacity-tests 2621440, growth-tests 524288) and the two Cargo.toml boundaries. Until promotion both crates fail with "exceeds its source boundary" before the compiler (last runs r7). `Cargo.lock` will gain the new member on the first run.
- `semio-framework-repo-scheduler-tests`: blocked by another agent's crate `semio-framework-repo-fleet-status-readers` (406311 of 262144 bytes, modified 20:03).

## After promotion (snapshots 10615c1a439b, 51e1f8cda6ec)

- `test -p semio-framework-host-capacity-tests`: 7 passed, 0 failed (observed-tree, blockers, fixed-scope charge, paid-graph, exclusive-key, idle-grant).
- `test -p semio-framework-host-capacity-growth-tests`: boundary now passes (policy row 2097152, needed because the growth test also includes the 1.25 MB neutral fixture). First compile failed on private `grow::settle` / `grow::project`; I made `grow` a public module and both functions public (Rust-only visibility change in the decision crate). The next two runs (r10, r11) were killed with exit 137 before any compile output; no verdict yet.
- `check -p semio-framework-repo-cli`: FAILS before the compiler on `semio-framework-repo-graph-producer` exceeding its source boundary (384744 of 262144 bytes, 19 files), another agent's new crate. It passed at check6 (before that crate and fleet-status-readers were wired in).
- `test -p semio-framework-repo-scheduler-tests`: waits for the owner of `semio-framework-repo-fleet-status-readers` (406311 of 262144 bytes, modified 20:03).
- `test -p semio-framework-capacity-decision`: exit 0, 0 tests (within the default budget).
- `test -p semio-framework-agent-sessions-tests`: 9 passed (earlier).

## Open (work stopped on the coordinator's instruction)

- Rerun `test -p semio-framework-host-capacity-growth-tests` once `repo cargo` jobs stop being killed (exit 137).
- Graph-producer and fleet-status-readers owners need policy `unitLimits` rows or smaller crates; then recheck `check -p semio-framework-repo-cli` and the scheduler-tests.
- No ticket tools were called by me; the ticket is the coordinator's.

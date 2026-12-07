# Repo CLI green attempt (2026-12-06)

Status: NOT green. `repo cargo ... check -p semio-framework-repo-cli` has not exited 0 and none of the companion crates ran. At 08:30 the `repo` tooling itself stopped working (see "Blocker").

## Done (source edits, none verified by a passing run)

1. Capacity ledger (`host-capacity/🎫️gate/📋️rows/🦀️.rs`): added `GrantIdentity::from_grant(&Value)` and `LedgerTransaction::admit_record(waiter, grant, monitored)`; `admit` delegates with `monitored=false`; `grant_identity` reuses `from_grant`. check1 got past `semio-framework-capacity-ledger` (its first error was later, in the decision crate). The TypeScript side has no ledger-row code (physical ledger is Rust only), so the contract is the schema and the shared fixtures.
2. Schema (`host-capacity/🧬️schema/🔣️.json`) had lost the physical-ledger fields (never in git history; reconstructed from the Rust, `attachments.json`, `attachment-oracle.mjs` and `scoped-parent.json`; wording and bounds inferred): `Grant.rebuildScopeMode`, `revision`, `plan`, `processAttachmentMode`, `attachments` (max 32, unique) and the definition `GrantProcessAttachment`; `Protocol.grantFormat` 4 to 5. `node attachment-oracle.mjs` exits 0 against it.
   - `🪤️foreign-row/🧫️fixtures/🔣️.json`: `current` 5, current-format rows 5, newer row 6. The format-5 fingerprint is NOT recorded yet: the foreign-row test could not get a capacity grant (900 s) and has not run. Record the hash it prints on its first run.
   - `📏️decision/🟦️.ts` `HostGrantV1` declares the five fields.
3. Decision (`📏️decision/🎫️queue/🦀️.rs`): `decide_with_plan_loans(..., plan_loans)` added (`decide` passes true); with false a graph plan borrows no `lendable` / `own_lent` balance. TypeScript parity: `decideHostCapacityV1(..., planLoans=true)` and new `evaluatePaidGraphHostCapacityV1`. Shared case `paidGraphCases` in `🧪️tests/🧫️fixtures/🔣️.json` (expected values produced by the TS evaluator under plain node) is asserted by a new TS test (`🧪️tests/🟦️.ts`) and the Rust test `paid_graph_owner_borrows_no_unrealized_balance` in `🧿️companion/🦀️.rs`. Neither has run.
4. Manifest: `semio-framework-repo-cli` already lists `semio-framework-repo-scheduler-ticket` as a path dependency (…/🗓️scheduler/🎟️ticket/📦️packages/🦀️rust); no edit needed. `agent-sessions-tests` depends only on `semio-framework-repo-cli` and `serde_json`; its tests already call `attach(..., agent: Option<&str>)` with four arguments (`attach` in `agent-sessions/🦀️.rs:374`). Result of `repo cargo test -p semio-framework-agent-sessions-tests`: NOT RUN.

## Check history

- check1: failed, `decide_with_plan_loans` missing in `queue` (fixed above).
- check2: failed, `let light` shadowing `fn light` in `🎫️queue/🦀️.rs` (another agent fixed it at 07:45).
- check3: failed before rustc, `generated-source:styling-tokens`: "exact managed workspace Source binding required".

## Blocker

Since ~08:01 (dependency generations under `.cache/b/d/m/j` were rewritten, a dependency sync by someone) every `repo` script command fails with that error, including `repo scheduler status`; unchanged after 28 minutes. The shared-worktree README says it needs `repo dependencies sync --all` after a relocation. I did not run it (another agent may be mid-sync).

## Next

1. Someone runs `repo dependencies sync --all` (or confirms the sync finished).
2. check -p semio-framework-repo-cli, then test -p semio-framework-agent-sessions-tests, host-capacity-tests, repo-scheduler-tests, one job at a time.
3. Run `repo test-file` on `🪤️foreign-row/🟦️.ts` and the host-capacity decision test, record the format-5 fingerprint.

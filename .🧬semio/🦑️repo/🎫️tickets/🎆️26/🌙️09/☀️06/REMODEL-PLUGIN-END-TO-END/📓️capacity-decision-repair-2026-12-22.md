# Capacity decision repair, 2026-12-22

## Fixed
`semio-framework-capacity-decision` did not compile, so `repo-mcp:install` failed: the queue called a missing `physical_grant` and used `EvaluationContext` without the `charges` field its parent still had.

The schema (`GrantCharges`) asks for the original physical roots, no truncation, and refusal of an oversized roster. The parent now follows it: `evaluate_with_charges` adds `queue::physical_charges` to the plain evaluation. Tests that still expected the removed 32-row limit, nested/lent counts and light-lane rows were changed to the schema contract. The runtime schema subset was regenerated.

## Open: four queue tests fail, not caused by this repair
Rust and TypeScript fail with the same decisions, so both carry the same rule while the older vectors and Python oracles do not:

- `🪂️allowance-backfill`: request 0 runs ahead of the head, expected none (two Rust tests).
- `🛤️light-lane`: `light-a` is admitted without a declared lane, expected to wait.
- `🗿️persistent-holder`: requests 0, 1, 2 run ahead in the classic case, expected none.

Likely cause, not proven: the uncommitted clause that lets up to `maximumBypasses` requests pass a head beyond its deadline (`📏️decision/🎫️queue/🦀️.rs`, `📏️decision/🟦️.ts`). Whoever owns that rule must decide whether the rule or the vectors are right.

Reproduce: `sh 🐍️capacity-decision-test.sh` from the repository root with this ticket's path.

## Next install blocker: `run-record show`
The operation catalogue declares `run-record show` with the handler `run_record_command::try_run`, which exists in no Rust source, and the MCP surface neither exposed nor excluded it, so the MCP build script stopped the install. It is now excluded with that reason. The command itself remains unimplemented.

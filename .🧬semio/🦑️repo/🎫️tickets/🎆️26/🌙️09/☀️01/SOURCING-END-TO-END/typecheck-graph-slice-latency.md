# Typecheck graph-slice latency and loan deadline

## Symptom
`repo typecheck --local <4 files>` printed "Reading the project graph slice ... scanning the owners (68591 distinct source observations)" for more than 700 s, then failed with "The compiler could not run: Original resource loan deadline exhausted".

## Root cause
1. `typecheck` is a graph-free verb (`freeVerbs` in `build/⌨️command/🧭️selection/🔣️.json`) and its own code never reads the graph. The graph slice read comes from the preparation phase: when a generator input read by the checked files is stale, `produceTypecheckInputsV1` (`🔬️typecheck/⌨️command/🟦️.ts`) runs `repo run <generator target>`. `run` reads a project graph slice (the sealed-generation shortcut `graph-policy=current` exists only for `graph` and `show`), and under heavy concurrent churn (184k files, a concurrent native build) the owner inventory is cold and takes more than 10 minutes.
2. The local workflow (`🏃️local/🟦️.ts`) held one resource loan of `policy.budgetMs` (600 s) around everything: the Rust child, the generation `repo run` children and every compiler call. A preparation that outlived 600 s consumed the loan, so the next `checkResourceLeaseControl` threw `ResourceLoanDeadlineExhaustedV1` and the compiler never ran. The Rust side already excluded service time from its own clock (`local_budget_reached(wall, service, limit)`, `🧪️tests/phase-budget.json`); the TypeScript loan did not.

## Fix
- `🔣️.json` of typecheck: new `preparationBudgetMs` (3600 s, the bound of the owner read in the slice report).
- `🏃️local/🟦️.ts`:
  - `typecheckLoanMillisecondsV1`: loan = preparation allowance + 2 compiler budgets (listing and checking pass).
  - `typecheckCompileTimeoutV1` / `typecheckPreparationLeftV1`: pure sizing; the compiler gets `min(remaining, budgetMs)`, which a slow preparation can no longer shrink below its budget.
  - `prepare(...)` wraps every generation call (`produce-stale`, `missing`, `produce-imported`): it charges the elapsed time to a preparation ledger, and aborts the generation through an `AbortSignal` when the allowance is spent, with the new refusal `preparation.timeout` (en and de) instead of a loan failure.
- Host admission waits were already excluded from the loan (`admissionWaitedMillisecondsV1`).

## Tests
`🏃️local/🧪️tests/loan-budget.json` (language-agnostic table) plus the test "a slow preparation never burns the compiler deadline of the loan" in `🏃️local/🧪️tests/🟦️.ts`; the oracle is SQLite arithmetic (`bun:sqlite`), like the existing phase-budget test. Run with `repo test-file`.

## Residual (not fixed here)
A stale generator still needs one `repo run`, which reads a graph slice. That read is now bounded by its own allowance and cannot kill the compiler, but it can still take minutes on a cold, churning tree. Follow-up: let `repo run` serve a single target from the sealed graph generation (policy `current`) or let typecheck run known generator commands without the graph (the owner-verifier fast path in `🏭️generated-inputs/✅️owner-verifier` is the model for it).

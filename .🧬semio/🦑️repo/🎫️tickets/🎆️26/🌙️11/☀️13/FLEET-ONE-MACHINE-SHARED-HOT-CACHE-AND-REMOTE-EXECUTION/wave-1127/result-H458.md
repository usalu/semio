ready to land: /Users/ueli/semio-wave-sp/1201/H458/stage (READY (train checks); 1 base file edited + 5 new; new member `🕸️graph/🚪️admission/💰️budget`)

# Result H458: the closure is dominated by `file` edges; the budget guard and declaration/producer indexes are staged, wiring of declared budgets is not

## Measurements first (read-only; no new graph read was run: coordinator load 47-57, an admission read of these targets takes 15+ min and was cancelled by H420 at 850 s)
- I measured nothing new on a CAD Model Diff target: I could not locate its target name from the feedback (row 2 only gives "736 units") and a live `[graph-closure]` read needs minutes under load 50. Not measured.
- Recorded evidence (H422 from m01/m08 failure traces): `run-many -p norm-din4108,norm-din4108-rs,repo-mcp -t build` admits 611-621 owners, `kinds {selection:3, file:607, task:1}`, top admitters `norm-din4108-rs` 544, `norm-din4108` 53, `repo-mcp` 11. Only 4 owners are observed; 607 are ownership-only.
- Reading `closeBuildOwnerAdmissionV1`: the driver is the `file` edge (`value.files` -> `sourceOwner(file)` -> `admit(...,"file")`): every file an observed owner reads from a foreign root admits that root's owner. Dev-deps/feature unification would show as `dependency`/`task`; in the measured case they are 1 of 621. So the 736 / 1,560 are most likely the same pattern (one observed owner whose input globs/imports reach hundreds of foreign roots); this is an inference from one recorded closure, not measured for the CAD target.
- Next measurement (needs load < 40): run the target with the trace on and read the `[graph-closure]` line; the new guard prints the same numbers at the crossing pass.

## Staged
- `💰️budget/🟦️.ts`: `declarationIndexV1` (content-addressed, order independent), `producerIndexV1` (exact producers per task), `issueScopeAuthorityV1` (owners + edges of selected tasks from declarations alone, digest over index + tasks), `judgeScopeBudgetV1`/`refuseOverBudgetV1` (numbers, kinds, heaviest admitters with the edges, en+de from `🧬️schema/🔣️.json`), `declaredBudgetV1`, `verdictFromTraceV1`, `sourceBoundaryPreflightV1` (one pass: every failure with file, rule bytes/lines/feature, value, limit, margin, plus tightest passing margin).
- `🚪️admission/🟦️.ts`: `closeBuildOwnerAdmissionV1` takes an optional last parameter `budget:{limit,refuse}`; it refuses at the first pass end whose admitted count exceeds the limit (before the closure is whole), with the walk's own trace (kinds, top admitters).
- Tests (`💰️budget/🧪️tests`, 4 pass, 20 expects, bun in an overlay copy of `🦑️repo`, nice 10): Python oracle equals scopes (4 selections incl. cycle, missing target, generated producer), producer index and boundary failures; digest equality under declaration reorder; refusal text numbers in en and de; the real admission walk with a fake observation port refuses at limit 2 and with limit 99 equals the oracle scope. Existing `🧪️tests/📋️frontier` still passes (2/2); `🧪️tests/🟦️.ts` could not load in the overlay (`ajv` absent, environment). tsc --strict on `budget/🟦️.ts`: no error.

## Not done (honest)
1. Declared budgets: `budgets` in the schema is empty; no measured closure to base a number on. No caller passes `budget` yet (wiring at `loadBuildGraphUnpinnedV1` + a `repo` option to declare `project:target` limits).
2. Declaration-index authority is pure and not yet consulted by `repo run <owner>:<target>`; the `file` edge (the real driver) is only seen by the runtime guard, since file facts need observation. The root fix for it is the Owner-scoped fast path: an authority scope lets the walk skip `file` admission of owners outside the scope's owners (ownership-only members) — not implemented.
3. `repo land check`, whole-suite tests: not run.

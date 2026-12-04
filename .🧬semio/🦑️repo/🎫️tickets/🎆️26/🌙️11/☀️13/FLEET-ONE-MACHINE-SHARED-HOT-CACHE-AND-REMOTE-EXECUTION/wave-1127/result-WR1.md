ready to land: /Users/ueli/semio-wave-sp/1203/WR1/stage (queued `WR1 <stage> U1,U3`; 3 base files edited, 3 new files; no live file touched)

# WR1: H458 scope budget guard and H459 lane decision wired into their real call sites

## (1) H458 budget guard -> graph load
- `🕸️graph/📥️load/🟦️.ts`: the one call of `closeBuildOwnerAdmissionV1` (owner-admission walk) now passes `scopeBudgetGuardV1(options.selection)` as the existing last `budget` parameter. The walk refuses at the first pass end whose admitted owners exceed the limit, before the closure is whole.
- `💰️budget/🟦️.ts`: new `budgetOfSelectionV1` (selection -> `project:target` names; whole graph has no budget; declared rows are summed; any undeclared name brings the schema default as one shared ceiling) and `scopeBudgetGuardV1` (the `{limit, refuse}` pair). `refuseOverBudgetV1` now carries `code: "scope-budget-exceeded"` and prints admitters without a dangling "via" when the trace has no edge list. Refusal text is the bilingual `over` text: numbers, edges counted by kind (selection/caret/task/file/dependency/input), heaviest admitters.
- Schema `💰️budget/🧬️schema/🔣️.json` (schema-first): `defaultOwners: 1000` and the budget table. Measured evidence only: default 1000 is above the worst recorded closure (621 owners, H422 run-many of three norm-din4108 targets; the "1,500" of the feedback is refused) and far above normal ones (88-owner sibling seed, 1 owner for `repo-graph-maintenance:test`). One declared row: `repo-graph-maintenance:test` limit 64 (measured 1).
- Not measured live: a graph read of other real targets takes 15+ min and the host load is 70-160, so I added no further rows (a row needs a measured closure). The walk prints the `[graph-closure]` numbers; the refusal prints them too, so rows can be added from the first refusal.
- Tests (`💰️budget/🧪️tests/🟦️.ts`, 7 pass, 36 expects): budget table equals a Python oracle (`🐍️limits.py`, 6 selections); the guard as budget argument of the real `closeBuildOwnerAdmissionV1` with a fake inspect port refuses with the typed bilingual verdict at limit 2 and closes equal to the oracle scope at limit 1000; a source check that `📥️load/🟦️.ts` passes the guard.

## (2) H459 lane decision -> host-capacity gate
- New `🛤️lanes/🚪️admission/🟦️.ts` (`laneStepV1`, `laneOfWorkV1`, `decideLaneAdmissionV1`): builds the `LaneAskV1` from the ledger (held megabytes per lane, high-memory steps running, oldest queued high-memory waiter) and calls `decideLaneV1`. Link/final word in operation or label -> high-memory lane; interactive priority -> interactive lane. No `🧾️reservations` use (stage H478 wires it). Named differently from H478's `🚪️gate-wiring` so both can land; H478's gate hunk will need a merge against this one (same position, same call; H478 additionally uses `reservedLedgerV1`).
- `🎫️gate/🟦️.ts` (`withHostCapacityV1` admission loop): after the evaluation and the ancestor checks, a would-admit decision (fits/reduced) is checked by the lane when other (non-ancestor, non-lent, non-foreign) work runs; `wait` becomes `queue-order` plus the bilingual lane line (throttled by the progress interval). A request alone on the machine is never gated; ancestors' own grants are excluded so a child link step cannot wait on its parent. `mine` became `let`.
- N2 overlap: none (N2 edits `📖️status`, `🙋️asks`, `🪢️fifo-wait`, `🫀️liveness`, scheduler; not the gate main file).
- Tests (`🛤️lanes/🚪️admission/🧪️tests/🟦️.ts`, 5 pass): lane table cases through `decideLaneAdmissionV1` with an injected clock, the real gate (`withHostCapacityV1`, fake sample, `immediate`) runs a general step beside a link step, refuses a second link step at once, runs a lone link step; negative control: before the gate edit the gate test failed. Source check that the call precedes grant creation. Tables of `decideLaneV1` itself keep H459's Python oracle.

## Proof
- Overlay: a symlink overlay (`SP/ov`, `mkov.py`) with only the 8 changed files real, `bun --preserve-symlinks test`, one process at nice 10 (a full-clone land overlay did not finish at load 70-160).
- Existing suites with the staged gate: `🧪️tests/🚪️gate` 35/35, `🪢️ancestors` 9/9, `🚦️starvation` 7/7, `🚑️priority` 10/10, `🤲️lend` 7/7.
- tsc --strict over the new/changed budget and lane modules and both test files: no error in them. Gate+load tsc: see the addendum below.
- Not run: land gates, other platforms.

## Not done
- Declared rows for further targets (need a measured closure under low load); the Owner-scoped fast path that avoids the `file` edge (H458 item 2).
- `endPhaseV1`/reservations (H478), native-build admission lane awareness.
- tsc --strict over gate and load with the staged edits: 4 errors, none in the staged files (all in unrelated modules, e.g. invocation/plan).

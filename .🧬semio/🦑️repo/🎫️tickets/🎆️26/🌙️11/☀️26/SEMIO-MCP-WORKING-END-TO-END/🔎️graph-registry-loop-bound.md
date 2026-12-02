# Graph Registry Loop Bound

Root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (BUILD).

## Change
One round budget (`RoundBudgetV1 {used}`) now spans a whole read.
- `🕸️graph/📥️load/🧭️registry-follow/🟦️.ts`: `RegistryCarryV1` carries `budget`. Every registry restart spends one round, adopting or not (`followBoundV1`, not sealable, so "fail" throws the typed refusal). The `stalled` counter, which an adopting round reset, is gone.
- `🕸️graph/📥️load/🟦️.ts` attempt: the owner loop starts at `max(carried.round, budget.used)` and writes its follows back to the budget. If the registry moves at a pass (`produced` or settled inventory invalidated) and a pass already completed, a spent budget seals the last completed snapshot (`membershipMoved=true`, `[graph-repair] registry:"moved"`), so the verdict names the later-changed owners. With budget left or no completed pass, the invalidation returns as before.
- `loadBuildGraphUnpinnedV1` `for(;;)` (invalidation adoption loop, formerly "no count"): spends the same budget and throws `ownerRegistryRefusalV1` once it is spent. No unbounded loop remains on the read path.
- Limitation: a read that completed no pass cannot seal; it is refused (typed, EN/DE) at the bound.

## Tests (all pass via `repo test-file`)
- `🧪️tests/🕸️graph/🧭️registry-follow/🟦️.ts` (12): round table from the new `🔣️round-budget.json` (language-agnostic), registry growing at every attempt (refused at 5 attempts without a pass; with a pass, seals at attempt 5 naming all 5 late roots), owner follows spend the same budget.
- `🧪️tests/🕸️graph/🌊️seal-under-churn/🟦️.ts` (4): new real-attempt test where the registry moves at every pass; unspent budget restarts, spent budget seals with `membershipMoved` and mode `sealed-with-later-changes`.
- `🧪️tests/🕸️graph/🩹️repair-rounds/🟦️.ts` (32) and `🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🟦️.ts` (12, wiring count of `followBoundV1` call sites 2 to 3) pass.

## Correction (2026-11-30 13:10)

- **What was wrong.** The shared round budget added to `loadBuildGraphUnpinnedV1` refused the read on the fifth registry adoption.
  - That contradicts the function's contract: under the pin the next registry read is fixed, so that loop ends with the first candidate that holds, and has no count to give up at.
  - It also contradicts the candidate corpus cases with 9, 64 and 40 registry moves. In a live 50-machine tree, the refusal could fail every read.
- **What changed.** The two lines (`roundBudget.used++` and the `followBoundV1 … throw ownerRegistryRefusalV1`) and the unused import were removed from `📥️load/🟦️.ts`.
- **What stays.** The shared budget inside `🧭️registry-follow` is unchanged.
- **Tests (`repo test-file`).**

  | Test | Pass | Fail |
  | --- | --- | --- |
  | `🔄️candidate` | 2 | 0 |
  | `🧲️adopt-registry` | 3 | 0 |
  | `🧭️registry-follow` | 12 | 0 |

- **Test sandbox.** The fix for the test-sandbox root is documented in [🔎️test-sandbox-root.md](🔎️test-sandbox-root.md).

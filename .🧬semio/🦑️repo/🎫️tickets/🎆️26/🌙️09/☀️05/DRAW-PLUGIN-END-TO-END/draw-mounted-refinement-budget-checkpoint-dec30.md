# Draw mounted refinement budget

Raster refinement now keeps the scene's absolute source-byte limit and independently charges bytes added to the mounted baseline. A cache hit receives credit only when the raster page is the exact same Arc at the same asset ordinal and ID. Freshly decoded pages and unrelated cache hits consume the incremental allowance. Shared pages still count toward the absolute candidate limit.

The mounted reactor holds a read borrow from the existing baseline shell during each advancement. It requires the same drawing identity and baseline build ID recorded at admission. A missing or changed baseline aborts the private refinement while the ordinary Canvas remains available. The scene core rejects a changed baseline borrow or allowance across turns. PNG, scene JSON, URI publication and retained-work budgets continue to have their own admissions.

## Evidence

- [Core implementation and neutral fixture](draw-refinement-budget-core-dec30.md) covers exact allocation reuse, wrong asset ID or ordinal, a different allocation, funded non-sharing, absolute-limit refusal, and baseline replacement. Independent SQLite arithmetic passed six assertions in `20261230T082059457Z-45568-jjidf8`.
- Mounted regressions exercise successful detail when the incremental allowance exactly funds the new large raster, a refusal when the allowance is zero, and rejection of a budget from a different baseline build.
- The vector and mounted paths and their changed Rust test files parsed in `20261230T082203527Z-44105-sj9o2x`. Syntax checks do not prove native compilation or execution.
- The earlier native test request `20261230T081558292Z-55483-b79ijt` ended cancelled with exit 130 after the MCP call's 300-second timeout. The native CLI replacement `20261230T082151055Z-25883-768xxy` covers all seven scoped raster tests and was live at 08:22 UTC.
- The native and frontend build and the exact staging, browser, and Pages promotion watchers were still live. The latest candidate is pending. The [release acceptance checkpoint](draw-visible-raster-checkpoint-dec30.md) links the pinned browser journeys. The Pages worktree still contains the previous preview.

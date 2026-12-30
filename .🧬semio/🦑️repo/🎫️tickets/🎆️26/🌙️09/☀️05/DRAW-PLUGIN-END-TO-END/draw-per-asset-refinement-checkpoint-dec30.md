# Draw per-asset raster refinement

The editor gathers asset ordinals that need more samples in at least one measured pane. The mounted job binds that bounded set to the exact baseline build and document revision. Scene preparation decodes the requested ordinals at the detail tier and uses the ordinary screen tier for other assets. Trace preparation still uses its full-resolution source. A published lane keeps every referenced asset, including baseline images and patterns.

A ready lane satisfies requests it covers. A changed demand can replace that lane with a complete mixed-tier publication. The newly requested assets receive detail and previously requested assets outside the new set can return to baseline. A pending reservation can adopt the latest set before it starts. A running job can settle, and completing a bound job dirties its surfaces so a newer demand can be observed.

## Verification

- All 28 independent Three.js geometry cases passed in `20261230T082817760Z-34335-wivhup`. Structural checks and the changed vector, mounted, and native test files parsed in `20261230T082817779Z-34336-4ai9kz` and `20261230T082817800Z-34337-upe0nd`.
- The [scene preparation check](draw-asset-selection-core-dec30.md) independently compared tier outputs using Sharp and SQLite. Six assertions passed in `20261230T082533017Z-64865-4rfhv8`. A native cursor test covers two large assets, preserved Whole mode, stable selection across turns, and edge ordinals.
- The mounted Rust test now exercises two references with raw space for only one new raster. It checks the complete published URI map before and after the demand moves to the other asset. It is included by name in the live targeted Rust receipt `20261230T082151055Z-25883-768xxy`. Native execution is pending.
- The [mixed-tier renderer check](draw-mixed-tier-browser-custody-dec30.md) verifies that the target renderer preserves both assets through deferred decoding. The focused run uses its existing unrelated 3D test fence. An unfenced collecting run exposed a missing shared export and remains under investigation.
- The exact release producers and pinned staging, browser, and Pages promotion watchers were still live. The Pages worktree still contains the previous preview.

The renderer regression passed for base/base, detail/base and base/detail in `20261230T082922079Z-40250-lyy2hd`. The current unfenced shared import failure is the missing `analyticSectionBodies` export in the UI 3D section module. Shared-source repair is in progress. The [scheduler trace](draw-detail-completion-repoll-dec30.md) confirms the follow-up render path for successful live bound jobs and identifies a separate retry gap if every mounted shell is occupied.

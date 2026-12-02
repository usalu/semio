# XLSX Cache Recalculation

The shared-formula law failed because an emitted cache mutation returned no XML diff on replay. The recalculation planner admits empty diffs and appends the admitted operation. The test originally did not print the operation or admission messages; it now does so to distinguish a no-op from a rejected replay.

The planner applies diffs with `apply_diff_cold_into`, while the test helper uses `apply_diff_cold`; the latter clones its input and delegates to the same in-place applier. The fixture contains an uncached single-cell array `SUM(A2:A5)`. The array evaluator does not support function calls, so it requests invalidation of an already absent cache. The planner must retain the incomplete status and request recalculation on load, but should not emit the empty invalidation.

The XLSX planner now omits empty array cache diffs while preserving admission and recalculation-on-load semantics. The law checks exact formula nodes, all six independently specified shared-formula cache values, the recalculation-on-load flag, and idempotent recalculation. The focused native law passed (1/1); the executable is newer than both changed source files. The full five-law run is pending under the parent task's monitoring.

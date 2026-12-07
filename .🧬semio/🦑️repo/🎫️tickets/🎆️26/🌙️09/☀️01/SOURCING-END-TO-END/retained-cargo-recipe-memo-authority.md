# Retained Cargo Recipe Memo Authority

The retained bridge is passed unchanged through every nested selection in the exclusive `withPreparedCargoDependencyBatchV1` lease. The safe lifetime is one batch replan attempt, ending before lease retirement.

The observation is not ready for publication when the recipe returns: the enclosing selection must first complete `current()`, cut input and physical observation checks, `retained.verifyRecipes`, and retained bridge recheck. A memo entry also needs the actual recipe package working directory and owner manifest, which the observation wire record does not contain. The script and argv alone are insufficient to establish the same producer execution context.

Lookup belongs in the selection's existing settle retry. It must rediscover the recipe and owner, require the exact batch and bridge, revalidate the complete original observation, and append that observation to the selection recipe roster without setting inventory stale. A verified concurrent input edit can retry the actual recipe; changed output or authority must remain a fail-closed error. A retry of a prior memoized observation must invoke the current selection's real settle closure. Clear entries for a batch replan and retirement.

The current `assertCargoPreparationObservationCurrentV1` marks changed non-output inputs as concurrent edits, while output drift is a plain error. Resolver drift also fails closed. Do not blanket-catch validation failures. The per-selection final current checks and batch held checks must still run.

The implementation uses the issued batch token as the capability. Its writable map remains private to the batch module, is cleared on replanning and lease retirement, and only receives traversal-derived keys and observations after the enclosing retained cut proof and current checks. The key binds owner and package manifests, working directory, physical script and argv. The lookup checks batch, bridge, root and issued control, and returns a clone.

The retained replay suite passed 12 tests and 69 assertions. Its language-neutral fixture is checked independently by SQLite; focused tests exercise the actual planning generator on a hit, its original provenance and unchanged inventory count, the real input custody helper on input and output mutation, retry selection, and forged or retired batch refusal. These are isolated custody and planning tests, not an end-to-end retained activation or a measurement of a-r9 speedup. The targeted typecheck was requested but did not return promptly. No native build or snapshot clone was started.

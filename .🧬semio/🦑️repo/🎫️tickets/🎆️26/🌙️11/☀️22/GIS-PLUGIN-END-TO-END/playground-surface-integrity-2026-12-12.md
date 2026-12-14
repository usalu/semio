# Playground Surface Integrity

The ordinary React playground now retains the existing missing-engine producer behavior and then opens the selected Surface through `withRepositoryWasmPackageV1` once, whether it was already present or just produced. The owned reader derives mode from original invocation authority; the route also requires that authority's repository root and mode match the requested workspace and profile. The package path, package name, delivery roster, declared roster and complete actual roster must agree with `exactPreparedRendererPackageV1`, followed by the live reader's recheck. Invalid packages fail closed. Other engines retain their prior missing-file behavior and deferred Puzzle remains lazy.

This verifies the selected managed package contract at preflight. It is not a source freshness receipt and does not claim that Vite's existing managed artifact reader lacked byte verification. The preflight reader ends before Vite's own reader begins, so it does not hold a continuous lease across those two phases.

The new language-neutral fixture and Node test cover present and missing Surface, malformed Surface on both paths, other engine production and deferred Puzzle, and compare the inventory result to an independent Node set oracle. The registered lightweight Node run passed eight tests. Repository typecheck could not start because the dependency store timed out with exit 75; no heavy build ran.

The final preflight uses the required reader's own pre- and post-inspection. The new refusals are in the English and German dev catalog. Cross-platform path fixtures and a SQLite routing oracle passed in `20261212T225943178Z-47281-q90gbh`. The real ordinary playground has not restarted under this check during the dependency-store stall.

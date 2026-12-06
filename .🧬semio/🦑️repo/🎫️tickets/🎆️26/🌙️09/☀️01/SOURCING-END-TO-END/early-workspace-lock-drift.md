# Early Workspace Lock Drift

Final provenance includes `selectedWorkspace.root/Cargo.lock` when no owned resolver lock is selected. The live watcher previously started empty and only learned per-artifact source announcements, which need not include the workspace lock. The checkout snapshot rows are authenticated by the snapshot receipt and contain regular-file digests. The watcher now immediately adds only the selected workspace lock when its path is inside the snapshot and its regular-file row exists; owned resolver locks retain their existing handling. Existing mismatch diagnostics, cancellation, and retry paths remain in use.

A language-neutral fixture compares selection with SQLite and checks a pre-existing digest mismatch. The red test failed because the selector was absent before implementation.

The focused fixture passed (2 tests, 17 assertions); neighboring live-origin, failed-origin, and retry suites passed (10 tests, 59 assertions). `repo typecheck` was stopped at snapshot capture to avoid a heavy operation.

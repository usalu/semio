# Mounted 2D live interaction diagnostic

`nest-release/mount-smoke.mjs --live-2d` runs only the 2D Cabinet Panels example after the existing staged-site custody verification. It commits and remount-verifies work limit 1,000,000, starts one solver, then brackets pin and unpin of `copy:back#0` and a stock width edit and restore with `Running` samples of that same run ID. It verifies the inspector and stock row after each change. A finished run yields an explicit inconclusive result, not a pass; a paused or other state fails. Artifacts and evidence go to `🗑️generated/live-2d`.

The synthetic Playwright fixture exercises both success and fast-completion cases, and rejects paused status. The red selftest failed for the missing probe; the green selftest passed via `repo tools exec --light bun`. The mount-smoke help includes the new flag. No real staged site run has been completed yet; the guarded builds are still in progress.

Changed files: `nest-release/live-2d-observation.mjs`, `nest-release/live-2d-selftest.mjs`, `nest-release/mount-observation.mjs`, `nest-release/mount-smoke.mjs`.

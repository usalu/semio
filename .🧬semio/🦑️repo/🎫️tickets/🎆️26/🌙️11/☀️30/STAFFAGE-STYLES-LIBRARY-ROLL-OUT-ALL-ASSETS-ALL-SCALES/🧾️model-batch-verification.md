# Model batch verification

The existing staffage model-batch suite passed all 11 tests with the registered Vitest runner. It checks full and per-scale GLB, FBX and JSON output, ZIP and manifest consistency, deterministic bytes, resumption, cancellation and bounded paths. Its references include SHA-256, fflate and the single-export paths.

The repo test-file request stayed in source snapshot capture while the shared worktree changed. The successful run used the same test file with the ticket's `🧰️model-batch.vitest.mts` configuration, one worker, and a scratch directory in this ticket. Vitest reported 653.78 seconds. Generated outputs were removed.

From the workspace root, set `TMPDIR` on macOS and Linux or `TEMP` and `TMP` on Windows to an existing scratch directory under the ticket’s generated folder. Run `repo capacity run --memory=850 --cpu=1 -- repo tools exec --light vitest -- run --config T2/🧰️model-batch.vitest.mts`, replacing `T2` with the ticket path.

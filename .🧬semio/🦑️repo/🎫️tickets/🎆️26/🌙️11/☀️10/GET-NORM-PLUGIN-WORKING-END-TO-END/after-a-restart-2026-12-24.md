# After a restart of the Mac (24 Dec, 00:20)
All background shells and runs end with a restart; nothing on disk is lost. The scratchpad under /private/tmp may be cleared: copies of the scripts are in `night-scripts/`.
1. `ps` check: no `norm-frozen-build.sh`, no `norm-queue.sh`. The replica daemon starts by itself; do not touch hold, marker, conflicts.
2. A run that was going on is not finished: take its line out of `norm-queue.txt.started`. State 00:20: EN 1993 (testing, 6 failures seen), EN 1991 (building).
3. Start in the background, from the repository root: `night-scripts/lane-mount-watch.sh`, `night-scripts/keep-units.sh`, `night-scripts/queue-gate.sh`, then `NORM_LANE_MB=99999 sh norm-queue.sh <ticket>/norm-queue.txt`, `norm-run-first.sh <session id>`.
4. Settings: `norm-queue.txt.parallelism` 3, `.memory` 3200, `.parallelism.en1998` 1, `.memory.en1998` 3600, `.hold` = `shared shared-tests`.
5. Shield against foreign changes: `~/build-pause/foreign-overlay` (58 files) and `norm-shared-sync.only` must exist.
6. Agents a78, a5aa and afda and the 15 sessions stop with the app; continue them by message.

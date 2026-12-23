# 🩺️ Failed share after the plain-action change (scheduler restart 15:26:40 UTC)

Verdict: no rollback. No plain action failed on a promoting worker.

| after the restart, per worker log | promoting | serving |
| --- | --- | --- |
| completed | 36 | 175 |
| failed (code 14) | 0 | 3 |
| cancelled | 3 | 20 |
| refused: memory | 28 | 118 |
| refused: queue order | 9 | 9 |

- `failed` in the scheduler counters includes every declined offload (status 8). Two reads after 15:39: `failed` +100, `offloadRejected` +100.
- Unpinned declines: 31/min before, 32/min after. Pinned: 7/min before, 30/min after; 343 pinned gate actions, mostly `not ready for gate work`, between 15:26 and 15:32.
- A non-zero compiler exit counts as `completed`.
- Limits: 120 log lines per worker, four workers gave no log, the one operation not resumed cannot be identified from the scheduler log.

Follow-up staged: `~/.local/share/semio/scheduler-failure-causes-stage` adds `commandFailed`, `failedDeclined`, `failedInfrastructure`.

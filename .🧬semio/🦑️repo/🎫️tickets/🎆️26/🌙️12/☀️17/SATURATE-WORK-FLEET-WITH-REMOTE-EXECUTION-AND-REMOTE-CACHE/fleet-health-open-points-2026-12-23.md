# 🩺️ Fleet health: open points (2026-12-23, about 23:15; work paused to save usage)

## State
Nothing of this work is landed; no worker has any of these fixes yet. Stages are in `~/.local/share/semio/`.

| Stage | What it does | Check | Handed to queue |
|---|---|---|---|
| `health-refused-stage` | finding when a daemon restart is refused; restart only when memory hurts | quick check passed | yes |
| `disk-stage/fsmonitor-bound`, `disk-stage/fsmonitor-tests` | 256 MB bound actually runs; gate defect g1-server-1346 | quick check passed | yes |
| `journal-deaf-watcher-stage` | journal watcher reconnects | earlier queue item | yes |
| `growth-kill-records-stage`, `growth-sidecar-path-stage` | bounded kill records; roles resolve current `repo` | agent's check | yes |
| `resident-charge-stage` | unmeasured grants charged max(booking, tree) | quick check pending | after the check |
| `health-record-stage` (after refused) | health record, restart cause, access alerts, OS major | tests 9/9, quick check open | named, not checked |
| `watch-reconnect-stage` | 7 watchers detect a dead stream | 11 tests; quick check and config test open | no |
| `growth-closure-logs-stage` | `closure-content` bound, log rotation | quick check and `content-key` test open | no |
| `cache-memory-bound-stage` | cap on tree digest memory | quick check open | no |
| `health-rest-stage` | health and graph roles rest, about 300 MB per idle worker (estimate) | quick check passed 23:01; tests open | no |
| `mcp-idle-release-stage` | releases gateway of read-only sessions | check and real run open | no |

## Open
1. `fseventsd` root cause: not found. Refuted: slow/stopped clients, stream churn, image attach, deleted watch roots. Needs `fseventsd-diagnose.sh` on a grown Mac and the health record series.
2. User: run the diagnose script; decide on the sudoers line (`fleet-health-plan-2026-12-23.md`); quit Activity Monitor on g1-m14 (3.8 GB).
3. Grants: heartbeat errors are not the cause (native holder never samples: `⌨️command/🏃️run/🦀️.rs:545,567,577`), needs the next binary. MCP server grants and waiting background requests not changed. Type check of `resident-charge-stage` showed 35 errors in importers, not compared with live.
4. Replica daemon 2.3 to 3.5 GB: described in `worker-memory-cuts-2026-12-23.md`, build after `change-groups-engine-stage`.
5. Soak report (24 h, 7 d): not started. Health record is macOS only.
6. Load shedding near limits: not done beyond the existing gates.
7. Store fixes (snapshots 38 GB, crashing blob reclaim): with "Fleet: reclaim disk".
8. `memory-census-probe.ts` here is the census script; it was renamed so no test pass picks it up.

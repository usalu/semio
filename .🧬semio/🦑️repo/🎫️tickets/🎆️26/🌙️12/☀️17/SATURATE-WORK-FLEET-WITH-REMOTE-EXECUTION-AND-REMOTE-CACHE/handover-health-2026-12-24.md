# 🩺️ Fleet health: handover (2026-12-24, about 08:45; work halted by the user)

**Nothing of this work is in live.** Stages are in `~/.local/share/semio/<name>-stage`. "qc" is the ticket's type-only quick check.

## Stages
| Stage | What | Checks | Handed to landing session |
|---|---|---|---|
| `resident-charge` | unmeasured grants charged max(booking, tree) | qc 0 errors, test 9/9 | yes; goes before the next two |
| `mcp-level` | bookings: MCP server grant at measured + 128 MB | qc 0, tests green | yes |
| `native-holder-measure` (Rust) | native holders measured | not compiled | yes; next binary |
| `health-rest` | health/graph roles rest; guard moved to the `agent` role | qc 0, rest 7/7, adoption 5/5, sidecar 8/9 (fails on live too, under load) | yes |
| `mcp-idle-release` | idle gateways released (not `mcp-idle`) | qc 0, 12/12; real run `fleet-native-mcp-idle-real-run.py` not done | yes |
| `replica-memory` (Rust, after change-groups-engine) | no deleted-object rows | TS tests and qc; Rust not compiled; see `replica-memory-rest-2026-12-24.md` | yes |
| `growth-kill-records`, `growth-sidecar-path` | bounded records; current `repo` | 20/20; 7/7 and qc 0 | yes |
| `growth-closure-logs`, `watch-reconnect` | log and closure bounds; watchers reconnect | qc 0, tests green (config 57 pass, 2 fail also on live; not rerun after a type-only fix) | yes; `cache-hits/stage-bundle-b` held an older config test |
| `journal-deaf-watcher`, `disk-stage/fsmonitor-*` | journal watcher; 256 MB fsmonitor bound | fsmonitor qc and tests green | yes (earlier) |
| `health-ts` (health record + refused restart, TypeScript) | replaces `health-record` and `health-refused` | qc 0; tests passed before the last edit (nesessionmanager alert report-only), machine-health not rerun | **no** |
| `health-rust` (after `health-ts`) | two `.rs` files | not compiled | **no** |
| `health-soak` (after `health-ts`) | `repo fleet soak`, 24 h and 7 d | **no test run has passed**, no qc, no typecheck; first remove the files listed in `health-soak-temporary-overlay-files.md` from `tree/` | **no** |
| `store-serving-alarm` | "NFS server serves nothing" (log and `fleet status`, no push) | Python oracle only | **no** |

Do not land: `health-refused`, `health-record` (superseded; the landing session was told, not confirmed read), `daemon-nesession-WITHDRAWN-do-not-land`, `mcp-idle`. `cache-memory-bound` already equals live.

Blocker `g1-server-1376`: stage tests are refused because live `🔬️test-file/🔣️.json` has `/vitest/targetLocations`, which its schema rejects. Fix first.

## Findings that count
* **Memory balance** (16 GB workers, `worker-memory-balance-2026-12-23.md`, `top` footprint): replica daemon 2.8 to 3.5 GB (0.5 to 0.8 in RAM), our bun jobs 2.2 to 2.6, sidecars 1.2 to 1.9, git fsmonitor 1.0 to 1.3, compressor about 3.6 GB. Unused bookings and waiting requests, not the memory reading, refuse placements (`memory-judging-2026-12-23.md`).
* **Incident 07:42:** `sudo killall nesessionmanager` on the hub (advised by this work, wrongly) froze `nfsd`; the fleet was cut off until `nfsd` was restarted at 08:00:39; 17 workers were writing again by 08:05. Never restart it; restart a system service first on one worker.
* **Cisco filter:** the hub runs the Cisco socket filter (`net.cfil.active_count` 1); the likely link between the restart and the frozen `nfsd`, and the suspect for `nesessionmanager`'s 11 GB growth. Both unproven. Workers have no network extension (2 sampled).
* **g1-m08:** `fseventsd` 4.4 GB, restart refused (no sudoers rule). Root cause of `fseventsd` growth still not found.
* **Hub:** `mds_stores` indexes about 1.2 million store blobs (`root-daemons-2026-12-24.md`). The `health` sidecar had hung at 2.2 GB and was restarted (170 MB after).

## Only the user can do
1. Hub: add `/Users/Shared/semio-store` under System Settings > Spotlight > Search Privacy. No `killall`.
2. Decide the sudoers line in `fleet-health-plan-2026-12-23.md` (`fseventsd`, `mds_stores` only), workers first; it lets g1-m08 recover.
3. Before restarting a grown `fseventsd`: `sudo sh fseventsd-diagnose.sh > fseventsd-$(hostname -s).txt 2>&1`.
4. g1-m14: quit Activity Monitor (3.8 GB).

## Next step
Fix `g1-server-1376`; rerun and hand over `health-ts`, then `store-serving-alarm`, then `health-soak`; the landing session lands the rest in the order above once its hold (cache outage) lifts.

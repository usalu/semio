# Fleet Daemon Impact

Checked at 2026-12-10T13:41:41.970694+00:00. The local machine record, signed registration and daemon lock identify this checkout as **g1-m18**, which appears in the coordinator’s restart list. The local daemon started at 2026-12-10T13:39:46.489000+00:00 with PID 70493 and is writing fresh health records. Its store reports `ok`.

The active daemon reports code `195c1d17aa5b`. The upgrade journal reports `recovering` at step `restart` with reason `snapshot-upgrade: 195c1d17aa5b -> 5f69e6235a8d`. The daemon restart is evident, and adoption of the target code remains unverified. This check made no change to the daemon.

The later heartbeat at 2026-12-10T15:13:06.385000+00:00 reports origin `g1-m18`, PID 76585, code `5e79b06def19`, store status `ok`, and upgrade status `recovering` at step `restart`.
The 15:39 UTC liveness check found the same daemon PID 76585 and code digest, a fresh local heartbeat, and store status `ok`. Fleet worker observation timed out separately in the main workflow.

At 16:58 UTC, the live daemon was PID 32401, started at 16:18:43 UTC. Its heartbeat was 1 seconds old, with code `ed88ab51e6b4bc9e318a5d2e280dc3df3454d0496191a2e3aeec9087877ed70e` and store `ok`. The newer upgrade journal had advanced to `fetch` in `recovering` for snapshot-upgrade: ed88ab51e6b4 -> 0a9df0224cfd. The replacement had already restarted and this inspection sent no restart signal.

At 17:01 UTC, the scheduler still reported unavailable for g1-m18 in the direct fleet doctor request `20261210T165938321Z-775-k3brpo`. The fleet workers section also timed out in its status reader. Repository commands continued on the local runner.

At 17:14 UTC, the same live daemon and healthy store remained in place, and the staged upgrade had advanced to validation.

The 17:24 UTC fleet-wide doctor retry `20261210T172408379Z-75105-bx3ag9` could not assign a worker because it could not connect to the cache health endpoint. Local execution remained available.

The 17:57 UTC fleet doctor through Repo MCP in `20261210T175745699Z-65159-527k24` reported the cache health endpoint was still unavailable. The 17:58 local check found the same healthy PID 32401 and the staged upgrade in apply.

At 18:36 UTC, the local daemon had restarted again and was alive as PID 15493. Its heartbeat was fresh, store status was ok, and the staged upgrade journal was at restart. The fleet doctor in `20261210T183646207Z-82706-bcsdix` still could not connect to the cache health endpoint. This check sent no restart signal.

The 18:55 UTC readback in `20261210T185551459Z-39708-hvep6r` identified the same live PID 15493. The lock heartbeat was 3.2 seconds old, the store reported `ok`, and the running code was `ed88ab51e6b4`. The journal still targeted `0a9df0224cfd` at restart, and the health record showed shared-source trust blocked. Raster work remained on the local runner.

The 19:27 UTC fleet-wide doctor in `20261210T192750253Z-15109-q2a5w0` again reported the cache health endpoint unreachable. No remote transpile alternative was needed once the managed local stage admitted.

At 20:21 UTC, g1-m18 PID 15493 still recorded a fresh 4.1-second heartbeat, store `ok`, code `ed88ab51e6b4`, shared-source trust blocked, and staged upgrade recovering at apply. Fleet doctor `20261210T202108136Z-82137-5tbtyi` failed its fleet observation timeout. The local verification continued.

At 20:38 UTC, daemon PID 88753 had started at 20:25:26 UTC. The heartbeat was 4.3 seconds old, the store reported `ok`, and the running code was newer at `5b1e14ad9293e`. Shared-source trust remained blocked. The separate journal was 39 minutes old with a previous recovery entry and could not establish the running version. This check sent no restart signal. Evidence is in `20261210T203833500Z-16171-3b7u7q`. Raster verification continued locally.

The 21:06 UTC fleet doctor in `20261210T210623838Z-7691-91orbx` timed out while observing fleet workers. It did not receive an assignment. The governed Raster builds continued locally.

The 21:37 UTC readback `20261210T213757733Z-12495-zaqx3j` showed another live g1-m18 daemon, PID 91267, code `0ee24db055d5`, with a 3.0-second heartbeat and store `ok`. Shared-source trust remained blocked. Raster verification continued locally.

### 22:43 UTC recheck

The local g1-m18 daemon now reports PID 91267, code generation `0ee24db055d5`, a 4.3-second heartbeat, and a healthy local store. Shared-source trust remains blocked. The observer never signaled or relaunched the daemon. The fleet-wide doctor declined assignment because it could not connect to the cache health endpoint, so the Raster verification continues through local repository tools.

- Local evidence and run receipt `20261210T224341510Z-96884-hw6nmg`.
- Fleet doctor receipt `20261210T224134884Z-91227-rrth0q`.

### 23:06 UTC recheck

The local lock still identifies g1-m18 and PID 91267 in `20261210T225954384Z-71973-4b91xt`. A new fleet doctor request reached fleet observation and ended without an assignable worker in `20261210T230542899Z-5478-6yos8j`. Local Raster verification continued.

### December 11, 00:44 UTC recheck

Fleet-wide doctor `20261211T004408688Z-28369-hqk5kf` ended without an assignable worker because the shared fleet store did not answer. Raster verification continued locally.

### December 11, 01:05 UTC recheck

The local daemon has restarted again. The lock identifies g1-m18 and PID 12804, with a 2.5-second heartbeat. Health reports code `cb95111d07d9`, store `ok`, and shared-source trust `blocked`. This check sent no signal. Evidence is in `20261211T010554257Z-81679-34nwwc`.

The 01:27 UTC fleet-wide doctor `20261211T012705548Z-74545-5xuyl1` again ended before it received an assignment, reporting `fleet-observation-timed-out`. Local tooling continued.

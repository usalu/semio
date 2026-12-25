# Offload saturation: demand, fit and local work (2026-12-24)

Read-only audit from the hub (`g1-server`). Window: 06:37:27 to 06:46:48 local, 18 samples, one every 30 s. Scheduler log timestamps are UTC (local minus 1 h).

## Answer

- Slots are not the limit: 4 to 20 actions executed (mean 11.1) on 120 to 132 slots.
- Queued work does not fit the free workers. The limit is memory admission and worker readiness, then platform restrictions (recovery-only workers, pins).
- Demand is also too small to fill about 80 idle cores. About 24 `repo fleet run --on=any test-file` submissions were open on the hub at 06:46. Even all of them running would not use 80 cores, if a test file uses about one core (not measured here).
- The hub does little offloadable work locally. No Rust unit of the main checkout was counted during 6 minutes.

## 1. Scheduler

| Measure | Value |
|---|---|
| Queued | 0 to 23, mean 7.4 |
| Executing | 4 to 20, mean 11.1 |
| Registered workers | 12 or 13 of 23 machines |
| Workers without headroom | 3 to 7 per sample |
| Completed / failed in the window | 465 / 319 (disjoint counters) |
| `offloadRejected` in the window | 314, so about 40 % of finished actions ended declined |
| `refused` (worker sent an action back) | 339 |
| Cancelled while queued | 103 |

The queue understates demand: an if-idle action with no candidate is declined at once and not queued. Queue wait was p50/p90/max 0/6/12000 ms at 06:37 and 5/6120/96150 ms at 06:44, so it grows in bursts.

Queued platform keys: mostly `semio-checkout-test=1;semio-operation=test` (up to 11 queued with 13 matching workers), up to 4 pinned to `g1-m02` (1 worker), and 1 or 2 compiler units (`argv-1`).

### Why actions were declined

Scheduler log 05:37:04Z to 05:46:59Z: 305 declines, 143 of them pinned to one machine. Each decline names a reason per machine; the counts below are machine reasons, not actions.

| Machine reason | Count |
|---|---|
| not ready for gate work (`need.admits` false) | 896 |
| serves only recovery operations (`g1-m17`, `g1-m07`: implementation not promoted) | 509 |
| excluded (requester, pin, already tried) | 412 |
| host capacity ledger admits less than the test file needs | 270 |
| is the requester | 160 |
| physically too little memory | 150 |
| no need report | 60 |
| cooling down after a refusal | about 100 or more |

Refusals by workers in the same window: memory 194, not-ready 97, replica-behind 37, queue-order 20.

`admits` is false when the worker drains, is not ready, has a disk problem, has load at or above 1.5 per core, or has no ledger room (`🛰️agent/🟦️.ts:93`). The log does not say which, so the 896 cannot be split. Load at or above 1.5 per core held for `g1-m15` (21.6 on 10 cores) in the hosts record.

Since 04:35Z (69 minutes): 1493 declines, 819 pinned. There were 2441 ledger reasons, all with floor 3276 MB; in 2253 of them (92 %) the machine had physically enough free memory above the floor. Medians: need 1536 MB, ledger room 1216 MB, physically free above the floor 2089 MB.

### Memory is the capacity of test files

A test file is admitted by need: its declared row (900 to 4600 MB) or 1536 MB (`🌡️load/🧮️need`). The floor on the 16 GB machines is 3276 MB. From one hosts record (available minus 3276, divided by 1536), the 13 machines with an execution record could take about 19 test files at once, against 130 slots. This is an estimate: it ignores the ledger, load and running actions.

## 2. The 184 cores

`fleet status --section=hosts` at 06:37: 104.3 of 184 cores busy (18 machines reporting); remote execution 6 running, 20 queued.

- Not registered but reporting: `g1-m03` (100 % CPU, load 49 to 79), `g1-m04` (Linux, 12 cores, 53 %), `g1-m08` (57 %), `g1-m10` (30 %), `g1-m13` (37 %).
- Offline: `g1-m05` (Windows, 16 cores), `m06`, `m12`, `m19`. No record: `m09`.
- Workers records: `m03` and `m10` withhold tools, cargo and run; `m08` has a stale readiness beat; `m13` holds worker-status for an unsettled macOS grant; the `m04` readiness loop ends with status 1.
- Linux and Windows machines cannot take `darwin-arm64` actions.

Agents on workers: the fleet records do not name processes, so they cannot show whether agents run there. They show readiness stages that build locally (`m14`, `m20`: dependencies; `m17`, `m22`: native) and per-machine local queues (`m22`: 9 queued, 1 running).

## 3. Local work on the hub

Mean of 16 `ps` samples, 10 cores, 32 GB. `ps %cpu` is a decaying average, and short processes between samples are missed.

| Category | Cores | RSS GB | Offloadable |
|---|---|---|---|
| system and apps (nfsd, fseventsd, mds, Finder, ...) | 2.18 | 3.1 | no |
| remote-execution and remote-cache processes (includes the worker's actions for others) | 1.84 | 4.5 | no |
| other repo CLI and bun processes | 1.29 | 4.1 | partly (`show`, staging) |
| shell search and copy (`bfs`, `ugrep`, `cp`) | 1.22 | 0.2 | no; avoidable |
| test runners | 0.47 | 2.8 | partly |
| fleet host and replica | 0.38 | 1.3 | no |
| Claude | 0.24 | 2.9 | no |
| cargo and rustc | 0.19 | 0.1 | mostly `cargo metadata`, not a compile |
| typecheck | 0.02 | 0.1 | yes, negligible |
| repo MCP | under 0.01 | 0.1 | no |

By the root of the process tree: `repo replica run` 2.24 cores (fleet services below it), sidecar graph runner 0.40 / 1.8 GB, `repo fleet run test-file` 0.26 / 1.9 GB, `repo mcp` tree 0.23 / 0.5 GB, `cache-hits-land-beside.sh` 0.16, `repo stage cargo` 0.13, `bun test` 0.06.

So offloadable work run locally was about 1 core or less. Not offloaded because:

- MCP servers are stdio processes of the local agent.
- `cargo metadata` is a tool query with no output to ship.
- Direct `bun test <file>` (about 0.06 cores) bypasses `repo test-file` and `repo fleet run`, so no offload path sees it.
- `show` (graph inference, 554 of 5875, ETA 22800 s, 4608 MB admitted) is a local graph build. I found no remote path for it.

Memory is the hub problem: at 06:45 the warden reported `danger` (swap out 215 MB/s) and cancelled a `🏛️seal` process holding 9412 MB on a 2048 MB grant. Load rose to 76 during the window; my own status commands added some of it. Agent `find`/`ugrep` scans over the checkout and `~/.local/share/semio` cost 1.2 cores.

Hub ledger reservations exceed use: several `unadmitted-run` rows reserve 1024 MB each and observe 12 to 180 MB.

## 4. Offload counters and policy

Counters are one byte per event, lifetime of the files (from November), Rust units of the main checkout only. Tests and typechecks are not counted, and stages keep their own counters.

| Counter | Value |
|---|---|
| `out` | 88280 |
| `refused` | 5294 |
| `fellBack` | 20943 |
| `local-slot` | 57551 (of these fleet-idle 9680, last written 12-18; fleet-busy 2075) |
| `cheap` | 38458 |
| `infrastructure` | 18037 |
| `not-portable` | 7914 |
| `unmapped-path` | 3670 |
| `deadline` | 3086 |
| `unmeasured` / `no-idle-machine` / `queue-timeout` | 2155 / 2038 / 1897 |

No counter changed between 06:37:53 and 06:43:45.

Policy (`🚀️offload`, mode `distribute`): expensive units go to a worker; units worth a round trip go to an idle worker even with a free local slot; cheap units and units with a free slot while no worker is idle compile locally (`🚦️admission`, `offloadGateV1`). The historic fleet-idle local-slot counter has not moved since 12-18.

## 5. Levers, largest first

1. Gate admission on the workers. Most declines are readiness or memory, not slots:
   - make `not ready for gate work` name its cause (load, ledger, disk, drain) so the 896 can be split;
   - charge the host capacity ledger by observed memory rather than declared reservations. 92 % of ledger declines had physical room. That over-reserved rows cause this on the workers is inferred from the hub ledger; worker ledgers were not read.
2. Promote the implementation on `g1-m17` and `g1-m07` so they take tests again (509 machine reasons, 2 of 13 workers).
3. Register the reporting but unregistered Macs (`m03`, `m08`, `m10`, `m13`, 40 cores).
4. Submit unpinned: pinned actions were 47 % of declines in the window and 55 % over 69 minutes.
5. Raise demand once admission holds: submit test files in wider batches.

## Method and files

- `offload-saturation-sample.sh`, `offload-saturation-demand-analyse.py`, `offload-saturation-demand-log.py`, `offload-saturation-demand-ancestry.py` in this folder.
- Raw output in `🗑️generated/offload-saturation-*`.
- No builds or tests started.

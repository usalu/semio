# 📏️ Coordinator Memory Survey (2026-12-04 02:50)

Host: 32 GiB coordinator (group server, runs relay to g2–g5). Sampler: `sample-footprint.sh` (phys_footprint every 30 s → `🗑️generated/footprint.log`).

| Process | Role | Age | phys_footprint | Notes |
|---|---|---|---|---|
| 80587 | sidecar `cache` (remote-cache server) | 1 h | 8.6 GB | JSC heap 7.7 GB, 52 M objects (19 M Array, 7.3 M string, 5.6 M Object, 285 k Set). Index rows 563 k, slots 465 k, bySlot 284 k. Memory governor `hard` (bound 3.84 GiB) since 01:15, sheds 8, reclaims 339; heap kept growing. Post-GC floor rose 0.4 → 1.4 → 2.5 → 3.2 GiB within 15 min. |
| 57645 | sidecar `cache` successor | 3 min | 0.5 GB ↑ | started while 80587 still alive → two cache heaps at once (handover overlap). 366 cache restarts since 11-22 (`counters.json`). |
| 39753 | replica supervisor `--boot-child run` | 16 min | 1.4–2.0 GB | daemon logs repeated "graceful reload … restart inside the running boot stage". |
| 34178 | `repo service host run` evaluated loader child | 12 h | 3.1 GB | RSS 0.6→0.9 GB in the same 12 h; compressed most of it. |
| 874 | `script.ts relay --peers g2..g5` | 9 d | 364 MB | |
| 62281/68269 | `repo land batch` | 1–2 h | 150–285 MB | short-lived |
| 30935 | `repo service host run` | 12 h | 180 MB | |
| sidecar agent/scheduler/ready/pool, warden, fleet boot entry | | | 12–120 MB | |
| 65874 | fseventsd (system) | 1 d 16 h | 4.9–6.1 GB RSS | grows with FSEvents clients that keep streams / do not drain; source in repo watchers. |

System: free 48 %, 3.5 M pageouts, capacity admission in the replica log waits 700–1000 s for 4 GiB ("swap is crowded").

Logs: `.cache/f/sidecars/build-cache.log`, `~/Library/Logs/semio-fleet-replica.log`, cache governor `.cache/b/p/m/fleet/cache-server/v1/{memory.json,memory-facts.json,counters.json}`.

## 🌐️ Workers (memory mirrors `/Users/Shared/semio-store/v1/origins/<origin>/memory.json`, 03:00)

8 of 16 workers at warden level `guard`/`danger`; swap 1.4–32.8 GB on 16 GB machines. Per-process `tree`/`others`:

| Process | Range on workers | Ages |
|---|---|---|
| replica supervisor `--boot-child run` | 1.0–1.9 GB on all 15 | 11–52 min (reloads every ~30–50 min) |
| whole `boot.sh run` tree | 1.0–2.8 GB | |
| fseventsd | 1.7–5.8 GB on 7 macOS workers | |
| `git fsmonitor--daemon` (enabled by the replica, README claims 10 MB) | 0.4–2.1 GB | |
| unit-cache `📜️script.ts --semio-un…` (sealed copy) | 1.0–1.75 GB | 187–1304 min |
| composition slice-pool `👷️worker.ts` | 0.5–3.2 GB | 0–24 min |
| `repo service host run` evaluated child | 0.3–0.5 GB (3.1 GB coordinator) | up to 3 d |

Fleet status readers time out under this load (`backlog`, `storage`, `fleet`, `workers`, `memory`, `rates` > 5 s), so `repo fleet status` shows no worker memory; the mirrors are read directly.

## 👁️ Replica watch plan (this worktree)

`REPLICA_WATCH_LAYOUT_V1` excludes only `node_modules .nx .cache target dist`; 38 recursive top-level FSEvents roots, including never-replicated generated trees (`🗑️generated`, `test-results`, `.venv`, `.pytest_cache`, `tmp`, `temp`). FSEvents filters by stream path only, so fseventsd queues every event below these roots for the replica.

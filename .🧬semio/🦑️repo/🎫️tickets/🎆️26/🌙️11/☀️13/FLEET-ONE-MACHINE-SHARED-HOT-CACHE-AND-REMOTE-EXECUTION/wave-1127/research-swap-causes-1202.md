# 🧮 What Causes the Swap on the Coordinator and the Workers (12/02 02:25)

Sources: coordinator `top -o mem`, `vm_stat`, `sysctl vm.swapusage`; every worker's warden facts `S/origins/<o>/memory.json` (S = /Users/Shared/semio-store/v1), sampled 02:24. Footprint = resident + compressed + swapped (what `top MEM` and the warden show); RSS hides swapped memory.

## Coordinator g1-server (32 GB RAM): swap 51.7 GB used

| Consumer | Footprint | Ours? |
|---|---|---|
| `fseventsd` (macOS file-event daemon) | **53 GB** | no — OS daemon, grows with file-system churn |
| `mds_stores` (Spotlight indexer) | **23 GB** | no — OS daemon, indexes the churn |
| fleet cache server child | up to ~11 GB per 30 min before the watchdog restarts it (now capped at 3 GB) | yes — leak, fix H434 queued |
| all fleet/build processes together | ~3–4 GB now (grants 16 GB reserved) | yes |
| Claude desktop + helpers | ~5 GB | no |

**Cause:** about 75 GB of the swap is two macOS daemons, not our processes. Both scale with the number of file-system events. We generate an extreme number: every land creates an APFS clone overlay of the whole framework (`~/.l-<lane>`), every test makes a sandbox, the replica rewrites files from 17 machines, and caches churn under `.cache/`. Since the last reboot (7 days ago), the machine has seen 450 M swap-outs. fseventsd never shrinks until it is restarted.
**Fix (no restarts, per user rule 12/02):** remove the growth at its source so the daemons stay small at any uptime. Lane H440 (a) finds and closes FSEvents streams our processes leak (recursive file watchers re-created per restart or per test and never closed), and (b) moves land overlays, test sandboxes and churny caches to a fleet-managed volume with event logging and Spotlight indexing off.

## Workers (16 GB RAM): swap 1.4–19 GB

| Worker | Swap | Our work (largest) | Foreign (largest) |
|---|---|---|---|
| m13 | **19.4 GB** | cargo 2.3 GB, bun-eval 1.5 GB | fseventsd 3.9 GB, ChatGPT 2.0 GB, fleet boot 1.4 GB |
| m02 | **12.7 GB** | plan slice worker 4.2 GB | fseventsd 2.6 GB, ChatGPT 1.3 GB, boot 1.0 GB |
| m04 (Linux) | 8.1 GB | bun-eval 2.1 GB, cargo 1.0 GB | systemd --user 1.7 GB |
| m14 | 5.8 GB | slice worker 3.1 GB, pool child 1.7 GB | Claude desktop 3.3 GB |
| m11 | 4.7 GB (danger) | **slice worker 5.8 GB**, bun-eval 3.5 GB | ChatGPT 2.1 GB |
| m07 | 4.1 GB (danger) | bun-eval 6.2 GB, cargo 2.3 GB | ChatGPT 1.9 GB, git fsmonitor 1.1 GB |
| m01 | 1.7 GB | slice worker 2.6 GB | git fsmonitor 2.5 GB, ChatGPT 1.6 GB |

**Causes, in order of size:**
1. **Our readiness work does not fit 16 GB.** The plan slice worker takes 1.5–5.8 GB, bun-eval jobs (typecheck/test/graph) 1–6 GB and cargo 0.6–2.3 GB. Grants reserve 5–11 GB per worker. The selected plan read alone peaks around 8 GB. Fixes: H418, H420 and H428 have landed (the coordinator produces and publishes the plan, plus memory release). H422 (lean publish on workers) is queued, and the per-owner plan memory (~13 MB per owner) is still open.
2. **Foreign memory is 6–11 GB on every worker.**
   - ChatGPT desktop is running on every macOS worker (1.3–3 GB each).
   - Claude desktop runs on m14 (3.3 GB).
   - `git fsmonitor--daemon` takes 0.5–2.5 GB on m01, m07, m08, m10, m15 and m16.
   - fseventsd takes 2.6–3.9 GB on m02 and m13 (the same churn problem as the coordinator).
   - The fleet's own boot daemon (`boot.sh run`) takes 1.0–1.4 GB on every worker, which is ours and heavy for a supervisor.
3. **Admission counts foreign memory, but peaks overshoot.** A slice worker grows past its grant (H416's funding decisions now catch the unfundable case). Swap then absorbs the overshoot instead of the work waiting.

## What follows
- **Ours, actionable now (lane H440):**
  - keep `git fsmonitor--daemon` off in fleet checkouts (or bound it);
  - slim the 1.0–1.4 GB fleet boot daemon;
  - move land overlays and test sandboxes off the watched, indexed tree to cut fseventsd and Spotlight load on every machine;
  - make admission reserve the measured foreign baseline.
- **Ours, root fixes in progress:** H441 (cache server leak, replaces H434's self-restart guard), H442 (graph read heap retention, replaces H433's checkpoint-restart), H422 (plan publish on workers).
- **Desktop apps on workers** (ChatGPT, Claude): admission reserves their measured footprint (H440), so the fleet stays functional while they run.

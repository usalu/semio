# 🩺 Result HL: Host Load 40-47 On g1-server (2026-12-10 03:41-03:43)

## Numbers

- Load average at start: 49.89 / 47.94 / 47.42 (1/5/15 min). At end: 53.36 / 49.65 / 48.12. Host has 10 cores.
- Three `ps -Ao pid,ppid,etime,pcpu,rss,command` samples, 20 s apart. Raw data: `🗑️generated/HL/ps-samples.txt`, grouping script: `🗑️generated/HL/group.awk`.
- Caveat: on macOS `ps %CPU` is the lifetime average (cputime / etime), not instantaneous. The group sums show where the CPU budget goes over each process's life. They do not show the exact instantaneous split, so the load of 50 is only partly explained by them.

Sum of `%CPU` per group (lifetime average, summed over all processes; 100% = one core):

| Group | Sample 1 | Sample 2 | Sample 3 |
|---|---|---|---|
| bun (repo, under `.cache/b` and `Documents/semio`) | 362.5% (27 procs) | 428.1% (27) | 235.0% (27) |
| other (incl. `bfs` and `ugrep` helpers, about 580 procs) | 370.4% (579) | 279.9% (581) | 476.7% (587) |
| spotlight (mds, mdsync, mds_stores) | 31.3% | 34.8% | 35.2% |
| rustc | 4.6% (4) | 18.9% (4) | 17.9% (4) |
| cargo | 8.6% (9) | 19.5% (10) | 17.6% (10) |
| git | 7.7% (3) | 36.1% (5) | 7.1% (3) |
| diskimages-helper and diskimagesiod | 5.7% | 22.6% | 21.8% |
| fseventsd | 16.2% | 8.7% | 4.9% |
| nfsd | 63.3% | 47.9% | 39.2% |
| bun-other | 0.0% | 0.0% | 0.0% |
| Total | 870% | 897% | 855% |

Notes on the groups:
- The `bfs` processes (`bfs -S dfs ... -exclude (... Group Containers ...)`) and `ugrep` processes are in "other". Together they account for roughly 330% in sample 3 alone. They are short-lived search helpers spawned by the tool layer. They are the main source of churn (5-7 live at any sample, each 0-150% CPU). The process is not an orphan; it is run and ends quickly.
- `nfsd` (pid 272, parent 1, up 15 d) is a system NFS server with 40-63% lifetime average. Nothing in the repo owns it; it is not killable here.
- `mdsync -s mdworker-scan` (pid 10974) at 16.9% and `mds` (pid 34003) at 11.2% in sample 3 are the Spotlight workers. `mds_stores` (pid 81175) is at 0.0%.
- Cargo and rustc together are about 25-35% lifetime average, and only 3-5 rustc processes were live per sample. The brief's "one cargo per lane" is respected in these samples.
- The largest instantaneous consumers in the last sample were `bfs` (151.8% and 46.3%), a cache-image bun (`.cache/b/t/m/bun`, pid 65932, 94.5%), another bun (pid 67743, 85.9%), `repo show projects` (pid 69177, 82.8%), `nfsd` (39.2%) and `ugrep` (43.2%, 36.6%, 30.7%).

## Spotlight And Cache Volumes

- `/Users/ueli/Documents/semio/.metadata_never_index` is present. `/Users/ueli/Documents/semio/.cache/.metadata_never_index` is present. `.cache/b` itself has no marker, but it is not a volume (it is a plain directory).
- There are 12 repo-owned cache volumes mounted under `/Users/ueli/Documents/semio/.cache/b/*/m` (including nested `native/m` under `b/n/m/<hash>`). All 12 already have `.metadata_never_index` at their root, and `mdutil -s` reports "Indexing and searching disabled" for each (`🗑️generated/HL/cache-mdutil-before.txt`).
- Action: no file was created because no cache volume lacked the marker. Nothing was changed.
- The `/` and `/System/Volumes/Data` volumes report "Indexing enabled". These are system volumes and were not touched. Spotlight CPU (mds, mdsync) is coming from the Data volume scan, not from the repo cache volumes.
- `mdutil -s /Users/ueli/Documents/semio` reports "unknown indexing state" for the directory. This is consistent with the never-index marker at the repo root.

## Orphans (ppid 1, over 6 h, repo or cargo related)

- No `cargo` or `rustc` process has ppid 1 in any of the three samples. Nothing was killed.
- Repo-related processes with ppid 1 and age over 6 h (0.0% CPU across all samples unless noted):
  - pid 15948 `bun` (repo cache runtime, `.lv/o/3f08/s/repo-5`), age 1 d 06 h, 0.0%. Report only.
  - pid 40028 `bun -e setInterval(()=>{},1000)` (idle sleeper), age 3 d 18 h, 0.0%. Report only. Looks like a leftover keep-alive.
  - pid 87656 `bun ./script.ts relay --peers g2=/Volumes/semio-peer` (cache bun), age 4 d 14 h, max 31.7% lifetime average. Looks active. Not killed.
  - pid 34583 `bun rust-image-guard-loop.ts` (age 3 h 40 min, under 6 h). Not orphan by age.
  - pid 58160 `repo dashboard daemon serve`, age 4 h 22 min. Not killed; not in scope for this lane.
- Not killed by rule: all `bun`, `repo`, `git`, and `ugrep` processes.

## Verified-by

- `ps -Ao pid,ppid,etime,pcpu,rss,command` three times, 20 s apart, at about 03:41 to 03:42 (raw file in generated/HL).
- `mount`, `hdiutil info`, `mdutil -s` on each of the 12 cache mount points (cache-mounts.txt, cache-mdutil-before.txt).
- `uptime` before and after sampling.

## Not Done

- No instantaneous CPU attribution (would need `top -l 2 -stats pid,cpu` or `powermetrics`, the latter needs sudo, not used).
- No changes to Spotlight or disk-image state were needed, so nothing was modified on disk.
- The `nfsd` and `mds` processes belong to the system and were left alone (no sudo).
- Orphaned idle bun processes (pids 15948, 40028) were reported but not killed, since the kill rule covers only cargo and rustc.
- No `.metadata_never_index` file was created (see above).
- Written, not run: none. Every number above comes from a command run in this session.

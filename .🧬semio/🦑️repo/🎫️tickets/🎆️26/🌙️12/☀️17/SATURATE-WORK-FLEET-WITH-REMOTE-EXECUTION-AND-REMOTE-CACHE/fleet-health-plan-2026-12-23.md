# 🩺️ Fleet health: plan and first measurements (2026-12-23, about 19:45)

## Results first
- **`fseventsd` on the hub did not grow again:** 5.6 MB footprint 14.7 h after the restart at 03:56, under the same or heavier load. Its growth is episodic, not proportional to the event rate.
- **Refuted by experiment** (`fseventsd-growth-experiment.sh`, `-client.c`, `-churn-client.c`; footprint from `top`): 4 clients that drain, are `SIGSTOP`ped or block in the callback, each with 4 x 5,000 create/unlink pairs: flat at 5.4 to 5.9 MB (the events are dropped); 3,000 streams created and destroyed in one process plus 300 processes leaving 4 streams each: +0.6 MB; 20 disk image attach/detach cycles: +0. So a stopped or slow client at this scale is not the cause.
- **Root cause of the `fseventsd` growth: still open.** Its internals need root. Next evidence: `fseventsd-diagnose.sh` (user runs it once on a grown Mac before restarting) and a footprint series from every machine (not published today: `.cache` is protected from the mesh, warden lines are not kept).
- **What grows on the hub now** (`top` footprint): `mds_stores` 13 GB (Spotlight), `nesessionmanager` 11 GB, our replica daemon 3.3 GB, `git fsmonitor--daemon` of the checkout 1.4 GB after 14.7 h (no bound active: the 256 MB stop exists only in code the running binary predates, or does not run there; to be checked), 5 bun processes of 1 GB.
- The warden already watches `mds`, `mds_stores`, `mdworker_shared`, `fseventsd` (limit 4096 MB) and calls `sudo -n /usr/bin/killall`. No sudoers rule exists, so it only writes to its own stderr, which nobody reads.

## Root permission: two options
| | sudoers line | root LaunchDaemon |
|---|---|---|
| Root code | none | a script we would own and update by hand |
| Who decides | the warden (tested, already written, reports) | the script, blind to the fleet |
| Risk | any process of the account can restart these two daemons (launchd starts them again) | a root-run script to keep safe |
| Update later | no password needed | password on 22 Macs each time |

**Choice: sudoers line.** Exact step per Mac, in Terminal (validates before installing):
```bash
f=$(mktemp) && printf '%s ALL=(root) NOPASSWD: /usr/bin/killall fseventsd, /usr/bin/killall mds_stores\n' "$(id -un)" > "$f" && sudo visudo -cf "$f" && sudo install -m 440 -o root -g wheel "$f" /etc/sudoers.d/semio-daemons && rm "$f"
```
Undo: `sudo rm /etc/sudoers.d/semio-daemons`. `nesessionmanager` is left out: restarting it drops network extensions (VPN), which would cut the mesh.

## Work, in order of effect
| # | Piece | Who |
|---|---|---|
| 1 | Health record: every worker publishes footprint and uptime of system daemons and of our long-running processes, stopped and zombie processes, stream holders, disk, swap; limits and growth rate; finding with the person's action | Sonnet |
| 2 | Bound `git fsmonitor--daemon` and replica daemon by footprint; warm restart before the limit; test daemons: gate defect g1-server-1346, then land `fsmonitor-tests` | Sonnet |
| 3 | Watchers reconnect after a `fseventsd` restart: one test per watcher (journal, replica, folder-watch, git monitor, Bun `watch`) | Sonnet |
| 4 | Store audit: size, growth, bound, enforcer on each reachable machine | Haiku reads, Sonnet closes gaps |
| 5 | Silent or permission-window machines reported within minutes; load shedding near limits | Sonnet |
| 6 | Soak report over 24 h and 7 d from the health records | Sonnet |

Changes go in stage folders (`repo land checkout`), checked and landed by the queue of "Fleet: raise the shared cache hit rate". Workers run a `repo` binary of 21 Dec, so only TypeScript changes reach them.

## Addendum: 22 December compared (20:00)
- Records of 22 Dec (`disk-load-22dec-for-fseventsd.md` in the shared notes): 23:17 `fseventsd` 5.3 GB footprint, 141 % of a core, load 36 to 43, 40 leaked `git fsmonitor--daemon` on test folders, 14 dead attached images. No event rate per tree and no time series were recorded.
- Load is not the difference: today's load is 45 to 53 with `fseventsd` at 5.6 MB.
- Deleted watch roots refuted (`fseventsd-deleted-roots-experiment.sh`): 40 clients whose folders were deleted, then 40,000 create/unlink pairs beside them: 6.6 MB at most, back to 5.6 MB after the clients ended.
- Not covered by any probe: git's daemon itself as a client, dead attached images as watched volumes, history replay (`sinceWhen` in the past) and durations of days. The last three need the fleet time series; history replay is not run on the hub because a large replay could grow a daemon nobody here can restart.

## Incident 2026-12-24 07:42: hub NFS server served nothing
* Cause in time: `sudo killall nesessionmanager` on the hub at 07:42:01, run by the user on the advice of this work. From that second `nfsd` counters stood still while connections stayed established; all workers were cut off from the store and left the scheduler. Nothing raised an alarm for 12 minutes. Recovery asked of the user: `sudo nfsd restart`.
* Rule: a system service is restarted first on one worker, never first on the hub.
* `nesessionmanager` is never restarted by any proposal or automatic repair; its growth stays open (cure without cutting connections, for example at a planned restart of the machine).
* Alarm to build, "NFS server serves nothing": server counters unchanged for 60 s while clients are connected, or no origin but the hub writes to the store for 3 minutes.

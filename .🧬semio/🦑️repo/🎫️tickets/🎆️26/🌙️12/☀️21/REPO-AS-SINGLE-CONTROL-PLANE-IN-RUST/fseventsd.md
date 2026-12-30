# 🍎️ fseventsd memory: read-only study (22 Dec, 21:55–22:15)

Nothing was stopped or changed. No build. Two short listeners of my own (90 s and 45 s, one stream on `/`, released afterwards) counted events. No root access, so the daemon's heap and its client list were not inspected.

## Evidence

### Size
- `top` for pid 104: MEM 16 GB, of it 13 GB compressed, 6 days uptime. Resident size moved between 4.3 GB and 2.65 GB within two minutes.
- Swap: 10.8 of 12 GB used.

### History store on disk
- `/System/Volumes/Data/.fseventsd` holds about **101,900 files** (APFS directory size 3,261,216 bytes; calibrated as 64 + 32 per entry). It gained 10 entries in 100 s.

### Event load
| window | events | share by place |
|---|---|---|
| 90 s from 22:04:38 | 46,339 (515/s) | agent scratchpad 90.9 %, repo sources 5.5 %, `.cache` 1.2 % |
| 45 s, a few minutes later | 7,032 (156/s) | `scratchpad/native-a45311` (a build folder) 50.2 %, outside the scratchpad 46.8 % |

- My listener (Python, trivial work per event) was itself told `UserDropped` 43 times in 90 s and 12 times in 45 s.

### The daemon's own log, 16:10–21:50
- 2,773 `USER DROPPED` lines, 6 client processes, all gone now. One of them (pid 6926) got 2,218, under **51 different client ids** between 16:41 and 20:00. No drop line after 20:00.
- 2,565 `fsevent_add_client` lines from **224 distinct processes**, 2 still alive (worker-status server, `semio-repo-watch`). Peak 417 lines in the 10 minutes from 19:00.
- 1,870 `scan_old: bailing out` lines (a reader of old history that found a mount without history).
- 43 `disk_logger_callback: Assign` (a logger set up for a volume). 8 disk images are attached now, two of them our `fixed.dmg` under `~/.l/3f08/x/` and two under `.cache/b/`.

### Our streams
| source | stream | released |
|---|---|---|
| replica watcher | one on the worktree; FILE_EVENTS, NO_DEFER, WATCH_ROOT; 50 ms; at most 8 excluded folders | yes, on drop |
| folder-watch (dashboard) | FILE_EVENTS, NO_DEFER | yes, on drop and on failed start |
| folder-watch history replay | from a saved event id | yes, at the end of the call |
| `semio-repo-watch` | FILE_EVENTS, NO_DEFER, WATCH_ROOT; replaced on `UserDropped` by one that replays history (up to 8 times, then a reported loss) | yes, old stream stopped, invalidated, released |
| Bun witness program | per device, short-lived | yes, unless a call threw |

- No unreleased stream was found by reading these sources. TypeScript `fs.watch` users were not audited.
- Running now: `semio-repo-watch serve` (pid 92308, 15 min old) and the replica daemon. No callback thread was busy in 20 ms samples of our long-lived processes; an idle stream has no thread, so this does not count streams.

## Guesses (not proven)
1. **Churn is the main feed.** Build folders and test trees create most events. Every event is queued for each client that watches a parent folder and is also written to the history store, whether we watch it or not.
2. **Slow or stopped readers make the daemon buffer.** The drop lines prove client buffers filled. Whether the daemon keeps memory after such a client has gone is not known.
3. **Replay makes it worse.** 51 client ids in one process fits a watcher that drops, reopens with a history replay, and drops again (`semio-repo-watch` does exactly this). I could not identify pid 6926. Replay reads from about 100,000 history files.
4. The growth is probably inside macOS and triggered by our load, not caused by one leaked stream of ours: the kernel tears down a dead process's ports, and only 2 of 224 registering processes are alive.

## What would help
- Only a restart of `fseventsd` (root) or of the Mac returns the memory now. That is the user's decision.
- Fewer events: build and test folders off the watched, logged data volume, for example on a volume carrying `.fseventsd/no_log` (the log shows macOS honouring it for one device). Live streams on that volume still receive events. Not tried.
- `semio-repo-watch`: after a drop, report a loss and rescan instead of replaying history while the load lasts. Needs a test with a slow reader first.
- To confirm guess 2 or 3: with root, `footprint fseventsd` and `heap fseventsd` before and after a heavy test run; and record pid and command of every watcher we start.

## Size after the restart of 22 Dec (sync-ready, read only, every 10 minutes)

| day time | memory |
|---|---|
| 22 23:42 | 4736K |
| 22 23:52 | 4464K |
| 23 00:02 | 4976K |
| 23 00:12 | 4336K |
| 23 00:22 | 5968K |
| 23 00:32 | 5840K |
| 23 00:42 | 5456K |
| 23 00:52 | 5104K |
| 23 01:02 | 5184K |
| 23 01:12 | 4544K |
| 23 01:22 | 5264K |
| 23 01:32 | 5024K |
| 23 01:42 | 4928K |
| 23 01:52 | 5056K |
| 23 02:02 | 4768K |
| 23 02:12 | 4624K |
| 23 02:22 | 4768K |
| 23 02:32 | 4752K |
| 23 02:42 | 4768K |
| 23 02:52 | 4624K |
| 23 03:02 | 4720K |
| 23 03:12 | 5840K |
| 23 03:22 | 6000K |
| 23 03:32 | 6016K |
| 23 03:42 | 5504K |
| 23 03:52 | 5632K |
| 23 04:02 | 5520K |
| 23 04:12 | 5360K |
| 23 04:22 | 4848K |
| 23 04:32 | 5392K |
| 23 04:42 | 4528K |
| 23 04:52 | 4896K |
| 23 05:02 | 4896K |
| 23 05:12 | 6080K |
| 23 05:22 | 4512K |
| 23 05:32 | 4976K |
| 23 05:42 | 5568K |
| 23 05:52 | 4800K |
| 23 06:02 | 5600K |
| 23 06:13 | 5024K |
| 23 06:23 | 4944K |
| 23 06:33 | 5216K |
| 23 06:43 | 4720K |
| 23 06:53 | 4656K |
| 23 07:03 | 6448K |
| 23 07:13 | 5808K |
| 23 07:23 | 5472K |
| 23 07:33 | 5168K |
| 23 07:43 | 5616K |
| 23 07:53 | 4928K |
| 23 08:03 | 5344K |
| 23 08:13 | 5488K |
| 23 08:23 | 5248K |
| 23 08:33 | 5168K |
| 23 08:43 | 5856K |
| 23 08:53 | 6080K |
| 23 09:03 | 5136K |
| 23 09:13 | 5120K |
| 23 09:23 | 5232K |
| 23 09:33 | 5152K |

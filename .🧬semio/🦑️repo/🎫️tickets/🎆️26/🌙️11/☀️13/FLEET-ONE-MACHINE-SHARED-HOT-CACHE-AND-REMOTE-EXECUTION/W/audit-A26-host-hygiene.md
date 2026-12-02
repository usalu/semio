# 📦️ Audit A26: Host Hygiene (wave 1201, read-only)

Host: coordinator Mac (origin g1-server), repo `/Users/ueli/Documents/semio`, 32 GB RAM.
Snapshot time: 2026-12-01 about 01:30. Load was 38 (not 25) during the audit, free memory 12.6 GB, swap 5.9 GB.
Nothing was killed, detached, deleted or edited. Every command below is for the coordinator to run.

Rules for the commands: `kill` sends SIGTERM. Run the verify step first. `hdiutil detach` by mountpoint, not by device number, because the top-level disk numbers of nested images cannot be inferred reliably.

## 1. Safe to remove (after the listed verify step)

### 1a. Processes

| # | Target (pid / path) | Age | RSS | Why stale | Verify first | Command | Frees |
|---|---|---|---|---|---|---|---|
| P1 | pid 50037 + child 50040, `bun -e setInterval` pair | 23h18m | 5.5 + 4.9 MB | ppid 1, leftover of an old test run | none | `kill 50040 50037` | ~10 MB, 2 slots |
| P2 | pid 51294 + child 51297, same pattern | 23h18m | 5.6 + 4.8 MB | same | none | `kill 51297 51294` | ~10 MB, 2 slots |
| P3 | pid 26103, sidecar-closure under `/Users/ueli/Documents/semio/.cache/scratch/25768-process-2rNXn0/sidecar-closure-xXeT1U` | 1d17h57m | 18.7 MB | ppid 1, state SN, sidecar from a finished process | `ps -p 26103 -o etime` still 1d+ | `kill 26103` then `rm -rf /Users/ueli/Documents/semio/.cache/scratch/25768-process-2rNXn0` | ~19 MB |
| P4 | Play CDN build tree: pid 34120 (`bash native-chain.sh`, ppid 1), 34131 (`bash native-play.sh all`), 24439 (same), 24443 (bun), 24477 (bun), 24532 (`bun ./site/script.ts build`) | 5d17h / 4d21h | 0.6 + 0.6 + 0.3 + 38 + 0.8 + 655 MB (now) | Play ticket `BUILD-SEMIO-TECH-PLAY-FOR-CDN-DEPLOYMENT` (26/09/23), more than 4 days old, no live parent. This tree holds the old-format capacity grant `rPP_bKYtJvxbfTSxUusB_A` (3584 MB counted) | Confirm the play ticket is closed or no longer building. Nothing in the tree has a newer child | `kill 24532 24477 24443 24439 34131 34120` | ~0.7 GB RSS and the 3.5 GB grant |

Notes on P4: after the kill, `repo capacity status` should drop the `rPP_` row. `repo doctor` reported healthy and did not flag this row, so it will not clean it up by itself. Then detach the play images (section 1b, play rows, only if the play lane is done).

### 1b. Disk images (hdiutil)

| # | Mountpoint | Device (partition) | Created | Size | Used | Why stale | Command |
|---|---|---|---|---|---|---|---|
| D1 | `/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed354110e5fc20e5ad2a99f6/native/m` | disk33s1 | 2026-11-27 05:59 | 159 MiB (fixed.dmg 166,764,544 B) | 37 MiB | Generation 4 days old, nested in a hash dir of an older generation | `hdiutil detach "<mountpoint>"` then `rm -rf "/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed354110e5fc20e5ad2a99f6"` |
| D2 | `/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed353b15ed6cccfc9fd80914/native/m` | disk41s1 | 2026-11-27 12:59 | 159 MiB | 38 MiB | same | `hdiutil detach "<mountpoint>"` then `rm -rf "/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed353b15ed6cccfc9fd80914"` |
| D3 | `/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed35c479a1be39706b966673/native/m` | disk63s1 | 2026-11-27 14:29 | 159 MiB | 38 MiB | same | `hdiutil detach "<mountpoint>"` then `rm -rf "/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed35c479a1be39706b966673"` |
| D4 | `/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed3503b040801bff7fed5a2b/native/m` | disk42s1 | 2026-11-27 21:28 | 159 MiB | 38 MiB | same | `hdiutil detach "<mountpoint>"` then `rm -rf "/Users/ueli/Documents/semio/.cache/b/n/m/4e015677855b6341ed3503b040801bff7fed5a2b"` |

D1 to D4 total about 670 MB of backing files (166 MB each) and four attach slots. Before detaching, run `lsof +D "<mountpoint>" | head` for each. No process was seen with a cwd inside these mountpoints. Only detach if they are not the current `n` generation. The `n/m` volume itself (disk19) is live and stays.
The Nov 14 hash dirs (`908c92…`, `a60539…`, `f0797d…`) are already detached and have no mount, so they only need `rm -rf` if the coordinator wants the disk space back.

Play images (after P4 is gone, and only if the play lane is finished): `hdiutil detach` for `/Users/ueli/.sinc/play/.cache/b/{l,o,d,t,p,r}/m` (devices disk21, disk23, disk25, disk27, disk31, disk29). The `r` image is at 91% (117 of 130 GiB) and is the one most at risk.

### 1c. Land caches and ticket generated output

| # | Path | Size | Why | Command |
|---|---|---|---|---|
| L1 | `/Users/ueli/.l-H380` | 8.2 MB (du measured) | lane H380 is dead | `rm -rf /Users/ueli/.l-H380` |
| L2 | `/Users/ueli/.l-H392` (35.0 GB), `/Users/ueli/.l-H399` (35.6 GB), `.l-H395`, `.l-H398`, `.l-H400`, `.l-H401`, `.l-H402` (each 4 KB or empty) | 70.6 GB for H392 plus H399 | lanes dead per coordinator; no process has a cwd in them; none has a hdiutil image | `rm -rf /Users/ueli/.l-H392 /Users/ueli/.l-H399 /Users/ueli/.l-H395 /Users/ueli/.l-H398 /Users/ueli/.l-H400 /Users/ueli/.l-H401 /Users/ueli/.l-H402` |
| L3 | `<T>/🗑️generated/H380` (27 entries under `<T>/🗑️generated`; H380 is the large one) | about 170 MB (`ls` total 170,040 KB). Largest: `land-h384b.txt` 55 MB, `land-h394b.txt` 27 MB, `land-h394.txt` 1.4 MB | tool-generated logs, lane H380 dead; `land-h384b`/`land-h394b` were written at 01:13 today, so check H384 and H394 are not running | `rm -rf "<T>/🗑️generated/H380"` (after checking H384/H394) |

`<T>` is `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION`.

### 1d. Scratchpads

| # | Path | Size | Why | Command |
|---|---|---|---|---|
| S1 | `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-4shSbK` | 0 KB | empty spare | `rmdir /private/tmp/claude-501/-Users-ueli--claude-spares-spare-4shSbK` |

### 1e. Capacity

| # | Row | Why stale | Resolution |
|---|---|---|---|
| C1 | `rPP_bKYtJvxbfTSxUusB_A` (older format, held by pid 24443, 3584 MB counted, 424,250 s since) | holder is the P4 tree | Clears when P4 is killed. Re-run `repo capacity status` after P4 to confirm the row is gone. |

## 2. Keep (with reasons)

| Target | Age | RSS / size | Reason |
|---|---|---|---|
| launchd and system daemons (ppid 1, `/System`, `/usr/libexec`, `/usr/sbin`) | 6 days | small | OS |
| Fleet relay pid 874 and fleet boot pid 888 / 923 (`fleet/entry/boot.sh run`, `boot.mjs run`) | 6 days | 92 MB + 0.6 MB + 12 MB | fleet daemons, not stale |
| pid 48245 (bun, child of fleet pid 923, `shared-worktree/replica`) | 1d10h | 2.3 GB, 18% CPU | child of a fleet daemon; probably a live replica job. Owner should check it, but it is not safe to kill from here |
| Remote-execution service pids 53627 / 53629 / 53630 (ppid 1, `build/🌐️remote-execution`) and its live workers 1680, 1740, 1741, 1742, 1743, 4158, 10251, 34457 | service 1d13h; worker 34457 is 15 min old | 34457 is 5.2 GB, 60% CPU | serving a live remote-execution job. Check with `repo remote-execution status` before doing anything |
| Live builds 98687, 98700, 98786, 98816, 98861 (`.cache/b/t/m` hot-cache, `repo-watch`) | 9 min | 83 MB to 277 MB | running now, capacity grant `gvS3_3LOG5iOD5zwwfktyA` |
| Live builds 1011, 1680, 1740 to 1743, 4158 (framework `products/repo/…/library/build`, shared-worktree replica) | 4 to 7 min | 1.8 GB for 4158, about 0.4 GB for the rest | running now |
| 5733 / 5751 (`land1.sh H403`, ppid 1) and 7154 / 7167 | 3 to 8 min | small | H403 is the lane that is active right now, leave it |
| 99952 (`sg-sweep/run.sh`, ppid 1) | 8 min | small | sweep in progress, `sg-sweep.pid` in the ticket |
| 10914 (`cp -c -R` of `spare-VO2sOR/f3e01f96…/scratchpad` to `/Users/ueli/semio-wave-sp`, ppid 1) | 4 min | small | active copy. Do not touch `spare-VO2sOR` until it exits |
| `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR` | Nov 29 | 35.5 GB | the largest item on disk, but it is being copied right now (10914). Ask the owner of session `f3e01f96` first |
| `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-1dOdZf` | dir dated Nov 25 16:25, session `35823786…` (its `cache-break-state-35823786…json` exists) | 749 MB | probable stale candidate. Keep until session `35823786` is confirmed dead, then `rm -rf` that spare |
| `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3` | not checked | unmeasured (`du` in progress) | keep |
| `/private/tmp/claude-501/-Users-ueli` (scratchpad of the session) and `…-Users-ueli-Documents-semio` | not measured | | live session scratch |
| Claude Desktop helper processes under pid 557 (35 processes, 4.6 GB, including 41431 at 2d1h and 32775 at 1d9h) | up to 2d1h | 8 to 60 MB each | owned by Claude.app. Restart the app to reclaim; do not kill them by hand |
| Live checkout images `/Users/ueli/Documents/semio/.cache/b/{l,t,o,n,p,d,r,g}/m` (devices disk5, disk9, disk17, disk19, disk15, disk13, disk7, disk11) and `.cache/b/n/fixed.dmg` | live | 1.5 to 14 GiB each | the live checkout; keep |
| `/Users/ueli/.sinc/play/.cache/b/{l,o,d,t,p,r}/m` (devices disk21, disk23, disk25, disk27, disk31, disk29) | play | r is at 91% (117 of 130 GiB) | keep until P4 is gone, then see 1b |
| CoreSimulator volumes `/Library/Developer/CoreSimulator/Volumes/xrOS_23O470` (disk35) and `iOS_23F77` (disk37) | system | 98% full each, about 0.4 GB free | managed by CoreSimulator; keep. Free space only through `xcrun simctl` |
| `~/.cache/semio/cas` (disk47/48, 62 GB, 76% of its 82 GB image) | 1 day | 62 GB | `v1` written 01:27 today, live. Candidate for `repo cache gc` later, not run here |
| `/System/Volumes/Data` | | 129 GiB free, 86% used | no action; watch the play `r` image |
| `T/🗑️generated` (except H380) | | unmeasured | keep until the lanes listed in the sections above are confirmed done |

## 3. Memory and capacity snapshot

- `repo capacity status`: 12,585 MB available of 32,768 MB (floor 4,096 MB), pressure normal, swap 5,928 MB, load 38.5, 21 images attached, 2 running and 0 waiting grants.
- Largest consumers the guard does not own: Claude (pid 557 tree) 4.6 GB, remote-execution build 3.8 GB, fleet boot tree 1.6 GB, relay 357 MB.
- `repo doctor --only=capacity,storage,leases` reports healthy with 0 warnings. Output saved to `/private/tmp/claude-501/-Users-ueli-Documents-semio/79bbe3fc-b991-41e7-827a-f8942b4424cb/scratchpad/a26-doctor.txt`.

## 4. Not measured (with the reason)

- `du` on `~/.l-H392` (pid 10634) and on `spare-fuDDx3` (pid 14815) and on `.cache/b` plus `.cache/scratch` (pid 15817) and on `~/.l-H399` (pid 16133) are still running at load 38. They were left running (I was told not to kill). Their output goes to the tasks output files under `/private/tmp/claude-501/-Users-ueli-Documents-semio/79bbe3fc-b991-41e7-827a-f8942b4424cb/tasks/`.
- Sizes for `~/.l-H392` to `~/.l-H402`, and the `1dOdZf` / `fuDDx3` spares, are therefore missing from section 1c and 2.

## 5. Recommended order

1. Run the verify step for P4, then kill P4 (this frees the 3.5 GB grant and about 0.7 GB RSS).
2. Kill P1, P2, P3, then remove the P3 scratch dir.
3. Detach D1 to D4 (verify with `lsof` first), then `rm -rf` the four hash dirs.
4. Remove L1, L2, L3 and S1.
5. Re-run `repo capacity status` and `hdiutil info | grep -c image-path` to confirm.
6. Revisit `spare-VO2sOR` (35.5 GB) after the copy (pid 10914) exits, and the play `r` image after the play lane is done.

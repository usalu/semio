# 🚦️ Worker readiness, 31 December 2026, 04:45

Measured = published records, the machines' own answers (`mesh status`), dry runs. Inferred is marked. Work goes on.

## 1. Disk

- **The clean-up works, but has nothing left to take.** Dry run of `source-snapshots`, `overlays`, `content-store`, `leaked-images`, 04:29 to 04:45: 0 bytes on g1-m03, m15, m18 and m20 (all four classes). The command ended after its 15 minutes with exit 2, because four had not finished: m02, m06 and m07 were still measuring `source-snapshots`; on m16 that class gave 0 bytes, the rest was open. Kept on m15 and m18 besides the newest copies: overlays that are "foreign" (5.0 GiB each) or kept by the landing rule (2.5 and 4.9).
- In ten hours the healers started about ten collections each on m02, m03, m06, m07, m15, m16, m18 and m20; nearly all ended "failed", most with "freed nothing" (`healer-collect.py 10`).
- **The published image sizes are wrong.** `partitions.json` gives a sparse image at its maximum: `.cache/b/p` 24 GiB on m06, m07, m18, m20; really 6.6, 2.7, 3.2, 2.9. A stage is being built (`images-are-counted-by-their-blocks`).

What holds the room (GiB, own count of each machine; clones count in full):

| Mac | Free 04:24 | Git folder | Compiler image | Other large items; whose they are is for their people to say |
|---|---|---|---|---|
| m03 | 3.8, then 2.4 | 18.3 | 5.4 | iOS simulator image 8.3, `~/.claude` 4.6, Android 4.6, simulators 3.0 |
| m06 | 9.8 | 18.1 | 5.9 | `~/t` 34 |
| m20 | 12.2 | not in the record | 13.4 | `~/.cache` 70, `~/.mit-bestand` 16, `/private/tmp` 9 |
| m16 | 13.3 | 17.7 | 7.9 | `/private/tmp` 52, `~/.sbc`, `~/.sbct`, `~/.sbcp` 68 |
| m02 | 16.9 | 20.0 | 13.8 | `~/semio-g1-m02-setup` 10 (never offer: perhaps the only copy) |
| m15 | 21.8 | 17.9 | 5.1 | `~/.sbct` 21, `~/.frz` 8 |
| m18 | 23.3 | 17.6 | 4.1 | dependencies image 10.4 |
| m07 | 23.8 | 19.1 | 9.6 | `~/.g` 27 |

- The compiler image is in use: on m02 it grew from 9.3 (28 December) to 13.8. So a rule "unused, may go" would be wrong. Only the native program can trim it (user's decision).
- `~/.l` looks large (m16 33, m20 36), but the newest source copies stay on purpose, and their size is an upper limit because they share blocks with the checkout.

## 2. The lasting faults

| Machine | Current? | Finding |
|---|---|---|
| m18, partition not mounted | no | ready, nothing withheld; back since 31 December, 00:54. Against a repeat: `a-repair`, first step is live, second step waits (below) |
| m22, module `peaks` | no | failure of 22 December in the held stage `native`; the file is on live |
| m07, lock file | no | failure of 28 December; `PointPlot` is a member and in the lock on live |
| m16, 27,890 MiB | no | log of 19 December; the stage passed on 30 December. It would come back if the image had to be made anew: 13 GiB are free |
| m08, `native` held | **yes** | the hold is the user's; m08 also runs an unsent `ready/🟦️.ts` of its own, so it withholds itself |

One cause for four of them: a ready worker goes on publishing the fault of its last failure (`ready/🟦️.ts`, the idle branch clears exit and log lines but not the fault). Stage `a-past-failure-is-no-fault-of-today`: fault and attempts go, `lastFailure` keeps the time and the cause. Red and green runs are queued.

## 3. Night stages against live (04:33)

| Stage | State |
|---|---|
| `old-tools-say-why`, `roles-say-their-memory`, `partitions-say-their-receipt`, `store-writer-test-drives-its-time`, `a-renewal-looks-again` | live |
| `restart-keeps-its-proof` | live; the readiness file has moved on since |
| `a-repair` | first step live; `second-step-b-repair` fits live, may land since 04:41 |
| `a-held-stage-keeps-the-retry-limit`, then `a-worker-keeps-what-it-offered`, then `a-past-failure-is-no-fault-of-today` | same file, in this order after `a-repair`; bases fit each other |
| `ready-is-asked-for-a-capability` | one of 7 files live; two more steps |
| `records-are-checked-while-one-project-computes` | fits live; two tests (`alone-fresh`, `cap`) red on the stage and green on live, being mended |

**04:41: the chain is free.** g1-m03 has room again (5.4 GiB) and took in both files of `early-repair` by itself; all 15 receiving machines have what the second step loads (6 read by checksum, 9 by their records). g1-m08 keeps its own unsent `ready/🟦️.ts`.

## 4. What stopped with the app at 04:15

| Watcher | Now |
|---|---|
| `unsealed-guard.py` (sync off for a silent machine that begins to send) | runs again since 04:37:35, outside the chat, ends 1 January 04:37; no entry on any of the eight since 04:10. Switching a sync on again only on the word of the coordinating session |
| `hold-hub-cache.py` | not needed any more: the cache server holds its folder itself (stage live, open file seen) |
| `self-installing-bell.py` | missing; its position is saved, so nothing is lost |
| `silence-bell.py`, `disk-bell.py` | `fleet status` says both already |

## 5. The old git pack (04:50)
The planned step would send nothing: see the correction at the top of `for-the-user-old-git-packs-2026-12-30.md`. `pack-heads.py` shows what the journals name; the store snapshot is needed as well.

## 6. g1-m03: what of the 228 GiB is ours (04:50, its own count and records)
| Ours | GiB really held | Can it go today? |
|---|---|---|
| Git packs | 17.7 | no: old pack (about 8) see point 5 |
| `~/.l` (build views) | 34.7, clones counted in full | compiler image 5.45: in use, native. Two newest source copies 8.0 and one with a lease 5.4, upper limits: stay by rule. **About 15.8 no class names**: contents unknown |
| Content store | 2.5 | 2.4 of it held by the unit cache |
| Partitions `t`, `d`, `p`, `g`, `o`, content | about 5 | tools and packages in use |
| Set-aside births, worktree caches | 1.9 | not offered in the dry run |
| Images larger than their content | products image really 0.5, so nothing | – |
| Stranded folders | none | – |

Leftovers elsewhere: g1-m17 `r.orphaned` (10.8 GiB; later counts broke off) and torn image 2.0, g1-m21 `p-damaged-2026-12-25` 6.2 (published size; real one unknown), g1-m14 `d-stranded` 0.7, g1-m08 `r.orphaned` 0.6. Nothing touched.

## 7. Slow sync rounds (04:44 to 04:51)
| Machine | Round | Why |
|---|---|---|
| g1-m15 | 271 to 301 s, 248 to 275 in `publish` | about 350 new files wait for git's history, 0.56 s each. Not the swap: g1-m11 has twice as much and a round of 1.4 s |
| g1-m18 | 77 to 89 s, 67 in `publish` | the processor is full since about 04:15: 33 to 52 % busy before, 86 to 98 % since (metrics read by remote-exec); the rounds got slower with it. Not remote units (closed then), not the graph pool alone (runs since 03:45). Left: local work begun about 04:15, probably compiles; who started them is not known |

g1-m10's `.cache/b/d` is a regular folder partition (receipt readable, `fixed.dir`), like seven others: no repair.

## 8. The machines at 05:00, first line with "minutes behind live" (`machine-table.py`)
Behind = time from publishing to applying, over each machine's last files, by its own record; samples in brackets. Disk and readiness of 04:24 are in `repo fleet status` of that time (`🗑️generated/status-before-1231.txt`).

| Machine | Ready | Free GiB | Swap MB | Round s | Waiting | Minutes behind: median / 95 % |
|---|---|---|---|---|---|---|
| m01 | – record 336 h old | None | None | None | None | None / None (100) |
| m02 | True  | 12.2 | 1015 | 0.6 | 0 | 0.1 / 0.1 (100) |
| m03 | True  | 3.4 | 2850 | 199.7 | 386 | 9.4 / 9.4 (5) |
| m04 | – record 238 h old | None | None | None | None | None / None (0) |
| m05 | – record 205 h old | None | None | None | None | None / None (0) |
| m06 | True  | 9.7 | 2675 | 6.4 | 56 | 0.7 / 0.7 (100) |
| m07 | True  | 23.6 | 993 | 1.1 | 0 | 0.5 / 0.6 (100) |
| m08 | False stage-held | 41.3 | 940 | 67.8 | 605 | 5.9 / 9.6 (100) |
| m09 | – no record | None | None | None | None | None / None (None) |
| m10 | True  | 30.0 | 490 | 1.8 | 166 | 0.6 / 0.6 (100) |
| m11 | True  | 26.5 | 10799 | 1.8 | 0 | 0.1 / 0.4 (100) |
| m12 | – record 213 h old | None | None | None | None | None / None (0) |
| m13 | – record 173 h old | None | None | None | None | None / None (0) |
| m14 | True  | 37.8 | 1150 | 0.9 | 47 | 0.4 / 0.6 (100) |
| m15 | True  | 25.2 | 5389 | 215.4 | 71 | 9.4 / 10.0 (5) |
| m16 | True  | 13.1 | 4863 | 3.2 | 305 | 0.6 / 0.7 (100) |
| m17 | True  | 36.3 | 808 | 0.4 | 0 | 0.1 / 0.2 (100) |
| m18 | True  | 22.6 | 826 | 70.5 | 984 | 5.5 / 7.6 (100) |
| m19 | – record 536 h old | None | None | None | None | None / None (100) |
| m20 | True  | 11.9 | 1147 | 6.1 | 0 | 0.2 / 0.2 (100) |
| m21 | True  | 86.1 | 904 | 9.4 | 53 | 0.3 / 0.3 (100) |
| m22 | True  | 31.4 | 932 | 3.3 | 0 | 0.1 / 0.1 (100) |

## 9. Half of what the sync carries is loose git objects (05:00)
- Last three days: 101,526 of 208,612 journal entries (49 %), 527 MB, all from the hub. Largest hour: 30 December, 05:00, with 63,560.
- 31 December, 04:27 to 04:30: 4,177 of them, 143 MB. All are file contents and in the hub's git index; 2,931 more (trees, as the coordinating session found) went out at 04:58 to 05:00. So something staged files there (`git add` or the like) at 04:27; which program is not known.
- That is the backlog of g1-m18, and the slow machines carried it longest. Fast machines took it in within minutes.
- Cure at the root: git objects out of the sync. That is the user's open question 14 and needs a new sync program. Pages: `for-the-user-git-objects-2026-12-31.md`, `git-objects-without-a-new-program-2026-12-31.md`. By the source, code is applied before single git objects; how much such a burst delays code is not measured.

## 10. g1-m02: 17.3 GiB free at 04:25, 12.1 at 05:02, steady since 04:59
- Not our images: the compiler image (13.80) and the products image (4.87) are the same in both answers of the machine. What else grew cannot be read from its count, which was unfinished both times.
- In time it fits a job of a person there: `site procedural release` with `retain-release-source.ts`, started about 04:30:30. Not shown.
- Nothing touched. A bell rings below 7 GiB or after 20 minutes without a report.

## 11. Order of what to speed up (05:15)
Machines that lag AND send edits overwrite newer texts of others (change-sets, `overwritten-without-a-base-2026-12-31.md`; upper bounds, cases since 30 December).

| Order | Machine | Cases | Minutes behind, median / 95 % | What holds it |
|---|---|---|---|---|
| 1 | g1-m03 | 10 | no figure: 0 files applied in its window, 494 waiting | 2.8 GiB free; takes nothing new below about 4.3 |
| 2 | g1-m15 | 17 | 8.6 / 9.9 (4 samples) | new files waiting for git's history |
| 3 | g1-m18 | 30 | 7.1 / 7.1 | processor full with local work |
| – | g1-m21, m10 | 57, 23 | 0.1 / 3.0 | fast now; their earlier delay is not known |

**Corrected 05:16:** I had written that speed only makes it rarer and that g1-m10 shows it on a fast machine. change-sets measured 365 of the 389 cases: in the middle case the newer text was 414 minutes old, 90 % were over 60 minutes, 4 within 3 minutes; g1-m10 had a long queue on 30 December. So shorter delays should remove most cases (inferred); the cure in the sync program is still needed for the rest. History from now on: `behind-live-2026-12-31.tsv`, every five minutes for 12 hours (`behind-log.py`, own process outside the chat).

## 12. g1-m03, 05:15 to 05:25 (`disk-trace.py`, `queue-watch.py`)
- 2.7 GiB free at 05:15:46, 9.6 at 05:17:59, 4.2 at 05:24:44. **Cause corrected in point 16.** The rise at about 04:30 was the content store (2.9 GB).
- 9 of 494 files went in. Round 360 s, 335 in `publish`: 249 new paths wait for git's history (as on g1-m15).

## 13. The readiness role stands still again and again, on all 15 machines (05:30)
- Worst stall in the last log lines per machine: 9 to 39 s (g1-m06, load about 2). Found by lean-builds on g1-m17.
- Old: the same line in saved logs of 22, 27 and 30 December, up to 80 s. Not from the landing of 04:42.
- Cause not known. Guess: blocking reads of the shared store over the network; no such line found in the hub's fleet logs, where the store is local. Cost: late reports of that role. After the pack trial.

## 14. g1-m17 `r.orphaned`: my claim "almost gone" is withdrawn (05:32)
The 0.02 GiB were a count that broke off for lack of time. The free disk did not rise, and the record of 05:31 counts at least 12.09 GiB: it is still there. See `an-active-store-is-taken-for-a-leftover-2026-12-31.md`, corrections.

## 15. "Minutes behind live", corrected (05:41, `unread-behind.py`)
By how far each machine has read the hub's journal: **g1-m03 63 minutes, g1-m15 61**, g1-m18 9, the others under 2. The columns "waiting" and "minutes behind: median" in point 8 are too kind to a machine that has not read on: "waiting" counts only what was read. g1-m15's jump from 178 to 4,490 was the burst of git objects of 04:27. Recorder with the new column: `behind-live-2026-12-31.tsv` from 05:41, older part `…-until-0540.tsv`.

## 16. g1-m03's swings are OURS: correction (05:50)
I had written that they very likely come from an AI session's working copies there and that no job of ours is behind them. Wrong.
- **Measured (`m03-trace.log`, 05:15 to 05:43):** space comes back in jumps at 05:17, 05:29 and 05:41 (6.8, 3.0 and 2.6 GB). Each time a build of the program `repo dev mcp stdio os` ends and the next begins: about 05:18:09, 05:30:00, 05:41:40. In between the disk falls steadily while its Rust compiles run. The same crates come again (`semio_plugin_actor_input_decoder` at 05:24 and 05:34).
- **Where it goes:** the placed images of the tools held 7.6 GiB in one count of the machine and 5.2 in a later one; compiles name the compiler image `p-16c1dec9`. So the build fills that image and the space is given back afterwards.
- **Who starts it:** the server "semio" of `.mcp.json`. Every AI session on a Mac starts one; it builds its program when that is missing or out of date (`🌉️mcp/🟦️.ts`, `serveWarmMcpStdio`). About eight were running on g1-m03.
- **Not known:** why the build is not finished after eleven minutes and starts again. Possible: it ends for lack of disk or memory, or the client gives up, or each server builds for itself. Nothing in g1-m03's blocker reports.
- **Cure to look for:** one build for all servers of a Mac, a growing pause after a failure, and no start below the free disk it needs.

# Why each worker refuses (31 December 2026, readings 04:24 to 04:41)

Read only. No mark changed, no job sent. Times are hub local time.

## State changed while reading

- 04:35:22: `open-for-units.py g1-m18 24 12 240` was started (by somebody else). **g1-m18 is open now.** It took 9 jobs from g1-m03 between 04:37 and 04:40.
- 04:38:00: the mark of g1-m17 was set anew, while `one-job-past-a-mark.py g1-m17` sends one trial job.
- So at 04:40: g1-m21 and g1-m18 are open, 13 of the 15 refuse.

## What refuses (read in code)

1. **Drain mark** (`scheduler/placement`: `draining` means no headroom for every job). This is the one visible, decisive reason on all closed workers. All 15 registered offer a worker, so none is out for toolchain or a detached partition.
2. Behind the mark, the worker's own admission (`load`, `agent/disk`), which cannot be read while drained (`headroom:false` by definition): load at or above 1.5 per core (15 here); memory pressure warn (units above 1,024 MB) or critical; a waiting local request that holds lent work back; only one unit of 6 GB or more at a time; no slot when the host disk is below 3.5 GiB (3 reserve + 0.5 per action).
3. Scheduler: the free memory above the floor (15 %, about 2.4 GiB) must cover the unit's booked peak. With 4 to 5 GB available, a default booking of 3,072 MB does not fit on most of them (inferred). g1-m21, open, refused 39 times for `memory` since 19:30 (scheduler log).
4. Class marks `cargo`, `typecheck`, `test-file` hold those for every worker. Opening a machine gives it compile units and plain actions only. No `small.<machine>` mark exists in live code: a machine is open for every size or closed.

## Table

Legend: by = setter, all `remote-cache-exec` unless said; [W] = "; opened only on the word of the main session" (verbatim suffix of the reason). Disk: free GiB at 04:39 and lowest of the last 30 min. Mem: available GB, median/lowest of samples 04:28 to 04:38; swap GB; G/D = share of the last 30 min at guard or worse / danger (metrics). Round: sync round s, median/max of the same 10 min. Load: share of the last hour at 15 or more. d = the dependencies partition, where a worker writes its results (img = mounted image, dir = plain folder). Q = files queued in the attestation; "unsealed" = the machine only receives, so Q says nothing about unpublished edits. Wait = local requests waiting. All are `ready` (stage native held, nothing withheld) except g1-m08.

| Machine | Mark: reason, until | Still true? | Disk now/low | Mem med/low, swap, G/D | Round | Load | d | Q / publish | Wait |
|---|---|---|---|---|---|---|---|---|---|
| m21 | none | open | 86/84 | 5.6/5.3, 0.9, 0/0 % | 1/32 | 0 % | img | 0 / ok | 0 |
| m18 | none since 04:35 (was "closed by its watcher: its watcher ended"[W]) | open | 23.3/21.7 | 4.6/3.9, 0.8, 0/0 % | 81/160 | 23 % | img | 0 / ok | 0 |
| m10 | "swap above 8 GB (8.4 at 13:33); open again when it has been below 6 GB for half an hour", 2 Jan 06:07 | **No.** swap max 1.4 in 30 min: condition met | 30/28 | 6.8/2.8, 0.8, 7/2 % | 22/78 | 28 % | dir | 11 to 49 / ok | 0 |
| m08 | "911 unsent files, 116 against live, its sync must not restart"[W]" (before: in a rebaseline)", 2 Jan 07:10 | Partly. Publish ground is ok now, 568 to 645 queued; count outdated | 41/41 | 5.1/4.6, 0.9, 0/0 % | 35/76 (50 at 04:40) | 4 % | img | 568-645 / ok | 0 (no waiters file) |
| m07 | "machine in danger: 2.8 GB available, turns of 116 s; opens after one calm hour above 5 GB", 2 Jan 09:04 | Danger and rounds gone; "above 5 GB" **not met** (med 4.6, low 2.7 in 1 h) | 23.6/23.6 | 4.7/3.8, 1.0, 0/0 % | 2/56 | 45 % | dir | 0 / ok | 0 |
| m17 | "1,545 unsent files, its sync must not restart", 2 Jan 09:12 | Yes, unsealed (count not re-measurable) | 37/37 | 4.6/3.1, 0.8, 4/1 % | 1/50 | 31 % | img | unsealed | 0 |
| m22 | "unsent files, its sync must not restart"[W]" (before: in a rebaseline)", 2 Jan 05:58 | Yes, unsealed | 31/31 | 4.7/2.7, 0.9, 10/5 % | 1/49 | 18 % | img | unsealed | 0 |
| m20 | "unsent files, its sync must not restart"[W]" (before: disk low)", 2 Jan 05:58 | Yes, unsealed; disk still low | 11.9/9.5 | 7.5/7.0, 1.1, 0/0 % | 1/35 | 0 % | dir | unsealed | 0 |
| m06 | "unsent files, its sync must not restart"[W]" (before: disk low)", 2 Jan 05:57 | Yes, unsealed; disk still low | 9.6/9.6 | 7.3/6.6, 2.7, 5/2 % | 10/52 | 22 % | dir | unsealed (114) | 0 |
| m02 | "unsent files, its sync must not restart"[W]" (before: protect semio-g1-m02-setup, keep disk free)", 2 Jan 05:58 | Yes, unsealed; disk **falling** 16.7 to 14.2 in 10 min | 14.2/14.2 | 6.5/4.2, 1.0, 6/1 % | 1/34 | 23 % | dir | unsealed | 1 (2,048 MB, 83 s) |
| m11 | "unsent files, its sync must not restart"[W]" (before: memory danger)", 2 Jan 05:58 | Yes, unsealed; swap still 10.2 | 27/27 | 4.9/2.8, 10.2, 14/2 % | 1/30 | 2 % | dir | unsealed | 0 |
| m15 | "memory danger, sync must not crash", 2 Jan 06:07 | Weaker: little danger now, but guard often, long rounds, swap 5 to 7 | 22 to 24/21.8 | 4.9/2.9, 5.1, 30/2 % | 98/156 | 0 % | dir | 41 / ok | 0 |
| m16 | by `main-session`: "disk 4.3 GiB at 18:34, falling; opens again when it has been above 15 GiB for 15 minutes", **31 Dec 06:36** | **Yes** (13.1, low 12.1) | 13.1/12.1 | 5.2/2.8, 4.4, 24/4 % | 2/25 | 2 % | dir | 0 / ok | 0 |
| m03 | "no compile units and no images until 12 GiB are free (word of the main session, 31 December, 01:48); sync must not crash"[W]", 5 Jan 13:00 | Yes | 5.9/**1.1** | 4.8/3.6, 3.5, 53/18 % | 152/174 | 69 % | dir | 395 / ok | 1 to 5 (one 3,192 MB waits 65 min for memory) |
| m14 | "unsaved folders below .cache; the user decides (continues the mark of ueli)", 2 Jan 05:59 | user's decision, no proposal | 37/37 | 4.1/3.1, 1.6, 17/5 % | 6/50 | 30 % | img | 623 / ok | 0 |

Jobs in the last 24 h per machine: **not known.** The metric `exec.offload.in` holds no sample on any machine, and `offloadedIn` in the scheduler counters is a lifetime figure. Known: g1-m18 took about 46 (30 Dec, `open-m18.log`), 127 (31 Dec, 03:19 to 04:15) and 9 (04:37 to 04:40).

Listed, not among the 15, no proposal: g1-m01 (user's switch), m04, m05, m09, m13 (user), m12 (mark "opened only on the word of the main session", sync paused, readiness stale 212 h), m19 (retired), hub (user).

Partitions (snapshots 04:20 to 04:29): plain folder `d` on m02, m03, m06, m07, m10, m11, m15, m16, m20. Product image `p` not mounted on m06, m16, m20.

## g1-m18, the open time 03:19 to 04:15 (measured, log and metrics)

| | Figure | Limit |
|---|---|---|
| Jobs | 127: m03 74, m02 34, m10 11, hub 5, m22 2, m16 1. 19 above 1,024 MB, 13 of them 3,072 MB | compile units only; no other kind came |
| Longest sync round | 114 s (first summary) | 240 s watch, 200 s to reopen |
| Lowest disk | 20.5 GiB | 12 (as started at 04:35) |
| Lowest available | 3.4 GiB; swap at most 1.8 GB | no own limit |
| Guard / danger | 26 % / 0 % | danger 60 s |

No breach. It closed only because the watcher ended.

What speaks against having it open:
- Rounds now: median 81 s, max 160 s (04:28 to 04:38), against mostly 40 to 70 s while open. The older mark of 01:26 (worker-readiness) was "publishing takes up to 152 s a round and grows".
- On 30 December it was closed at 20:24 for a round of 285 s.
- Disk 23.3 GiB is below the 24 GiB warning; the 6 h history has a low of 8 GiB.
- Whether worker-readiness gave the word their mark asked for: not known.

## Proposals, safest first

**First, not an opening: renew the g1-m16 mark before 06:36.** It ends by itself with its condition not met (13 GiB, needs above 15). Then g1-m16 takes units, and through `open.test-file` (until 16:40) and `open.typecheck` (until 16:37) also test files and type checks, with nothing watching it.

Common to every opening: start `open-for-units.py <machine> 24 12 240 <log>` detached from the chat app (`nohup`, own session), since it died with the app at 04:15. It closes at: disk below 12 GiB, memory danger 60 s, a round above 240 s, a new sync process, records older than 5 min. Way back at any time: `repo remote-execution drain set <machine> --reason="..." --for=72h --by=remote-cache-exec --language=en`; running steps finish. The watcher does **not** watch swap.

0. **g1-m18: keep open** (already done). 23.3 GiB, rounds 81/160, calm. Close early if rounds stay above 200 s.
1. **g1-m10.** The mark's own condition is met (swap 0.8, max 1.4). 30 GiB, available 6.8 median, rounds 22/78, no waiting request, no unsent-work reason. Risk low to medium: load at 15 or more in 28 % of the hour (it will refuse then), lowest available 2.8, a short danger reading, plain-folder `d` (jobs write there and can delay a mount repair, as on g1-m18 on 30 Dec). Extra limit by hand: swap above 6 GB. Somebody already follows it (`calm-m10.log`, from about 04:39).
2. **g1-m08, only if the coordinator accepts jobs beside unsent work.** Best figures of all closed ones: 41 GiB, calm in every reading, load almost never high, no waiting request, `d` mounted. Risk medium: it holds unsent work (568 to 645 files queued), and a memory crash of its sync would cost it; about 7.4 GB sit in 9 inference pool children; stage native is held. Stricter limits: disk 15 GiB, round 200 s. No restart or clean-up in any case.

Not proposed: g1-m17 (good figures, but unsent work, and it has its own one-job-at-a-time route, in use now). g1-m07 (own condition not met; load high in 45 % of the hour; worth a look again after a calm hour). g1-m22 (unsent; 5 % danger). g1-m20 (disk 11.9 GiB; the watcher needs 15 to start). g1-m06 (9.6 GiB). g1-m02 (unsent, disk falling). g1-m11 (swap 10). g1-m15 (rounds, swap). g1-m16 (disk). g1-m03 (disk, load, waiting local work).

## Not known

- What each drained worker's own admission would answer right now.
- Jobs of the last 24 h per machine.
- The unpublished files of the "unsealed" machines (m02, m06, m11, m17, m20, m22); the counts in the reasons could not be checked.
- Sync rounds further back than these 10 minutes (no history in the metrics), except watcher logs and yesterday's list.
- Who started the g1-m18 watcher at 04:35, and on whose word.

## What "0 left" does not say (added 04:55)

For EVERY machine: the sync's own count of files left to send (`activity.json`, total minus done) does not show edits that were refused. A machine with 0 left may still hold work of its own that is nowhere else. Example, reported by the coordinating session: g1-m10 had 0 left at 04:41, although edits of its own had been refused between 04:05 and 04:08. `refused.json` is about program versions, not about edits. `conflicts.json` does list texts that lost against another machine's, with time and winner: for g1-m10 see `texts-of-m10-that-lost-2026-12-31.md`. In the 24 h before 04:55 such texts of their own: m10 37, m21 24, m15 8, m07 5, m16 5, and one each on m01, m03 and m18. Whether it holds every refused edit is not shown.

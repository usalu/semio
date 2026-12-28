# What makes `publish` take minutes on slow workers

27 December 2026, read-only, about 14:10 to 14:30 local. `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`. "Installed" = binary `e13d499a`, read from commit `d9a463a0f42` (the nearest commit before its publication; equality is assumed). Log times are UTC (`Z`), other times local.

## Answer
- **The guess "publish time grows with outdated files" is wrong.** Outdated files cost a `stat` per pass at most.
- **On m18 the time is spent on about 430 new files that were written there today and never published.** Every turn, the installed binary goes through them one after another, at 0.8 s each (median; mean 1.3 to 1.7 s), and publishes none. Measured.
- **So the fact "no readable file exists only there with unknown content" is wrong for them.** Their content is "known" only because m18 uploaded it itself on each pass. No journal names these paths (3 of 438 contents appear under another path).
- **Why they are not published** is read from code, not measured: a new path needs a `git log` over the whole history with a 10 s limit; on failure the path is retried.

## Measurement on m18
`store_blob` sets the modification time of an existing blob to now (`touch_blob`, `🤝️shared-worktree/📒️journal/🛢️blob/🦀️.rs:188-194`). So the blob times show when m18 last processed each file.

| Measured | Value |
|---|---|
| Never-published files with a blob (of 438 "only there, path in no journal") | 427 touched within 15 minutes |
| Order of the touches | path order, 425 of 425 (the pass sorts its paths) |
| One pass | 14:10 to 14:18, 30 to 64 files a minute, gaps sum 534 s |
| m18 `publish` in the same hours | 521, 724, 549, 859 s |
| Next pass | the same files touched again from 14:25, in order |
| Blob created vs file written (hour) | same hours, 27 December 05 to 12 for 424 of them |
| Files equal to the journal head, or older than it | blobs not touched by these passes |

The files: 313 under `.🧬semio` (tickets), 105 under `✏️s/🔌️plugins/🗄️stdio`, 20 others; 193 `.ts`, 119 `.json`, 82 `.md`, 37 `.mjs`. **Their only copy outside m18 is a blob that no journal refers to. Save them before anything else** (I do not know whether the store's cleanup would drop such a blob).

## Machines
Outdated = from the finished manifests. Publish = median of the last five turns (`publish-times.py`). Waiting = `queue.incoming`, 14:14.

| Machine | Never published | Behind hub, still queued | Old content kept (re-publish of 17 Dec) | Waiting | Publish | Publishing on? |
|---|---|---|---|---|---|---|
| m18 | 492 (438 + 54) | 1,209 | 722 | 1,530 | 543 s | yes |
| m06 | 5,036 | 8 | 722 | 0 | 0 s | **no (`unsealed`)** |
| m02 | 3,755 | 15 | 724 | 0 | 0 s | **no (`unsealed`)** |
| m01 (manifest unfinished) | at least 841 | 15 | 722 | 47 | 0 s | **no (`unsealed`)** |
| m07 | not counted | | | 1,389 | 124 s (313 to 545 before 12:57Z) | yes |
| m11 | not counted | | | 1,938 | 890 s | yes |
| m15 | not counted | | | 1,470 | 243 s | yes |
| m21 | not counted | | | 1,492 | 424 s | yes |
| m22 | not counted | | | 498 | 607 s | yes |
| m03 | not counted | | | 996 | 518 s | yes |
| m08 (manifest stopped) | not counted | | | 377 | 0 s | yes |
| m10, m14 | not counted | | | 0 | 0 s | yes |
| m17, m20 | not counted | | | 0 | 0 s | **no (`unsealed`)** |
| m16 (other binary `48ceffa6`) | not counted | | | 47 | 9 s | yes |

- **Proportionality cannot be tested across machines:** m18 is the only publishing machine with a finished manifest. m06, m02 and m01 publish nothing, so they are no counter-example and no support.
- **Estimate for the others (assumed, at 0.8 to 1.4 s a file):** m11 600 to 1,100 files, m22 450 to 750, m03 and m21 300 to 650, m15 170 to 300. Not checked.
- **The unsealed machines are a risk:** if they start publishing with this binary and their new-file checks fail the same way, m06 would need 1 to 2 hours per turn (assumed).
- **Natural experiment on m07 (likely):** at 12:56Z a step failed with `No such file or directory`; `publish` then fell from 545 s to 124 to 165 s. The installed loop empties its list before the call and returns on error without restoring it (`R/🏃️daemon/🦀️.rs:428-430`). Two turns right after the error show `publish=0`, which I cannot explain.

## Rival explanations
| Explanation | Finding |
|---|---|
| Number of waiting changes | No: m22 498 waiting and 607 s; m07 1,389 and 124 s; m08 377 and 0 s. Unchanged queued files are skipped |
| Large files | No: about 1,466 files over 1 MiB of equal size on m18, m06 and m02 alike; an unchanged file is not read |
| Size of the index | Not measured; nothing in the publish path read here depends on it besides the git call |
| Waiting for contents | No: `publish` does not wait for blobs; a queued path is deferred (`…publish/🦀️.rs:196`) |
| Pack check | m07 and m22 only; 128 MiB a pass |

## What the installed code does per turn
Lines of `R/🔄️engine-refresh/📮️publish/🦀️.rs` and `R/🏃️daemon/🦀️.rs` at `d9a463a0f42`.

| Case | Work per turn | Remembered? |
|---|---|---|
| File as recorded in the register (size, time, mode), however old against the head | `stat` only (`publish:180`, `769-774`) | yes, the register row |
| Changed stamp, newer head queued | deferred to `follow` (`publish:196`) | no, retried |
| New path, no register row | hash, `store_blob` (copy into the store's temp folder, verify, touch) (`publish:281`); all journals read once per pass (`284`); one `git log` per pass, 10 s (`407`); failure → retry (`408`) | **no: the whole chain again every turn** |
| Judged stale, adopted or unchanged content | row stamped | yes |
| Refused by lineage | `continue` without a row (`publish:594`) | no |

- **List:** `take(touched)` → `publish_paths(all)` → `touched = retry` (`daemon:428-430`). No size or time limit.
- **Cost per file:** 0.81 s median between two blob touches, about 2.2 s at the 90th percentile. The logs have no finer timing, so the split between upload, verification and other checks is unknown.
- **Only in the new source:** 256 paths per turn (`publish_window`, live `daemon:523`), a git query limited to the asked paths, a follow slice that grows with publish time (`daemon:387`).

## Why m18 kept the older content of 17 December
- The rows of g1-m13 (16:42) and g1-m16 (18:39) carry **`"reassert": true`**.
- **Live rule:** a reassert never replaces a different head (`📒️journal/🧬️lineage/🦀️.rs:53`; `R/⚙️engine/🦀️.rs:675` at `d9a463a0f42`). The hub held the newer content and kept it. Its file is still from 17 December 12:20.
- **Journal fold:** the greatest `hlc` wins and the flag is ignored (`📒️journal/🧮️fold/🦀️.rs`, `fold_events`). A manifest built from a snapshot or the journal (seed, rebaseline) therefore takes the old content. **Likely** why m18, m06, m02 and m01 all hold the same 722 (m18 was in probation on 17 December from 16:26); not proven for m18.
- **682 of the 702 g1-m16 cases are under `✏️s`** (660 `.json`, 21 `.rs`), not ticket notes.

**Would m18 take the newer content by itself?** No. Its file equals its head, so audit, publish and restart see nothing to do. It needs a new journal row without the flag whose `base` is m18's content, or new bytes:
- An authority request on the hub does that without touching m18: `{path, sha256: <hub content>, base: <m18 content>}`. It publishes when the hub's file and head equal `sha256`, 50 a turn (`R/🏛️authority/🦀️.rs:42-50`, `…/🏛️reassert/🦀️.rs`). Read in code, not tried. Publishing the same bytes with any other base would be refused by a replica that knows them as superseded.
- Any later real edit of the file is accepted.

## Does new binary 1 help?
| Files | Effect |
|---|---|
| Outdated (queued or re-published) | none; they cost nothing in `publish` now |
| New, never published | yes, **if** the path-limited git query answers on the worker: they are published and leave the list. It then also publishes scratch files |
| First turns | at most 256 paths, so about 200 to 360 s a turn until the list is gone (assumed from today's cost per file) |
| Receiving | follow slice up to 20 s instead of 0.5 s: helps |

## Is the hub slow to deliver, or the worker slow to take in?
**`mtimeMs` is the arrival time on the machine**, not the hub's: the apply writes the file anew, and a cloned file is stamped "now" (`📒️journal/🛢️blob/🦀️.rs:146`); no hub time is carried over in the source. Negative values mean the machine already had the content.

Seconds from the hub's journal row to the file on the machine (hub files of today; `–` = not there at 14:21):

| Published | Bytes | m20 | m16 | m07 | m15 |
|---|---|---|---|---|---|
| 10:19 | 7,583 | 2 | 44 | older | 5,431 |
| 10:25 | 1,187 | 181 | 227 | 13,470 | had it |
| 10:49 | 36,784 | 63 | 112 | 585 | had it |
| 10:51 | 7,902 | 2 | 82 | 5,700 | 3,762 |
| 11:10 | 8,059 | 2 | 5 | 307 | 2,630 |
| 11:20 | 11,639 | 5 | 165 | 3,953 | 2,014 |
| 11:42 | 448,538 | 101 | 153 | 2,644 | 702 |
| 11:51 | 3,750 | 4 | 18 | 2,073 | – |
| 12:25 | 4,347 | 12 | 73 | 2,023 | – |
| 12:40 | 555,555 | 3 | 49 | had it | had it |
| 12:42 (`16fb2597`) | 116,190 | 3 | 2 | older | older |
| 14:02 | 630 | 87 | 326 | – | – |

- **Over all 23 comparable files:** m20 median about 6 s, m16 about 49 s. On m07 and m15 the ones that arrived took 5 to 225 minutes, and many have not arrived.
- **How far this carries:** the hub can deliver in seconds at the same times. It does not measure how quickly it serves m07's requests, and m20 does not publish (`unsealed`) while m16 runs another binary. Worker clocks were within the 10 s measuring error for m20 and m07.
- **Hub load at 14:20:** load average 65, `nfsd` 21 % of one core. High load, but m20's `read` calls and arrivals were not stalled by it.

**Split of the delay**
| Part | Finding |
|---|---|
| Waiting for `follow` | it runs once per turn: up to a whole turn (2 to 15 minutes) |
| Waiting in the queue | the dominant part: below 2,000 queued the follow slice is **0.5 s** (`daemon:266-278`, `341`), so a turn applies 6 to 16 files (median), 300 to 400 an hour |
| Fetch vs apply | **not separable**: logs give only the `follow` lap and the count (m07: 7 s for 6 files) |

**"Applying takes 96 s, up to 366 s"** is `latency.applyMs`: time from the publisher's `hlc` to the apply here, so it includes waiting and fetching. Samples above 10 minutes are thrown away (`🎣️tiers/🦀️.rs:70-79`), so it is far too optimistic. m07, m18, m22, m15 have no sample at all.

**Order in the loop.** Publish comes before follow, fixed in the program (`daemon:428-445`, then `498`). I found no comment with a reason. It is a cycle, so the order hardly matters; the share of time does. `publish` already defers any path whose newer head is still queued (`publish:196`), so it does not rely on running first to avoid overwriting.
- **A time limit on publish** would be safe for unsent files (they stay in the list). Deletes must still be judged together. Applying more often makes incoming changes meet unsent local edits more often; the merge rules keep the local file, but advance the register, after which the next publish can undo the hub change (a known defect, `replica-skips-clean-merge.md`).
- **It needs a new binary.** No setting read at run time reaches pace, slices or batch sizes.

## Smallest repair
1. **Save m18's never-published files** (blob → a folder on the hub, names from `manifest.tsv`).
2. **Publish the ones worth keeping from the hub**, with identical bytes, starting with m18. m18 then adopts an equal head and records the row; its list shrinks without anyone touching it.
3. **Verify:** their blob times stop moving, `publish` on m18 drops within two turns, `follow` count rises.

Risk: scratch files enter the shared tree; if the worker is still editing one, it becomes a clash or merge; more inflow once. Not tried. Ignoring the paths in `.gitignore` instead (read at run time) would also shorten the list, but the files would never be shared.
The 722 old contents are a separate repair (authority requests) and do not affect speed.

## Sentences that are wrong
**`replica-backlog.md`**
1. "**Likely, not proven:** the list holds new files that fail the git history check … and every pass also reads store and journals again." The first part is now measured for m18; the minutes are the per-file work, not the journal reads.
2. "**m16, m20 keep up:** `publish` is short, so `follow` runs every few seconds." m20 publishes nothing: its binary is `unsealed`. The same holds for m17, so "m10 and m17 … show hot passes of 55 and 68 ms … consistent" does not support the point for m17.
3. "**Same cause on m07, m18, m15, m11, m22:** the same picture." The same picture, but the cause is shown for m18 only.
4. In the table of section 2, m20's "same binary as the slow ones" needs "publishing off".

**`new-daemon-binary.md`:** no sentence found wrong. Its items 3 (keep the journal index) is of minor weight; item 4 (back off retried paths) is the one that matters, together with not uploading a file again that is waiting for the git check.

**In the task's facts:** "no readable file … exists only there with unknown content" (see above); the 1,209 "older published version" files are changes published today that m18 has not applied yet.

## Open
- Does the git query fail on m18, or is another check returning "retry"? `repo replica status` on the worker or a log line per reason would show it.
- What the 0.8 s per file consists of.
- The lists on m07, m11, m15, m21, m22, m03.

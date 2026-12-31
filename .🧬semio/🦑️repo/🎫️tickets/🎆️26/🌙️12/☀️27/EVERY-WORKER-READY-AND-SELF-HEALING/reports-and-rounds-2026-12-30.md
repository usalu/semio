# 🔁️ Late reports and long rounds of the sync, 30 December 2026

## m06: a working sync whose reports stood
- 15:07 to 15:21 and 15:21 to 15:33 no report of m06's sync reached the store, 15:33 to about 15:41 again. By its own log its rounds ran all the time.
- **CORRECTED at 17:55, see the last section: not the write takes long but a search before it.** The attestation that arrived at 15:21:21 says 15:07:15 inside; that is the time before the search. The reports are written by one thread, one after the other (`🏃️daemon/🛡️fleet`, `Core::round`), so everything behind it waited.
- **Proven:** the sync forces each report to the disk of the hub (`replace_file`: `sync_all`, then rename); the readiness role on the same Mac does not, and its files came through all the time.
- **Not proven:** why such a write hangs on m06 and not elsewhere. On the hub itself a forced write into the store took 0 to 2 ms (with fsync; the stronger flush the sync asks for on a Mac I did not time).

## What would cure it (for the sync's owner; text only)
1. Reports without the forced write: they are rewritten every few minutes, a lost one costs nothing.
2. Each report by a slot of its own, so a hanging write does not hold back the next; a report that hangs longer than a minute is given up.
3. The healer believes the local signs: `late-reports-are-no-standstill-stage` (held). The machine's answer to the healer already has them: on m06, with reports 7.6 minutes late, the beat was 1.0 s old.

## The hub's relay
A whole starter archive for joining machines: 1,355,727 entries, a git pack of 6.15 GB. No finished archive in the store.
- **Correction, 16:50: it does not build every hour, it waits for disk.** Its own record says at 01:16:29: needs 35.1 GB and keeps a reserve of 29.8, had 29.5 free. It then looks once a minute. At 15:04 there was room for the first time and it began; at 16:22 that build was ended (883,500 of 1,355,727 entries). At 16:50 the hub has 55 GB free, below the 65 it wants, so it waits again.
- 104,749 git objects were looked up and not found by 15:51. Of these 68,870 lie in the new pack; 35,879 are neither single files nor in that pack.
- **None of them is lost.** Checked over all 769,520 single objects that the store names (list of 03:33): 18,910 (12,868 trees, 6,042 blobs, no commit, written 12 to 17 December) are nowhere in the hub's `.git`, and all 18,910 lie whole in the shared store. No branch, tag, HEAD or index entry needs them; files of the 71 reflog commits were not followed.
- At 16:22:32 launchd started the relay again after it had stopped with exit code 0, its 58th start; the build of 15:04 was cut off. It was a stop signal from outside (the code says "stopped" and leaves with 0 only then); who sent it is not found: no landing (it had run through all of them since 01:14), no log of ours names it. A landed stage takes effect at such a start by itself.
- Held stages, for the yes to 2b:
  1. `archive-is-built-at-night-stage`: once a night from 02:00, in a program of its own with low priority for processor and disk, ended before the next one starts; an archive older than two days does not count for a join.
  2. `archive-skips-packed-objects-stage`, on top of it: what lies in the pack is not looked up; what is gone is told in one line.
- A joining machine mounts the store read-only and cannot ask by itself. It is told, as today, to run `bootstrap-archive` on the group server; by day that builds at once.
- What the restart of the relay interrupts: copying from the stores of g2 to g5 (none of the four is mounted at present, so nothing is being copied), the check of the starter kit, and a running archive build or pack tidying, which begin anew. The sync is a separate process (pid 38950, since 28 December) and stays.

## Long rounds of the sync, 15:07 to 15:54, 1,397 samples (a sample is a round that ended when I looked, not every round)
| Machine | median | over 20 s | where the time goes (median) |
|---|---|---|---|
| m03 | 168 s | 14 of 15 | publishing own changes, 143 s |
| m10 | 67 s | 28 of 28 | publishing, 53 s |
| m21 | 46 s | 18 of 23 | publishing, 33 s |
| m08 | 45 s | 24 of 25 | following others, 40 s |
| m01 | 11 s | 11 of 28 | following, 10 s |
| m06 | 1.6 s | 3 of 29 | |
| the other eleven workers | 0.1 to 1.7 s | 2 of 992 | |

- **It is not the hub.** With a hub load below 50, 7.5 % of the rounds were over 20 s; with 50 to 80, 9.5 %. The slow rounds belong to five machines.
- m10 publishes for 30 to 60 s in each round, yet its log of the last hour names no published file. Read in the source: files that cannot be published yet are put back and go through the whole check again in the next round, up to 256 a round, and some of these checks read a file's history from the hub's store.
- **Conclusion, not proven:** on m03, m10 and m21 the same waiting files are checked again in every round. Which files, the machine does not report.
- **Possible cure, for the sync's owner:** a file that was put back waits longer each time, unless it changes. Native, so with a release. The log line of a long round should name how many files were put back.
- m21 had a round of 0.6 s again after a full walk of its tree at about 16:02. Whether that lasts is open.

## 30 December, 16:54 to 17:24: a working sync was restarted by a healer
| Time | What |
|---|---|
| 16:54:04 | m06 writes in its own log that the store is unreachable, back at 16:54:09. Its last report is of this minute. |
| 16:57:17, 17:01:54 | the store is "unreachable" for a second each |
| 17:09:46 | asked directly: beat 0.5 s old, loop 48 s, health record 0.8 s; both reports 15.7 minutes old |
| 17:16:14 | last round before the restart ends, 13 changes applied |
| 17:16:21 | the healer on g1-m16 orders `restart-replica`: "attested nothing for 21 min while the machine answers" |
| 17:16:43 | done; free disk 18 of 24 GiB, so the ordinary clean-up starts beside it |
| 17:20:03 | new sync process 15723 loads its state (before: 1077, since 28 December) |
| 17:24:07 | it runs: "not a sealed binary … only receives and publishes nothing" |
| 17:27:32 | reports young again; ground "unsealed", nothing sent, set-aside files 4,185 before and after |

- **The silence began in the same minute in which m06 lost the store for five seconds.** The other machines asked show no such line for that minute, as far as their logs reach back (m08, m10 and m12 do; most others only a few minutes). m03, m10 and m21 each had one such moment at another time today; m06 had six between 16:54 and 17:26. So it points to m06's own way to the hub, not to the hub as a whole. Not proven: a write that is under way when the connection stumbles may hang on.
- For the next time: `look-at-a-hang.py g1-m06 <folder>` looks at both sides within seconds. What system call the sync hangs in, the mount's options and its error lines cannot be read through the gate; that needs somebody at m06.
- What fills m06's disk, as far as the gate counts it: caches of the user account 15.1 GB, two placed volumes 9.0, build volumes 8.2, state of the sync 1.3. Of 229 GB used the count explains about 37.

## 17:55: the cause of the late reports, measured
The time inside a report is taken before the thread asks whether new code of the sync may be used; the hub knows when the report was written. Measured with `report-delay.py` for 2.6 minutes from 17:49:30 on all machines: with new code waiting up to 787 s (m01), 748 (m06), 157 (m02), 154 (m22), 143 (m16), 117 (m17); without 1 to 13 s. The activity report, written at once by the same thread, takes 0.1 to 3.9 s.
- For the question the thread goes through every name in `v1/bootstrap/code` of the store and tries to open `sealed.json` in each (`🏃️daemon/🛡️fleet/🦀️.rs` `offered`, `🛟️supervisor/🔏️code/🦀️.rs` `list_in`), again every few seconds while the code waits.
- There are 2,798 names: 19 whole copies, 1,660 folders without a list, about 1,100 `._` files and unfinished ones. The 1,660 are what broken-off clean-ups left: `remove_dir_all` takes the list first, and `prune_store` only looks at copies with a list. About 54 MB each (12 taken at random), about 89 GB together; the oldest from 15 November, 239 from 29 December.
- Every landing in the sync's folder sets this off on all machines at once.
- Cures: (a) take the dead folders away (a deletion in the store, the user's decision); (b) in the code, held: `offered` looks only at the digest it is asked for instead of listing all; `prune_store` renames a copy to `.tmp-…` before it deletes it, so that a broken-off deletion is found again; the report is written before the question is asked.

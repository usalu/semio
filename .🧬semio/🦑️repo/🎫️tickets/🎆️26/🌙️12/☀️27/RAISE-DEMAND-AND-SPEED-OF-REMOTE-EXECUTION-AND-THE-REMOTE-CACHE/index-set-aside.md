# 🗄️ The cache index was set aside six times (27 December)

## What happened

| Moved (folder stamp) | Entries in the folder | Inside this run |
|---|---|---|
| 05:49:07, finished 06:00:58 | about 439,000 | `repo cache gc --reclaim`, 05:40 |
| 06:17:02 | about 4,000 | 06:06 |
| 07:00:03 | about 6,200 | 06:53 |
| 08:14:09 | about 8,800 | 07:57 |
| 09:16:31 | about 9,700 | 09:05 |
| 10:39:20 | about 10,500 | 10:27 |

Entry counts are estimates from 40 of 256 subfolders.

## Cause

1. The cache role starts `repo cache gc --reclaim=…` as a new process. It may do so at every retirement pass (every 10 minutes, or earlier under pressure) while less than the reserve plus 40 GiB is free (27.8 + 40 = about 67.8 GiB), at most once an hour. The hour is kept in memory only, so a restarted role may start one at once. No setting was found that stops only this.
2. The partition `.cache/b/p` has an empty anchor (`fixed.dir`, 0 bytes, changed 26 December 00:02) and no receipt (`image.json`). Who emptied the anchor is not known.
3. `retainFixedUnpublishedBirthV1` sees "no receipt" and takes the partition for an unfinished birth.
4. It moves the content of `m` to `p-stranded-<time>` and only then checks the folder. The check allows three entries and finds a fourth, `usage`: "Native directory inventory exceeds its owned bound".
5. The run ends with exit 1. The next one repeats it.

Earlier reclaims since 26 December also ended with exit 1, but without this message. Before 5a8 the role read the output through a buffer of 16 MiB and ended the run when it was full; 5a8 removes that limit. So since 5a8 a reclaim is more likely to reach the last step, where the move happened. What made them reach this step from 05:40 on is not known.

The same can happen on any Mac where the cache role created the partition: `birthProductsPartitionV1` writes an anchor but no receipt. Not checked on other machines.

## Damage

Hits on action results, from the server's own counters:

| Period | Hits | Misses | Rate |
|---|---|---|---|
| since 17 December, until 06:01 | 10,566,692 | 8,669,164 | 55 % |
| 06:01 to 06:17 | 681 | 8,770 | 7.2 % |
| 06:17 to 07:00 | 2,513 | 58,492 | 4.1 % |
| 07:00 to 08:14 | 10,768 | 77,866 | 12.1 % |
| 08:14 to 09:16 | 5,578 | 109,134 | 4.9 % |
| 09:16 to 10:39 | 5,019 | 157,209 | 3.1 % |

The long average is no direct comparison: the mix of work changes from hour to hour.

After the 10:39 move the running server had lost its temporary folder. From then to 10:46 it stored one action result; the other writes failed with ENOENT. At 10:46 the empty folder was created by hand under the expected name, without a restart. In the next minute: 1,734 puts, 1,083 hits, no ENOENT.

## What the old folders are still worth

A sample, read as action results; "complete" means that every output file is still in the content store.

| Folder | Sample | Complete | Projected |
|---|---|---|---|
| 05:49 | 6,000 | 240 | about 17,600 |
| the five later ones | 5,926 | 1,026 | about 6,800 |

More than half of the 05:49 folder (3,375 of 6,000) is pieces of transfer logs. Of the rest, most have lost files. The number falls with every collection of the content store.

## Fix: `partition-in-use-stage`

Six files, no dependency on another stage. A partition with a backing but no receipt is checked before anything is moved. A further entry, a torn anchor or attached content is refused in English and German, and the content stays. Four new test cases, one of them today's exact state: red with the old code, green with the fix. Live since 10:58:28; the next reclaim started at 10:58:48. The self-heal test is green too.

With the fix the reclaim still ends with exit 1 on this hub, but it moves nothing. A repaired anchor and receipt would end that, but see below.

## 11:03: the folders were moved to safety

The main session renamed all six to `~/.local/share/semio/lost-cache-index-2026-12-27/`, complete, because the step `retained-births` of the mesh collector deletes such folders in `.cache/b` after one hour without a write when space is short. Read them only; clone before writing.

## Live and promoted

`repo` runs a sealed copy of the code, not the live tree. The fix was live at 10:58:28; the cache command was promoted with it at about 11:00. At 11:11 all ten promoted commands on the hub that contain the file held the fix. Not checked on the workers.

The first reclaim after the fix (10:58:48) still ran the old sealed code; the main session ended it at 11:00:30, before the critical step. The first refusal by the fix is still to be seen.

What four reclaims of today reported as freed, asked for 35 to 40 GiB each: about 60 MiB (05:40), 2 GiB (07:57), 130 MiB (09:05), 200 MiB (10:27).

## Plan for the entries (needs the main session's word)

The server lists its folder at every pass and takes in new files, so it does not have to stop.

1. `python3 -I restore-index.py plan`: counts, changes nothing. An entry counts only if all files its side record names are in the content store.
2. `… apply`: clones the complete entries that the live index lacks. The set-aside folders stay as they are. An entry that exists on live is never overwritten, so everything stored since 05:49 stays; among the old folders the newest copy wins.
3. The server takes them in at its next pass.
4. Way back: `… undo` removes exactly the files that `apply` added and that nobody has replaced.

Tried on a second server on a local port with copies (`restore-trial.ts`): 60 of 60 complete entries were served after one pass, without a restart; 5 of 5 entries with missing files were refused; after removal all 60 were gone. The script itself was tried on a small made-up index: newest copy wins, live entries stay, a second `apply` is refused, `undo` leaves replaced entries alone.

Not tried: 24,000 entries at once on the live server, and how many of them would be asked for.

## The anchor stays as it is for now

The cache server takes no lease on the partition. With a valid anchor and receipt the reclaim would go on into the maintenance of the whole partition, and nothing tells it that the server is working there. Whether it would then detach the partition is not checked. First the server has to register as a user; then the repair can follow. Nobody should delete the empty `fixed.dir` either: without it, two other places in the code would move the content (`birthProductsPartitionV1`, `imagelessMountSettledV1`).

## Is bringing them back worth it? (11:15)

- About 441,000 side records in the 05:49 folder. Of a sample of 4,000: 56 % name no files (mostly transfer logs), 40 % have lost files, 4 % are complete (about 17,000). In the incomplete ones on average 80 % of the files are gone from the content store. Expiry and old toolchains were not examined.
- Only 43 of the 4,000 are complete and younger than 24 hours: about 4,700. The five later folders add 2,352 complete results that live does not have.
- 2,903 of the 8,402 live entries were already in the 05:49 folder: this work was wanted and has been stored again. So normal work does refill the index.
- Bringing entries back needs no stop of the server, but it keeps their files in a content store that is at its limit, at the cost of newer ones. Judged, not measured.

Recommendation: let normal work warm the index.

`browser` holds WebAssembly packages and JavaScript modules of 19 December (39 files, 54 MiB), `dotnet` a few files of a check run of 18 December, `entry` one file, `vite-cache` nothing. These look like build outputs that a build makes again; whether somebody reads them from this path was not checked.

Exact count (plan finished before 11:38): 17,316 complete entries in the 05:49 folder; 19,736 different ones in all six; 17,030 of them not in the live index.

## The fix is proven (12:23)

The reclaim of 12:10:13 ran to its end (762 s) with the promoted fix. It refused `.cache/b/p` with the new message, moved nothing, and the folder `m` is still the original one. The steps after the refusal ran. The run ends with exit 1. It printed the English text; the German one exists but did not appear in this log.

It reported about 6.8 GiB freed: 5.9 GiB from the content store, 0.8 GiB run records, 0.15 GiB others.

## What the six folders hold, for the decision about deleting

| Content | Only cache? |
|---|---|
| index entries (`v1`), `mirror` | yes |
| `pins.json` | the 23 pinned keys are all in the live file, unchanged |
| `browser` (54 MiB), `dotnet`, `entry`, `vite-cache` | look like build outputs of 18 to 26 December; readers not checked |
| `provenance.jsonl`, `consumption.json` | history: who stored and read what. Not needed to run, cannot be made again |
| `divergences.json` and `evidence` (191 entries) | history of 1,887 differing results. Of use only to somebody who looks into non-deterministic builds; cannot be made again |

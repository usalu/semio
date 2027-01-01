# One whole graph: plan of 1 January 2027, 03:50

Read from tonight's logs, the Macs' `pool.json` (03:48) and the code. What was tried is marked.

## Does one need it for `repo run` and `affected`? No
They read only their own slice. **Tried on the hub, 03:32:** `repo run <one target> --dry-run` got its plan without a whole graph ("plan answered and verified", 478 s at load 40). It then failed only on the import fault of 31 December. So the import cure brings `repo run` back, not the whole graph.

| Command | State |
|---|---|
| `test-file`, `typecheck` | work (31 and 15 green on the hub since 31 December, 12:00; 9 red test files) |
| `repo cargo` build | works (play's carried jobs, all night) |
| `run` | plans on a slice, fails until the import cure is live; slow on the loaded hub (8 minutes) |
| `affected` | starts its slice, not waited for to the end (45 s) |
| `test` of a project | not tried; by the code the same way as `run` |
| `show project`, `show projects` | refused on the hub: image `rust` missing. Not tried elsewhere |

## Do the failed owners stop live's graph? No, by what is seen
- Three crates named in the last errors of g1-m11, m17 and m22 (`📐️description`, `📚️references`, `🗜️deflate`) are neither on live nor in live's owner list. They are unsent work there; the work list does not know them.
- A failed owner goes back to the others after at most 20 minutes (the Mac that failed leaves a note for that long, `failureMaximumAgeMilliseconds`): g1-m10, m07, m14 and m18 have 0 failures. The hub's own read had none of these errors.
- `stdio-psd-rs`, `nest-2d`, `ui-…` stood only because they waited for the hub's one helper. Not in the hub's own list of published records; whether the fleet has them is not checked.

## Which Mac, how many helpers, how long
- **The hub.** The graph service serves whole reads only from 24 GB of memory on. g1-m10 and m22 have 16. (g1-m14 is closed to our jobs by the user.) Whether a 16 GB Mac could do it by direct command was not tried.
- **Helpers:** 3 to 4 instead of 1, if the read is asked for (`repo graph --graph-policy=fresh`) and does not run as a background read.
- **Time: 2 to 3.5 hours.** The best pace tonight was 28 projects a minute over 5 minutes, with one helper, so 6,099 would take 3.6 hours. The main process itself used about 1 to 1.5 s of processor time per project (computed), which more helpers do not shorten: about 2 hours. An earlier estimate of mine (45 minutes at best) did not count that and is withdrawn.

| Time | Step |
|---|---|
| about 04:45 to 05:15 | the wave ends (4,737 published by the Macs' own count, which may hold repeats; 26 a minute) |
| by 05:45 | pool repair live, import cure as soon as it is checked |
| about 06:00 | start of the read on the hub, as the only heavy thing there |
| 06:45 | first judgement: under 25 projects a minute after the preparation, stop and choose another way |
| 08:00 to 09:30 | finished, offered to the others by the usual way |

This falls into the day, when the hub allows heavy work only under a load of 24: it needs the coordinating session's word.

## Is it kept then? Yes, by the code; not observed, since there has been none since 24 December
- The key of a whole graph holds only the record format and the list of catalog providers (`buildGraphGenerationIdentityV1`).
- A changed, new or removed project makes only itself and those that read it stale; the rest is carried over (`createGenerationPlanV1`).
- The old one stays valid until the next is published.
- **Thrown away whole only by:** another record format, a changed list of catalog providers, `repo reset`, or damaged or missing files of the store. So one changed manifest does not lose it.
- A test for exactly this (one manifest changed, one project added, the whole stays) should stand before we rely on it; whether one exists was not checked.

## What it brings
`show project(s)` and questions about all projects, and by the code quicker first plans. **On the hub `show` stays refused even then** until the Rust store has its image record (`rust-partition-birth-stage`; the store holds 45 MB now).

## Added at 03:55: the work list can be renewed without a read
`renew-the-work-list.ts --renew` publishes the same list again with the function the read used. Tried at 03:53:16: 0.3 s, valid until 06:53:16 instead of 06:17:24, same wave. A background task of this session renews it at 05:30 and 08:00. So the wave no longer depends on the start of the whole read; that can wait until the wave is through.

The pace: remote-exec counted 4,322 done at 03:50 (17.4, 11.2, then 9.6 a minute). At 03:52 the pools themselves reported 15.4 a minute together, with 17 children; at 03:48 it had been 34.

## Added at 04:20: why the wave slows down, and why "published" is not "done"
A record is stored under the project's name and definition, and every Mac judges it against its own files (`🌱️fresh`, `staleNoteOf`). A Mac with unsent files takes good records for stale, computes them again and replaces them; the next Mac with live's files does the same the other way round. Protected for 2 minutes only.

- On the hub's read 131 of 164 named mismatches came from two manifests: `🖱️ui/🎬️scene` (96; g1-m06 has its own text) and `👷️job/📨️emission/🏛️host` (35; g1-m17). Asked over the mesh, 11 Macs, four files.
- remote-exec: of the last 24 publications only 4 were new names.
- Publications in the wave at 04:14: 2,927 by the eight Macs with unsent work, 3,624 by the others. 1,670 names come only from the eight; 408 were repeated among the others alone, whose cause is not shown (landings during the wave are possible).
- **So the count of names overstates what holds on live.** How many hold is not measured; the hub's read found 133 of 735 stale.

Stage `a-mac-with-unsent-work-pulls-no-graph-stage`: the eight leave the waves to the others, by a list in `🏊️pool/🧬️schema/🔣️.json`. Left out of account: g1-m06 is the strongest single contributor. The lasting cure comes by day: a record once computed in a wave is not replaced by another Mac of the same wave, and a Mac does not publish what has read its own unsent files. The sync's list of unpublished files (`unpublished-edits.jsonl`) does not serve for that: none of the four known differences appears in the blocker reports made from it.

### The list of resting Macs: who empties it, and when
- An origin comes off when its unsent work is sent or given up, by a stage that takes it out of `restingOrigins`. Who settles the work of a Mac says so to `lean-builds`, who lays the stage.
- The whole list goes when the lasting repair is live (a good record is not replaced by a Mac with other files). `lean-builds` owns that.
- Side effect until then, found by remote-exec: a graph read of one of these Macs for its own commands gets no help from its own pool. It becomes slower, not wrong.
- Known blemish: the status of a resting pool says "the machine's own work holds the capacity; the pool keeps one child", which is untrue there.
- **Not covered:** the Macs' own reads (a person's `repo run`, by the code) also store records, and replace one they took and found stale (`publisher`, `seeded` gives `head:true`). Whole reads do not run on them (switch off, under 24 GB). So the overwriting falls, it does not end.

## Added at 04:35: a list with only the open owners
`publish-the-open-owners.ts --publish`, 04:28:57, list `d381baf258b7…`, 1,476 owners (1,481 open, 5 no longer on live). The pools work on at most three lists, newest first, so the big one dropped out. **04:33: 84 published, 84 different names**, about 21 new ones a minute instead of 5.

Repeats in the big wave, by the Macs' lists (04:28): 6,968 publications, 4,615 names, 2,353 repeats (34 %).
| Repeat | Count |
|---|---|
| another Mac, one of the eight with unsent work among them | 1,410 |
| another Mac, none of the eight | 539 |
| the same Mac again | 404 |

Live itself changed during the wave: 24 of its 6,099 owners are no longer in live's owner list, 5 new ones are missing in it. That explains a part of the 539, how large a part is not shown.

Not explained: the small list `d93efd9a…` (8 owners) was worked off by ten Macs within a few minutes, each owner up to eleven times.

## Added at 04:52: why finished results are made again, the second cause
`which-results-hold.ts` puts the pool's own question to published results, reading only (no claim, no write). Hub, 04:38 to 04:44:

| Sample | Hold | Stale for the pool | Missing | Fault |
|---|---|---|---|---|
| 60 | 4 | 55 | 0 | 1 |
| 24 | 1 | 21 | 2 | 0 |

In the second sample 22 results were judged. Of them:
- **15: every file the result names holds.** Only the attached list of a build tool's files does not (`cargo-command`, 4,244 files; `typescript-build`). A landing on those files makes the pool take every result that carries the list for stale. Since midnight: 00:13:58 (macro stage) and 01:58:20 (`change-group/🟦️.ts`, `land/⌨️command/🟦️.ts`).
- The rest: single manifests and sources, mostly the known ones of g1-m06 and g1-m17.

Not shown: whether a real graph read refuses the 15 as well. The read of 01:23 took over 602 and found 133 stale. A sample of 200 is running.

**For the lasting repair:** the pools should judge a result as a reader does, and not by the attached tool lists if the reader does not.

Short list, 04:48: 527 publications, 490 names, in 19 minutes.

## Added at 05:02: 200 results judged, and `repo run` after the import cure
- **200 published results, hub, 04:48 to 04:58 (573 s, 903 MB, reading only):** 9 hold for the pool, 185 stale, 6 missing. Of the 194 judged, in **147 (76 %) every file they name holds**; they fail only by the attached tool lists. The rest: 33 name `operation-wire`, 32 `🎬️scene` (both g1-m06), 8 `🏛️host` (g1-m17), 2 `📸️projection` (g1-m22), a few single ones. (One result can name several.)
- So about a quarter of what is published has to be made again, and nearly all of it goes back to unsent manifests on three Macs.
- **Work left at 05:00, computed:** 913 of the short list and about 1,250 of 5,190 published ones, together about 2,150 projects.
- **`repo run` on the hub, 04:59:** the import fault is gone. Now "Cache partition .cache/b/r: its content stays, because retire.stamp was written 0 minutes ago". Needs the step of `rust-partition-step-hub-2026-12-30.md`; the store holds 45 MB now.
- **Helpers of a requested read:** not bound to one (`backgroundGrantWorkersV1` only binds class `batch`); up to 9 by processors, fewer by memory. By reading; to be seen in the log line "asking the host for up to N".
- **The read has to run with `SEMIO_OWNER_POOL=off`:** otherwise it publishes the big list after 15 minutes, and the pools make everything anew that carries `cargo-command` (changed again by step 2, 04:54:13).

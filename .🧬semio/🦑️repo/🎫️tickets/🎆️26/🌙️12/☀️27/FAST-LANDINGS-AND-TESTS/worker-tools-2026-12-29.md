# Tools of the workers after test jobs, 29 December

What happened: a test job on a worker published the tools of its test copy into the machine's real store. "Read" means one reading call to the machine for the ten pointers; "hub" is the hub's fingerprint of the same tool.

## Jobs with tool files on workers

| Machine | Time | Stage | Tools published | State now |
|---|---|---|---|---|
| g1-m16 | 05:21:02 to 05:22:15 | `empty-runs-are-red-stage` (mine) | YES, 05:21:23 to 05:22:15, read at 05:22:53: nine of ten were another text, and the job's output names the same fingerprints | clean: nine renewed by the machine itself 05:24:58 to 05:25:03, one untouched since 05:17:21; ten of ten equal the hub (read 05:36:16) |
| g1-m16 | 05:22:44 to 05:24:48 | job 39723a0dc553, not mine | nothing that remains: no pointer is newer than 05:25:03, and all equal the hub. Whether it published before that cannot be seen | clean |
| g1-m16 | 05:05:43, 224.5 s | `healer-collect-pause-stage` (worker-readiness) | whether it published cannot be seen any more: every pointer has been renewed since. If it did, then live's text: none of its 8 files belongs to any of the ten tools (`landing-renews-tools.py`: 0 of 8) | clean |
| g1-m10 | 05:19:26 to 05:21:20 | `empty-runs-are-red-stage` (mine) | NO: nine pointers of 05:16:13 to 05:16:15, one of 04:21:16, all equal the hub (read 05:28:22) | clean |
| g1-m10 | after 05:05 | `healer-collect-pause-stage`, given back with 75 | nothing after 05:16:15; before that not visible, and no tool file in the stage | clean |
| g1-m21 | possibly before 05:21:45 | job 39723a0dc553, taken back | NO: nothing newer than 05:16:47 (read 05:35:45) | clean, ten of ten |
| g1-m07 | 02:12 to 02:35 | `local-builds-book-disk-stage`, `marker-and-rebuild-CHECK-stage`, mine | not visible any more | clean, ten of ten, nothing newer than 05:14:31 (read 05:36:39) |
| g1-m18 | 02:12 to 02:35 | the same three | not visible any more | closed (main session, 05:55): the tools are built from its own files, which are not yet complete. None of the ten equals the hub; all were renewed at 05:08, while the machine was closed for jobs. Of the 122 files of the smallest tool one differs from live, `🟨️jsx.mjs`, there of 27 December (read 05:41). That it was no job is likely, not proved |

## Limits

- The publication records (`promotions.jsonl`) are larger than the mesh reads in one call, so only the last publication of each tool is known, not the ones before.
- Which text a pointer holds is known by comparison with the hub only.
- The smallest tool (122 files, none of them in my stage) was published by my job with another fingerprint than the hub's. Explained by reading: the folder path is part of the snapshot text, so the same files in another folder give another fingerprint.
- m18: its nine unsent edits of 27 and 28 December are not the reason, none belongs to a tool; and none of its ten fingerprints was ever current on the hub.
- m08, m14 and the machines with unsaved work were not read.

## Cause

Read in the code, not yet proved by a test: the repair of 04:06 never worked in a test copy. A stored tool names the folder it was captured from; in a copy it counts as foreign, so as missing, and missing meant publish, for all ten. My first explanation (old code in the job service) was wrong; the second (an inherited order to publish) is not needed. Not explained: why the job on m10 published nothing. A stage that fails closed is being built, `test-copies-never-publish-stage`.

## The fault repeated on the hub, row by row (measured)

New test `🏛️sealed/🧪️tests/🚫️copy-publication`, invented checkouts, hub, 29 December.

| Text | Time | Result |
|---|---|---|
| live, as written | 06:13:17 | 0 passed, 2 failed |
| live, every row a case of its own | 06:36:41 | 1 passed, 8 failed |
| `test-copies-never-publish-stage` | ended 06:25:17 | 2 passed, 0 failed (before the schema correction; rerun pending) |

Red on live, each because the real store's `current.json` and `promotions.jsonl` changed: inherited promote; a copy nobody named; a sealed job; a background refresh; an inherited pin; an entry never published; an unreadable pointer. Red as well: the last lock lets a copy publish.
Green on live: "a mode no version knows". Live refuses an unknown mode with exit 2 before anything else (read), so this row shows nothing about the repair.
Still not explained: why the job on m10 published nothing.

## Proof on a worker: `publication-proof.py`

Name, size and time of every file beside every pointer, and the digest each pointer names, by two readings over the mesh. A publication with the same digest shows as well, because it appends a record. A renewal of the machine itself between the readings looks the same as a publication: place the job right after a renewal and repeat it when in doubt. First whole reading: g1-m21, 06:34:21, all ten pointers equal the hub.

## The trial on g1-m21 (agreed with remote-cache-exec, 29 December; not before the stage has landed)

1. m21 has finished a renewal with the stage, and its job service started after it (both times read by two sessions).
2. The state of every machine is written down; every machine except m21 is closed and read back as `draining`. A mark of the user is never overwritten.
3. First reading with `publication-proof.py`.
4. Only the class `test-file` is opened; ONE small test file of a stage without tool files is sent; the class mark goes back as soon as it is placed, or after 60 s. Then every other machine gets its written state back.
5. Second reading. Any trace of a publication: nothing is opened again, main session told at once.
Void and repeated: a foreign job on m21, or a renewal of m21 between the readings. Exit 75 means safe, but not a success.

## Which text a worker's job service runs (measured, better than any time)

`/Users/Shared/semio-store/v1/origins/<origin>/sidecar-code.json`, role `agent`: `running` is the checksum of what the process has loaded, `disk` that of the files beside it. The hub's record gives the number for live's text. 29 December, 08:52 to 08:53, after the landing of 08:40:46 (live: `0ccf5b49cf47`): m03, m07, m10, m14, m16, m21, m22 run live's text; the hub's own service (`b91e979812c3`) and all others do not yet.

### Result (measured)

| | |
|---|---|
| Job | `trial-one-job-CHECK-ONLY-stage`, one test file, no tool file; EXECUTING 10:28:09, ended 10:30:30, green 6/0, exit 0, 142 s |
| Before / after | 10:26:38 / 10:31:35, both whole: no difference in any file of the ten tool folders (`trial-m21-2026-12-29/`) |
| m21 | tools 10:09:03, job service 10:18:12, loaded text `a215c686d99d` = live |
| Attempts before | 09:15 (reading too slow, nothing sent), 09:43 (my tool refused m21 for a moment of lag, nothing sent) |

Limits: no tool file in the stage; m10 published nothing last night without the repair, unexplained. Wanted before anything is lifted: the job of the incident itself (`empty-runs-are-red-stage`, `nothing-ran`).

### The job of the incident, sent once more (measured)

`empty-runs-are-red-stage` (13 files, nine of them tool files) with `nothing-ran`, g1-m21, EXECUTING 10:35:27, ended 10:37:26, green 9/0, exit 0, 138.5 s. Readings 10:33:13 and 10:38:49: no difference in any file of the ten tool folders. On 29 December, 05:21, the same stage and test had published nine to ten tools into g1-m16's real store.
Not explained to this day: why m10 published nothing last night without the repair.
Beside it, from m21's log (remote-cache-exec): first trial, no other job ran (one was refused at 10:28:15). Second trial, job `cc793d6c` (action 2b18e37a76f9) is ours by its times; ten other jobs of 3 to 17 s completed with 0 in the same two minutes, compile units by their length (inferred). Nothing was published in either window, so they hide nothing. Class open 10:27:38 to 10:29:37, and until 10:36:23.

### A new pointer alone is no alarm (10:40, measured)

g1-m16 (10:37:20) and g1-m07 (10:38:14) had new tools without a landing. Cause: one file edited directly on live, `🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts` (10:34:44; the hub's own record of 10:41 names it). The hub renewed at 10:41:27 to the same ten fingerprints. `publication-proof.py compare` now says 2 for "renewed from live, known to the hub" and 1 for a fingerprint the hub does not know.

## All four opened workers with the incident's own job (measured, 29 December)

| Machine | Job (local) | Result | Whole readings before / after | Published |
|---|---|---|---|---|
| g1-m21 | 10:35:27 to 10:37:26 | green 9/0 | 10:33:13 / 10:38:49 | nothing |
| g1-m16 | 11:28:26 to 11:30:58 | green 9/0 | 11:27:48 / 11:31:43 | nothing |
| g1-m07 | 11:32:54 to 11:35:43 | green 9/0 | 11:32:38 / 11:38:47 | nothing |
| g1-m10 | 11:58:58 to 12:01:10 (m10 refused a first assignment at 11:58:44, memory) | green 9/0 | 11:39:57 / 12:01:31 | nothing |

One ordinary test ran green on each as well. Class `test-file` open since 11:06:28; watched hour 12:01 to 13:01. Nine attempts of another stage at 11:47 were refused with "input-differs" before a copy was made; they prove nothing.

`EXECUTING` in the tools is the ASSIGNMENT by the scheduler, not a start: m10 refused the first one at once and ran only the second (its own log, remote-cache-exec). A job counts as run only with "worker started" in the worker's log, or with its verdict and the lines of its test program.

## Alarm on g1-m16, 12:15:49: explained, no trace of a job (measured)

Nine pointers moved to fingerprints the hub did not have; remote-cache-exec's watch closed `test-file` at 12:16:13. A fingerprint is the SHA-256 of the record (entry, root folder, files with checksum and size). All nine come out exactly from the hub's records of 12:10 with one file exchanged: live's `📦️dependencies/🏗️native/🟦️.ts` (88f231250fca). That file reached m10 at 12:15:15, m16 at 12:15:26, the hub at 12:15:48; m16 wrote its first new record at 12:15:30. `publication-proof.py explain <reading>` does this for every reading (20 s); it refuses an invented fingerprint and the same record with a test copy as root (exit 1, both tried). It does not cover added or removed files: those stay NOT EXPLAINED until the hub has renewed.

## The watched hour, 12:01 to 13:01: clean (measured)

Whole readings of the four at 13:03 to 13:07. Every tool version written since 12:01 or in use then: 112 (m07 28, m10 19, m16 28, m21 37). 94 the hub has published itself, 18 recomputed exactly from live edits (m16 12:15, one edit; m21 12:48, four edits in the middle of the landing of 12:41:58 and a neighbour's work; `recompute-between.py`). None left over. The class was closed 12:16:13 to 12:25:55 and from 12:58:44, both times for such renewals.
Real tests known to me in that hour: one of mine (ended 12:01:10) and one of lean-builds on m10 (12:28:44 to 12:33:52, green). Limits: versions already collected before the reading are not seen; tests that wait for file events depend on the machine, see the table at the end; a worker's green counts for a landing only beside a hub run.

Real demand, from the workers' own logs (remote-cache-exec; compile units / other operations started):

| Machine | 11:06 to 11:56 | 11:56 to 13:01 |
|---|---|---|
| g1-m07 | 176 / 8 | 324 / 18 |
| g1-m10 | 232 / 5 | 209 / 6 |
| g1-m16 | 168 / 5 | 20 / 0 |
| g1-m21 | 100 / 5 | 155 / 1 |

No "not verified", no end with 75, every end seen was 0. But of these 48 operations only 27 ends were seen; at least 8 of the rest were refused attempts, the others are not accounted for (holes of 80 to 150 s in the logs). m21's alarm was explained a second way: two files it had 8 minutes before the hub.

## File events by machine (measured by lean-builds, 29 December)

| Machine | Changes | Never reported | |
|---|---|---|---|
| g1-m21 | 240 | 0 | slowest 19 ms (16:26 to 16:33) |
| g1-server (hub) | 240 | 99, not even after two minutes | at load about 83 |
| g1-server (hub), morning | 360 | 51 | others up to 20 s late |
| g1-m10 | 240 | 237 not within 15 s | 12:28 to 12:33, swapping |

So a test that waits for file events is judged best on a machine like m21, not on the hub and not on m10. m07 and m16 are not measured. One run each: no statement about other days.

## 27 unknown versions after the hub's stand-still, 17:00 to 18:12: explained, no trace of a job (measured)

The hub's sync stood 16:55 to 17:16. Workers sealed their tools from texts the hub did not have yet, so `publication-proof.py explain` could not find them. `explain-by-journal.py` rebuilds the state of a machine at the moment of sealing from the change journal (texts, imports, files that come and go) and compares the fingerprint.

| Machine | Reading | Sealed | Result |
|---|---|---|---|
| g1-m21 | 17:15:59 | 17:09:10 | 9 of 9 recomputed; at 17:54 on the hub's own version |
| g1-m16 | 17:16:57 | 17:00:55 | 9 of 9 recomputed; at 17:54 10 of 10 known to the hub |
| g1-m07 | 18:01:44 | 17:22:19 | 9 of 9 recomputed, with its one own file (24243b08086b) |

Wrong turns on the way, for the next reader: equal length of a record proves only its structure; a late journal line can confirm a text the worker had long since; `import type` is no import of a record; the second "version" of archive-event in the journal is a copy in a ticket folder.
norm's cargo call (16:57 to 17:15:08) never reached m21; the cargo trial is still open.

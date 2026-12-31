# ⏳️ Why `publish` takes 17 minutes on g1-m03 (31 December, 18:00; read only)

## Answer

- **The time is the upload of about 2,200 waiting files, repeated in every round.** The installed code copies each waiting new file to the store first and asks git afterwards. It was working until the second it ended itself. It was not hung.
- **Git is why they wait, not why it is slow.** One `git log --name-only` answers for the whole round, limit 10 s. If it does not answer, every file without a base waits, after its upload, and no log line is written.
- **No progress was counted** because the installed `publish` pass sets no mark at all: the 1,200 s run from the entry into the lap.
- **Live already has the three repairs.** g1-m03 does not run them.

## Measured

- Blob modification times of the files of g1-m03 that live does not hold (`~/.local/share/semio/own-unsent-texts/g1-m03.tsv`, 6,636 rows, list of 14:13). The sync touches a blob each time it stores the file.
  - The last pass touched 2,129 of them from 17:15:35 to **17:33:58**, in path order, 0.46 s each after 17:18. 17:33:58 is the second it ended itself.
  - 84 files still carried 17:13:06 to 17:13:12. They are exactly the ones that sort after the last one touched. So the round before did the same 2,213 files, and the last pass was about 40 s before its end.
  - 2,213 × 0.47 s = 1,040 s. The round measured 1,035 s.
  - 36 MB in all. So the cost is round trips per file, not bytes.
- None of the 2,129 is in the journal of g1-m03. 3 of the 2,213 were ever committed (hub's `HEAD`). 1,999 lie under `🧰️framework/🛍️products`.
- Before the first of them: 17:13:58 to 17:15:35 (97 s), then single pauses of 120, 64 and 39 s.
- On the hub, `git log --format= --name-only -z HEAD` writes 318 MB and took 136 s wall, 15 s of processor time (load about 65, `nice 15`). The limit is 10 s.
- Changed files of 1.5 to 6 MB leave g1-m03 0.1 to 0.5 s apart (event times 16:58 in its segment 131).

## Read

Installed text: commit `d9a463a0f42`. The sealed folder of `e13d499a…` holds only the binary, so this rests on the dates (commit 21 December 00:17, seal 06:32). Line numbers: `📮️publish/🦀️.rs` of that commit.

### Steps of the publish lap

| # | step | line | cost per | limit |
|---|---|---|---|---|
| 0 | the lap: one pass over everything waiting, then the healer's requests | `🏃️daemon` 429, 438 | waiting set | none; requests per turn |
| 1 | register check, module warm-up | 138, 158 | whole tree; fixed | warm-up bounded |
| 2 | `lstat` and rules of each path | 176-180 | waiting file | none |
| 3 | early leave of files that still have an inbound row | 196 | waiting file, cheap | none |
| 4 | object and pack check, churn and module gates | 232-264 | changed or new file | pack bytes per pass |
| 5 | **hash, and copy into the store** (`store_blob`) | 275, 281 | **each new or changed file, again each round it waits** | **none, no cancel** |
| 6 | contents of all journals (0.38 GiB read from the store) | 277, 284; `path_journal` 355, 385 | once per pass each | none |
| 7 | `history_holds`: all journals again | 307, 338 | each file whose bytes others sent and whose head differs | **none, not kept** |
| 8 | git: paths ever committed (`rev-parse`, `log --name-only`) | 407 | once per pass | 10 s |
| 9 | git: blobs of one path (`rev-parse`, `log --raw`), not batched | 421 | file that git has and that has no base: 2 processes | 64 files and 10 s per pass |
| 10 | comparison with the head, merge, conflict records | 450-595 | changed file with a head | merge size |
| 11 | delete gate, retired packs | 605-615 | whole tree | delete limits |
| 12 | **append of all events, once, at the end** | 634 | pass | none |
| 13 | check of what stayed unsent (local hash) | after the pass, line 45 | waiting file, after a bound | path limit |

## The hypothesis "git per new file"

**Not supported as the cost.** A pass starts 2 git processes for the shared question and at most 128 for single files, together at most about 20 s. **Supported as the reason for waiting**, see inferred.

## Inferred

- The shared git question runs out of its 10 s on g1-m03 in every pass. It fits everything above: thousands of new files that git does not have would be sent at once if it answered. No line of g1-m03 shows it, because this path is silent (line 408). Git's own time on g1-m03 is not measured.
- The pauses of 40 to 120 s are the journal reads of step 6 (or step 7).
- The longer rounds today (924, 721 to 1,035 s) are the same 2,200 files at 0.3 to 0.5 s on a busier machine; 2,200 × 0.15 s is the 285 to 338 s of the morning. How large the set was then is not measured.
- The pass that was ended lost the events it had gathered (step 12). The files are still on disk.

## Progress: the smallest clean change

Live has it: `publish_pass` calls `Replica::at("publish-file")` for each path (line 337), and the daemon's marker sets the watchdog's time (`🏃️daemon` `live_cut_progress`, `Phase::mark`). For an installed text without it:

- `publish_pass`: mark once per path, before the work of that path.
- `store_blob`: pass `StoreOptions.alive` (mark per 1 MiB copied or read back).
- the journal readers (`path_journal`, `stored_shas`, `history_holds`): mark per segment read.

A true hang stays visible: a mark happens only when a file, a chunk or a segment was finished, and a pass is a finite list. No timer thread may set it. A larger `stallMilliseconds` would only hide it. Still open in live: `slice` is `None` in `publish_paths`, so follow and the other laps still wait for the whole pass.

Live also has the other two repairs (read, not run): the upload comes after every verdict (line 917), so a waiting file costs a local hash only; events are appended every 64 files or 2 s (line 927). It asks git only about the waiting names (`committed_paths`, line 625).

## Would landing from the hub shorten it?

**Yes, about 0.47 s per round for every file that leaves the set**, if it lands at the same path with the same bytes (the register then equals the file) or is removed on g1-m03. 1,000 fewer files: about 8 minutes less. A landing with other bytes leaves an inbound row, which the pass leaves early (step 3, cheap). None of the 2,213 was in live at 17:55. Many look like files of an old layout; whether live moved or deleted them was not checked, so do not land them just for speed. To stay under 1,200 s at today's 0.47 s the set must stay below about 2,500 files.

## Open

- Git's time for the shared question on g1-m03. Deciding: run that command there once, timed.
- The "150 to 160" and "262 to 264" waiting files of earlier notes do not match the 2,213 measured here; their source was not checked.
- Whether live's path-limited question answers in 10 s for 2,200 names over this history. If not, the files still wait, but cheaply.
- g1-m03 publishes nothing since the restart (unsealed), so it cannot run into the limit again until it has sealed code.

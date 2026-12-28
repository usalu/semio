# Reading waits for sending

28 December 2026, 05:50. Found by worker-readiness: six workers (m03, m07, m11, m18, m21, m22) had not received the morning's bundle after 24 minutes.

## Measured

- One round of these machines spends 253 to 913 s in `publish` (`activity.json`, 05:45), 91 % to 98 % of the round. Machines that are up to date: 0 to 16 s.
- It is not the amount: they sent only 12 to 180 entries in the last hour.
- Five of the six stood in `publish`, before the step `publish-file`.
- The journals are 234 files, 320 MB, 909,000 lines. Reading them without parsing takes 1.5 s on the hub, from the local disk. Not measured on a worker.

## Read in live's source

The installed programs are older than this source; the workers may differ.

- One round sends first and reads the others once afterwards (`🏃️daemon/🦀️.rs`, `publish` before `follow`).
- Sending is limited by number (`publishTurnPaths` 256, deleted files on top), not by time.
- `publish_slice` can stop after a time and go on later. The daemon calls `publish_paths`, which passes no time.
- To judge a file, a pass may need the history of its path. `indexed` in `📜️engine-history/🦀️.rs` then reads and parses ALL journals of all machines. It keeps the result for one pass only. The `hot` step starts another pass and may read everything again.
- Files that may not be sent yet go back into the queue and are judged again in the next round. That fits numbers that stand still.

## Inferred, not proven

The repeated reading of all journals is the likeliest large cost. It alone does not explain 900 s. A profile of a running service is not allowed; a timing inside the program would show it.

## Fix, native, so binary 1

1. Send in slices of time, and read the others between two slices.
2. Keep the journal index between passes and read only what was appended.
3. Report the seconds of the index and of the judging separately in `activity.json`.

None of these is in a stage so far.

## Added at 05:50, for the plan of binary 1

- **Which cause fits:** all six slow machines have files waiting (261 to 3,229); g1-m10 and g1-m16, which are fast, have none. On g1-m11 and g1-m22 one `hot` pass of at most 200 files took 47 s. That fits one full read of all journals per pass; not proven.
- **Order:** read before sending and between slices, target at most 15 s behind. A newer text received for a waiting file voids its judgement; it goes through the base check again.
- **Script side before binary 1:** no. The pace (`publishTurnPaths` and the others) is compiled into the program from the schema.

| Part | Size |
|---|---|
| Read first, send in slices | small: `Round` and `publish_slice` exist |
| Base check again after a newer text arrived | small to medium: the check exists, the case needs tests |
| Keep the journal index between passes | medium: new state, memory must stay small |
| Hold a save within 15 minutes when it takes lines out (`held-base`) | small to medium: the comparison exists, new shared vectors in three languages |

## New files that never leave (06:05)

From worker-readiness, out of the health records: g1-m07 "6 puts without a base wait for a later round", counted 382 times; g1-m03 8 puts, 338 times.

Read in live's source (`publish_pass`):
- A file without a register row is checked against the committed history with `git log`, at most 10 s for the whole question. If git gives no complete answer and the journal does not settle it, the file is not sent and waits for the next round.
- **It keeps no place and no answer.** The next round asks again from the beginning. If git fails on that machine every time, the file waits for ever.
- A second branch is not bounded per round: a file that comes back on a path another machine deleted costs up to 10 s each.

Measured on the hub: the first question takes 0.1 to 0.6 s for two files, the second 0.2 s for one, at a load of 58 and 804 commits. So the length of the history is not the reason on g1-m07. Open: what stops git there (missing objects, disk, a lock).

Fix, native: keep the answers per commit and path across rounds; bound the second branch; say per file which reason holds it.

### Correction to the section above (the heading time 06:05 is wrong too, it was 05:59)

The counted sentence comes from one place only (`replay_held`): files whose turn did not come, because the 10 s of the round were spent or 64 files had been asked. It covers files without a base whose path the committed history knows, or whose head comes from another machine. A file that never existed anywhere is not among them.

- Files are taken in alphabetical order each round, and unanswered ones are asked again first. **So when the first ones use up the 10 s every time, the later ones never get a turn.** That is starvation by order.
- For a file that never existed (`🌧️capture.rs`), another hold applies: the question whether the history touched the path got no complete answer (`history`). Whether that happened on g1-m15 is not known.

Fix, added: start each round where the last one ended.

## The running program itself (06:20), read from its file and its source of 21 December

This replaces guesses above that rested on today's source.

- All pace values are compiled in: `stallMilliseconds` 1,200,000 among them. There is no limit of 256 files per round; everything open is sent in one pass.
- The stall clock runs from the start of the lap. A sent file does not count as progress.
- **"Waiting" in `activity.json` is what was received and not applied yet, not what waits to be sent.** The numbers 261 to 3,229 above are meant that way.
- Before a file is judged, its content is stored in the hub's store, every round again. That explains contents without a journal entry (g1-m15, 05:08).
- One pass may read all journals over the network up to three times (320 MB each).
- **Entirely new files:** once per round the program asks git for the names of the WHOLE history, limit 10 s. On the hub, first run under load: 82 s. No answer in time means the file waits for the next round. Today's source asks only for the named paths (0.1 to 0.6 s).
- The journals were last compacted on 13 December; 293 of 320 MB are older than the last snapshot.

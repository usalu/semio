# New files that never leave a worker: cause and cure without a new binary

28 December 2026, 20:20. For the main session's request about g1-m03.

## Cause: measured on g1-m03 and read in the installed binary's source (`d9a463a0f42`)

For a path no machine has published, the program asks git for the file names of the WHOLE history (`committed_paths`, `git log --format= --name-only`), limit 10 s.
- No answer in time: the file goes back on the list, every round (`report.retry.push`). It never leaves.
- The tip commit is missing: the history counts as empty (`Ok(HashSet::new())`), so every new file leaves.

| Local time, 28 December | g1-m03's log and journal |
|---|---|
| until 19:00 | `publish` takes 250 to 410 s of each round; 1 to 6 changes leave per round; load of the machine 2.4 |
| 19:00:18 | "Git cannot read this repository: tip-missing" (commit of 18:04, its pack not there yet) |
| 19:04:28 | 657 changes leave at once; 664 new files in that hour, 0 to 8 in every other hour of the last 36 |
| 19:06:36 | "Git was repaired"; from then on hardly a new file again |

The same question on the hub, asked twice at a load of 44: not finished after 55 s, the second time after 768,176 names. So 10 s cannot be enough anywhere at that load. A larger object cache in git did not help (one try).
**Not the cause:** turns lost by order. All these files share one question; none gets an answer.
**The burst at 19:04 was half as well:** it was cut off by the repair at 19:06.

## Cure without a native binary: the hub sends them
The hub publishes a new file after 26 s (median; 90 % after 28 s, longest 134 s; 473 files in 24 h, birth time to journal).
A worker names its unsent new files, the hub creates them on live from the same bytes, the hub's daemon publishes them, the worker recognises the equal content and drops the file from its list. Rounds get short again, so receiving gets faster too.

## Before anyone switches to holding
`set-closure` alone would hold the importers on such a machine for ever, because the new file never counts as published. The courier has to run first.

## Missing manifests ("os error 2") in the workspace stage: the other direction

Asked by fast-landings: 12 runs, 10 on g1-m11 (28 December, 00:01 to 01:19), 2 on g1-m21 (27 December, 21:01 and 21:06). One path is on record: `…/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧱️components/🏛️declarations/📦️packages/🦀️rust/Cargo.toml`.

| | Time |
|---|---|
| published by the hub (journal) | 27 December, 18:24:38 |
| arrived on g1-m21 | 27 December, 22:02:58 (3 h 38 min later) |
| arrived on g1-m11 | 28 December, 01:45:33 (7 h 21 min later) |

All 12 runs lie before the arrival on their machine. For the one recorded run the cause is shown, for the other 11 it is inferred.
The file was published in time. These machines took it in hours late, because sending comes first there and the hub is read last (`reading-waits-for-sending.md`). The courier helps only indirectly, by shortening the sending. The cure is in the native candidate: receive before sending.

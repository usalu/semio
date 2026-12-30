# tree-index: `Stamps` where the journal should answer (2026-12-22)

Cause: FSEvents numbers an event when `fseventsd` receives it, not at the write. A `.gitignore` seeded just before the first listing was therefore reported again after the stored cursor (`ignore file .gitignore appeared=true`, seen with a temporary print), and `Index::replay` walked everything on any report of an ignore file. The journal was not lost.

Repair: everything is walked only when the reported ignore file no longer carries its stored stamps (`Index::stands`, `walk::unchanged`). New case `an_ignore_file_the_journal_reports_again_unchanged_keeps_the_journal` (cursor taken before the write; red before the repair, together with `every_change_is_listed_by_the_next_run`). The test listings wait up to 120 s for the journal.

Measured: both journal cases 15 times in a row at load 7.7 to 9.0: 30 of 30 green, 1.4 to 5.1 s per run of both (three journal listings). The host was never idle, so there is no figure without load. Earlier, two runs of the unrepaired `every_change…` took 10 s, the value of `PATIENCE`; whether the journal was late or only its history was, was not established.

Open for turn 19: a journal listing costs on the order of half a second and more even for a folder of a few files, and may wait 10 s before it falls back to stamps.

## Where a journal listing spends its time (2026-12-22, `fsevents-probe.c`)

Busy host (load 5 to 10), an almost empty folder, cursor = now, 20 rounds each.

| step | path stream (as built) | device stream (`FSEventStreamCreateRelativeToDevice`) |
|---|---:|---:|
| create and start the stream | 26–53 ms | 39–56 ms |
| `HistoryDone` (median) | 472–497 ms | 178–204 ms |
| marker delivered, one stream (median) | 330–740 ms | 417–540 ms |
| marker already inside the history | 4 to 17 of 20 | 0 to 1 of 20 |
| resident stream: write → delivery (median) | 90–290 ms | 150–290 ms |
| resident stream: write → delivery (p90) | 125–1,850 ms | 960–1,990 ms |

- The latency parameter (10 ms or 0), `NoDefer` and `FlushSync` change nothing that is larger than the spread between runs.
- The history replay has a fixed floor of about 0.48 s for a path stream and 0.18 s for a device stream, with no event at all; it grows with the distance to the cursor (1,000,000 ids back: 0.53 s; 10,000,000: 1.1 s; repository root with 50,000 events: 1.1 to 1.8 s).
- The larger cost as built: `folder_watch::replay` stops each stream at `HistoryDone` and, when the marker is not in it, sleeps 15 ms and replays the whole history **again**. That happened in 3 to 16 of 20 rounds.
- The rest is `fseventsd` delivering a fresh change: a few hundred ms, under load seconds. No client flag shortens that, a resident stream included.

## For turn 19

1. One stream per listing, kept open until the marker arrives (no second replay). Median about one delivery instead of two replays.
2. Small trees: stamps. A journal listing has a floor of several hundred ms; it only pays where the stamp walk costs more.
3. Resident host: keeps one stream open from the stored cursor and accumulates dirty folders; a listing writes the marker, waits for it on that stream and reads the set. No replay and no stream start, but the delivery delay stays (median 90 to 290 ms, tail above 1 s under load). Only a listing that accepts "as of the last delivered event" answers at once; that must be the caller's choice and be shown as such, never silently.
4. The device stream has the lower history floor and reports paths relative to the volume root. Whether to switch is not decided here: measure again on a quiet host, the resident figures spread more than the two kinds differ.

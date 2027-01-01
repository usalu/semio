# The board in small files: plan (1 January 2027, 11:55)

> Accepted by the coordinating session. Order, half arrival and sleeping Macs are now in `board-in-small-files-day-of-change.md`; it replaces the section "Order" below. The stage is `board-in-small-files-stage`.

Goal: a new entry costs its own few kilobytes instead of the whole file. Nothing is written in code yet.

## In short

1. The stage for this **already exists**: `blocker-segments-stage`, laid on 27 December by `worker-readiness` (paper: `☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/blocker-segments.md`). Same idea as your direction. I would take it over, not write a second one.
2. It **cannot land before a new `repo` program** is on the machines. The installed one (22 December) reads and writes the single files itself. After the change it would show an empty board and number its next entry 1 again.
3. **Today** something else helps, without code: the hub collects its entries and writes them together every 15 minutes.

## What it costs today

Calculated from the entries' own times; per receiving Mac, last 24 hours. Check of the method: 20 separate hub writes from 09:50 to 11:52, `fast-landings` measured 21 sendings.

| | sent to each Mac in 24 h | new files in 24 h |
|---|---|---|
| today, all machines | 1,412 MB | 0 |
| of that the hub's file | 732 MB (276 writes) | 0 |
| parts of up to 64 KB (the old stage) | 13.1 MB | 14 |
| **parts of up to 32 KB (my proposal)** | **7.7 MB** | **24** |
| parts of up to 16 KB | 4.1 MB | 42 |
| one file per entry | 0.5 MB | 591 |

The board holds 17,637 entries in 20 files, 48 MB; the longest entry is 13.8 KB. 64 KB would break your limit of 50 KB. One file per entry sends least, but in the last seven days it would have made 5,744 new files, and many files are what slows the small Macs. A part by day or by number of entries has no upper size.

## Who writes and reads

- **Writes:** `🚧️blockers/🗄️store` in Rust (`repo blocker`, MCP `blocker_report` and the others, through GraphQL) and its TypeScript twin (the sync's reports, the readiness role, change groups, scripts). Each machine writes only its own file, under a lock.
- **Reads:** the same two stores, always all files together; `repo://blockers` comes from the Rust one. The dashboard on live does not name the board. I found three ticket scripts that open the files directly (`blockers-cost-2026-12-30.py`, `wave-back.py`, `blockers-batch.ts`); I searched only the December tickets from the 27th on, two levels deep.
- **References:** confirm, triage and resolve name the older entry by its id, `<machine>-<number>`. The number stands in the entry and in its checksum. So an entry can move to another file without any change to ids, order or references.

## The layout

`🚧️blockers/<machine>/<number of its first entry, 8 digits>.jsonl`. Entries stay byte for byte as they are. An entry that would push the newest part over 32 KB starts the next one; a part with a successor is never touched again. An entry longer than 32 KB stands alone. One lock per machine, as today. A part that has not arrived yet is named in a warning, not passed over.

## Existing entries

Each of the 20 files is moved as it is and becomes the closed first part of its machine: 20 moves by hand, no script, nothing renumbered. Cutting the old entries small as well would make over a thousand files and save nothing, because closed parts are not sent again.
Not known: whether the sync sends a moved file's content once more. At worst 48 MB once per Mac, about 50 minutes' worth of today's traffic.

## What I change in the old stage

- 64 KB becomes 32 KB.
- Five of its files have moved on live since; I join them, above all live's newer recovery after an interrupted write, in Rust and TypeScript.
- New language-neutral test cases: after 5,000 entries one more changes under 50 KB, and only one file; two machines writing at once lose nothing; list, order and ids of a fixed board are the same before and after the move. The independent Python model computes the expected answers, as it does already.
- Already there and kept: six writers at once on one machine, a torn first entry, a missing part.

Its Rust half was **never compiled**, and its tests never ran through the official line.

## Order

1. Now: rebase, mend, write the tests (reading and writing only).
2. After about 14:00, by `hub-calm.py`: TypeScript tests and types. The Rust compile and tests go to a worker.
3. The stage then waits for the next `repo` release. It goes on the list `native-release-list.md`.
4. At the release: every machine has the new program ready, then stage, the 20 moves and the switch to the program go together. For the next hour somebody watches for single files that an old process still writes. Their entries go by hand into the right part.

There is a short gap on each machine between new files and new program. I see no order without it, except stopping the board for those minutes. A report in that gap fails or lands in a single file that the board warns about. Whether the automatic watchers repeat a failed report I check in step 1.

Not proposed: landing only the TypeScript half now (the installed program would restart at number 1), or letting both layouts live side by side (a compatibility layer).

## What helps today

If the hub writes together instead of singly, its share falls (same calculation):

| hub writes every | sendings in 24 h | to each Mac |
|---|---|---|
| singly, as now | 276 | 732 MB |
| 5 minutes | 72 | 195 MB |
| **15 minutes** | **44** | **119 MB** |
| 60 minutes | 17 | 46 MB |

That takes the whole board from about 1,410 to about 800 MB per Mac and day. 223 of the hub's roughly 340 entries were signed `live-is-whole`, mostly triage, so most of it lies there. `blockers-batch.ts` (in `worker-readiness`' ticket) already writes many triage and resolve entries in one go (it knows today's single file and would need its new path at the switch). Answers a Mac is waiting for still go out at once.

## Decisions for the coordinating session

1. May I take over `blocker-segments-stage` from `worker-readiness`?
2. Shall the hub's sessions collect their entries for 15 minutes from now on? That word has to come from you.
3. The release itself stays where it is today: not with me.

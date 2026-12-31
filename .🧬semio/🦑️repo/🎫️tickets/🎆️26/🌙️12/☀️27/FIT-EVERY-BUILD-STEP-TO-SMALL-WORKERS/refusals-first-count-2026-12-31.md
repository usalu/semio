# Waiting calls before the refusal rule: first count, 31 December, 02:22 to 03:32

The rule "a call that cannot be served is told so" was off in this time (taken off live at 02:29:04). This is therefore the picture BEFORE it, to compare with. Source: published `waiters.json` and `grants.json`, every 30 s (`watch-refusals.py`, raw lines in `refusals-2026-12-31.jsonl`). Nothing was asked of any machine.

360 calls left a line on 7 machines: 165 served (median wait 19 s), 195 "ended" (median 17 s). "Ended" is NOT "failed": a call that was served and finished between two readings counts as ended too, and so does one that was cancelled. Only the long ones say something.

| Machine | Call | Needed at least | Waited | Most that was ever grantable while watched | Gone at |
|---|---|---|---|---|---|
| g1-m15 | command | 1,024 MB | 9.7 h | 795 MB | 02:47:01 |
| g1-m15 | cargo | 4,944 MB | 9.3 h | 795 MB | 02:51:01 |
| g1-m15 | cargo | 4,944 MB | 8.8 h | 795 MB | 02:51:31 |
| g1-m15 | cargo | 4,944 MB | 8.3 h | 795 MB | 02:51:01 |
| g1-m15 | command | 1,536 MB | 1.6 h | 795 MB | 02:47:01 |

Watched for 24 to 29 minutes each, since the watch began at 02:22; what was grantable in the hours before is not known. None was followed by a booking of its kind, so none was served as far as the records show. Who or what ended them is not in any record.

Whether the rule would have answered them is NOT shown. It asks what the machine could give after every run of ours has ended (`reachableMegabytes`), and that figure is in no published record; `grantable` is only what was free at the moment. An earlier version of this page said that each would have had an answer after 30 minutes; that went too far. One of the five needed only 1,024 MB.

Weak points: as in the head of `watch-refusals.py`; one night, seven machines, one of them with nearly all long waits.

## Two answers for the main session (03:40)

- **Two measures of fseventsd:** `others` in the guard's `memory.json` is RESIDENT memory (docstring of `HostWardenOtherV1`): m15 5.3 to 5.8 GB, m16 3.9, m11 2.9. `who-fills-the-file-watcher-2026-12-30.md` of worker-readiness gives the FOOTPRINT, which counts what is compressed and swapped out as well: 12.3, 9.5, 14.3. They were also read on different days. The footprint is what the service really costs; the refusals name the smaller number.
- **`stage:catalog` (1,792 MB)** is a stage of the playground of the developers (`🎛️commands/🛠️dev/🎮️playground/🧱️stages/📜️script.ts`), not the preparation of a tool server. The light front does not take it away. Seen waiting on m15 and m03 at 03:35.

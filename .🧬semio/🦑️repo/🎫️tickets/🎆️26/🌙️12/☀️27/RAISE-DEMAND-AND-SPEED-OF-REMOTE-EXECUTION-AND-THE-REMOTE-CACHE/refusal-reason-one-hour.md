# refusal-reason-stage: one hour after the scheduler renewal (27 December)

Live 20:50:50, scheduler with it since 20:53:31. Scripts: `scheduler-table.py`, `refusals-table.py`.

| Scheduler log | 19:54-20:54 | 20:54-21:54 |
|---|---|---|
| refused, all | 50 | 46 |
| memory | 20 | 18 |
| queue-order | 16 | 18 |
| input missing (counted as "?") | 4 | 10 |
| implementation-behind, not-ready, replica-behind, swap-activity | 10 | 0 |

| Fleet runs | 17:00-20:50 | 20:54-21:57 |
|---|---|---|
| free jobs: sent / ran / waited | 13 / 3 / 0 | 0 / 0 / 0 |
| tied jobs: sent / ran / waited | 26 / 1 / 0 | 0 / 0 / 0 |

- No fleet run was sent after the renewal, so whether free jobs now wait instead of being dropped is NOT shown.
- "input missing" is not new: 3 to 35 an hour since 06:00 that day. Whether each of these jobs was sent again with its input was not traced.
- The table script prints "?" for it because that line names no worker.
- Repeat on a day with fleet runs: `python3 -I refusals-table.py <from> <to>`.

## First tied fleet jobs after the landing (22:40 and 22:41)
`doctor` for g1-m18, twice, both refused after acceptance with the reason `behind`, stated with the cut of each origin. The first time m18 was 400 to 18,000 bytes behind on five origins; the second time its checkout report showed no position for six origins ("?"). Both waited only about 8 s on the worker ("8 s left"), although 240 and 600 s had been allowed. The reason is readable now; whether 8 s is right for a machine that is seconds behind is open.

## Two and a half hours each (23:30)
| Scheduler log | 18:24-20:54 | 20:54-23:24 |
|---|---|---|
| refused, all | 164 | 99 |
| memory | 77 | 50 |
| queue-order | 37 | 29 |
| no reason in the line (mostly input missing) | 13 | 17 |
| not-ready, implementation-behind, swap, disk, draining, replica-behind | 37 | 3 |
| lines "worker" (activity, for scale) | 231 | 89 |

Fleet runs after the landing: free 0; tied 2 (my own `doctor` for m18), both refused with `replica-behind`, neither waited in the queue. Fewer refusals go with less activity, so no gain can be read from this.

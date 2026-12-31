# Why g1-m15 still works with the tools of 16:52 (30 December, 23:34)

- **It needs 989 MB for the renewal.** Two calls with the priority "tooling" ask for it; one waits 23 minutes, the other 5 (23:30). The one that waits longer has no living caller any more.
- **How the room is counted** (calculated with the gate's own function `admissionHostV1`): memory available, minus 2,457 MB that always stay free, minus a deduction for swapped memory: half of what is above 4,096 MB of swap, at most 1,228 MB. The light lane is not deducted for a request of this size (read).
- **Swap on m15 since 17:11:** 5,528 to 7,249 MB, median 6,122. So the deduction always applies.

| Minutes from 17:11 to 23:33 (377) in which 989 MB were free | on the average of the minute | at some moment of the minute |
|---|---|---|
| as it is | 5 | 222 |
| if the swap were below 4,096 MB | 256 | 374 |

Not in these figures: bookings that are not used yet, which take away more. So they are an upper limit.

- **The largest single consumer is macOS' file watcher:** `fseventsd` with 12,288 MB by the guard's own look (4,967 in its list of large programs). The sync has 3,028, ChatGPT 2,106.
- **What would let the first renewal through:** less memory in `fseventsd`. The user is not asked to do anything on another machine and we use no `sudo`; whether one of our own programs can bring it about was examined: not shown, see `who-fills-the-file-watcher-2026-12-30.md`.
- **The rule "a renewal keeps the time of its first try"** does not bring m15 up to date: "tooling" already stands before the ordinary line, and what is missing is memory, not the place. It is being built anyway (`a-renewal-keeps-its-first-time-stage`).

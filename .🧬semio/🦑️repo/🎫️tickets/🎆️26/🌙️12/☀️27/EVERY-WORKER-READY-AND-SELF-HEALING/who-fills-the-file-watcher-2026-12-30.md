# Who fills macOS' file watcher (`fseventsd`)? State of 30 December, 23:36

**Short: not our sync, as far as the records show. What does fill it is not known.**

## Measured now (guard's records, footprint)
| Machine | fseventsd | one round of the sync | files waiting |
|---|---|---|---|
| g1-m11 | 14.3 GB | 1 s | 0 |
| g1-m15 | 12.3 GB | 136 s | 833 |
| g1-m16 | 9.5 GB | under 1 s | 0 |
| g1-m10 | not listed | 86 s | 548 |
| g1-m18 | not listed | 113 s | 63 |
| g1-m21 | not listed | 94 s | 737 |

- So a slow sync does not go with a large watcher: two of the three large ones have the fastest rounds, and three slow ones have none. ("Not listed": below the guard's 4 GB for this list.)
- My figure of 4,967 MB for m15 was the smaller one from the list of large programs; the guard's own look at this service says 12,288 MB.
- ChatGPT runs on nearly all workers, with and without a large watcher, so by itself it explains nothing either.

## Read
- The sync takes its events on a system queue of its own (`semio.replica.watcher`); the function that receives them only sorts them into a list (`👁️watcher/🍎️fsevents/🦀️.rs`, unchanged since 14 December, so by its date also in the installed program of 21 December, and in the next one). The length of a round does not hold it up. The list itself has no limit; that costs memory in the sync, not in the watcher.

## Shown earlier by others
- Hub, 22 December: 40 watching git helpers were ended. "This did not shrink fseventsd. It keeps its heap until it restarts."
- Workers, early December: it rises and falls by itself (g1-m07 5,748 to 753 MB).
- g1-m10, 30 December, 18:58 to 19:01: swap fell from 17.6 to 2.0 GB. The sync there has run without a break since 27 December, so it was not the sync. What it was no record says.

## What follows
- "The memory comes back when one of our programs closes its stream" is **not shown**. So there is no `restart-replica` on g1-m15.
- Smallest trial, not on the hub: `restart-ready` once on g1-m16 (large watcher, nothing waiting). It restarts our watching roles, not the sync, and carries its proof over. Ten minutes before and after from the guard's record. If the watcher does not shrink, our roles are not it.
- Not proposed: a restart of the sync on g1-m16. After such a start six Macs no longer sent anything.

## Closed: our roles are not it either (31 December, 00:52)
The trial on g1-m16 was not needed, the landings of the evening did it: its roles (graph, pool, spool, ready) started anew at about 21:47 (twice), 22:03, 22:19, 23:18 (with the whole build agent) and 00:29. The watcher held 9,462 MB at 23:32, 9,466 at 23:40 and 10,240 at 00:48. The same on m15 (roles anew at 23:59 and 00:43; 12,288 to 13,312 MB) and m11 (14,336 before and after 00:30).
- Finding: neither our sync's slow rounds nor our roles explain it, and ending our roles does not bring the memory back. macOS keeps it until the service itself starts anew. No way of ours is known.
- Not excluded: the tool servers of the sessions (7 on m16) and programs of others; and the sync's stream itself, which has not been closed anywhere while the watcher was large.
- For later: one watch per machine instead of several (our roles could follow the sync's list of events); on `fleet-heals-itself-2026-12-30.md`.

# The project graph takes the workers' memory after each landing

Measured on 1 January 2027 between 01:48 and 02:42, from each machine's `memory.json` and `sidecar-code.json`.

| Time | Machine | Graph processes (`project-node`) | Memory | Oldest |
|---|---|---|---|---|
| 01:48 | g1-m07 | 4 | 6.8 GB | 260 s |
| 02:16 | g1-m18 | 5 | 5.5 GB | 527 s |
| 02:40 | g1-m10 | 4 | 6.0 GB | 859 s |
| 02:42 | g1-m06 | 8 | 5.7 GB | 931 s |
| 02:42 | g1-m07 | 4 | 3.3 GB | 201 s |

The graph role started anew on g1-m07, m10 and m18 at 02:23 to 02:24, and on all eight machines looked at between 02:40:49 and 02:41:25.

## Effect

While the graph is worked out, a 16 GB machine grants 0 to 1.6 GB, a piece needs 2.5 to 4. Three pieces taken at 02:28 and 02:29 on g1-m07, m10 and m22 began at 02:38.

## Inferred, not measured

- The role starts anew on all machines within a minute, so a change of its own code on live is the likely trigger.

## Open

Who owns the role, which landing triggered it, whether the result can be shared, and whether the graph could book its memory, so that it waits like any other work.

## Correction, read at 03:15

The graph IS shared already. `pool.json` of each machine shows one common wave (`0c4e167b…`, 6,099 owners). Each owner is claimed by one machine and published for all.

| Machine | Published in this wave | Per minute | Failed |
|---|---|---|---|
| g1-m06 | 493 | 4.4 | 0 |
| g1-m18 | 473 | 6.6 | 0 |
| g1-m07 | 463 | 2.8 | 0 |
| g1-m17 | 410 | 4.0 | 99 |
| g1-m14 | 358 | 5.0 | 0 |
| g1-server | 145 | 2.2 | 0 |
| g1-m22 | 114 | 0.6 | 207 |
| g1-m10 | 74 | 0.2 | 0 |
| g1-m03 | 2 | 0.4 | 0 |
| **sum** | **2,532** | **26.2** | |

g1-m11 is left out of the sum: its counters run since 22:38, over earlier waves as well (1,431 published, 1,279 failed; 1.4 per minute now).

- So at least 2,532 of 6,099 are done, and at about 27 a minute the rest takes some 2 hours at most. Inferred; the last ones may be the slowest.
- The hub does 2.2 of 27.6 a minute, 8 percent, with three processes at one core each.
- The failures on g1-m11, m17 and m22 have one text: `build.graph.native-dependency-has-no-build-project-owner`. All three hold unsent work, so they may compute from another source than the wave. Not checked.

## Published twice, 04:10

Counted by `rce-watch/wave-watch.py` (looks in `rce-logs/20261231/wave.jsonl`) from `pool-published-0c4e167b3e6b-*.txt` of all machines: 6,499 lines, 4,508 distinct owners. Share of new names per window: 48 % at 03:30, 44 % at 03:40, 42 % at 03:50, 17 % in the last two minutes before 04:10. The machines publish 23 to 36 a minute throughout. Open: whether the owners' content changed, or two machines did the same work.

## Correction, 07:45
A name in `pool-published-*.txt` means that a pool computed the project OR accepted its stored record (read in the child's code by lean-builds). So every pace on this page that comes from counting names says how fast more projects became there, not how much was computed, and repeated lines are no repeated work. What was computed is `published` in each `pool.json`, what was accepted is `stored`; both begin at 0 with each start of a pool. `wave-watch.py` counts that way since 07:38.

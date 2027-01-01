# What a carried job costs the hub

1 January 2027, 03:11 to 03:13, two carried jobs running on g1-m10 and g1-m22. Hub: 10 cores, load 51. Tool: `hub-cost.py <seconds>` (two looks at the process table, CPU time of the difference; processes that live only between the looks are missing).

## While they run, 75 seconds

| What | Cores |
|---|---|
| clients of the carried jobs | 0.03 |
| my watchers and distributors | 0.02 |
| shared store | 0.04 |
| **both jobs together, at most** | **0.09 of 6.2 in use** |

`nfsd`, by which the machines read from the hub, took 0.43 core in one look at 03:13. It serves all machines; the part of the two jobs is not known.

## When they begin: sending the source

- 21 sends from 01:00 to 03:13, 659 seconds in all, median 20, longest 141 (new folders of `play`), 95 and 43. That is 8 percent of the time.
- Each send of a whole source looks at about 92,000 files. CPU and disk of one send: not measured.

## Where the hub's load comes from, same window

- 1.8 cores: the project graph, three `project-node` processes, the oldest since 02:54.
- 0.6 core: one `show projects` since 01:23, 26 minutes of CPU time.
- 0.5 core each: the replica; Spotlight with file events.
- About 30,000 disk operations a second at 200 to 390 MB/s. With only 6 of 10 cores in use, a load of 51 may come mostly from waiting for the disk. Inferred.

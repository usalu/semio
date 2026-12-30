# Owner memo performance seam

Compared the indexed pre-fix source (SHA-256 0e5604461115b9274b2b6d084d9c49cc8f535d8be7f750022348dde10bb268b7) with live source (fbc2def552ccd589a12be11aa7af3474d1bb7273b394080e021d3ca5ef8d80ae), using the existing TypeScript function extraction seam, real packed row store and owner facts pages. Each owner had 70,000 file observations. The same test inputs exercised held, trusted and stale-with-identical-checkpoint paths; the expected result and number of hold calls matched in both implementations.

| Branch | Old row getter reads | Live row getter reads | Distinct arrays, old / live |
| --- | ---: | ---: | ---: |
| Held memo | 3 | 1 | 1 / 1 |
| Trusted memo | 2 | 1 | 1 / 1 |
| Stale, identical checkpoint | 2 | 1 | 1 / 1 |

Both runs, 20261227T084307224Z-60816-i178vm and 20261227T084332170Z-63447-lypx8w, produced the same counts and outcomes. Under these no-forced-GC conditions, the real packed list weakly retained its materialized array, so repeated getter reads did **not** create more physical arrays in this measurement. This establishes fewer reads, not a measured reduction in array materializations.

Elapsed times varied across branches and runs from 28 to 59 ms; heap deltas were dominated by garbage collection and RSS by sequential allocation. These are not controlled comparative timings or allocation measurements and do not establish a speedup. The fixture did not run a graph build, change production code, or operate on a shared host. Reproduce with the ticket input 🧪️owner-memo-performance.ts; its historical source comes from the current Git index and may change if the index changes.

# TG8 result: the snapshot seed, bounded in memory

Stage: /Users/ueli/semio-wave-sp/1206/TG8 (after TG6 and GVF1c; 12 files). GVF1c restaged in place on TG6's gates tree (merge clean, same id, queue line now `FX18,FX18h,TG6`, precheck GVF1c OK).

## What went wrong before
The first seed emitted a widened program (every script of the checkout) and the compiler runs under bun, which ignores the node heap flag: 27 GB resident under a 4096 MB grant. Killed by the coordinator.

## Is a whole-program emit needed? No
Measured (RSS of the compiler tree, sampled every 2 s, hard kill at 7-9 GB):
| program | files | peak | wall |
|---|---|---|---|
| 3 roots of TC1o, closure | 3111 | 3499 MB | 88 s |
| 31 roots of TC1o, closure | 4986 | 4136 MB | 143 s |
| the whole library project | not finished | over 7216 MB at 79 s, killed | |
Forecast: 2500 MB + 350 KB per file (policy, schema file). Only the closures of the roots the gate checks are emitted.

## The four requirements
1. Real reservation: the run holds a host grant of the forecast (4551 MB for the 6000 expected files, never above 12000) taken from the capacity broker before it emits; the host admits it or the run waits at most 120 s and ends (no run, lock freed, notice "no headroom").
2. Fleet first: a `fleet` port decides placement before anything starts (fleet gives no local run). The land gate already tries the fleet for the whole type check first, so a local run happens only after the fleet could not take it; the port is not wired to a remote seed job (the remote path ships changeset gates, no arbitrary commands): follow-up.
3. Observed memory: the compiler tree is sampled every 2 s; above grant plus 25 percent the process is killed and the run ends with an `[aborted]` error and harvests nothing. Test with a child that really allocates 600 MB against a 100 MB grant.
4. Store: all proofs used `🗑️generated/TG8/store`, nothing in /tmp (the tmp caches are deleted).
Seeding is chunked (at most 40 roots per emit) and runs at process priority 19, one run at a time (lock file, stale after 2 h). Where `ps` is missing no run is started.

## Also fixed (found while measuring)
Roots importing JSON the snapshot does not know made the shadow check miss: the shadow tree now links assets a root or changed source names (vectors, Python oracle, real-tsc test).

## Measured on TC1o (real gate, load 45-65, store in 🗑️generated)
- first landing, snapshot absent: the full check judges, the background run (3 GB, finished unharmed) builds the snapshot from that landing's roots; this landing: 234 s (own files), no emit on its path.
- next landing with other roots needing modules the seed lacked: shadow miss, emit extends: 387 s once.
- next: 26.6 s, 3907 files read from 2662 declarations and 155 sources, the verdict equals the full check (49 errors, 3 declaration drifts).
Tests: seed 7 pass, declarations 4 pass, GVF1c's own land tests unchanged (the 2 baseline-typecheck tests and the help catalogue test fail with GVF1c alone too, they wait for FX18/TG1b).

## Follow-ups
Seed from the roots of past landings too (a roots log in the store) so that a landing with new roots does not pay the extension; remote seed job; wire the seed to RL1/LT1's green live so the snapshot holds no degraded declarations.

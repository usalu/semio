# 📈️ Proctor load report: 100 concurrent learners (2026-12-18)

## Setup

- Binary: release build of `proctor` (`-j 4`, private target `.cache/b/r/m/u/l/load/t`), port 8795, production mode (`PROCTOR_MODE=production`, trusted forwarding `proxy`, default limits, default 100000 learner cap), fresh data directory per run under `🗑️generated/load/data-<label>`. Allowed origin is the capacity gate's `https://quizzes.capacity.test` (same code path as the production origin).
- Driver (`load/driver.ts`, run by `load/run.sh`, Node 24, no new dependencies): the real `ProctorClient` and presence wire, the capacity gate's hall learner (`🧪️tests/🏋️capacity`: enrol, course/learner/leaderboard reads, leaderboard poll every 10 s, two quizzes at two challenges with 2 to 4 answer revisions per task, submit, results reads, three presence rooms with cursors at 30 % of 100 ms, 16-scope watch at 250 ms, one Wi-Fi drop of all ~270 sockets mid lecture) plus three phases of its own:
  - `burst`: 100 learners sign up, start, answer and submit at the same instant, then 400 results reads at once; run from 4 processes synchronised by wall clock so the generator is not the bottleneck (one process measured its own queueing: reads 400 to 650 ms, 4 processes: 55 to 105 ms).
  - `presence`: 100 roster sockets push a state at the client cadence (5 % carry a 95 kB leaderboard), two reconnect storms of all sockets with zero jitter, an observer socket times convergence.
  - sampling every 500 ms: RSS, CPU, SQLite and WAL size.
- Weak hardware: `run.sh ... weak` = `TOKIO_WORKER_THREADS=1` + `taskpolicy -b` (efficiency cores, background I/O). Slow disk: `load/slowfsync.c` interposes `fsync` with +20 ms (a cheap VM disk), 1 tokio thread.
- Pace: `--scale 1` is a real lecture (5.5 min, 100 learners); `--scale 0.2` plays it 5 times faster, `0.05` 20 times faster. The host was shared (load average 5 to 8), so tails of the fast runs carry noise.

## Numbers before any change (0 errors in every run)

| Scenario | reads p50/p95/p99 ms | commands p50/p95/p99 ms | proctor CPU | peak RSS |
|---|---|---|---|---|
| Real lecture, full machine | 2.4/7.8/16.7 (leaderboard), run 2.8/8.8/14.7 | 2.2/7.3/16.3 (answer), submit 2.2/6.5/8.7 | 0.06 core | 103 MiB |
| Real lecture, 20 ms fsync + 1 thread | 1.9/31.9/73 (leaderboard), run 2.5/51.7/80 | answer 28.6/59/107, submit 28.6/58/113, sign-up 51/87/222 | 0.04 core | 119 MiB |
| 5x pace, weak (E-cores, 1 thread) | leaderboard 2.5/7.8/14 | answer 2.2/7.8/18 | 0.16 core | 102 MiB |
| 5x pace, 20 ms fsync + 1 thread | leaderboard 33/140/206, run 50/159/198 | answer 48/120/166, submit 50/106/140 | 0.1 core | 109 MiB |
| 20x pace, weak | leaderboard 8.8/163/1276 | answer 8.5/189/527 | 0.43 core | 111 MiB |
| Burst of 100 at once, full machine (4 processes) | course 49/75/79, run 19/28/30, 400 results reads 55 to 68/89 to 94/99 to 103 | sign-up 63/74/84, start 16/22/25, answer 16/26/28, submit 31/35/36 | | 42 MiB |
| Burst of 100 at once, 20 ms fsync | course 61/179/184, results reads 91/127/139 | sign-up 83/194/194, answer 77/153/156, submit 121/167/168 | | 52 MiB |
| Presence, 100 roster sockets, state pushes, 2 storms | all sockets joined in 124 to 127 ms, observer sees all 100 in 102 to 109 ms, storm 1 and 2 converged in 20 to 42 ms, everyone gone 50 to 308 ms after leaving; presence to the observer 160 to 410 kB/s | | 0.07 core | 115 MiB |

Further findings:

- The targets (reads p95 < 150 ms, submissions p95 < 300 ms, 0 errors, presence converged in < 10 s) hold at 100 learners in real time on a full machine, on one slow core, and with a 20 ms disk flush. Headroom on weak hardware is about 5x pace; the knee is near 10 to 20x pace, where reads queue behind folds and presence fan-out on one thread.
- Memory is bounded: RSS returns to 31 to 60 MiB after each phase (128 then 38 MiB after lecture 1 and 2 of the 4-lecture endurance run, which a stray `pkill` of mine cut short; repeat before release). SQLite grows 22 MB for 100 learners x about 3 runs (about 75 kB a run, WAL at most 7.6 MB). A restart on that 22 MB file is serving after 0.22 s.
- `proctor` serves reads fast: `ab -c 100` of the leaderboard 27k to 44k requests/s, the 101 kB course view 10.8k/s (1.3k/s on the weak configuration, p95 104 ms).
- Reads wait for one disk flush: every query first folds the commits since the last fold, and the fold needs the one SQLite connection a flushing commit holds. This is why p95 reads equal one fsync (32 to 52 ms at 20 ms). Not a defect at real class sizes; it grows with fsync time (about 2 x fsync + 5 ms).

## Changes

| Change | File | Test |
|---|---|---|
| Read-only connection pool for a served database (4 idle WAL readers): projection, log, receipt, snapshot, outbox, lease, blob and session reads no longer wait for the writer's mutex, hence not for a commit's flush; in-memory and read-only handles keep one connection | `🎓️teaching/🛂️proctor/🔨️modules/🗄️storage/🦀️.rs` (`Readers`, `Database::read`) | `🗄️storage/🧪️tests/🔬️unit/🦀️.rs`: `reads_of_a_served_file_do_not_wait_for_a_commit_holding_the_writer`, `many_reads_at_once_open_a_bounded_number_of_idle_connections` |
| Caddy keeps 128 idle upstream connections (default 32) so a class reading at once does not open and close one per request | `🚀️deploy/Caddyfile` (`keepalive_idle_conns_per_host 128`) | `🧪️tests/🧪️deploy/🧩️compose-caddy-and-workflow/🟦️.ts` |
| Caddy's Go collector limited to 200 MiB inside its 256M cgroup | `🚀️deploy/compose.yaml` (`GOMEMLIMIT`) | same test |

## Open: NOT verified

- **The reader pool is written but was not compiled or run.** After the first release build the repository's cargo gate stopped admitting any compile (`InvalidObservation("host sample shape")`, then a panic `uncovered pressure` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/policy.rs`, for `repo tools exec cargo`, `repo cargo` and `repo test-rust` alike, for 40 minutes), a peer's infrastructure. Run `repo test-rust teaching-proctor-base::storage::tests` and the capacity gate before relying on it; if it does not compile, revert only the `Readers`/`read` edits. No after numbers exist for it. Expectation: reads that need no fold (and the projection get after a fold) stop waiting for the flush; reads that need a fold still wait, because a fold writes through the same writer.
- Not done: the structural fix for the remaining wait (projections in a file of their own, so a fold never queues behind a flush), the 4-lecture endurance repeat, 300 learners, deploy tests run.

## Files

`load/driver.ts`, `load/run.sh`, `load/bodies.ts`, `load/slowfsync.c` (kept); outputs in `🗑️generated/load/` (`before-*.txt/json`).

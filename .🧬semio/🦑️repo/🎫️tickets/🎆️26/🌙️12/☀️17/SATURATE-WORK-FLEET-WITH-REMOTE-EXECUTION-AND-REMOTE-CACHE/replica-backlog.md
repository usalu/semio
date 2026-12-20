# Replica backlog: why workers sit on 35 000 to 50 000 queued paths, and the fix (2026-12-20)

## 1. Measurement (attestations in the store, `status` verb of the mesh, script `replica-queue-watch.py`)

- 15 of 19 live workers carry a `queue.checkout` of 27 000 to 50 000 paths (sum over live origins 600 000 at 09:20, 438 000 at 10:50 without a fix). g1-server has 1. The queue never falls: net drain measured over 80 s on m03/m11/m18 was 175 to 320 paths, i.e. 2 to 4 paths/s, while dozens of agents add as much.
- Apply latency p50 attested by the workers: 100 to 410 s.
- Not a stopped daemon: `turns` count climbs, `activity: idle`. The beat (`status` verb, `facts.beat`) shows **every sampled worker in step `apply` with a turn lag of 5 s to 450 s** (m22 451 s, m06 320 s in its very first turn, m18 199 s, m11 146 s). One turn is minutes long although the follow slice is 4 s (20 s draining).
- Not a poison event at the queue head: stuck paths (blob missing, no room, copying) are passed over by the apply loop and `unappliable.count` is 0. g1-m04 (the earlier "blocked/refused/set-apply" counters) is a TS-fallback replica with queue 0; those counters are notices, not a stall. Not sweep-drift, not CPU: worker load is 2 to 9.
- Store journal: 430 000 retained events, **121 000 of them members of 4 356 marked change sets (28 members on average)**.

## 2. Root cause

`gate_sets` (`🛬️engine-follow/🧳️sets/🦀️.rs`), the all-or-none gate of change sets, ran at the start of every apply and
1. judged **every** open set of the 65 536-path plan (per member: blob `exists()` on the NFS store, a SHA-256 of the local file, ownership checks) with no time bound,
2. did that even for sets older than the 900 s horizon, whose verdict is `Release` whatever the members say,
3. committed **at most one set per bounded turn** (the other sets were judged again next turn and held).

With N open sets a turn costs N x members disk hashes and lands one set: a backlog is quadratic. 430+ sets x 28 members is 12 000 hashes per turn on files such as multi-MB `Cargo.lock`, 100 to 450 s per turn, one set landed. The ordinary apply (which has staging, bounded slices, 400+ events/s in `⏱️throughput.rs`) only ran for paths outside sets and after the gate.

## 3. Fix (Rust engine, schema-first fixture, independent oracle)

- `gate_sets`: a set older than `SET_HORIZON_SECONDS` is dropped before any disk look; a bounded turn spends at most half of its slice in the gate and commits as many sets as fit; sets not reached keep their members out of the ordinary apply for that turn without I/O; `Sets::cursor` (new, `🧳️engine-sets`) makes the next turn continue behind the last judged set, so a waiting set cannot starve the rest.
- `follow_within` (`🔄️engine-refresh/🛬️follow`): the pre-apply steps (refresh/journal read, resolutions, releases, reassertions, gate-settle fold) and the blob tend no longer abort the turn with `?`; a failing step is set aside as an open fault `step-failed` (path `turn:<step>`, resolved when the step succeeds again) and the queue is applied anyway. Kill and cancel still end the turn. So one bad release row or journal can no longer stop all progress.
- Fixture `⚙️engine/🧪️tests/🧫️fixtures/⏱️set-backlog.json` (240 sets x 10 members, fresh and aged variants), oracle `⏱️set-backlog.py` (stdlib, tree digest `5d683fc6...`, checked with `python3 -I`), Rust test `⏱️set-backlog.rs` (registered as `[[test]] set-backlog`).

## 4. Verification

- `repo cargo ... test -p semio-framework-replica-engine -p ...-engine-sets -p ...-engine-follow -p ...-engine-refresh --tests`: scenarios 192 pass / 11 ignored, throughput pass (168 s), set-backlog pass, sets crate 6 pass.
- set-backlog on this overloaded host: fresh 19 turns (longest 1.2 s) for 240 sets, aged 2 turns. Pre-fix the fresh case needs one turn per set (240 > `maxTurns` 60) by construction; I did not rebuild the old code to run it.
- Promotion `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools`: exit 0.
- The TS twin (`🧳️change-sets/🚦️gate/🟦️.ts`) has the same shape (`deferred: one`) and was not changed (only m04 runs TS).

## 5. Rollout state and what is not done

- Native install (`install-backlog.sh`) joined the single-flight `repo run repo-mcp:install` of another agent (started 10:12, after the edits). The host has 12 of 13 GB swap in use and fseventsd at 3 GB; the capacity ledger estimated 5 000 s for the queue behind it. Workers adopt through the canary path (g1-server first, followers after 1 min healthy) once a binary for the tree digest is published. At the time of writing nothing new is published, so **queues were not yet verified to fall**; baseline numbers above are the reference (`python3 -I replica-queue-watch.py`).
- No rebaseline was done: a rebaseline would not skip the set gate and the new daemon drains by itself. Offline machines (m01, m05, m15, m20 stale attestations 2 to 6 h; m19 not in roster; m09 never enrolled) cannot be healed remotely.
- Host memory exhaustion of the coordinator (swap full, capacity wait times of 20+ minutes, NFS service for all workers) is a second, separate throttle on every worker's blob reads.

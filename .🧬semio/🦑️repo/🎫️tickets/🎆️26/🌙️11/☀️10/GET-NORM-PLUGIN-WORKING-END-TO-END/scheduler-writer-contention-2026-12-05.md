# Scheduler Writer Lock Contention (2026-12-05)

## Symptom

Many concurrent `repo` commands print "Queued in the scheduler writer queue, position N; last recorded holder pid X (heartbeat), record age 0s" although `repo capacity status` shows spare memory and only ~2 waiting grants. The holder operation is `heartbeat`, not `submit`/`complete`.

## Measured on the live host (16 GiB, load ~21, 19 live tickets)

- Live store: `~/Library/Caches/semio/scheduler`: 12 queue entries, one new holder about every 100 ms (about 10 exclusive transactions per second, the lock was saturated), 2.3 million lifetime events, `log.ndjson` 474 rows, `state.json` 89 KB.
- One `heartbeat` transaction on a copy of the live state, no contention: median **108 ms** (max 499 ms on the first call). A lock-free snapshot read of the same state: 2.5 ms. `vm_stat`/host sampling is already cached (about 1.4 ms per transaction); the rest was process spawns.
- A `ps` shim in front of `PATH` counted **19 `ps -o lstart=` spawns per transaction** (one per live ticket owner), all inside the exclusive lock.

## Root cause (three compounding defects)

1. **Every poll is a writer transaction.** `runScheduledV1` polls every `pollMs` (500 ms) with the `heartbeat` operation for every queued, watching and running ticket. The body writes an event only every `heartbeatTimeoutMs / heartbeatJournalDivisor` (22.5 s), so about 45 of 46 polls take the exclusive kernel lock, join the file queue, load the journal, run two ticks and write the holder record, only to write nothing. With P waiting processes the demand is 2P transactions per second against a capacity of about 10 per second, so the queue is permanently saturated and unrelated `submit`/`complete` calls (for example a new `test-file` admission) wait behind the pollers. First come first served makes this serialization, not a memory problem.
2. **The owner-liveness cache never hit.** `createFileSchedulerStoreV1.host()` built a new `schedulerOwnerStateV1(directory)` (with a new `ownerStarts` map) on every call, so the 2 s start-token cache was thrown away each transaction. Each tick spawned one `ps` per live ticket owner under the lock (19 spawns, about 100 ms, up to 500 ms on a loaded host). This is what made one hold last 100+ ms.
3. **The wait loop itself scaled quadratically.** Each waiter re-read and re-parsed every queue file on every 10 to 250 ms iteration and verified every queued pid with a start-token probe (a `ps` spawn per other waiter per process every 2 s). Waiters also only sampled host memory once they were first in line, leaving the lock idle between hand-offs.

The Rust writer (`🔒️writer/🦀️.rs`, used by `repo scheduler cancel|prioritize` only) has the same per-transaction `ps` per owner; it is rare and untouched (see follow-ups).

## Fix (protocol and files unchanged on disk; Windows/Linux/macOS)

All in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/`:

- `💾️store/🟦️.ts`
  - One owner resolver per store (`ownerOf`), with start tokens re-verified only every `heartbeatTimeoutMs / heartbeatJournalDivisor` (22.5 s); a dead owner is still found on every call by the cheap `kill(pid, 0)` existence check. `schedulerOwnerStateV1` gained an optional `probeTtlMs` argument.
  - Owners of all live tickets are warmed outside the lock right after the host sample, so the locked tick finds the cache hot.
  - `transact(body, afterCommit, operation, {optimistic})`: an optimistic transaction evaluates tick + body on a consistent lock-free read (`load("reader")`: snapshot, log, snapshot re-check; torn tails ignored). When it would record no event it answers from that snapshot without ever taking the lock, which is linearizable at the read point. Anything due (admission, loss, expiry, a heartbeat that is due, progress) falls through to the unchanged exclusive path, which re-evaluates on the state under the lock, so no grant is lost or doubled. The evaluation is shared (`evaluate`), so both paths decide identically.
  - Waiters sample the host while second in line as well (the sample is ready when they become first), and `onMeasure` reports `{operation, path: lock-free|locked, waitedMs, heldMs}` for tests and tooling.
- `🎟️ticket/🟦️.ts`: the poll (`look`) is a pure function of the state and runs optimistic; the "progress sent" mark moved to `afterCommit`, so a discarded optimistic evaluation can never swallow a progress event.
- `🚦️queue/🟦️.ts`: queue records are immutable, so they are read once per name (cache pruned to the names present); only the first living waiter is verified against its process start, the others by existence; `lockQueuedPidsV1` needs no start probes.

Crash safety is unchanged: writers still append with fsync under the kernel lock, readers only read; a crash leaves the same torn-tail/holder-record states handled as before. No lease files or journals were added, so there is nothing to migrate or compact.

## Tests

- New language-agnostic scenario `🧪️tests/🚇️writer-contention/🔣️.json` (schema in `🧬️schema/🔣️.json`), driven by `🟦️.test.ts` with `👷️client.ts`: 16 real client processes, 4 slots. Checks that every ticket runs exactly once, never more than `maxConcurrent` at once (peak overlap judged by SQLite as the independent oracle over the journaled intervals), writer hold p95 and max bounded, at least half of the heartbeat polls lock-free, and at most four locked heartbeats per client. It fails on the old code (no lock-free polls).
- Existing scheduler suites via `repo test-file` (18 files): 16 pass, including soak, single-flight, lock-queue, lock-contention, submission, silent-alive, pause, completion, learn, shared-priority, native-status, interactive-service and the new contention scenario. Two files fail for reasons that exist without this change: `💓️heartbeat` "foreign lock holder" (see below) and 4 tests of `⏸️pause/handover.test.ts` that `mkdtemp` inside a hard-coded, no longer existing `☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated` ticket folder (ENOENT in the snapshot). Note: `bun test <path>` run from the repo root scans the whole tree and takes 15 to 20 s per file; run it from the scheduler directory or use `repo test-file`.

## Queue wait before and after (same machine, load ~20, real processes, fake 100 GB host budget)

| scenario (clients / slots / pollMs / workMs) | metric | before | after |
| --- | --- | --- | --- |
| 1 transaction on a copy of live state | hold | 108 ms median (19 `ps` spawns) | 4.0 ms (0 spawns once warm) |
| 16 / 4 / 50 / 400 | wall time | 5972 ms | 2378 ms |
| | exclusive transactions | 140 | 32 |
| | heartbeat polls locked | 108 of 108 | 0 of 323 |
| | hold p50 / p95 / max | 26.5 / 92.5 / 248.5 ms | 1.4 / 3.9 / 11.8 ms |
| | lock wait p50 / p95 | 410 / 1721 ms | 222 / 846 ms |
| 16 / 4 / 500 / 400 | wall time | 4916 ms | 2490 ms |
| | hold p50 / p95 / max | 42.0 / 89.9 / 187.3 ms | 1.4 / 8.5 / 9.5 ms |
| | lock wait p50 / p95 | 403 / 1369 ms | 84 / 509 ms |
| 32 / 4 / 500 / 1000 | wall time | 34853 ms | 11006 ms |
| | exclusive transactions | 352 | 64 |
| | heartbeat polls locked | 288 of 288 | 0 of 344 |
| | hold p50 / p95 / max | 62.9 / 233.9 / 646.1 ms | 2.7 / 14.8 / 33.5 ms |
| | lock wait p50 / p95 / max | 1942 / 4453 / 5764 ms | 224 / 1643 / 1916 ms |

(The 32-client ideal is 8 waves of 1 s plus start-up; the remaining wait is the simultaneous submit stampede and process start-up on a loaded host.) "Before" is `HEAD` of the scheduler directory plus the identical `onMeasure` instrumentation, run from a scratch copy; scripts: `scheduler-writer-measure.ts`, `scheduler-writer-spawns.ts`, `scheduler-writer-bench.mjs` in this folder.

## Pre-existing failures, now fixed

- **`⏸️pause/handover.test.ts` and other tests wrote into hard-coded ticket folders** (`☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated`, `GIS-PLUGIN-END-TO-END`, `DRAW-PLUGIN-END-TO-END`, `GET-CAD-WORKING-END-TO-END`, `PROCEDURAL-3D-END-TO-END`), which vanish from snapshots and replicas (ENOENT). They now use `os.tmpdir()` with the per-test `mkdtemp` they already had (cleaned in their `finally`): `⏸️pause/handover.test.ts` (4), `⏸️pause/🪪️identity.test.ts`, `💓️heartbeat/🟦️.test.ts` (3), `🎫️submission/🟦️.test.ts` (2), `🌡️host-capacity/🧪️tests/🛑️cancellation/🗓️scheduler.test.ts` and `👶️scheduler.test.ts`, `🛑️cargo-scheduler/🟦️.test.ts`, `⏳️unit-waits/🧪️tests/🟦️.test.ts`. No production code assumed these paths (grep of the scheduler and host-capacity sources: only documentation `@see` links remain).
- **`💓️heartbeat` "foreign lock holder"**: the test was wrong, not the 1 s threshold. The schema's `lockProgressMs` (1000) is the grace before a wait is reported (so a short wait is silent by design), and after the lock-free polls only a locked operation can wait. The store gained an injectable `clock` port (lock wait: progress grace, silence bound, holder record); the test now holds the foreign lock while the runner completes, advances the injected clock from the injected `sleep` by a quarter of `lockProgressMs` per call, releases the lock from `onWait`, and asserts exactly one `lockWaitingNoHolder` report, without sleeping.
- Also seen: `selfStart` in the ticket client is module-cached, so test files that expect "could not verify runner process identity" must run in their own process (as `repo test-file` does); not changed.

### Other hard-coded ticket paths

About 165 test/source files mention `🎫️tickets/🎆️26/...`; most only read fixtures or cite documentation. Writers of hard-coded ticket output folders that remain outside the scheduler and host-capacity areas (not changed here, same one-line fix): `🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/🟦️.test.ts` (6), `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/*` (9), `🎛️commands/🛠️dev/🌱️birth/🧪️tests/📸️cut.test.ts` (4), `🏗️build/🎚️mode/🦀️profile/...📐️context/🧪️tests/🟦️.ts` (2), `🧪️test/🧪️tests/🔌️adapter-invocation`, `🌐️remote-execution/🛰️sidecar/🤝️ready-drain`, `🎛️commands/🛠️dev/📸️cut/🪟️overlay` and `🎮️playground/📸️vite-cut`, `⚡️caching/🧹️pruning/...` (2), `🛍️products/💻️os/...🧩️driver-stages/📸️plan`, `🏃️process/🧭️routing/.../📤️settlement`.

### Final suite run

`repo test-file` on 22 files (all scheduler suites, the new contention test and the 4 host-capacity scheduler tests above): **22 passed, 0 failed**.

## Follow-ups

- The Rust writer (`repo scheduler cancel|prioritize`) still spawns one `ps` per ticket owner under the lock per transaction; reuse a probe cache and warm owners before taking the lock when it matters.
- A queue head that is polled only at 10 ms granularity plus a handoff of about 25 ms remains the floor per exclusive transaction under load; admission of many tickets at once still serializes the submit stampede.

## Second finding: the graph-plan "6062 MB reserved" (coordinator request)

Not a regression and not withheld memory: the shrink works, the status line prints the reservation, not the charge.

- Live grant `UBnQ2Z01ITM32J3f2yBkvg` (graph-plan, reserved 6062, holds 1928, peak 3639, 100 observations, resumed 1004 s ago, no `rebuildBookedAtMs`): `chargedHostMegabytesV1` = `elasticHostMegabytesV1` = **3385 MB** (max(held, 80 % of peak) + 15 % slack, fully converged; `settled` is deliberately 6062 for a plan, the minimum picks the elastic charge). The Rust ledger (`📏️decision/💳️charge/🦀️.rs`) uses the identical formula.
- `repo capacity status --json`: total `unrealizedMegabytes` of all grants = 1020 MB, `headroomMegabytes` = -6794, `binding: budget`, `unmanagedMegabytes` = 13284 (Claude 4 GB over 124 processes, fleet, bun services, swap/compression). So the plan holds about 1.4 GB of unrealized charge at most; what blocks admission is foreign (unmanaged) memory against the budget, not the plan.
- The grant line `{reserved} MB reserved, {observed} MB observed` therefore reads as 4 GB withheld when about 1.4 GB is. Test added: `🌡️host-capacity/🧪️tests/🎚️elastic-reservation/🟦️.ts` pins this live snapshot (charge 3385, and the full 6062 while a resumed plan warms up again).
- Not changed: showing the charge on the grant line needs a message and renderer change in the host-capacity schema, which also invalidates the embedded schema of the installed `repo` binary (its Rust fast path checks the authored schema bytes); follow-up if wanted: `{charged}` in `grant`.
- A resumed plan (e.g. by the warden after a suspend: `resumedAtMs` 2026-12-05 00:09:55) is charged its whole reservation for `warmupMilliseconds` (60 s) and converges over another 60 s; this is intended.

## Follow-up: live store at 01:31 (2026-12-05), still queued at position 2

Sampled `holder.json` every 30 ms for 60 s on the live store: **524 exclusive holds per minute (8.7 per second)**, queue length avg 1.2, max 6. Every hold has operation `heartbeat`; 99 % come from six long-lived processes that poll about 86 times per minute each (the pre-fix cadence: every poll takes the lock). Only 5 other holds (1 to 2 per client) came from short-lived post-fix clients (submit/complete).

| pid | command | started | code it runs |
| --- | --- | --- | --- |
| 72581 | `repo capacity run --memory=2048` (door, parent launchd) | Dec 4 23:56 | pre-fix (before 00:11) |
| 24242 | `repo cargo --store=shared ...` | Dec 4 23:55 | snapshot `~/.l/3f08/s/repo-4`, store without `optimistic` (snapshot dated Dec 4 21:44) |
| 38130 | `repo run-many --projects=@semio-tech/nor...` | Dec 4 23:59 | pre-fix |
| 48078 | `repo cargo --store=shared ...` | Dec 5 00:15 | snapshot `repo-3`, code of Dec 4 21:44, pre-fix |
| 56019 | `repo cargo --store=shared ...` | Dec 5 00:15 | snapshot `repo-5`, code of Dec 4 21:44, pre-fix |
| 4954 | `repo capacity run --memory=768` (preview interactive-service, parent launchd, 4 h 21 min) | Dec 4 21:10 | pre-fix; not touched, owned by another agent |

Notes:
- The two `repo cargo` clients started at 00:15, after the fix, but ran from frozen snapshots (`repo-3`, `repo-4`, `repo-5`, all dated 21:44 with no `optimistic`). Snapshots `repo` (01:00) and `repo-7` (00:45) contain the fix; `repo cargo` 35237 (01:00, `repo`) made only 2 holds in the minute. New cargo runs must not reuse the stale lanes `repo-3/4/5`.
- With the pre-fix hold of about 60 to 110 ms (19 `ps` spawns per tick; measured 108 ms on the live state) 8.7 holds per second means the lock is busy 50 to 90 % of the time, which is the position-2 wait. Restarting these six processes (preview 4954 by its owner) removes about 520 of the 524 holds per minute; no code change can help them because their process image is old.
- Fixed path check: `runScheduledV1` is the only polling caller of `transact` (`grep` of all non-test sources: `⌨️command` cancel/prioritize and `🧭️invocation/🗓️schedule` use it once). On a copy of the live state 10 consecutive optimistic polls were all `lock-free` (3.4 ms median after the 128 ms warm-up). Queue waiters themselves only call a non-blocking `tryLock` while first in line (no holder record, no journal read); the `door.capacity` phase goes through `runScheduledV1`, so with the new code it is lock-free as well.
- Mitigation for old clients without restart is not possible in the store: their polls must take the lock; the only server-side lever would be making every locked transaction cheap, which this change already does for the lock path (owner cache, warm-up, queue cache) for any process that loads the new store code.

### Follow-up: remaining hard-coded ticket writers moved to the OS temp folder (2026-12-05)

Same fix as the scheduler tests: `os.tmpdir()` (or `std::env::temp_dir()`) plus a per-test `mkdtemp` with cleanup in `finally` or `afterAll`; `@see` links untouched; no production code assumed these paths. A repo-wide scan of test files in `🧰️framework`, `✏️s` and `🌎️hub` (ticket path combined with mkdir, mkdtemp or write calls) found the report's list plus these not listed: `🧊️wgpu/🖍️draw` census writer, `🧹️retirement/🗃️unready` cuts, `🧹️pruning` measurement and metadata, cargo-context (2), router/locale/fixture law ownership, `⚙️root-script-compiler`, `🔗️markdown-inline-references`, `📜️historical-document-evidence`, the hub `💬️agent-reply` screenshot and the `⏱️latency-bench` Rust report.

Files changed (29 TypeScript test files plus one Rust test helper):

- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts`
- `🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📤️settlement/🟦️.ts`
- `🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🧪️tests/🟦️.ts`
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧪️tests/🟦️.ts`
- `🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts`
- `📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/📦️chunks/🧪️tests/🟦️.ts`
- `📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🗃️unready/🧪️tests/🧹️cuts.ts`
- `📚️library/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts`
- `📚️library/⚡️caching/🧹️pruning/⏱️measurement/🧪️tests/🟦️.ts`
- `📚️library/⚡️caching/🧹️pruning/📦️metadata/🧪️tests/🟦️.ts`
- `📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/📸️cut.test.ts`
- `📚️library/🎛️commands/🛠️dev/🎮️playground/📸️vite-cut/🧪️tests/🌐️channel.ts`
- `📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/entry-child.test.ts`
- `📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/overlay-child.test.ts`
- `📚️library/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/🟦️.test.ts`
- `📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🧪️tests/short.test.ts`
- `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🤝️ready-drain/🧪️tests/🟦️.ts`
- `📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/⚙️arguments/📐️context/🧪️tests/🟦️.ts`
- `📚️library/🖱️ui/🧪️tests/🧭️router-ownership/🟦️.ts`
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/🏭️batch.test.ts`
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/📂️kinds.test.ts`
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/🔗️alias.test.ts`
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️cut/🧪️tests/🟦️.ts`
- `📚️library/🧪️tests/⚙️root-script-compiler/🟦️.ts`
- `📚️library/🧪️tests/📜️historical-document-evidence/🟦️.ts`
- `📚️library/🧪️tests/🔗️markdown-inline-references/🟦️.ts`
- `📚️library/🧪️tests/🧱️fixture-law-ownership/🟦️.ts`
- `📚️library/🧪️tests/🧱️locale-law-ownership/🟦️.ts`
- `🧪️test/🧪️tests/🔌️adapter-invocation/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/…/🧪️tests/⏱️latency-bench/🦀️.rs` is not in the list above (Rust): the report fallback is now `std::env::temp_dir()/semio-realtime-qa`, `SEMIO_LATENCY_REPORT_DIR` still overrides (under `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface`).

Special cases: router-ownership symlinks `node_modules` into its temp folder (the bundled script resolves packages from there); `🔗️markdown-inline-references` got a `base` parameter on `ancestry`, `snapshot` and `writeNew`, the ticket-owner retention folder became a temp owner, and its `../🧫️fixtures/…` child path became `🔣️.json`; `⚙️root-script-compiler` no longer walks ancestors from the workspace root. Left alone on purpose: tests that only read ticket documents or use ticket paths as virtual strings inside an existing temp root (`workspace-cleanup`, `journey`, `docs-and-mounts`, watch-policy, `never-input`) and the absent-path `warden-test-absent` input of `🔒️fetch-order`.

Verdicts: edits are complete and a final scan finds no remaining ticket-folder writer. Verification via `repo capacity run --memory=1024 --cpu=1 -- repo test-file <path>` is queued for all 29 files (logs and `results.txt` in `/private/tmp/claude-501/-Users-ueli-Documents-semio/3f533096-66fa-406b-bfca-6f35e6c7e9a3/scratchpad/ticketpaths/`); the host scheduler queue stayed at positions 8 to 40 for over 40 minutes, so no file had a verdict when this was written. Not yet verified: whether the router and law-ownership tests still pass outside the workspace, and whether the markdown-inline-references test passed before the change.

## Follow-up: pid 28868 "silent since 01:47" is not a lost wakeup (02:06 live store)

- Lock queue directory `queue/` is empty; `holder.json` is pid 4954 (pre-fix preview poller); no dead or stale queue records exist. pid 28868 (state `SN`, not stopped; no process in state `T` on the host) is not in the lock line at all.
- Its ticket `24aa477c-8598-4de2-815d-2371033cc707` is a **queued job**: #3 of 43 in the job queue (`repo scheduler status`), 1024 MB, queued 3645 s. Its last printed line is a lock-queue line from before it got the lock, and a job-queue wait prints nothing until the position changes.
- Why the job is not admitted: its agent (`3f533096-…`, this session) already has two running non-service jobs (`capacity run#63935ca16333` 2048 MB since 01:02, pid 81570; `cargo#b85b71e48e3c`, pid 35237), and `maxPerAgent` is 2 (`decideTickV1`, `ownerFits`). 4 of 8 slots and 3840 of 14336 MB are in use; memory is not the limit. A tick on a copy of the live state (script `scheduler-live-tick.ts`, host available 3413 MB) emits no events, so nothing is due and no wakeup is missing: the 40 queued jobs of this agent run as soon as one of its two running jobs finishes.
- Dead-owner reaping verified and covered by a test: `🧪️tests/🚇️writer-contention/🟦️.test.ts` ("reaping", fixture key `reaping`, schema updated) puts a queue record of a dead pid and one of a live pid with another start token (reused pid) ahead of a live transaction; both are dropped, the transaction commits within the bound, queue and holder record are gone. 4 of 4 tests of the file pass.
- Remaining design limit (unchanged by this work, not observed live): a live waiter at the head of the line that is suspended (SIGSTOP by the warden) never takes its turn, so the line behind it waits until it resumes.

## Follow-up: work-conserving per-agent cap and sub-agent attribution

Problem: about ten sub-agents share one `CLAUDE_CODE_SESSION_ID`, hence one scheduler owner, so `maxPerAgent: 2` capped the whole fleet at two running jobs while 4 of 8 slots and about 10 GB of budget sat idle with 40 jobs queued.

### Rule (identical in the TypeScript tick, the Rust tick and the independent Python oracle)

- Fair share = `max(maxPerAgent, ceil(maxConcurrent / agents with work))`, where agents with work are the owners with a running or queued non-service job. `extraPlansPerAgent` still adds to a plan job's room; the one-service-per-owner rule and the lanes are unchanged.
- A queued job is eligible when its lane has room and either its owner is under that share, or **no other agent has a queued job that is itself under its share and lane-eligible**. So the cap only binds while somebody else can use the slot. A lone agent gets up to `maxConcurrent`; memory/capacity admission (`fits`, headroom, aging, priority, top) is untouched.
- Fairness restores without preemption: running jobs are never stopped; when another agent arrives its jobs are the only eligible ones until it reaches its share, so it receives the next freed slots, then the first agent resumes.
- Files: `🗓️scheduler/🟦️.ts` (`decideTickV1`), `🗓️scheduler/⏱️tick/🦀️.rs`, `🗓️scheduler/🧪️tests/🐍️.py`.

### Tests (language-agnostic corpus + oracle)

- Corpus `🧪️tests/🧫️fixtures/🔣️.json`: four new scenarios with the starts recorded from the Python oracle (single agent with 10 jobs: 8 start at 0; two agents with 8 jobs each: 4 and 4 at 0 and 4 and 4 at 1000; a late agent: first agent fills 8, late agent takes the next four freed slots at 1000/1100/1200/1300 and the first agent resumes at 1400; a 2048 MB budget with six 1024 MB jobs: two at a time). One existing scenario (`one-plan-beyond-compile-slots`) changed its recorded starts for the single agent (plan-b at 20 ms instead of 50, compile-c at 30 instead of 100), the intended work-conserving effect.
- `🧪️tests/🟦️.ts`: new test asserting the properties above; the 80 seeded random scenarios still match a live run of the independent oracle.

### Sub-agent attribution

- New environment variable `SEMIO_AGENT` (schema `agent-sessions` `identity.agentEnvironment`): when non-empty it names the agent before the client's own session variable (`CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID`), so a coordinator launches each sub-agent with its own `SEMIO_AGENT=<name>` (letters, digits, `.`, `_`, `-`, up to 64) and each gets its own session, scheduler owner, capacity budget and fair share. Empty or unset keeps today's behaviour. Implemented in `agent-sessions/🪪️identity/🟦️.ts`, `🌿️current/🟦️.ts` (the variable is part of the cache key and the picked variables) and `agent-sessions/🦀️.rs`; test added to `agent-sessions/🧪️tests/🟦️.ts`.

### Live effect

Before: `repo scheduler status` showed 4 running, the agent `3f533096` at its cap of 2 compile jobs, 43 (later 15) queued. The queued clients that started before the change run the old tick, so admission happened on the next transaction of a client with the new code: after `repo capacity run --memory=64 --cpu=1 -- true` the status read **8 running** (the slot limit) and 11008 of 14336 MB reserved, with four of the agent's queued jobs (#1 to #4, 2048+2048+1024+2048 MB) started. Pre-change processes keep their old tick rule until restarted; they only matter when they are the first to tick.

### Verification status of the work-conserving change

- Run directly with bun from the scheduler directory: corpus + oracle + new work-conserving test (`🧪️tests/🟦️.ts`) 35 of 35, agent-sessions 15 of 15 (with the `SEMIO_AGENT` test), lock-queue 9, contention 4, heartbeat 3, pause 19 + 6 + 1, completion 1, submission 2, soak 1, lock-contention 1, learn 7, shared-priority 5, interactive-service 2, native-status 1, single-flight 14 of 15. The only failures there are harness-bound (`SEMIO_TEST_PYTHON_BINARY` / "Ticket test artifact directory required" exist only under `repo test-file`).
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli` (compiles the Rust tick and agent-sessions edits) finished with exit 0 (warnings only, bound to a source snapshot).

Update: the 29 parallel verification jobs were cancelled by exact pid (only mine; a foreign running-budget job was left alone) and replaced by one sequential runner (router-ownership, the two law-ownership tests and markdown-inline-references first). Verdicts are appended to `results.txt` in the scratchpad folder named above (`<exit code> <path>`, ending with `done`). The first file was at scheduler queue position 2 when this was written.

### Cancel/start race found by the soak (fixed)

The `repo test-file` run of the 23 files stopped at the soak test, which failed in 3 of 5 direct runs with the work-conserving rule (and passed with the old per-agent cap): a job `agent09-c4` stayed `running`, `stopping`, with its only ticket cancelled and no client left. Cause: a client's last look saw its ticket queued; a peer's tick then started the job with this ticket as runner; the client's cancel arrived after the start and the client returned "cancelled" without ever completing the job it now ran (the old strict cap made the window rare; more concurrency widened it). It was a latent race, not a work-conserving rule defect; without the fix such a job waits for the 90 s heartbeat timeout and ends as `runner-lost`.

Fix (`🎟️ticket/🟦️.ts`): when the client leaves through the cancelled branch it calls `release()`, a `complete` transaction that emits `completed(cancelled)` only if the job runs with this ticket as its stopping, cancelled runner (idempotent otherwise). Test `💓️heartbeat/🟦️.test.ts` "a cancellation that races with the start of its own job ..." injects exactly that interleaving; it fails without `release()` and passes with it (4 of 4 in the file). The soak then passed in 3 of 3 `repo test-file` runs that executed (two dedicated runs, one inside the final run; one more dedicated run only timed out waiting for a capacity grant); direct `bun test` of the soak is cancelled by the memory warden (ungranted heavy command).

Interim verdicts (sequential run): `🧭️router-ownership` FAILS because the router bundle pulls `🏗️build/🌡️host-capacity/📡️sampling` which imports the repo product `🏗️build/🔣️policy.json` (product dependency refused). `🧱️locale-law-ownership` FAILS at its own product-root assertion, line 41: a general Kernel dependency resolves under a product root, before any temp folder is used. Both are layering breaches unrelated to the temp-folder change; not fixed here. Remaining files still running; see `results.txt`.

### Final verdict: 24 scheduler files via `repo test-file`

All 24 files (every scheduler suite, the new contention test with its reaping cases, the four host-capacity scheduler tests, and `agent-sessions`) **passed, 0 failed**, after the cancel/start race fix. The first full run executed 16 files (soak, heartbeat 4, silence, lock-queue 9, completion, lock-contention, shared-priority, interactive-service, native-status, load-retry, host-capacity 4, agent-sessions 15); the other 8 were `not run` because the capacity gate gave no grant within its 900 s bound and were rerun with retries (7 passed on the first retry, the learn suite on the fourth attempt): submission 2, handover 6, identity 1, pause 19, contention 4, corpus/oracle 37, single-flight 15, learn 7. Nothing else was found; no further code change was needed.

## Follow-up: explicit `SEMIO_AGENT` must win over an inherited `SEMIO_AGENT_SESSION`

Bug: `currentAgentSessionV1` (and the Rust `named_session`) attached to the session named by the inherited address `SEMIO_AGENT_SESSION` before looking at `SEMIO_AGENT`, so a sub-agent started below a `repo tools exec` chain (which exports the parent's resolved address) kept the parent's agent, owner and one-service-per-owner slot; this is how the handoff deadlock arose.

Fix (schema unchanged: `identity.agentEnvironment` already names the variable):
- TypeScript `🌿️current/🟦️.ts`: the address is attached only when `SEMIO_AGENT` is unset/empty or the addressed session's agent id equals it (sanitized); otherwise resolution falls through to derive the explicit agent (own session, own scheduler owner, own share). An inherited address of the same agent is still attached, so a chain of repo-spawned processes keeps one consistent identity. `adoptAgentSessionV1` writes the address of the resolved identity into the environment, so children of a resolved process inherit a matching `SEMIO_AGENT_SESSION` and `SEMIO_AGENT` pair.
- Rust: `agent-sessions/🦀️.rs` `attach(registry, address, time, agent)` refuses a session of another agent than the explicit name; `repo-cli/🪪️session/🦀️.rs` passes the `SEMIO_AGENT` value (and the variable already counts as a client environment variable, so ancestry is not walked).
- Tests: `agent-sessions/🧪️tests/🟦️.ts` (explicit agent + inherited address of another session: explicit wins, new session; inherited address of the same agent: same session; no `SEMIO_AGENT`: inherited address still wins) 16 of 16 and the adapters suite 9 of 9 with plain bun; `agent-sessions/🧪️tests/🦀️.rs` asserts `attach` with another agent name yields none and with the session's own agent yields the record.
- Consumers that only read the address from the environment (`🔒️leases` priority and registry owner) see the adopted address of the resolved identity, so they follow the explicit agent as well.

Sequential verification, first 12 of 29: pass: `📤️settlement`, `📸️plan`, `📦️chunks`. Failures unrelated to the temp-folder change: `🧊️wgpu/🖍️draw` (another test, an `effect.rs` source-bound assertion; the census test is opt-in), `🧩️contribution` (3 of 4 pass, my symlink test among them; the failing test is a node strip-only TypeScript syntax error), `🧹️cuts` (production `payload.rows` undefined), `💾️state` (production refusal wording changed, line expects "Exact live repository"). `💬️agent-reply` is a script with no tests (0 run). Router, locale-law, fixture-law and markdown-inline-references failed before other agents fixed their causes and are queued for re-run; markdown-inline-references now also accepts the declared dependency store (policy-derived, with a new test case).
- Rust build status of this fix: not compiled. `cargo test -p semio-framework-agent-sessions-tests` stops at "Missing inherited Cargo dependency ... semio-framework-repo-scheduler-ticket" and `cargo check -p semio-framework-repo-cli` fails in `semio-framework-capacity-ledger` (`GrantIdentity::from_grant`, `LedgerTransaction::admit_record` missing; other agents' edits). Rerun the check once those land; `attach` gained a fourth parameter (`agent: Option<&str>`), its only other caller is the updated Rust test.

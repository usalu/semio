# 🔎️ Scheduler Lock Not Acquired Within 30 s

## Where the message comes from
- Text: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json:1028-1031` (`error.lock`, en + de, `{seconds}`).
- TypeScript throw: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts:67-80` (`acquire`): deadline = `policy.lockWaitMs` (line 69), loop `tryLock()` + `sleep(5..25 ms random)` (line 74-76), then `throw SchedulerLockTimeoutV1` with the en and de text joined (line 75). Class at line 41.
- Rust throw: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🔒️writer/🦀️.rs:81-87` (same deadline, `sleep 12 ms`, `ErrorKind::TimedOut`), rendered at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/⌨️command/🦀️.rs:154-157`.
- Retry: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts:22-28` retries a timed-out `store.transact` `transactionLockRetries` = 1 time (`schema:17`), so a ticket can wait about 60 s before it fails; the Rust writer does not retry.
- 30 s: `schema/🔣️.json:48` `"lockWaitMs": 30000` (min 1, `:178`). It is an arbitrary fixed constant. It is deliberately below `heartbeatTimeoutMs` 90000 (`:36`; asserted by `🧪️tests/💓️heartbeat/🟦️.test.ts:14`: heartbeat timeout > 2*lockWait + poll) so that a ticket stuck in the lock wait is not declared lost. No reason relates it to how long a holder really holds.

## Which lock
- Not an in-process mutex. It is an OS advisory file lock (flock on macOS/Linux, LockFileEx on Windows) on the zero-byte file `<scheduler dir>/lock`; macOS dir = `~/Library/Caches/semio/scheduler` (`💾️store/🟦️.ts:24-28`, override `SEMIO_SCHEDULER_DIRECTORY`). Backend: `🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts:32-38,81-90`.
- It serializes every scheduler transaction (submit, every heartbeat, completion, tick/admission, `repo scheduler` commands, Rust writer, learn/fleet-status/compile-health readers that write) for ALL agents and all `repo run`s on the machine: one global single-writer lock.
- flock is released by the kernel when the holder dies, so a dead process cannot keep it. A holder that is alive but slow, or SIGSTOPped, can.

## Who held it (evidence, read-only)
- Now: `lsof lock` shows no holder; state has 1 job, no live ticket; last journal event at 08:02 is a normal `completed`. So the 30 s was a transient contention, and the holder cannot be named after the fact: **the lock file is empty, nothing records holder pid, host, operation or since-time**. That is the diagnosis gap.
- Candidate holders, ranked by code:
  1. `transact` holds the flock across slow work: `await host()` (store:92, a host sample per transaction), `load()` re-reading and JSON-parsing snapshot + whole journal every transaction (store:49-57, journal up to `compactEveryEvents` 512 rows, 50 KB state, with `durableWrite` fsync at 98 and 69-71), and `await afterCommit?.()` (store:104) which is arbitrary caller code inside the lock. A machine under build load (many bun/cargo processes, replica daemon fsync pressure) makes each hold slow.
  2. Convoy: every queued ticket heartbeats every `pollMs` 500 ms (ticket:53,58,72), each a full locked transaction with an fsync'd journal append (the journal grew to n=511 402, 418 heartbeats among the last 460 rows), with up to 512 queued and 8 running. Waiters spin on `tryLock` with 5-25 ms random backoff: no fairness, no queue; flock is unfair, so a waiter can starve past 30 s although each hold is short.
  3. Rust writer / `repo scheduler` command or a stopped/suspended process (laptop sleep: monotonic deadline in `performance.now()` may count sleep, so a wake-up expires every deadline at once).
- The resident graph service is not a holder: no code path under `🗓️scheduler` is called from the graph read; I found no flock on this file from it. The in-flight graph read only loads CPU/IO which stretches holds (1).

## Root cause
A single global flock with an unfair spin-wait, a fixed 30 s bound unrelated to holder liveness, and long critical sections (host sample, full journal parse, fsync, caller callback) amplified by 500 ms heartbeat transactions per waiting ticket. The failure mode "timeout" conflates "holder alive and progressing" with "holder dead/hung". No holder identity exists, so neither progress to the user nor reclaim of a hung holder is possible.

## Fix plan (greenfield, no compat layer, no fixed timeout)
1. **Holder record** (schema first): add `StoreProtocol` `holder` file (`holder.json`) and `holderSchema` {pid, startedAt (process start token, to defeat pid reuse), host, operation, since, heartbeat}. Write it right after `tryLock` succeeds (`acquire`, store:77, and `transact`, Rust writer:88), delete on release. Updates of `heartbeat` by the holder every `pollMs`.
2. **Queue instead of spin**: replace the loop in `acquire` and Rust `transact` by a ticketed wait: waiters append a `waiter-<seq>-<pid>` file (or use the existing journal-less sidecar `queue/` dir), take the lock only when first in the queue (FIFO, fair), remove stale waiter entries whose pid/start token is dead. Wait is unbounded but cancellable (`signal`) and liveness-bounded: it ends in an error only when the holder is alive but silent for longer than `holderSilenceMs` (derived from `heartbeatTimeoutMs`, not a new constant).
3. **Reclaim**: if the holder record's pid is dead (kill(pid,0) / OpenProcess, start token mismatch) or its heartbeat is silent past the bound, the waiter removes the holder record and takes the flock (the kernel already freed it when dead; for hung-but-alive report `error.lockHolder` with pid and let the dev decide; never kill).
4. **Progress**: new texts in `schema/🔣️.json` (en + de): `lockWaiting` ("Waiting for the scheduler lock held by pid {pid} ({operation}) for {seconds}s, position {position}" / "Wartet auf die Sperre des Planers, gehalten von Prozess {pid} ({operation}) seit {seconds}s, Position {position}"), `lockReclaimed`, `lockHolderSilent`. Remove `error.lock` and `lockWaitMs` (schema:48,91,178), `SchedulerLockTimeoutV1` (store:41), the retry in `ticket/🟦️.ts:22-28` and `transactionLockRetries` (schema:17). Surface through `ports.onWait` -> `options.onQueued`/MCP progress notifications (repo MCP already reports progress).
5. **Shorten the critical section**: move `await host()` before `acquire` in `transact`; run `afterCommit` after `writer.close()` (it is documented as after commit; semantics unchanged for callers that only notify); cache the parsed snapshot by (checkpoint n, journal size) so `load()` re-parses only the tail; do not journal pure heartbeats (keep them in a heartbeat sidecar file written without the lock, or coalesce: write a heartbeat event only when the last journaled one is older than `heartbeatTimeoutMs/4`), cutting the convoy by about 99 %.
6. **Sleep safety**: use wall-clock plus liveness, not `performance.now()` deadlines, so suspend/resume does not mass-expire waiters (no deadline remains after step 4).
7. Mirror every change in Rust (`🔒️writer/🦀️.rs`, `⌨️command/🦀️.rs:154`): schema-first, both read the same schema.

## Tests
- Language-agnostic (`🧪️tests/🔒️lock-queue/🔣️.json` fixtures run by TS and Rust runners): scenarios (a) holder alive and progressing for 120 s of virtual time: waiter never errors, emits progress lines in en and de naming pid; (b) holder pid dead with lock record left: waiter reclaims and logs `lockReclaimed`; (c) FIFO: 3 waiters acquire in arrival order (no starvation); (d) holder silent past `holderSilenceMs`: error `lockHolderSilent` with pid, no kill; (e) cancel while queued removes the waiter entry; (f) pid reuse (same pid, different start token) is treated as dead.
- TS unit: update `🧪️tests/💓️heartbeat/🟦️.test.ts` (drop the `lockWaitMs` invariant at line 14, replace by holder-silence invariant) and `🧪️tests/🎫️submission/🟦️.test.ts` (lines 21-48 expect `SchedulerLockTimeoutV1`; they become queue/reclaim cases using `preparePersistentPhysicalLockV1` as the foreign holder). Soak `🧪️tests/🏋️soak/🟦️.ts:44` asserts the lock file is empty: adapt for the holder file being removed.
- Third-party validation (project rule): cross-check FIFO and reclaim semantics against an established lock implementation, e.g. `proper-lockfile` stale/update behavior (test-only dependency, behind a test adapter) on identical fixtures.
- Heartbeat coalescing test: N queued tickets over 60 s of virtual time yield fewer than N*(60/heartbeatTimeoutMs*4+1) journal rows.

## Immediate workaround
None needed: the lock is free now (`lsof` empty), re-run `repo run semio-hub-note-component:component:prototype`.

## Fix

Implemented in TypeScript and Rust (base dir `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler`).

### Changed files
- `🧬️schema/🔣️.json`: StoreProtocol gains `holder`, `queue`, `holderSilenceDivisor` (2, silence = `heartbeatTimeoutMs/2`), `heartbeatJournalDivisor` (4), `lockPollMs`, `lockPollMaxMs`, `lockProgressMs`, `probeTtlMs`; removed `transactionLockRetries`, Policy `lockWaitMs` and `error.lock`; new en+de texts `lockWaiting`, `lockReclaimed`, `lockHolderSilent`.
- `🚦️queue/🟦️.ts` (new) and `🔒️writer/🚦️queue/🦀️.rs` (new): holder record (`holder.json`: pid, start token, operation, since, heartbeat), `queue/<ms>-<pid>-<n>.json` FIFO waiters, pure decisions (`planLockQueueV1`/`plan_queue`, `decideLockV1`/`decide`, `lockOwnerAliveV1`/`owner_alive`), start-token probe (`/proc`, `ps`, PowerShell; pid reuse = token mismatch), silent-holder error that never kills.
- `💾️store/🟦️.ts`: `acquire` replaced by the cancellable FIFO wait with `onWait(wait)` progress, dead-holder reclaim, host sampled outside the lock (once first in line), holder heartbeat refresh, `afterCommit` after release, `transact(body, afterCommit, operation)`; `SchedulerLockTimeoutV1` removed.
- `🎟️ticket/🟦️.ts`: retry removed; operation names; heartbeats journaled only when `lastSeen` is older than `heartbeatTimeoutMs/4`.
- `🔒️writer/🦀️.rs`, `⌨️command/🦀️.rs`: Rust `transact` uses `wait_turn`, samples host before the lock, drops holder and lock before `committed`; command prints en/de wait lines to stderr and renders `lockHolderSilent`.
- `📈️learn/🟦️.ts`, `⌨️command/🟦️.ts`, `../🧭️invocation/🗓️schedule/🟦️.ts`: wait lines written in the user language.
- Tests: `🧪️tests/🔒️lock-queue/` (new fixture `🔣️.json`, schema, `🟦️.test.ts`), `🧪️tests/💓️heartbeat/` (timeout case and lockWaitMs invariant dropped; holder-silence invariant, foreign-holder wait), `🧪️tests/🎫️submission/` (queue handoff and cancel instead of timeouts; fixture and schema), `🧪️tests/🏋️soak/🟦️.ts` (holder file absent, queue empty).

### Tests
- Language-agnostic fixture `🧪️tests/🔒️lock-queue/🔣️.json` covers (a) 120 s progressing holder, (b) dead holder reclaimed, (c) FIFO, (d) silent holder, (f) pid reuse; validated with Ajv and an SQLite oracle (ordering and silence arithmetic) in TS, and run by the Rust unit test `lock_queue_decisions_match_the_neutral_fixture`. (e) cancel-while-queued is an integration test in TS.
- `repo test-file` (TS): lock-queue 7 pass, heartbeat 3 pass, submission 2 pass, lock-contention 1 pass, soak 1 pass, completion 1 pass. After `repo tools setup toolchains`: `tests/🛫️single-flight/🟦️.ts` 13 pass, `tests/🟦️.ts` 34 pass.
- Rust: NOT VERIFIED. `repo run @semio-tech/repo-cli-rs:test` failed three times (latest after the uv setup; deterministic, `🔎️graph-cache-headroom.md` has no fix section yet) before compiling, in the resident graph service ("Graph cache cannot admit original required publication headroom", reference 486435e5, 1.0 GiB available vs 1.07 GiB required); `repo test-file` does not accept `.rs`. The Rust unit tests to run once the graph service works: `lock_queue_decisions_match_the_neutral_fixture` and `paused_lock_holder_matches_the_neutral_fixture` in `🔒️writer/🚦️queue/🦀️.rs`, and the existing `⌨️command/🦀️.rs` tests.

### Not done
- Parse cache of snapshot plus journal tail (step 5): not implemented; the critical section is shortened by the other steps only.
- Windows start-token probe (PowerShell) is untested.
- `proper-lockfile` is not installed; the third-party check is Ajv plus the SQLite oracle.

# Scheduler Writer Queue Diagnostic Audit

## Diagnosis

The recurring `Waiting for the scheduler lock held by pid ? (?) for 0s, position N` describes a scheduler event-store writer transaction, not the longer-lived scheduler job queue. `🗓️scheduler/🚦️queue/🟦️.ts:40-47` and `🗓️scheduler/🔒️writer/🚦️queue/🦀️.rs:85-100` derive `?` and zero when no holder record can be read. In both writers only position 1 tries the physical lock; a later writer may see no record during a handoff without trying the lock itself. The old line therefore asserted an unknown holder and an elapsed time that was never observed. When a record exists, its `since` timestamp describes the age of that record, not the caller's wait. Immediate reporting on changed position or a new acquisition can produce many lines even when each transaction is short; the line alone does not establish a stuck physical lock.

A separate `repo scheduler status --json` sample at 1796318252408 showed 3 running and 8 queued jobs, including Actor typegen at position 5 and recovered Viewer at position 8. This real job backlog is independent evidence, not the meaning of the physical-writer position in the old message.

## Correction and evidence

The shared schema now distinguishes a missing holder record (`lockWaitingNoHolder`) from a known record (`lockWaiting`), in English and German. Both messages preserve writer queue position; the known-record message identifies it as the last recorded holder and labels seconds as record age. TS and Rust decision and writer callsites choose the matching key. Lock acquisition, ordering, retry pacing, heartbeat and cancellation semantics are unchanged.

The existing neutral JSON fixture and fixture schema were updated first; the focused TS neutral test failed against the original implementation, then passed after the correction. `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🔒️lock-queue/🟦️.test.ts` passed 8 tests and 77 assertions. It validates the fixture with Ajv, compares queue/silence behavior with a SQLite oracle, and includes a real physical lock with no holder record. The Rust writer's same fixture-consuming test and emission callsite were checked in source; no heavy or duplicate Rust compilation was started. Already captured or running processes can continue to display the old text.

## Exact native selection

The shared Rust corpus law is compiled into the root Cargo workspace's `semio-framework-repo-cli` library: `⌨️cli/🦀️.rs` includes `repo_cli`, which exposes `scheduler`; its command includes `writer`, which includes `queue`, whose test is `repo_cli::scheduler::writer::queue::tests::lock_queue_decisions_match_the_neutral_fixture`. The exact normal managed invocation is:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked -p semio-framework-repo-cli --lib repo_cli::scheduler::writer::queue::tests::lock_queue_decisions_match_the_neutral_fixture -- --exact --nocapture
```

Require Cargo's terminal report to show one named test ran. Source inspection confirms both implementations distinguish null holder with `lockWaitingNoHolder`, preserve the same values and emit the selected key, and the Rust test consumes the same fixture and locale text as the passing TS/Ajv/SQLite law. This is a source comparison, not a native execution.

At the check, capacity status reported 4,507 MB available, budget headroom -4,166 MB and reachable 1,382 MB, with 5 grants and 10 waiters; scheduler had 3 running and 8 queued, including the current agent's two running jobs. The CLI package has a broad native dependency graph, and no exact fresh cached test binary was established. A cheap nonduplicating native compile cannot be assumed, so none was launched.

## Live Diagnostic Observed

At 2026-12-03 18:50 CET, the live issuer measurement command produced both forms through the normal repository scheduler, one with an unavailable holder record and one naming the last recorded holder and its sampled age. Its host-memory wait was printed separately by the capacity gate. The source-owned Rust exact test is still pending.

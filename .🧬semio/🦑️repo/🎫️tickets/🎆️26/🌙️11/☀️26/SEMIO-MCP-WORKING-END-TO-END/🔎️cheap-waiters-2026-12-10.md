# Cheap waiting clients (2026-12-10)

## Baseline (live, `ps`, before the change)

35 `bun` processes, 6.2 GB RSS (32 / 5.5 GB at the first measurement). One waiting `repo test-rust` chain:
native `repo` 8 MB + bun door 53-60 MB + bun loader 236-520 MB + queued native `repo cargo` 17-34 MB (about 330-620 MB per chain).

## Root cause

The native door already has a parking mechanism (`script-runtime/🅿️parking`): a request that would queue for capacity waits in the
native binary (a ticket file, a few MB, no bun) while `maximumSpawnedWaiters` runtimes already wait in the capacity queue. Two holes:

1. The list of parked operations was a hand-written Rust constant that did NOT contain `test-rust`, so every `repo test-rust` started door
   and loader at once, however many waited (the dominant waiter of this host).
2. The bound was 8 resident waiting runtimes (8 x 330-620 MB, up to 5 GB), which alone starves a 16 GB host whose gate counts that
   memory as held by other applications.

## Decision: (a) native-first queueing, not (b) handoff

(b) was rejected for test-rust: after the queued `repo cargo` child the TS parent still judges the test lines, splits and retries, and
writes the merged-group verdicts of other tickets through the host scheduler. A handoff needs all of that in Rust first; it is not safe
in a tree that other sessions edit. The parking door already is (a); it only needed the right coverage and bound.

## Change

- Schema `host-capacity/🧬️schema/🔣️.json`: `wait.parkedOperations` (optional array, en/de description), the operations that park.
- Policy `🏗️build/🔣️policy.json`: `maximumSpawnedWaiters` 8 -> 3; `parkedOperations` = run, run-many, affected, test, test-file, test-rust,
  typecheck, units, cargo, exec (the former constant plus `test-rust`).
- Rust `🅿️parking/🦀️.rs`, `🚪️door/🦀️.rs`: `Limits.operations` read from the policy; `applies` takes the limits (no constant any more).
- Waiting stays cancellable: the parked loop polls `observe_cancellation` (SIGINT/SIGTERM) and the owner's liveness, gives the ticket
  back and exits 130; unchanged and now tested against a real ledger directory.

## Tests

- `🅿️parking/🧪️tests/🦀️.rs`: `applies` covers test-rust and cargo, never the reads (capacity, scheduler, leases, graph, doctor, tools,
  session), the install, nested grants and an unnamed operation; the shipped bound is <= 4.
- `🅿️parking/📂️ledger/🧪️tests/🦀️.rs`: a waiter over a full real queue directory holds only its ticket file, has no child process
  (`pgrep -P`, the declared bound: zero loader children), and cancellation removes the ticket and returns `Cancelled`.
- Existing ports tests (order, cap, dead tickets, abandoned, cancelled) unchanged.

## Measured after the reinstall (`repo run repo-mcp:install`, generation a5c5b68f)

| waiter | before | after |
| --- | --- | --- |
| `repo test-rust` waiting at the gate | native 8 MB + door 53-60 MB + loader 236-520 MB + cargo child 17-34 MB = 330-620 MB, 3 bun processes | native binary alone, 7.6 MB RSS, 0 child processes (`pgrep -P`), prints "Waiting for host capacity before starting (no runtime is running for this request yet)" |
| bun processes on the host | 35 / 6.2 GB | 27 / 2.95 GB (other sessions' chains that started before the install still hold loaders; new waiters add none) |

Cancellation (live): SIGINT to a parked `repo test-rust` ended it within 4 s; `timeout 590` (SIGTERM) ended a parked run with exit 124
after 10 minutes of waiting, no leftover process.

Not changed: waiting chains that were already past the door when the policy changed, and TS orchestrators that queue deeper
(a `repo cargo` child started by an admitted loader) still wait inside their loader; at most 3 queued runtimes are admitted now.
Trade-off: the gate sees at most 3 queued requests for backfill; parked requests start in arrival order as room opens.

## Test run (after the install)

`repo test-rust semio-framework-repo-cli::repo_cli::script_runtime::parking::{ledger::tests::a_parked_waiter_over_a_full_queue_..., tests::only_requests_that_queue_..., tests::limits_are_read_from_the_shipped_policy_...}`: 3 passed, 0 failed. (The filter needs the full `repo_cli::...` test path; a module prefix matched 0 tests.)

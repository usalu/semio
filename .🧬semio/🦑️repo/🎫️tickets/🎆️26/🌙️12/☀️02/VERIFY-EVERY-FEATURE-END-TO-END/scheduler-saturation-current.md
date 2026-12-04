# Scheduler Saturation Reproduction

The full Windows soak on current source ran 16 real client processes and passed 234 earlier checks before the finish-time spread assertion. The actual ratio was 1.57549 against 1.50. It exited 1 after 57.73 seconds. Its later store-drain checks did not execute.

The separate equal-work diagnostic ran the same four unique jobs per client with zero later chaos submissions. Every process exited zero. Equal-work times ranged from 18,898 to 22,293 ms for a ratio of 1.17965.

The following mixed diagnostic timestamped submission and actual work start. Every process exited zero, with equal-work times from 33,288 to 42,816 ms for a ratio of 1.28623. The first agents submitted 20 of their later chaos jobs before the last agent ended its four equal-work jobs. Unique submit-to-run latency had a median of 8,571 ms and a maximum of 11,408 ms. The two diagnostics did not rerun the state-drain assertions.

Current source serializes each ticket status check through the file store write transaction, even if its heartbeat is not due and there are no progress events. That transaction may still expire old work or admit a queued job, so eliminating it requires retaining bounded scheduler wakeups and due-heartbeat settlement. The observed mixed overlap and latency establish a repeatable diagnostic path. The pass and failure under different interleavings leave precise causality open.

## Checkpoint read under the writer lease

The scheduler already holds its exclusive physical writer lease before loading state for a transaction. The writer now reads and decodes the checkpoint once. The existing lock-free snapshot path still verifies that the checkpoint sequence stayed consistent around its journal read, so it can recover a concurrent compaction. Before the change the existing real compaction, torn-journal and writer serialization case passed. After the change, 43 tests passed with 393 assertions, including that case, lock queuing and pause evidence retained across compaction. Five host-specific cases skipped. A complete 16-process Windows soak passed all 249 assertions in 91.0 seconds, including the fairness bound and subsequent journal, state and queue drain checks. Earlier runs varied between a pass and a failure, so this pass does not establish a sustained throughput or fairness improvement. A native WSL verification is running.

The registered Ubuntu 24.04 WSL tool run exited zero on the scheduler core and physical lock queue suites. Its private Linux mount ran the current Windows checkout read-only and used Linux-native temporary storage at the ticket output path. It reported 42 passing tests and 389 assertions, with 0 skipped.

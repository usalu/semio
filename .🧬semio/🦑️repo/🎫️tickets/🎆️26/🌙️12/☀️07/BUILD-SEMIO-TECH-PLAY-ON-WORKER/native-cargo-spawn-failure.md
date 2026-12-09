# Native Cargo Spawn Failure

The release log's shell type-generation failure originated in an `ENOENT` spawning the previously pinned native launcher `f0356726b35b`, which had been pruned. The wrapper rejected the spawn error but its later close callback also tried to construct an owned terminal outcome with null status and signal; that threw `Original owned command outcome required` and obscured the original cause. Both held routes also called their consumers after the failed spawn.

The native Cargo run, capture and two held routes now retain the original child error and skip close-event settlement after an error. Real terminal status and signal handling remains unchanged. This corrects failure reporting; launcher lifetime is a separate issue.

Focused run `20261209T013556403Z-92505-g5v5nm` reproduced the exact invalid-outcome error and both unexpected consumer calls. After the fix, run `20261209T013700196Z-93760-gzm9on` passed all 12 tests, including the missing-launcher regression across all four routes. The repository reported that the tested input files remained unchanged.

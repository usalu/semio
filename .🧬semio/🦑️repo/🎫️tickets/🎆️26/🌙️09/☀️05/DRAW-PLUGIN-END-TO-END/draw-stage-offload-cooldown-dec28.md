# Stage execution and cooldown

The observed transpile used a configured cache client: the log reports a granted cache flight followed by no sharing. The remote callback declined or failed silently, or offload was disabled; the log cannot distinguish these causes. Transpile later completed locally and optimize then waited for memory. Fleet execution status is configured and reachable.

The stage cache now invokes its supplied remote producer on a local cache miss even without a result-cache client, with an open cache breaker, or without a slot. The producer's existing SEMIO_OFFLOAD=never check and its signed execution/custody path remain authoritative; local production remains fallback. The focused cache test passes 3 cases; the existing stage-fleet suite passes 13 tests, 118 assertions.

Restored missing overhead cooldown from broker contract. Existing broker tests revealed the caller used the width retry interval and failed to retry when headroom returned; fixed both. Neutral SQLite-backed cooldown tests pass 13 assertions and existing broker livelock suite passes 9 tests, 41 assertions.

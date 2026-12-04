# Fleet oversized result classification

The managed browser run previously received HTTP 413 over its result route after reaching a remote worker. The HTTP client mapped that response to gRPC RESOURCE_EXHAUSTED. The offload client classifies that status as a worker-capacity refusal. Checkout tests can then re-enter the fleet capacity wait even when a shared store rejected the result payload.

The content adapter now maps HTTP 413 to gRPC OUT_OF_RANGE. The existing execution classifier reports an infrastructure failure and the checkout client exits its busy-worker retry path. The HTTP body still supplies the exact CAS address and refusal text. HTTP 507 continues through the separately tested storage-pressure path. The earlier failed browser verdict remains unavailable.

The neutral wire fixture reproduced the original code 8 where the range code 11 was expected. After the change, the four focused suites passed 16 tests and 134 assertions. A separate local worker, scheduler and client round trip injected one HTTP 413 for a known stderr object after the worker ran. The client received the expected infrastructure failure and the cache saw one upload attempt. That refusal suite passed five tests and 16 assertions. Targeted git diff checks passed.

The independent result and stderr transfer still share one execution completion. The next transport change should keep the signed test verdict available when the diagnostic upload alone fails and explicitly account for missing log bytes.

At the latest live check the Dev PID 52362 still had port 6020 closed. Its graph service held 598 completed owner checks and awaited a 667 MiB host grant. Hub PID 75291 remained live behind that resident graph generation. Native Engagement watcher 20422 launched child 16652 into the intended Cargo target, and the managed Cargo build-entry was active. Its result has no executed-test census yet. The local browser and canonical retry chain remains armed.

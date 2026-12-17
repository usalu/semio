# Admission Heartbeat Wire

The scheduler manifest declared 9dc0003d115f while the live broker schema hashed to 85301744de4f. The Rust scheduler and existing watchdog fixtures had already introduced a no-memory heartbeat, but the schema and broker did not yet accept it. Adding the closed HeartbeatV1 frame with required version 1 and operation heartbeat to the wire catalogue produces exactly the existing manifest fingerprint. The existing scheduler fingerprint was not changed.

The broker validates heartbeat frames only for an admitted running unit and updates its last-seen timestamp without modifying resident or charged memory. Existing tests showed the missing definition and dropped live connection before the fix. The full watchdog and protocol suites passed 30 tests and 91 assertions after it; an independent Python digest oracle agrees with both the authored schema and selected manifest.

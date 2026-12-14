# Idle Lane Custody Investigation

The idle-lane dry run reports candidates without executing the custody check. Actual removal refuses six old lanes q336f6f, q6687fa, qf360c4, qc2266d, qcf67d7 and q865b1a because each trial target lacks lane.ledger, the target destination marker, not the root provenance ledger.

Read-only inspection found a produced release/repo and repo.d in each trial. The root semio-cargo-provenance directory is empty in each case. The SHA-256 keyed target binding for none of the six appears in either canonical prototype or release shared provenance ledger. In q336f6f the binary is 66,469,784 bytes. A missing destination marker therefore cannot be treated as an unproduced scratch target or as proof of completed custody. No lane was deleted or altered.

The existing language-neutral unproduced fixture and independent SQLite oracle already assert that a missing destination with a produced output is refused (including empty or absent provenance ledger). The relevant code is 🧵️lane/📤️retention/🟦️.ts; unproducedTargetV1 intentionally refuses profile payloads and retainRemovedLaneV1 requires authenticated target destination evidence. Candidate planning is in 🧹️gc/🧵️lanes/🟦️.ts.

Recovery requires authoritative destination and custody evidence, or freeing a different store through its supported collector. Inferring a destination from build mode or ignoring the produced payload would bypass custody and is not safe. No code change was made.

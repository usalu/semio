# Hub lock ai drift — 01:16 UTC

The ai reviewed Hub lock base is `ff86bf1e68effcfb74f5f0ab96a74d09e9390ec2730dc02370f69e7c5e7374af`; current live is `fa9ea6c22ef5c17b6d23d6edbdffa2446d41cde3067e35c38c3f03bd2cd6782f`. The exact former bytes were read from the active `pool-0/🌎️hub/Cargo.lock`, not reconstructed from a report; both hashes were rechecked at `20261230T011518443Z-28062-784u9q`. This is a read of an active overlay and is only a point-in-time witness.

Python TOML comparison finds exactly 5,290 package identities in both, no added or removed package identities, and no version, Cargo registry source or checksum changes. Six local dependency edges were added:

| Package | Added dependency |
| --- | --- |
| `semio-os-store-engine-derived` | `semio-framework-replication-ids` |
| `semio-s-artifact-energy-model-mut-boundary` | `semio-s-artifact-energy-model-native-mutations-lifecycle` |
| `semio-s-artifact-energy-model-mut-fenestration-geometry` | `semio-s-artifact-energy-model-native-mutations-lifecycle` |
| `semio-s-artifact-energy-model-mut-surface` | `semio-s-plugin-energy-engine-geometry` |
| `semio-s-artifact-energy-model-native-mutations-lifecycle` | `semio-framework-value-snapshot-projection` |
| `semio-s-artifact-energy-model-session` | `semio-s-artifact-energy-model-native-mutations` |

All six edges are explicitly declared by their corresponding live package manifests. None of those six manifests is staged in ai, and each live manifest byte hash matched the active pool overlay in `20261230T011542058Z-31275-c4qsav` and `20261230T011554231Z-33288-acbiws`. The changed lock contains no directly observable version or source change that would itself raise an MSRV; this is not a compiler or dependency-MSRV compatibility proof. The retained previous lock remains stale relative to the six declarations and must not be copied as a replacement.

`overlay-preflight-1229.py:419–445` pins the exact Hub live base in `managed_refreshes`, so the present composer will intentionally refuse `fa9e…`. The owner can review and change that one base to the exact new full SHA, run a fresh preflight, review the entire newly emitted `managedLockBases` and unchanged source/deferred entries, and pin the new plan digest. A new named materialization computes source-stage IDs and closure for that new tag (`:175–206`, `:550–575`); it does not place the lock in a source stage. Run the normal managed cumulative lock operation from a fresh resynchronized overlay, validate resulting complete lock-slice receipts, lock base, source and manifest-inventory pins, and compare its output semantics before any atomic land. This is a safe admission procedure, not proof that Cargo will succeed or retain exactly six edges; source and dependencies may drift again and must be rechecked.

The already running resolver began against the old held overlay lock. Its owned freshness checks govern any result; do not assume the old plan is valid or reuse a result without confirming exact current source/base and receipt consistency. The audit did not edit the composer, stages, source or running process.

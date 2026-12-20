# Channel Source Boundary

The active channel library exceeded its 4,000-line boundary. Its self-contained projection wire implementation was moved into the first-party `semio-os-channel-projection` crate and re-exported as `channel::projection`. The implementation matches the prior held cut byte-for-byte except for the test fixture relative path; the existing neutral wire fixture stays in place.

Repository boundary measurement now reports 3,880 active lines for the largest channel target, zero crates over the limit, and 120 lines of margin. Root workspace membership and the Cargo lock were reconciled through repository Cargo ingress. Locked offline metadata confirms the new package is a workspace member and its `serde_json` test dependency is present. No Rust compilation or app relaunch was performed for this change.

The exact locked projection crate fixture test requested a 2,720 MB Cargo capacity grant and was blocked by broker contention, so it was cancelled before compilation (exit 130). Rust fixture execution remains pending.

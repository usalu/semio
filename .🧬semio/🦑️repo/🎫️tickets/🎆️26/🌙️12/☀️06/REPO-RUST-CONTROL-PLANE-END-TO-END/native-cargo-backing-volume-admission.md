# Native Cargo lane disk admission

The active Rust Cargo session admits pooled compiler lanes through the lane pool's room planner. Discovery found no active caller of the separate native image-shard birth or growth API. A fresh host disk sample previously replaced the room planner's actual backing volume measurement. The exact native crate reproduced a false admission with the backing volume one byte short in `20261217T080140751Z-34303-nmtto1`.

The planner now respects both observations. It uses actual backing volume bytes when that volume is tighter, and the host's available bytes less the published recovery floor when the host is tighter. The floor is applied once to the applicable budget. When only the backing volume is available, the existing local fallback floor still applies. Running-lane growth, idle reclamation and configured lane limits continue to participate.

The source-linked Rust crate matched all 15 neutral room cases in `20261217T080208141Z-34648-exu73b` under a 384 MB reservation. The independent Python oracle checked the corpus. The new cases cover exact physical fit, a one-byte physical shortage and a roomy compiler volume alongside insufficient host headroom. The fixture also preserves prior incident inputs and now records that the native pool has no backing-volume expansion action in this admission path.

The proof exercises the actual Rust admission function called by the pool, on macOS, with fixture values. No full installed Repo rebuild, real compiler launch under low space, or Windows/Linux runtime verification ran. Persistent publication identity and recovery during stale host observations, compiler-partition quota projection, and a qualified Darwin backing remain open.

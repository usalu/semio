# Replay edit bound in the descriptor cut

The failed frozen descriptor build `2577242dab8f` reports E0425 at `🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs:79,248` for `semio_os_spr::ids::EDIT_MAXIMUM_BYTES`. The current caller still uses that path, now at lines 82 and 251.

The authoritative value is `semio_framework_replication_ids::EDIT_MAXIMUM_BYTES`, in `🧰️framework/🔨️modules/📡️replication/🆔️ids/🦀️.rs`. The live replication facade already reexports it in its `ids` module at `📡️replication/📦️packages/🦀️rust/🦀️.rs:130`; the frozen descriptor snapshot lacks that reexport. The replication package's library name is `protocol`, and `semio-os-spr` reexports `protocol::ids`, so the existing caller path is the intended facade. The current facade test `📡️replication/🧪️tests/🔬️facade/🦀️.rs:43–46` asserts the exposed value equals the owning constant.

No product change was made: the missing reexport is already present in the shared live workspace, and changing the caller or inventing a new limit would be unnecessary. This was verified by reading the live and frozen source and package manifests; no Rust compilation or test was run. A new exact-cut descriptor build must include the live facade change, and can still encounter other errors.

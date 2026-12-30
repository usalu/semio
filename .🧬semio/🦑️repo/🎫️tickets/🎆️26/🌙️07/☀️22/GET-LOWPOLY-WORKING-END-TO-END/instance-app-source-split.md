# Instance app source boundaries

The mounted instance app exceeded its host-test source budget. Artifact schema descriptions and archive byte-reference receipts each have a distinct owner, so they now compile as dedicated crates. The app directly imports their existing typed operations; their tests and fixtures remain with those owners.

Changed files, relative to repository root:

- `Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/📐️description/🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml` below that owner
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/📦️archive-member-byte-references.rs` and `📦️archive-reference/📦️packages/🦀️rust/Cargo.toml` below the app implementation

Focused repo limits: 245,596 / 262,144 source bytes for the app host-test unit, zero over. New crate root, workspace and dependency paths were checked. Root offline locked metadata with no dependency resolution parsed successfully after the first split. A coordinated guest graph and lock refresh remains in progress; neither native compilation nor the browser release has been verified by this check.

The managed root lock refresh completed; both new package records and both app edges persisted after cancellation of the still-queued compiler. All 709 external package name/version/source/checksum records match the pre-refresh fingerprint. Hub lock and guest graph are coordinated separately.


At 20:29 UTC the parent history byte-reference collector and query/dispatch helpers moved into the existing archive-reference owner. The collector matches sealed b byte-for-byte after replacing the receiver with an explicit `InstanceStores` loan; the app delegates to it. Two prior external imports had reverted and were restored. Current app root SHA-256 `1ebc24323a0258e42cca11d4438f1f2a7b1a389593be27de2559b3845f223b91`; archive owner `eddfdc140c12f7c1c0b4a4ab3c8ff0fda4206a4b668a7fa5b0ac745ed40f74eb`; archive manifest `1d5f3aac1d59e34964c503527731e1b75ebced49fb2b22cea41952093766d7f8`. Existing tests remain with their original owners. Focused app host-test source guard is 239,566 / 262,144 bytes, zero over. New crate Rust compilation is pending.

Live Hub lock now has both added archive-owner dependencies and its 772 external package tuples match the pre-refresh fingerprint. Root lock still lacks the two owner edges. The managed root refresh was stopped before compilation because its ingress attempted to fetch 678 missing registry crates despite the selected Cargo offline flag; no manual lockfile changes were made.

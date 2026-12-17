# Job decoder owner convergence — 2026-12-17

Job context, native-decode, failure and receiving consumers now import concrete decoder retirement controls and extension traits from semio-framework-value-native-decoding. NativePreparedDecodeControl remains a direct standalone retirement contract import in the receiving test, and both test-host packages retain that contract as a dev dependency. Job native turn already declared the decoder owner.

Changed Rust files: job context/🛬️decode/🦀️.rs, context/🛬️owned/🦀️.rs, context/🦀️.rs, failure/🧪️tests/🦀️.rs, receiving/🎟️state/🦀️.rs, receiving/🎟️work/🦀️.rs and receiving/🧪️tests/🦀️.rs. Changed Cargo.toml files: context, context/🛬️decode, context/🧱️step, failure and receiving packages. Root coordinates exact Cargo.lock edits.

A read-only path audit confirmed all added direct decoder and retained contract manifest paths resolve to their named packages and found no other job source imports of concrete symbols from the contract crate. This is not a Rust compile; the shared decoder repair and lock reconciliation must complete before meaningful compiler verification.

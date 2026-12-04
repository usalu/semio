# Window Preview Owner Static Review

The boxed admission reserves and releases its vacant backing in separate funded actions, and cancellation selects the vacant backing before input and factory cleanup. The derived operation quotes the boxed factory authority allocation and release separately.

The boxed Store admission still constructs `ArtifactDerivedOperation` as a local value and passes it by value to `Box::write` in `🏪️store/⚙️engine/🔭️derived-replay/🧩️operation/🦀️.rs` lines 42–43. Its final destination is boxed, but source-level construction and transfer still involve a full-size value; this does not establish that the native stack frame fits the 4096-byte quote. Inspect the exact compiled frame or construct the fields in the allocation without a full-size local.

This was a static review of live files only; no build or runtime test was run.

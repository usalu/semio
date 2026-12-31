# Causal value codec ownership

The managed GIS snapshot failed with ten Rust E0117 errors: the glue crate included `ToValue` and `FromValue` implementations for five types now owned by `semio-framework-replication-causal-core`. The core already depends on the value and ID crates. The existing text module is now included by the core crate root and no longer by the glue crate, with its implementation bytes unchanged. No dependency or compatibility layer was added. Fleet reads of m15 and m16 showed the same uncorrected type owner and text implementation.

A core unit regression requires both traits for all five types; existing public tests exercise value round trips for the envelope and frontier. The focused managed Cargo check was cancelled before compilation because the case-sensitive compiler partition was unavailable, the host had 8.9 GiB free, and the fallback proposed fetching 730 crates. A compiler-backed check is still required.

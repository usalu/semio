# Derived Operation Export

The WGPU build's E0432 arose because the public `ArtifactDerivedOperationBirth` implementation lived in the private `operation` module of `semio-os-store-engine-derived`, while the lifted store imported it from that crate's root. The root now reexports the existing type without changing its implementation.

A neutral JSON API fixture drives a focused Rust-token source contract with an independent SQLite text check. The managed test passed one test and four assertions, including a negative in-memory removal of the export. An initial harness run split Rust's `::` token incorrectly; it was corrected before the green run and is not evidence of a product failure. The captured actual E0432 is the production red evidence. The full Cargo build has not yet been rerun with the change.

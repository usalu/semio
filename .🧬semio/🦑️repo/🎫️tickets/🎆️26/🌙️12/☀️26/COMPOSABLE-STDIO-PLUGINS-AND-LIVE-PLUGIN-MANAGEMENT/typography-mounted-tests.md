# Mounted typography tests

Restored the two missing Rust test mounts with deterministic bitmap assertions and embedded-font shaped assertions. Coverage includes packed pixels and atlas refusal, UTF-8 byte ranges and pen advances, probe limits and nonmutation, exact-size raster reuse, invalid sizes and zero-width formatting controls.

The repository test-file dry run waited for host capacity and was canceled to avoid adding to the shared build queue. Rust compilation and execution remain unverified.

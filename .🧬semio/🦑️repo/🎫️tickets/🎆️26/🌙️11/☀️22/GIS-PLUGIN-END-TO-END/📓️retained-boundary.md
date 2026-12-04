# Retained Mutation Source Boundary

The Map v8 held snapshot and the live production module graph both contained nine Rust source files totaling 262,502 bytes, 358 bytes over the unchanged 262,144-byte ceiling. The independently owned retained byte-span implementation moved into its own package; the parent retains the same `retained::span` module and `RetainedByteSpan` exports. Its JSON fixture and Rust test remain alongside the implementation, with the fixture path adjusted for its new manifest directory.

The resulting parent production graph contains eight files totaling 256,164 bytes, leaving 5,980 bytes of headroom. `repo limits` reports nothing near or over for the retained tree and its lockfile edges. A direct JSON fixture check confirms all nine policies share the expected byte-range slice. The existing Rust behavior test and Cargo resolution still require a coordinated run; no broad build was started.

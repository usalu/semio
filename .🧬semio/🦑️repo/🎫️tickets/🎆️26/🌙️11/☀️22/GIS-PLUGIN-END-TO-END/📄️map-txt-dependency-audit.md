# Map Native TXT Dependency Audit

The GIS Map library directly depends on the full TXT artifact through its ordinary dependencies. Its TXT import and export adapters use TxtSnapshot from that artifact. The TXT artifact declares semio-s-artifact-stdio-txt-tests under ordinary dependencies, so a focused Map native library test compiles the TXT test package as a normal transitive dependency.

The narrow ownership boundary is the TXT snapshot or schema package exposing TxtSnapshot, used by Map adapters without importing the full TXT artifact. Verify the snapshot package public API and all adapter requirements before changing the dependency. Separately move TXT test-only packages out of the TXT runtime dependency graph where supported by its actual source ownership. This is independent of test selection, compiler job count, and cache policy.

Sources: GIS Map and TXT artifact Cargo.toml files under their respective package directories, GIS Map TXT import and export adapter sources, and the Map Cargo.lock.

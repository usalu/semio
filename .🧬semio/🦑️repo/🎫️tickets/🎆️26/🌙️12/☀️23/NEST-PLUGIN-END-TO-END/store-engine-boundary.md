# Store engine source boundary

The held release cut reported 262,652 source bytes for `semio-os-store-engine`, exceeding its 262,144-byte limit. The current live source had changed since that cut and a direct non-test module-path count was 260,753 bytes before this change.

The existing pure initial-child identity module now belongs to the initialization runtime, with the original engine module path re-exported. Its `DocumentScope` comes from the same directory-schema crate that the directory facade re-exports. Replay finalization and supersession vocabulary now belongs to the existing replay crate, with its original engine paths re-exported. Their bodies, ordering and semantics are unchanged.

The direct live source-path count after the changes is 257,912 bytes, leaving 4,232 bytes under the limit; this is not a compiler-ingress admission result. Root offline locked Cargo metadata finds the new runtime dependencies; a dependency-graph walk found no path from directory schema back to initialization runtime. Rust parser checks passed on engine and initialization roots. `initial-child-oracle.mjs` checked the existing language-neutral identity vectors with independent Noble BLAKE3 and passed. No heavy compilation or typecheck was run.

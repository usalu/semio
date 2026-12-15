# WFC graph archive fixture

The adjacent Rust helper creates 256 isolated slots per graph. It uses the artifact Pack encoders, native empty history encoder, and native document archive encoder. It asserts both Pack round trips. Pass the generated 256-slot WFC3D DSL and a generated output directory as arguments.

Warm native libraries exist under the selector-free ticket generated build/debug/build directory: semio-s-artifact-wfc-2d-schema/2c60e3a3b479f5c6, semio-s-artifact-wfc-3d-snapshot/6b6441759fbe2b34 and several semio-os-spr hashes. Their dependency and compiler compatibility must be established before linking. No build was attempted.

Both archives currently have no owned members. All three 3D tile media entries are inline meshes, so the 3D snapshot requires no external media members. Actual mounted import still needs verification. The input snapshots are synthetic test data encoded by the genuine application codecs; public archive import remains the browser ingress.

## Native compile attempt

The managed 768 MB rustc attempt cannot load either WFC graph crate. Both were compiled against semio_os_kernel-9f32a0e357325a79 crate hash a78d0e66e8f5ab2c2f92ac5cf1ab2dcc; the current cached kernel metadata with that same filename has crate hash 1a4ce9021d473e4e33677dd281ac4352. The source and response file remain available for retry with a consistent build set. No archives were produced.

The WFC2D and WFC3D TypeScript binary snapshot files export carrier types and identifiers only. They are not Pack encoders or decoders. Native Pack encode/decode and browser archive import remain unverified.

The isolated Cargo workspace and offline lockfile are in wfc-graph-fixture. Managed shared-store prototype build was submitted with one job and remains capacity gated. The history identity is stamped with each fixture UUID and the artifact dialect standard 1, subset *. Non-paged public import derives expected identity from source history; folder rehydration additionally requires the current identity to match.

## Successful fixture generation

The isolated Cargo project built successfully offline and locked using the pinned nightly, dev profile, one job, the ticket native target and build directories, and a 1792 MB repo capacity grant. The helper subsequently ran under a 256 MB grant. Both native Pack round trips, archive decode equality, and SPR identity, schema, composition and empty edit checks passed. Outputs are generated/wfc2d-256.semio-archive (1995 bytes) and generated/wfc3d-256.semio-archive (2527 bytes). The 2D SHA-256 is `a2a13df8815018b6be40bc4fd86d5b2ad3fc5a5f248840899e925341d2eae0b7` and the 3D SHA-256 is `3b907c803f6e6cab7e39ef94b7c85b4bdfd81749d880f5cc3aa124aea1a91319`. Browser import and rendering are separate pending checks.

The binary is in the selector-free ticket generated/target/debug/wfc-graph-archive-fixture. Run it from the repository root with the selector-present generated/wfc3d-control-256.wfc3d and selector-present generated directory as its two arguments. Source and isolated Cargo.toml/Cargo.lock are retained beside this note. Build with repo capacity run --memory=1792 -- repo tools exec --light cargo, set RUST_MIN_STACK=33554432, and pass Cargo --config entries for pinned nightly rustc, empty rustc-wrapper, and selector-free generated/target and generated/build directories; then build -j 1 --offline --locked --manifest-path wfc-graph-fixture/Cargo.toml.

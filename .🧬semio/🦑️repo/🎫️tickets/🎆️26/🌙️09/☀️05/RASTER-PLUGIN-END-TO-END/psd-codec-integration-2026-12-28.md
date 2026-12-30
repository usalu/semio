# PSD codec integration — 2026-12-28

Mounted the codec-only candidate and its 12 binary fixtures in the new stdio PSD artifact. Root, s and stdio workspaces register that artifact. Its Cargo package references the actual framework value and deflate packages, and the crate root registers its Rust fixture suite. No Raster editor, bridge, bundle, or Pages files were touched.

The patch applied with zero fuzz after a clean dry run. The independent Python fixture generator reproduced 17 checked-in PSD/PSB and JSON files byte for byte (run 20261228T101712331Z-26944-3gn4z8). Installed rustfmt parsed all 10 Rust source files (run 20261228T101749337Z-28096-g5o9z4). The longest absolute path in the new artifact is 207 bytes (run 20261228T101824099Z-29216-kxb6dw).

An offline, one-job shared repo cargo test was attempted against the real dependencies. Repository admission stopped before compilation: the offline resolver could not find cached serde. No downloads or duplicate native closure were started. Therefore the codec has not yet been compiled against the real packages, and its tests have not run in this integration. The independent fixture match and parser check do not prove codec behavior.

PSD support remains unavailable in the app and Pages. The bridge, file admission, progress/cancellation, descriptor and packed end-to-end gates require independent integration and proof. Prior standalone results relied on a value shim and are not accepted as real-dependency evidence.

## Bridge contract observations

PsdDecoder borrows the entire input; new synchronously parses and plans metadata. step permits one whole RLE row, performs all ZIP prediction rows on channel completion, and splits a complete composite into newly allocated vectors. cancel synchronously clears job and record vectors. The byte budget therefore does not itself satisfy the Raster retained-allocation, fuel, and bounded-retirement contracts. A production actor needs owned input and funded resumable metadata, row/prediction and composite conversion plus scoped cancellation and retirement; wrapping this borrowed decoder directly would not prove those properties.

A second real-dependency native attempt is queued in an isolated generated harness at 1664 MiB and one job. Its registry index and cached archives are borrowed offline; extraction, target and lockfile are isolated from the accepted source and target lanes.

AJV 2020 independently validated all eight projection JSON files against the declared PSD schema (run 20261228T102336603Z-40402-susf2o). This checks fixture/schema consistency, not the uncompiled Rust decoder.

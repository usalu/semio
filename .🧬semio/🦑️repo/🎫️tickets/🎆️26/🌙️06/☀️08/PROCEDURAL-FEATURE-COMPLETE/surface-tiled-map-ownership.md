# Tiled-map source ownership

The tiled-map host's WASM production source admission exceeded 4,000 active lines at 4,053. The world-space overlay spatial index is a pure projection and overlay-model structure; moved its existing implementation into the existing tiled-map model crate and exposed its bounds, entries and index methods to the host. Existing spatial-index fixture tests compare indexed behavior against brute-force picking and selection; the algorithm was not changed.

The repository Rust source-closure analyzer reports 3,934 active lines, 190,513 bytes and 9 source files for the host WASM production closure, and 1,661 lines, 67,037 bytes and 8 source files for the model closure. These are below the declared 4,000-line, 262,144-byte and 32-file limits. A fresh managed capture and native compilation remain necessary to prove the complete build.

The host test aggregate remains over the independent test source boundary: repo limits reports 5,580 active lines and 279,246 bytes after the move, down from 5,699 and 284,454. The related paint host test aggregate also remains over its boundary. The separate Surface compaction test has not reached Cargo because the machine capacity gate is still queued.

The targeted Surface model compaction test was cancelled on coordinator instruction after about 2,849 seconds waiting for its initial memory grant. Cargo compilation never started; no test verdict was produced. Its locked registry provisioning was retained.

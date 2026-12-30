# PNG eXIf orientation on reserved import

The PNG decoder records the first eXIf payload range only after chunk CRC verification and exposes it once decoding is complete. `PngIngress` reads that borrowed payload using a retained, one-byte-per-step TIFF directory cursor and routes transformed images through the existing funded orientation stage before publication. No additional full PNG scan is introduced. Existing metadata and colour processing remain in their normal stages.

The language-neutral `🎨️colour/🧪️tests/png-orientation.json` fixture contains non-square 3×2 PNGs for orientations 0–8 and no orientation. Sharp/libvips generated the full RGBA and dimensions independently (`20261228T162758977Z-89533-h2hj3i`); orientation 6 is 2×3. The mounted native integration and cursor unit tests are added but have not run in a complete package build.

Focused source-extracted probes, using a tiny standalone Rust shim only, establish:

- The PNG publication branch failed the transformed-image case before the change (`20261228T162906096Z-91245-pshkum`) and passed both transformed and ordinary image cases after it (`20261228T163439538Z-99410-id6ywp`).
- The actual cursor agreed with the existing TIFF parser on the fixtures, both byte orders, malformed inputs, multiple entries, and 9,600 deterministic short inputs, with at most one byte read per step (`20261228T163608596Z-2130-czmdj6`).
- The actual orientation mapping agreed with Sharp full RGBA and dimensions for all ten rows and chunk sizes 1–6 (`20261228T163538665Z-1414-c4h7a4`).

The temporary shim compiler invocations disabled capacity accounting only for their dependency-free extracted witnesses; no package or release build used that override. Full native compile, mounted integration, cancellation/retirement behavior, and packed browser import remain to be verified through normal managed ingress. This evidence does not establish an end-to-end native pass.

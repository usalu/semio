# Block Rust extern-name precheck

`🔎️block-externs.ts` walks the existing cfg-aware first-party Rust source closure for each selected Block production library in the saved `ae223e214c5f` guest unit graph. It compares root `semio_*::` references with Cargo's recorded `extern_crate_name` values, plus ordinary non-optional dependencies in the inspected source's current manifest. It removes comments, strings and nested qualified paths and recognizes local aliases. The live manifest overlay prevents reporting already-landed dependency repairs as stale graph defects.

Against the immutable `ae223e214c5f` source the check examined 59 selected libraries with no closure errors and reproduced both actual 2D E0433 diagnostics: `semio_s_artifact_stdio_semio_drawing` at the export-snapshot module and `semio_framework_value_native_decoding_loan` in the editor root. Receipt: `20261227T131047588Z-29351-htyovm`.

Against live source, the same saved graph and current manifests examined 59 libraries with no closure errors and no remaining candidates. Receipt: `20261227T131041452Z-29127-e8f3cu`.

The same replay against draft `.t19364-9dcc8ed1` examined 59 libraries with no closure errors and no candidates. Receipt: `20261227T131113066Z-30666-ojuynn`.

Run with `repo tools exec --light bun -- '<ticket>/🔎️block-externs.ts' '<ticket>/🗑️generated/guest-unit-graph-ae223e214c5f.json' <source-root>`. This is a bounded precheck, not Rust name resolution: it checks `semio_*` names, not renamed non-`semio` externs such as `pack`, nested paths such as `schema::inferences`, generated macro expansions, or type correctness. Source closure respects the supplied Wasm cfg at module boundaries, but lexical scanning does not fully evaluate cfg attributes on individual items. The graph predates current source and manifest changes; new units and feature changes require a fresh graph. No native compiler or product file was run or changed.

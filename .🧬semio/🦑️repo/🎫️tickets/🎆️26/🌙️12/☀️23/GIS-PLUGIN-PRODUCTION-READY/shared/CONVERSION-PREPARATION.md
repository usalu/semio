# Conversion preparation

The authored feature fixture exposed a failure: the renderer accepted a feature map while callers supplied a TOML manifest. Preparation also lost existing dependency options. The renderer now parses the manifest, preserves validated workspace dependency options, and marks dependencies optional for `dep:` and weak `?/` feature edges. Unsupported dependency keys and non-workspace definitions are rejected. The authority admission, publication checks and ownership validation remain intact.

The fixture independently checks generated TOML with Bun TOML and Ajv, including feature arrays, default features, feature gates and a second rendering. The feature edge corpus uses SQLite as an independent oracle. The three focused Bun test files passed: 8 tests and 83 assertions. The initial focused run failed on the manifest argument before the repair.

Image-export preparation encountered duplicate PDF entries when an authored target already existed outside its generated capability region. The renderer now rejects such collisions before publication. A focused regression test failed before the change and passed afterwards; the two focused suites passed 6 tests and 76 assertions. The duplicate manifest entry was removed concurrently by another worker.

## Stdio preparation custody failure

Native retry 26342 reported `cargo.preparation-custody-changed` for the mesh projection. In custody code this specific diagnostic is emitted for a published output whose current digest differs from its recorded output digest; an earlier input mismatch follows a different concurrent-edit diagnostic. The Stdio producer records each output after publication. Both full and owner-selected preparation compute the mesh source from the same `rustSource(owner, rows, ...)`; selection filters published paths and does not change generated content. Thus sequential invocations with unchanged projection inputs should write identical bytes. The diagnostic and modification time alone do not identify the later writer or establish whether projection inputs changed between invocations. No custody behavior was relaxed; identifying the writer requires the two observations or a trace of writers and inputs from that run.

Recipe observation files are read into memory and the preparation directory is removed in a `finally` block even on failure, so this completed run does not retain those files for comparison. The available output and modification time do not prove which worker wrote the projection.

## Prepared assembly module

The mounted internal test module was absent; the existing component-assembly test is a separate integration test and no moved copy was found under Stdio. Restored a small module that uses the authored registry and catalog contributions to compare prepared and regular local assembly manifests and identity, and reject duplicate and missing local definitions. Focused `repo limits` passed for both module and mount. Rustfmt was cancelled while waiting for machine capacity; Rust compilation and execution were not performed under the no-heavy-build constraint.

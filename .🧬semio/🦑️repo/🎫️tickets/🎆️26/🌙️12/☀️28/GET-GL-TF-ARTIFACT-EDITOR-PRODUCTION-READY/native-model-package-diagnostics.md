# Native glTF package diagnostics

The source-matched fleet log `🗑️generated/native-gltf-current-dec30-auto-7.log` exposes an ambiguous `ValueError` in direct member retained work, missing unit-valued loop terminators in direct-member and image-URI tests, and a missing `JsonReadSource` import. Those visible errors were corrected in the corresponding package Rust files.

The compiler reported 18 errors, but only 11 diagnostic locations are in the captured tail; E0425 appears only in the final error-code summary. A fresh full capture and native test run are required to identify the remaining errors and validate these changes. No duplicate compiler invocation was started while the coordinator owns the build queue. Repo preflight did not return and was cancelled.

## Export completeness dependency

The schema crate at `🚪️io/📝️text/📸️snapshot/🧪️serde-oracle/📦️packages/🦀️rust` mounts the export module that owns `snapshot-complete.rs`. Its `testing` feature now enables the optional `semio-framework-job` dependency, and its own test builds receive the same dependency through dev-dependencies. This preserves the existing `cfg(any(test, feature = "testing"))` boundary. The manifest path is 169 Unicode characters and 242 UTF-8 bytes; the snapshot source path is 137 characters. Feature declarations were checked directly. No Rust build was started to avoid duplicating the coordinated fleet run.

The glTF workspace lock initially lacked the model-schema dependency entry. It was updated concurrently before the guarded targeted edit; `repo tools exec --light python3` and `tomllib` confirmed one sorted `semio-framework-job` dependency in that package and one job package at version 0.1.0. The guarded write did not execute, preserving the concurrent lock update.

# Geometry and native app law verification (2026-11-28)

## Geometry

The language-agnostic example-geometry-3d-1 Python oracle passed through repo test-file on g1-m01. NumPy 2.5.0 and SciPy agree with all 26 committed expectations across nine examples. The dry run identified the managed Python oracle.

All nine per-example TypeScript test files passed through repo test-file: 35 tests, zero failures, zero skipped. The fleet ran five files and the remaining four ran locally when no other machine had headroom. These tests and the independent SciPy oracle check committed geometry expectations; this does not establish that the current Rust procedural runtime or browser produces those results.

## Native app laws

No current native app-law pass was established. Existing generated test-generation3d-app-laws-run36.log shows Rust compilation failed with a SnapshotProjection-derived preparation factory trait error. phase-law-4.log records a separate exact Cargo build failure from no space left on device, and phase-law-5.log was cancelled after a missing caching.daemon.service-required error. These historical failures do not establish the current source state. A separate component build is already running, so no duplicate heavy build was launched.

The workspace graph has no sealed generation; a project-list request failed during graph admission. Fleet and leases were inspected before testing; no held lease was interrupted.

# CAD mesh export test API repair

## Scope and changes

Repaired test-only API drift found by Rust test run `20261226T204323538Z-96451-41rgb7`. The mesh edge integration test still uses `IoEntry` for legacy codec hops and now uses the current `ComposerEntry` plus `ErasedComposeSource` for BREP/STEP composer hops. Those test functions use the first-party `async_test` macro and await the composer futures. Diagnostic codes are read through `FaultCode::as_str()`. The DXF third-party reader test uses the same supported async test macro; its face count, layer, and coordinate oracle assertions are unchanged.

No runtime source, manifest, or installed rc5 file was changed.

## Evidence

- Current Composer API source defines `ComposerEntry { writes, reads, compose }`, `ErasedComposeSource { dialect, payload }`, and a future-returning compose function in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📥️lifted/🚪️io/🦀️.rs`.
- Current BREP edge declarations expose `ComposerEntry` arrays: STEP export reads the semio BREP dialect and writes STEP; STEP import reads STEP; BREP-to-mesh writes the semio mesh dialect. The updated selectors follow those declared directions.
- The neutral mesh fixture remains the four-vertex tetrahedron. The existing STEP test asserts the returned point set and signed volume (`1.0`); the DXF oracle asserts two 3D faces, the sanitized layer name, and the nonzero third-corner coordinate.
- Current test-only source SHA-256 values:
  - `mesh/.../export/🧪️tests/🔬️edges/🦀️.rs`: `87366abca73e4a9fa9655824cb0abfe0462e0374c5a8699a3045b0d1ee918684`
  - `mesh/.../export/.../dxf/.../🧪️tests/🔬️unit/🦀️.rs`: `9277a7006d2d726664156871076f62f74591a662f728fd15ca7cd3f53c011a44`

## Validation state

The original fleet run provides the compile diagnostics. Static source checks passed in repo run `20261226T211102338Z-64147-j3t3tr`: the test selectors match the current Composer API and the DXF oracle assertions remain present. A follow-up `rustfmt --check` was submitted through `repo tools exec --light` but cancelled while waiting for capacity; it did not modify source. No Rust test or local Cargo job was started because the rc5 production Cargo compile owns the available capacity. The repaired Rust integration test therefore still needs the owning fleet run to compile and execute before it can be marked passing.

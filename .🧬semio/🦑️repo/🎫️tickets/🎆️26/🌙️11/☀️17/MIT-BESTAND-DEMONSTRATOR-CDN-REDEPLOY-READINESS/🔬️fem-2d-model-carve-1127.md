# FEM 2d model source-boundary carve (2026-11-27)

Problem: `semio-s-artifact-fem-2d-model` reached 29 files / 264502 bytes (limit 32 / 262144); admission refused the FEM browser release build. The limit was not raised.

## Carve (mirrors the existing 3d split)
Two new crates, taxonomy folders under `.../🌐️any/🧬️schema/`:
- `semio-s-artifact-fem-2d-diff` at `🔺️diff/📦️packages/🦀️rust`: schema diff (`🔺️diff/🦀️.rs`, `🏋️loads`) plus `io::text::diff` and `io::binary::diff`. No source file moved, only crate manifest and lib wrapper added.
- `semio-s-artifact-fem-2d-guards` at `🛡️guards/📦️packages/🦀️rust`: shared mutation guards (they return `MutationOutcome<Fem2dDiff>`, so they must sit above diff).
- Orphan rule: `Keyed` impls for the foreign row types (element, load, section, support, load case, region, combination, combination term) moved into the model `🏗️structure/🦀️.rs` (as in 3d); diff deltas use `key: String = keyed`.
- Model lib drops the diff, guards and io diff modules and two unused `extern crate`s.

## Registration
- `◻️2d/Cargo.toml`: workspace members and `workspace.dependencies` for both crates.
- Dependents (229 files rewritten to `semio_s_artifact_fem_2d_diff::` / `semio_s_artifact_fem_2d_guards::` paths, no shims) and their Cargo.toml: load, load-2, material, boundary, analysis, mesh, mesh-topology, mesh-regions, mesh-elements, mesh-sections, io, snapshot-tests, mutations, editor, editor-interaction, editor-commands, fem-2d top crate.
- `📋️build-owners.json`, `◻️2d/Cargo.lock`, `🧊️3d/Cargo.lock`, `🌎️hub/Cargo.lock` list both crates (written by the repo tooling during the runs).

## Sizes (source closure incl. include_str)
| crate | files | bytes |
|---|---|---|
| model | 23 | 179272 |
| diff | 7 | 67860 |
| guards | 2 | 17863 |

All under 32 files / 262144 bytes.

## Verification (repo cargo, prototype, shared)
- `check --lib`: model, diff, guards and all 16 dependents OK.
- `check --tests`: all dependents OK except `semio-s-artifact-fem-2d-mutations` lib test, whose only 3 errors are `os_spr::protocol_laws` missing (feature `protocol-laws` of `semio-os-kernel` is not enabled for that crate when checked via `-p`; it comes only through feature unification of the results-config crate, which currently fails on an unrelated `semio-plugin-document-media` error). Pre-existing, not caused by the carve.
- `test -p semio-s-artifact-fem-2d-snapshot-tests`: all 17 `diff_tests` pass plus roundtrip, write_pack, examples. 6 native/identity/load tests fail with "native decoding canceled" in `semio-framework-test-original-snapshot-owners` (original receiving/cancellation owner), unrelated to diff or guards.
- Full FEM release build not run, as instructed.

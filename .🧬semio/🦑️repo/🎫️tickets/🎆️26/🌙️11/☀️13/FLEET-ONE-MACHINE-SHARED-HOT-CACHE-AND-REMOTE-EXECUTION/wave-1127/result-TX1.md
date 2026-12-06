ready to land: /Users/ueli/semio-wave-sp/1204/TX1/a/stage (queued TX1a), then /Users/ueli/semio-wave-sp/1204/TX1/b/stage (TX1b, after TX1a)

# TX1: test-only crates out of production dependency graphs

## Finding: TC3 overstated the problem
TC3 counted edges grep-wise. Of 386 normal edges from non-test-role crates to role=test crates, 270 are `optional = true` behind a `testkit` feature (not compiled unless enabled), and 116 come from test crates whose own role is not "test" (`*-tests`, `*-laws`...). A feature-aware resolver (Python tomllib, mini cargo feature resolution; work/resolve.py) over hub, `*-component` and product roots finds the real production leaks: ~18 manifests (fixtures into gltf-editor/gif-schema-2/tiff/pdf-io-export/pdf-testkit/architect-inferences/puzzle-2d/5d; os-store-test-support into 6 procedural-3d crates; value-testing-admission into sequence-editor; original-snapshot-owners into wfc sqlite-bitmap; store-testing-doubles into wgpu-native-probe). Manifests are hand-authored (no generator emits them), so the stages edit manifests directly. N9b does not cover these edges.
Note: the 4933 real manifests exclude 133 copies under `.🧬semio/` that TC3's count of 5066 included.

## Stage a (20 files)
18 edges moved (or de-duplicated where a dev-dependency already existed) from `[dependencies]` to `[dev-dependencies]`; `use ...fixture_text` in puzzle 2d and 5d `🦀️.rs` gated with `#[cfg(test)]`. No Cargo.lock change (kind only).
## Stage b (12 files, after a)
8 test helper crates marked `role = "test"` (job-testing-caller, os-store-test-support, os-store-testing-{doubles,fixtures,prelude}, plugin-testing-{acceptance,instance-laws,laws}). The existing `testkit-leaks` law (called by `verify dependencies`) now also flags any taxonomy test-only crate in a normal/build table, allows optional ones only behind `testkit` or a `*-testing` feature, and treats harness/oracle/fixture crates as test crates. EN/DE text updated. Python tomllib oracle `🐍️.py` beside the test; tests: unit cases, hostile git checkout agreement, repository agreement.

## Proof (proof clone, nightly-2026-07-20, private target, nice 15, empty wrapper)
- Law: live tree 9 leaks (only role=test targets), with a+b 0 (work/law-before.json, law-after.json). Oracle agrees with scanner on the hostile fixture and on the repository; 5 new/unit bun tests pass. The repository-wide "no production manifest" test timed out at 120 s in the untracked clone (git ls-files), not rerun with a longer timeout.
- `cargo check --lib` exit 0: sequence-editor, gif-schema-2, tiff-mutations, gltf-editor + mut-any-4, pdf-io-export + pdf-testkit, architect-inferences, wfc sqlite-bitmap, puzzle-2d, procedural-3d editor-config/io-text/viewer-config. `--tests` exit 0: sequence-editor, gif-schema-2, sqlite-bitmap, procedural-3d. Not proven: puzzle-5d lib (fails in `semio-os-store-space-schema`, MutationLeaf project.json pair, a dependency not touched by the stage; same edit as puzzle-2d which passes), puzzle-2d tests (needs `geo-types`, not in the offline registry). wgpu-native-probe not checked.
## Measurement (hub workspace, `cargo build --release --unit-graph`, `cargo tree -e normal`)
- semio-hub-wfc-component: units 1207 -> 1201, normal packages 942 -> 936 (removed the six value-testing/trace/snapshot-owners test crates).
- semio-hub-stdio-mesh-component: units 837 -> 835, packages 636 -> 634 (test-fixtures, process-routing-workspace).
- semio-hub-flow-component: no test crates reached before; unchanged.
Production compile shrinks by about 0.5% of units for the affected components; the 2,900-3,300 root claim did not hold.

## Left to owners (class a / not changed)
pdf-testkit mirror re-exports (6 pdf-mut/snapshot crates), gif-fixture-tests, txt/xml/json/deflate/las/png/dxf/avi/md/mp4 `*-tests` with production exports, 5 `*-mutation-bridge` tools using test-mutation-inventory, energy-model-examples and energy-epw using the BESTEST engine, cad-editor-fixture-* and sourcing-curation-history-* (test crates by function, role library). Still optional/gated: job -> job-testing-caller, value -> effect-bank (reached only when a test crate enables `testkit`/`law`; `semio-os-kernel` `protocol-laws` enables `snapshot-clone/law`, so a production crate enabling that feature would re-leak).
Incident: an early `cargo metadata` against the live root added 52 lines to the live `Cargo.lock` (peer crate sync); coordinator said leave it.

# brep-representation split (2026-11-30)

## Root cause
`semio-framework-3d-brep-representation` compiled 4003 active lines in its lib (limit `maxActiveLines` 4000, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json`, counter `limitsMeasureCrateV1` over `readRustSourceClosureV1`, the compile admission's own). Lib breakdown (non-test, comment/blank-free): `🔖️contract` ~2050, `🕸️topology` ~840, `🏟️arena` ~170, `🚨️error` ~90. The coordinator's one-statement collapses were only a stopgap. With tests the closure was 4486.

## Fix (taxonomy carve, no file moved)
The `#[path]`-mounted folders already followed the domain taxonomy, so two of them became their own crates in place (same pattern as `➰️curve`, `🏄️surface`, `〰️polynomial`):
- `semio-framework-3d-brep-arena` at `📸️representation/🏟️arena/📦️packages/🦀️rust` (lib path `../../🦀️.rs`): generational `Store`, typed ids. `define_id!` now expands to `$crate::ArenaId`; added `extern crate semio_framework_value_derive as value_derive;`; one docstring link to `crate::topology::Body` made plain text. Dev-deps copied for its tests (async-macros, geometry, pack-json, value-control-contract, testing-support, serde_json); its tests still `include_str!` the topology fixture by unchanged relative path.
- `semio-framework-3d-brep-contract` at `📸️representation/🔖️contract/📦️packages/🦀️rust`: neutral kernel contract (deps vector, tolerance, curve, value, value-derive); got its own `extern crate ... as value_derive;`.
- `semio-framework-3d-brep-representation` keeps `🕸️topology` + `🚨️error` and re-exports explicitly in `🦀️.rs`: `pub use semio_framework_3d_brep_arena as arena; pub use semio_framework_3d_brep_contract as contract;`. All ~30 client crates keep `representation::arena::` / `::contract::` paths, so no client Cargo.toml needed a change (they only depend on representation). `crate::arena::...` inside topology resolves through the re-export. Crate docs and `description` updated.

### Files
- new: `🏟️arena/📦️packages/🦀️rust/Cargo.toml`, `🔖️contract/📦️packages/🦀️rust/Cargo.toml` (under `$B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation`)
- edited: `$B/🦀️.rs`, `$B/📦️packages/🦀️rust/Cargo.toml` (+2 deps), `$B/🏟️arena/🦀️.rs`, `$B/🔖️contract/🦀️.rs`
- `🧰️framework/Cargo.toml` (2 members, 2 `workspace.dependencies`)
- `🧰️framework/🔨️modules/🧊️3d/🧪️tests/🔬️rust-package-commands/🟦️.ts` (`SEMIO_FRAMEWORK_3D_PACKAGES` +arena, +contract so the 3d test/lint commands cover them)
- lockfiles via `cargo update --workspace --offline` (adds exactly the two packages and the two representation dep edges): `🧰️framework/Cargo.lock`, `🌎️hub/Cargo.lock`, `✏️s/Cargo.lock` and ~55 plugin/dev/bridge `Cargo.lock` files that list representation. Six lockfiles could not update offline (missing registry crates `bzip2`, `json`, `multiversion`, `geojson`, `calamine`: docx, sequence artifact, animate bridge, gismap, forms artifact) and will refresh on their next online build. An unrelated ticket lock (`GET-PROCESS-WORKING-END-TO-END/kernel-unit-harness/Cargo.lock`) was touched by my loop and restored byte-for-byte from the index.
- Not touched: `📋️build-owners.json` (does not list vector/tolerance/surface either; generated).
- `SEMIO_FRAMEWORK_*` plugin allowlist (`plugin-architecture/🟦️.ts`) not changed: plugins depend on representation only.

## Verified
- `repo limits 📸️representation` after the split: representation, arena, contract no longer listed (under 80 % of 4000; contract is the largest at ~2050 lib lines). Remaining flag in the folder: `semio-framework-3d-brep-curve` (below).
- Lockfile gate rows (`not in Cargo.lock`) disappeared after the lock update for framework.
- Compile check NOT yet done: `repo capacity run --memory=3072 --cpu=2 -- cargo check -j 2 -p arena -p contract -p representation --tests` is queued (log `$T/🗑️generated/brep-split-check.log`) but the capacity queue is head-blocked by a 3500 MB request (pid 83499, "past the wait limit") that cannot be admitted with 4.1 GB available and a 2 GB floor; my 1536 MB measurement (pid 91010) is also queued behind it. Whoever sees `Finished` in the log has the answer; any error in it is mine to fix.

## Neighbours near the limit
The gate measures what compiles: lib/bin/build under host and wasm32, and (for `cargo test`) the lib-test harness. Test-inclusive closure of the hub's whole dependency closure (`brep-split-closure.json` in `$T/🗑️generated`, includes dev deps) top by max-entry lines; most of these only exceed 4000 as test harness, which `repo cargo` of the hub does not compile:
1. semio-s-artifact-stdio-ifc4x3-mvd 6658 (test)
2. semio-s-artifact-stdio-ifc-4x3 5767 (test)
3. semio-framework-mesh-engine 4871 (test)
4. semio-s-artifact-stdio-pdf-testkit 4562 (test)
5. semio-framework-3d-brep-representation 4486 (test; now fixed)
6. semio-s-artifact-stdio-ifc4x3-evaluator 4463 (test)
7. semio-framework-3d-brep-intersect 4417 (test)
8. semio-plugin-reactor-lifecycle 4387 (test)
9. semio-s-artifact-stdio-pdf-mut-family-11 4384 (test)
10. semio-os-store-sync-native 4332 (test)
Closest in LIB (non-test) terms from the same run: semio-framework-3d-brep-native-registry 3995 (5 lines from refusal), semio-framework-3d-brep-solid-transaction 3970, semio-s-artifact-stdio-pdf-native-save 3961. These two brep engine crates and the others in the 3d brep tree (tessellation 3873 test, queries 4269 test, engine 4214 test) are the next to break the hub build with any growth; native-registry should be split next (next carve: its `🧮️spline-construction` sibling already shows the pattern). `semio-framework-3d-brep-curve` is 4156 test-inclusive (lib below the limit): `cargo test -p semio-framework-3d-brep-curve` will be refused until its `✂️curve-ops` (928) / `🪢️bspline` (707) are carved out the same way. The precise lib-only top 10 (`libLines`) from `$T/brep-split-measure.ts` is queued behind the same capacity block (output `$T/🗑️generated/brep-split-closure2.json`); rerun `repo capacity run --memory=1536 --cpu=1 -- <bun> $T/brep-split-measure.ts $T/🗑️generated/brep-split-metadata.json` once admitted.

## Wasm
No wasm rebuild needed for the split itself; hub/plugin wasm builds pick up the new crates on the next build.

## Open items
- Compile result of the three crates (queued, see above).
- Carve `semio-framework-3d-brep-native-registry` (3995) before it stops the hub build; carve curve test closure.

## Update: lib-only top 10 of the hub closure (normal+build deps, 1384 crates, policy counter, max over lib/bin/build host+wasm32)
1. semio-framework-3d-brep-native-registry 3995
2. semio-framework-3d-brep-engine 3981
3. semio-framework-3d-brep-solid-transaction 3970
4. semio-s-artifact-stdio-pdf-native-save 3961
5. semio-framework-mesh-engine 3856
6. semio-framework-3d-brep-intersect 3839
7. semio-s-artifact-stdio-ifc4x3-mvd 3822
8. semio-ui-contract-values 3699
9. semio-s-artifact-stdio-xlsx-base-model 3686
10. semio-framework-3d-brep-tessellation 3600
(measured before the split; representation no longer appears.) Three crates are within 40 lines of refusal: native-registry (5), engine (19), solid-transaction (30).
Compile check still queued (log brep-split-check.log), blocked behind the 3500 MB request.

# brep native-registry and solid-transaction carve (2026-11-30)

Nothing was compiled (memory exhausted: no cargo, rustc or test runner). Only `repo limits` (light) and text checks ran. Treat the compile check below as pending.

## Root cause
`semio-framework-3d-brep-native-registry` counted 3995/4000 lines. Every module is an `impl BrepRegistry` block, so the orphan rule forbids moving any module into a crate below the registry as-is. A carve needs either free-standing code or an upward crate that adds the operations as an extension trait.

## Carve 1: registry (3995 -> about 3050)
New crate `semio-framework-3d-brep-native-face-publication` (`$R/🧿️face-publication`, `$R` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry`). It sits above the registry and mounts the existing folders by `#[path = "../..."]`, so no file moved:
- `📐️polygon-face-publication` (with `🔁️mapped-boundary`) and `🪷️conic-face-publication`, about 940 lines.
- Each `impl BrepRegistry { ... }` became a public extension trait plus a `pub(super)` private-helper trait, with bodies unchanged: `PolygonFacePublishing`, `MappedPolygonFacePublishing`, `ConicFacePublishing` (private: `PolygonFaceSteps`, `MappedPolygonFaceSteps`, `ConicFaceSteps`). The public types `PolygonFacePublication`, `PolygonSectionSet`, `SECTION_FACE_LIMIT`, `ConicFacePublication` and `SectionPlan` are re-exported from the crate root.
- Registry (core) changes: removed the two `mod`/`pub use` pairs from `$R/🦀️.rs`. Moved `conic_face_boundary` into `🗃️session-state` because five core modules call it. Raised visibility to `pub` for `AnalyticTransform::map`, `PolygonWirePublication::{set_tolerance, face_boundary, transfer_polygon_wire_boundary}` and `plan_perforated_profile_extrusion`.
- The original paths cannot be kept by re-export (it would be a dependency cycle). The only client is the engine (`⚙️engine/🦀️.rs`, `📮️native-publication`). It now imports the three traits and re-exports the five types from the new crate, so every downstream path through `semio_framework_3d_brep_engine` is unchanged. The engine gained 2 lines and one dependency.

## Carve 2: solid-transaction (3970 -> about 3180)
New crate `semio-framework-3d-brep-solid-conics` (`$R/🏗️solid-transaction/🌀️conic-family`) sits below solid-transaction and is re-exported from its root (`pub use`), so all paths are unchanged:
- Mounted over existing folders: `🪷️conic-face-draft`, `📐️conic-section` (with `📈️open-conic`) and `🕳️circular-opening-offset`, about 735 lines.
- New file `🏗️solid-transaction/🧱️slot-funding/🦀️.rs` holds `store_demand`, `store_insert`, `topology_slot_depth`, `remove_topology_slot` and the `each_entity!` macro. They were cut from the solid-transaction root, which the moved modules need.
- `opening_member` and `CircularOpeningOffset::orientation` became `pub` (`📐️rectangular-extrusion` now imports them from the root).

## Not carved: brep-engine (3981, now 3983)
No obvious split. `📮️native-publication` (585 lines) and the other session modules are `impl Brep` blocks, so they hit the same orphan rule. The cheap fix is an extension-trait crate like carve 1. Do it only after carve 1 compiles, to avoid several blind refactors at once. Its test closure is already 4216, so `cargo test -p semio-framework-3d-brep-engine` is refused independently of this work.

## Registration
- `🧰️framework/Cargo.toml`: members `🧿️face-publication` and `🌀️conic-family`; `workspace.dependencies` `semio-framework-3d-brep-native-face-publication` and `semio-framework-3d-brep-solid-conics`.
- `🧰️framework/🔨️modules/🧊️3d/🧪️tests/🔬️rust-package-commands/🟦️.ts`: both names added to `SEMIO_FRAMEWORK_3D_PACKAGES`.
- Dependencies: engine `Cargo.toml` +native-face-publication; solid-transaction `Cargo.toml` +solid-conics.
- Lockfiles were edited by script (offline, text only, no cargo): the new `[[package]]` blocks and the extra edges (engine -> face-publication, solid-transaction -> solid-conics) went into all 23 to 24 lockfiles that list engine or solid-transaction. These include `🧰️framework`, `🌎️hub`, `✏️s`, the plugin, dev and bridge locks, and the ticket scratch lock `GET-PROCESS-WORKING-END-TO-END/kernel-unit-harness/Cargo.lock`. That last one depends on the engine by path, so it needs the entry. If cargo disagrees with any block, `--locked` fails at once and `cargo update --workspace --offline` repairs it.
- Scripts (inputs, kept): `🗑️generated/registry-carve-traits.py` (impl-to-trait converter, run once, not rerunnable) and `🗑️generated/registry-carve-locks.py`.

## Measured with `repo limits` (the repo's counter)
`repo limits .` on `$R` reports "nothing near or over" (80% = 3200 per compile unit; 5 compile units: registry, face-publication, solid-transaction, solid-conics, spline-construction). Raw file lines: registry about 3050, face-publication about 1020, solid-transaction about 3180, solid-conics about 830. Registry therefore sits at about 76%, short of the 3000 target; the next cohesive 100-line carve is `🧺️compound-publication` (self-contained, but needs its own trait or crate). Engine on its own folder still reports OVER 4216 in test mode (before: 4214).

## Compile check (for the coordinator, run from `🧰️framework`)
```
cd /Users/ueli/Documents/semio/🧰️framework && repo capacity run --memory=3072 --cpu=2 -- env CARGO_TARGET_DIR=/Users/ueli/t/src-e2e CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo check -j 2 --offline --locked -p semio-framework-3d-brep-solid-conics -p semio-framework-3d-brep-solid-transaction -p semio-framework-3d-brep-native-registry -p semio-framework-3d-brep-native-face-publication -p semio-framework-3d-brep-engine
```
Then the hub with the same env: `cargo check -j 2 --offline --locked --manifest-path 🌎️hub/Cargo.toml -p semio-framework-3d-brep-engine`. Warnings (unused imports left in the registry or solid-transaction roots) are expected.

Likely errors if any, all mechanical:
- A name missing in the face-publication root imports (it carries a trimmed copy of the old registry header).
- A privacy error on a core item the moved modules touch (`E0624`/`E0616`): make that item `pub`.
- A trait method not in scope in the engine's `native-publication` (the three traits are imported in `⚙️engine/🦀️.rs`).
- In solid-conics: a `super::` name that lived in the old solid-transaction root.

## Wasm
Needed: no source change reaches an app crate except through the engine re-exports (paths unchanged). Plugin wasm builds pick the crates up on their next rebuild; `rebuild-sourcing-retry.sh` needs no change.

## Open items
- Compile check (above).
- Registry could drop below 3000 with `🧺️compound-publication`; engine and the test closure of `semio-framework-3d-brep-curve` remain as in `brep-representation-split-2026-11-30.md`.

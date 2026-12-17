# Process3d Brep API Port (2026-12-15)

## Findings

The brep engine (`framework/.../brep/engine`) no longer has `precise_volume_sync`, `capsule_prism_sync`, `lumps_sync`, `top_entry_bore_sync`, `screw_outer_sync`, `nail_outer_sync` or `Brep::annular_drill_tolerance`. Neither HEAD nor the working tree defines them; the only copies are in `.cache/f/lost/*`. The engine now exposes budgeted plan/publish APIs plus `representation()`, `geometry_solid()`, `live_solid_primitive()` and `merge_representation(Body)`.

Three framework files that implemented the dropped operations are untracked and unwired (not declared by any `mod`): `brep/engine/native-registry/screw`, `brep/queries/analysis/lumps`, `brep/operations/solid-boundaries/pointed-bore`. They are other agents' in-flight work and were left untouched. `build_pointed_bore` and `build_bored_box` are gone from the registry.

## Port

New process3d-owned module `p3d_slot_boundaries::kernel_shapes` at `process3d/🔨️modules/📐️slot-boundaries/🧰️kernel-shapes/`:

- `ProcessKernel`: an extension trait on `Brep` with the six `_sync` methods, built only on the public engine surface (`merge_representation`, `representation`, `geometry_solid`, `live_solid_primitive`, `extract`).
- `annular_drill_tolerance()` (`Tol::DEFAULT`) replaces `Brep::annular_drill_tolerance()`.
- Process-owned copies of the screw/nail builders (`🔩️fasteners`), the lump splitter (`🪓️lumps`) and the pointed-bore boundary (`🕳️pointed-bore`).
- Through bores are cut with a cylinder Boolean, because the exact bored-box builder is gone.
- Compound volumes fall back to the 1e-6 `volume_sync`.

Callers (`machine-planning/**`, `twist-drill`, `spot-weld`, `tap`, `annular-drilling`, `blind-rivet`, `move-member`, `tree/evaluation`, `kernel-replay/**`, unit tests) now import from `p3d_slot_boundaries::kernel_shapes`. The `inferences` and `kernel-replay` crates gained a `p3d-slot-boundaries` dependency. The process3d workspace gained path deps on 11 `semio-framework-3d-brep-*` crates.

## Second pass (exact ports, no degraded semantics)

- No fleet implementation is wired into the engine (`screw`, `lumps` and `pointed-bore` are untracked and unreferenced by any `mod`), so the process3d-owned `kernel_shapes` trait is kept with 1:1 ports of the lost code.
- Through bores are built from `BoreBoundary::from_profile` (the public `semio-framework-3d-brep-boolean-certified` crate) with the lost boundary-to-body builder. The cylinder Boolean is gone.
- Blind bores use the copied `PointedBore` builder. The stock proof now requires an exact analytic box (`live_solid_primitive`, all faces planar), replacing `live_translatable_box`.
- `precise_volume_sync` is now `&mut self`. It sums per-solid 1e-8 volumes over `explode_sync` members in raw-index order, as the lost compound path did, then disposes the member handles. There is no `volume_sync` fallback.
- Ported `OpenBoreCertificate`, `topological_open_bore` (via the engine's `certify_bore_stock`) and `matches_open_bore`. Callers in `recipe-adapters`, `tap-planning`, `blind-rivet-planning`, `kernel-replay/evaluation` and the tests now import them from `kernel_shapes`.
- Also ported `frustum_prim_sync` (another dropped method, used by kernel-replay). It builds a `ConicalFrustum` boundary body, centred as before; equal radii use a cylinder.
- Added `brep_snapshot_for_frustum` and its match arm in snapshot `brep-converters`, because another agent's new `WorkingSolid::Frustum` variant broke that match.
- New native tests in `kernel-shapes/tests`, all against analytic values: capsule volume, screw and nail volumes, through-bore and blind-bore volumes plus certificate, and lumps split. They are written but not run (see below).

## Verification

- `check -p p3d-slot-boundaries` (second pass, with the exact bore ports): exit 0. The earlier clean check was before the exact bore, open-bore and frustum ports were added.
- `snapshot-converters` passes after the Frustum arm.
- In the last full run, `semio-s-artifact-process-process3d-model` failed with 179 errors from in-flight records and schema changes (`MeasureRecipe.orientation`, `Capability.description`, `semio_framework_schema_registry` unresolved, non-exhaustive `ProcessMeasure`). That blocks `machine-planning`, `kernel-replay` and `inferences`, which were therefore not type-checked after the second pass.
- A later run covering the wasm crate plus those three stopped earlier, at a generated-source producer: `mutation-schema-document-index` failed with `Cannot find package 'ajv'` from `framework/products/os/modules/dsl/derive/tests/rust-pack`. This is environmental (node dependencies missing after the image rebuild), so the wasm crate set and the new unit tests could not be run.
- `--all-targets` also fails earlier in the framework crate `semio-plugin-testing-laws` (other agents' work).

## Third pass

- Frustum cone convention (checked against the semio-brep snapshot to Surface bridge): `BrepSurface::Cone.origin` is the apex and `radius` is informational (0). The engine `Surface::Cone{frame,half_angle}` has its frame origin at the apex, with `half_angle = atan2(large - small, height)`. `brep_snapshot_for_frustum` now emits apex origin, axis +Z (bottom < top) or -Z (bottom > top), radius 0 and `|top - bottom|.atan2(height)`. Equal radii use the cylinder snapshot.
- Re-running `check -p ...-model`, the machine-planning, kernel-replay and inferences checks, and `test -p p3d-slot-boundaries` was blocked by the environment. Generated-source producers fail with `Cannot find package 'jsdom'` (assets-build). The earlier `ajv` failure persists too. `node_modules` holds only `@semio-tech` and three `semio-framework-*` symlinks, with no `ajv`, `jsdom` or `.bin`, so cargo never reaches rustc. The 179 model errors were not re-classified, and `repo dependencies ensure` was cancelled with SIGTERM when I tried it.

## Fourth pass (deps restored)

- `test -p p3d-slot-boundaries`: 4 of 4 native tests pass (capsule, screw/nail, through and blind bore plus certificate, lumps), all against analytic volumes. One real bug was fixed on the way: an eagerly evaluated `then_some(rings[7+face])` indexed out of bounds in the through-bore body builder.
- `check -p ...-model` still fails with 180 errors. They are not brep-API skew. They come from the fleet's in-flight redesign of `snapshot/🪚️machines-and-catalogs` (Dec 14 19:45), which added `CatalogText`, `ParameterUnit`, `RuleOperand`, `Comparison`, `RuleSeverity`, `PlacementQuantity`, `DiscOrientation` and `CapabilityRule` as a struct. It also added the fields `description` and `duration`, `MeasureRecipe.orientation` and `ProcessMeasure::Countersink`, and removed `generic_machines()`. HEAD defines `generic_machines()` there; neither HEAD, the working tree nor `.cache/f/lost` defines a replacement. The consumers are stale: the model `snapshot`, `io/sqlite`, `io/binary`, `inferences`, editor tests and `semio_framework_schema_registry` (unresolved in the model Cargo).
- Per-category count: 60 trait-bound errors, 71 missing-field initializers, 13+4 unresolved paths, 7 missing fields, 5 trait-signature mismatches, 2 non-exhaustive matches. I did not touch these: the generic catalog content has no source to port, and any fix would revert or invent fleet design.
- `machine-planning`, `kernel-replay` and `inferences` depend on `model`, so they cannot be type-checked until the catalog migration lands.

## Fifth pass (six more dropped engine methods)

Ported 1:1 from the lost engine copies into `kernel_shapes`, adapted to the public API (private scratch `Body`, `merge_representation`, `certified` validation):
- `countersunk_bore_sync`: `CountersunkBore` boundary (copied from the untracked framework file) built by a generic loop/face builder (11 vertices, 17 edges, rings [4x8,1,1]), after re-proving the through-bore with `topological_open_bore`.
- `annular_drill_sync`: exact-box stock check, `BoreBoundary::from_profile` for the outer workpiece, and a `make_cylinder` plus `transform_solid_in_place` core, returning `[outside, core]`.
- `bent_sheet_prism_sync` and `band_saw_piece_prism_sync`: edge/arc profile prisms through a shared `profile_prism` (`make_planar_face_from_wire` plus `extrude_face`).
- `convex_polygon_prism_sync`: private `Brep` (`planar_face_from_points_sync`, `extrude_sync`), then merge of its representation.
- `convex_prism_outline_admitted` is now a free function. `kernel-replay/evaluation` calls it directly.
- New native tests compare against analytic values: shoelace polygon volume plus rejection of a clockwise outline, annular sector plus flanges, circular segment, countersink frustum mouth, and annular core and workpiece volumes.

`test -p p3d-slot-boundaries`: 9 of 9 pass.

`check -p machine-planning -p kernel-replay -p inferences` (lib): exit 0. This completes the type-check for all process3d crates that used the dropped brep API. `--all-targets` (test constructors, edited by another agent) was not part of this run.

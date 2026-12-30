# 🎯️ 183 Stepped classification, screening and coincidence (design package P5)

Listed in `apply-all.sh` after 182; `--check` passes (104 patches). Not compiled, no Rust run. Edited Rust parses (rustfmt). The TypeScript oracle passes (run under Node through a `bun:test` shim; `bun` is not installed here).

**The signatures below are final.**

`BOOL/🦀️.rs` gets `mod point_probe;` and `use point_probe::PointProbe;`, so any module of the crate reaches it through `use super::*;`. Do not declare it again.

```rust
pub(crate) struct PointProbe;                       // 🎯️point-probe, the only point-in-solid
impl PointProbe {
    pub(crate) fn new(body: &Body, solid: SolidId, point: Pnt3, tol: f64) -> Self;
    /// One (point, face) test. `None`: more to do. `Some`: the verdict, call no more.
    pub(crate) fn advance(&mut self, body: &Body) -> Option<Result<PointClassification, KernelError>>;
    pub(crate) fn close(&mut self) -> bool;          // StagedOperation::close ladder rules
}

pub(crate) struct Containment;                       // ⚡️fast-paths: probe points of `inner` against `outer`
impl Containment {
    pub(super) fn new(body: &Body, inner: SolidId, outer: SolidId, tol: f64, strict: bool) -> Self;
    /// One face of `inner` sampled, or one `PointProbe` unit.
    pub(super) fn advance(&mut self, body: &Body) -> Option<Result<bool, KernelError>>;
    pub(super) fn close(&mut self) -> bool;
}
// solid_wholly_inside(body, inner, outer, tol) keeps its signature and drives Containment.

pub(crate) struct ScreenState;                       // ⚡️fast-paths
impl ScreenState {
    pub(super) fn new(body: &Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64) -> Self;
    /// One unit. `Some(Ok(Some(solid)))`: answered; `Some(Ok(None))`: the general engine is owed.
    pub(super) fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Option<Result<Option<SolidId>, KernelError>>;
    pub(super) fn progress(&self) -> (usize, usize); // (done, total), done monotone; total grows until the last unit settles it
    pub(super) fn close(&mut self) -> bool;
}

pub(crate) struct PairCursor;                        // 🏷️classification-and-coincidence
impl PairCursor {
    pub(super) fn new(faces_a: Vec<FaceId>, faces_b: Vec<FaceId>) -> Self;
    /// One (fa, fb) test. `Some`: every coincident pair with its alignment, in (a, b) order.
    pub(super) fn advance(&mut self, body: &Body, tol: f64) -> Option<Vec<(FaceId, FaceId, bool)>>;
    pub(super) fn progress(&self) -> (usize, usize);
    pub(super) fn close(&mut self) -> bool;
}

pub(crate) struct FaceClassification;                // 🏷️classification-and-coincidence
impl FaceClassification {
    pub(super) fn new(face: FaceId, other: SolidId, tol: f64) -> Self;
    /// The interior sample, or one `PointProbe` unit.
    pub(super) fn advance(&mut self, body: &Body) -> Option<Result<PointClassification, KernelError>>;
    pub(super) fn close(&mut self) -> bool;
}
```

## What changed

Paths under `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `BOOL` = `BREP/🛠️operations/🔀️boolean`.

- `BOOL/🎯️point-probe` (new): `PointProbe`; `local_point_in_solid` drives it (classification, containment, mesh preview).
- `BOOL/⚡️fast-paths`: `ScreenState`, `Containment`, `screen()` (the driven form). `trivial_topology_fast_path` and `box_fast_path` are gone. `solid_strictly_inside` is `Containment` with `strict`.
- `BOOL/🏷️classification-and-coincidence`: `FaceClassification`, `PairCursor`; `classify_face_against_solid` and `find_coincident_face_pairs` drive them.
- `BOOL/👁️mesh-preview-and-shell-helpers`: `solid_vertex_positions`/`solid_probe_points` became `face_vertex_positions`/`face_probe_points`.
- `BOOL/🌐️whole-spheres`: unchanged; it is one screening unit of constant detection.
- Outside P5's ownership (no other package owns them): `BREP/💡️queries/📏mass-properties` exports `face_axis_bounds` and `full_sphere_bounds` (`solid_axis_bounds` is built from them), so bounds can be a face per unit. In P7's files: `boolean_job` calls `screen()`; `BOOL/🦀️.rs` imports, the `screening` test module, `solid_volume` now test-only.

## Unit bounds

One unit is one face (bounds, containment sampling, box volume), one (point, face) test, one (face, face) coincidence test, or one interior-point search. Linear in one operand, and not split: the construction of an answer (`copy_solid`, cavity, detached shells, `make_box`), the last unit of a screening.

## For P7

- `Screen` phase: `ScreenState::new` after the operand checks, `advance` until `Some`; `boolean_job` and `screen()` then go away with `BooleanAdmission`.
- `Coincide`: `PairCursor`. `Classify`: `FaceClassification` (in place of `Option<PointProbe>` in the design's sketch).
- Import these types in `BOOL/🦀️.rs`; until then `close`/`progress` of the four cursors have only test callers (`dead_code` warnings).

## For P6

`PointProbe` as above. `solid_wholly_inside` keeps its signature; `Containment::new(body, inner, outer, tol, false)` is its stepped form (`use super::fast_paths::Containment;`). `🧵️stitch-and-cleanup` line 14 still links `trivial_topology_fast_path` in a docstring; say `ScreenState` when rewriting it.

## Tests needing a verdict

- `cargo test -p semio-framework-3d-brep-boolean` (new `screening` module: one face test per unit, stepped equals driven for points, screenings, coincidences and face classifications, progress, close at every unit; plus `differential`, `plane-cuts`, `whole-spheres`) and the `-unit-tests` package.
- Queries mass-properties tests (bounds refactor).
- `BOOL/🧪️tests/🔬️screening/🟦️.ts`; fixture `🧪️tests/🧫️fixtures/screening/🔣️.json`.

## Reviewer, please check

Compile; that `PointProbe` keeps the vote and grazing order of the former loop; that `ScreenState` keeps the order whole spheres → disjoint → containment → box, including which errors surface; that per-face bounds equal the former whole-solid bounds.

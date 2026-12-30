# 🧵️ 184 Stepped stitch and cleanup (design package P6)

Base: the stack through 183. Not compiled, no Rust run. Edited Rust parses (rustfmt). The TypeScript oracle passes (Node shim).

## Contract for P7 (`use super::stitch_and_cleanup::{StitchInput, StitchState};`)

```rust
pub(super) struct StitchInput { selected: Vec<FaceId>, operands: [SolidId; 2], protected_edges: HashSet<EdgeId>, protected_vertices: HashSet<VertexId>, tol: f64, sheet: bool }
impl StitchState { pub(super) fn new(input: StitchInput) -> Self }
impl StagedOperation for StitchState   // advance, progress (with detail), close; yields StageOutput::Solid
pub(super) fn stitch(body, input, rec) -> Result<SolidId, KernelError>   // drive_solid of the same state
```

With a private work body (P7) pass empty protected sets. The empty-selection refusal stays with the machine.

`BooleanJob`'s `Stitch` phase now calls `stitch()`: still one unit there until P7 holds the state in its phase.

## Unit bounds

One face (p-curves, edge uses, shell indexing and visit, volume, removal), one edge (weld, join, split), one `Containment` unit, one lump (assemble, dissolve), 64 arena slots (orphan sweep), one `MergeCoplanarJob` unit. Linear and not split: a weld against earlier contact points, a join against later open edges, `add_shell` of one lump, flipping one lump.

## Changed

`BOOL/🧵️stitch-and-cleanup` (rewritten; `group_shells` and `remove_solid_and_orphans` keep their signatures and drive the steps; `stitch_selected_faces`, `separate_contact_lumps`, `gc_orphan_edges_and_vertices` are gone), `BOOL/🦀️.rs` (imports, `stitching` test module), `BOOL/⏳️resumable-boolean-job` (call site), new `🧪️tests/🔬️stitching` and `🧫️fixtures/stitching`.

## Tests needing a verdict

`cargo test -p semio-framework-3d-brep-boolean` (`stitching`, `differential`, `plane-cuts`, `whole-spheres`, `screening`) and the `-unit-tests` package; `🔬️stitching/🟦️.ts`.

## Reviewer, please check

Compile; that the order of minted and deleted ids equals the former functions (p-curves → weld → join → split → shell and solid per group → voids → dissolve → outer shell → operand removal → sweep → facets); that no other caller needed the removed functions.

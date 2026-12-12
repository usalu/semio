# Kernel lumps report

## What changed
`BrepKernel::lumps(&mut self, solid: &GeometryHandle) -> Result<Vec<GeometryHandle>, BrepError>`: one NEW solid handle per edge-connected lump
(own outer shell, faces/edges/vertices deep-copied via `FaceCopier`, plus the void shells it encloses), ordered by centre of mass
(x, y, z with tolerance 1e-6) then volume. The source solid is untouched. A single-lump solid yields one copy with identical geometry.

Design notes:
- The algorithm lives in the analysis crate (`split_into_lumps`, `LUMP_ORDER_TOLERANCE`), because the engine crate was at its 4000 active-line source boundary (a first in-engine version failed with 4051/4000). `lumps_sync` in the engine is a 4-line delegate.
- `connected_lumps` (union-find over faces sharing a non-degenerate edge) is now `pub` and re-exported by the analysis crate.
- Each lump's outer shell and each void shell (from `solid.inners`) is partitioned separately. A void is assigned to the smallest lump whose outer-only solid classifies one void vertex as Inside.
- `BrepKernel` has exactly one implementor (`Brep`); the other hit (`🧪brep-kernel-HEAD.rs` in an old ticket) is an archived copy.
- Kernel box primitives span `[0,w] x [0,d] x [0,h]` (corner at the origin, not centred).

## Files
- `📐️brep/⚙️engine/🧬️kernel-contract/🦀️.rs` (trait method)
- `📐️brep/⚙️engine/🔌️brep-kernel-implementation/🦀️.rs` (delegate)
- `📐️brep/⚙️engine/🏷️validation-gate-and-labels/🦀️.rs` (`lumps_sync`)
- `📐️brep/💡️queries/🔎️analysis/🪓️lumps/🦀️.rs` (new, algorithm), `…/🔎️analysis/🦀️.rs` (module + exports), `…/🧮️topology/🦀️.rs` (`connected_lumps` pub)
- `📐️brep/⚙️engine/🧪️tests/🔭️api/🦀️.rs` (test `lumps_split_a_cut_solid_into_individual_solids_in_centre_of_mass_order`)
- `📐️brep/⚙️engine/🧪️tests/🧫️fixtures/🪓️lumps/🔣️.json` (language-agnostic cases: box dims, tool boxes `size`+`min`, expected lump count / volume / centre)
- `$T/lumps-oracle.py`

## Cases (fixture)
slab-through-cut: 2 lumps, 28 + 28 (= 64 - 8), centres x 0.875 / 3.125 · blind-pocket: 1 lump, 62 · two-parallel-slabs: 3 lumps, 28 / 24 / 28 in x order.
The Rust test checks kind, count, volume, centre, `validate_gate_sync`, tessellation (non-empty index buffer) of every lump, that lump volumes sum to the workpiece, and that the source stays intact.

## Results
- Rust: `repo capacity run --memory=5500 -- repo cargo --store=shared --configuration=prototype -- test -p semio-framework-3d-brep-engine-tests --lib -- lumps` -> 1 passed, 0 failed.
- Oracle: `uv run --with manifold3d --with numpy python lumps-oracle.py` (independent manifold3d: cut, `decompose()`, signed-tetra volume and centroid) -> PASS for all 3 cases, matching the JSON expectations (counts, volumes, centres) within 1e-4.

## Void-shell cases (added)
- enclosed-cavity: 4^3 box with an enclosed 1^3 cavity -> 1 lump, volume 63 (excludes the cavity), centre (2,2,2), `shells` = 2 (outer + void).
- cavity-then-slab-through-other-half: 6x4x4 box, cavity in x 0.5..1.5, then a slab x 3..3.5 that misses the cavity -> 2 lumps: 47 (centre x 71/47, 2 shells: carries the cavity) and 40 (centre x 4.75, 1 shell).
- Fixture rows gained `shells` (1 + void shells); the Rust test asserts `solid_shells(lump).len()`.
- Oracle now also counts shells per part (connected components of the manifold3d mesh) and all 5 cases PASS; Rust test (`... --lib -- lumps`) passes with all 5 cases.

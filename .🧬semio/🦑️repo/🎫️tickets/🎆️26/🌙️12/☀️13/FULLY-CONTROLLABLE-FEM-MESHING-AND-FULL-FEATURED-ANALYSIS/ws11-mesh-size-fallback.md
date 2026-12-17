# Workstream 11: optional per-region and per-solid mesh size (2026-12-13)

## Task 1: the global `mesh.size` now applies

`FemRegion.meshSize` (2D) and `FemSolid.meshSize` (3D) were required numbers, so `mesh.size` never took effect. Both are now optional. The effective size of a region or solid is:

1. its own `meshSize`, else
2. the document's `mesh.size`, else
3. an automatic size from the bounding box of the whole model and the `maxElements` budget, clamped to `[minSize, maxSize]`.

A `region`/`solid` size control (`mesh.sizes`) still overrides all three, as before.

### The automatic size
`semio_s_fem_mesh::automatic_size(extents, max_elements)` (`⚙️engine/🕸️mesh/📏️size-field`), dimension-neutral:
- resolution term: a twentieth of the bounding-box diagonal;
- budget term: the size at which the estimated element count (`2·A/h²` triangles for 2D, `6·V/h³` tets for 3D) equals half of `maxElements`;
- the larger of the two wins; collapsed sides count as no dimension, an empty model gives 1 m.

### One place per dimension
`Fem2dSnapshot::{inherited_mesh_size, effective_mesh_size}` and `Fem3dSnapshot::{inherited_mesh_size, effective_mesh_size}` live in the model crates (`🧬️schema/📸️snapshot/🦀️.rs`; new dependency `semio-s-fem-mesh` in both model crates). The bounding box covers all region outlines (2D) or the world corners of all solids through `FemAxis::to_world` (3D), plus all document nodes. The engine (`region_mesh_controls`, `solid_mesh_controls`), the inspection panel and the tests all call these two functions, so the inspector hint and the mesher can never disagree.

### Schema, structure, adapters (2D and 3D, hand-fixed together)
- Structure: `mesh_size: Option<f64>` with `#[value(default, skip_serializing_if = "Option::is_none")]`.
- JSON schema (`🧬️schema/🔣️.json`, the snapshot and diff copies, create/replace/change region and solid mutation schemas): `meshSize` removed from `required`, descriptions say "when empty, the global mesh size applies, else an automatic size" (en and de). The diff and change schemas allow `null` to clear.
- GraphQL, proto, TypeScript snapshot and diff twins: `meshSize: Float`, `optional double mesh_size`, `meshSize?: Binary64`; the TS diff `Fem2dRegionPatch`/`Fem3dSolidPatch` carry `meshSize?: Binary64 | null` and the parser admits `null`.
- Diff patch (Rust): `Fem2dRegionPatch.mesh_size` and `Fem3dSolidPatch.mesh_size` are `Option<Option<f64>>` (`None` untouched, `Some(None)` clear, `Some(Some(x))` set); the retained row patch declares the field as `Option<f64>`.
- Guards: only a present size must be finite and positive.
- Native record receiving: the derived record omits the absent optional field, so the field id is skipped (3D: id 7 in the middle of the record). New `semio_s_fem_receiving::declared_optional(record, total, optional_id, ..)` checks that id layout; 2D reads field 6 and 3D field 7 only when present.
- SQLite (`🗄️.sql`, Rust and TS): `mesh_size` stays a nullable `REAL`, its `ieee754_bits` / `numeric_class` side columns became nullable; Rust reads `opt_real` and writes `cell_real`; TS uses `shape(.., ["meshSize"])`, `optReal` and `?? null`.
- Fixtures: the committed documents keep their `meshSize` values (still valid). The sqlite fixture readers (`meshSizeBits`) accept a missing value and the every-word helpers keep an absent size absent. All struct literals in tests were moved to `Some(..)` by hand.

### Commands and UI
- `add-region` / `add-solid`: an omitted `meshSize` stays absent (no more 0.25 / 0.5 default, `DEFAULT_REGION_MESH_SIZE` deleted). An explicit size on a region still runs the element-budget check.
- `patch-region` / `patch-solid`: `meshSize` with an empty or blank value clears the own size; `patch.mesh_size = Some(None)`.
- Clipboard: `meshSize` is written as `null` when absent and read as optional. Geometry import creates regions and solids without a size.
- Inspection row (`mesh_size_row`): shows the own size, or an empty field whose placeholder is the inherited size with its source ("0.3 (from document)" or "0.22 (automatic)"). New labels `mesh_size_document` ("from document" / "vom Dokument") and `mesh_size_automatic` ("automatic" / "automatisch") in both terminology crates, plus the roster test.
- The mounted 3D model step checks `mesh_size` only when present.

### Shipped examples (decision per example)
All keep their explicit sizes; none needed the fallback to be correct:
- 2D `demo` (`mesh-size 1` on a 2 m by 0.1 m slab): keeps, a coarse size is the demonstration.
- 3D `demo`, `concrete-forest`: keep their sizes in the DSL assets; the table row is positional and the sizes are part of the shown model.
- 3D `house`: keeps `Some(MESH_SIZE)` on purpose, `√2 · MODULE` puts the mesher lattice exactly on the module (its example test now expects the size).
The DSL text keeps the `mesh-size:NUM` column; a region or solid with an absent size round-trips through DSL and pack (new tests).

## Tests added
- `semio-s-fem-mesh`: `the_automatic_size_resolves_the_geometry_and_respects_the_element_budget`.
- 2D engine (`settings`): `the_regions_own_size_beats_the_global_size_which_beats_the_automatic_one`, `the_global_size_refines_regions_without_an_own_size_and_an_unsized_model_meshes_automatically`.
- 3D engine (`settings`): the same two for solids (`world_extents` helper).
- Commands: `an_empty_mesh_size_clears_the_regions_own_size_so_it_inherits_2d`, `a_region_added_without_a_mesh_size_carries_none_and_inherits_2d`, `an_empty_mesh_size_clears_the_solids_own_size_and_an_added_solid_inherits_3d`; `add_region_action_emits_set_region_2d` now expects `None`.
- Round trips: `a_region_without_its_own_mesh_size_round_trips_through_the_dsl_and_the_pack`, `a_solid_without_...` (3D); SQLite Rust and TS twins `..region_mesh_size_is_optional_and_clearing_it_roundtrips`, `..solid_mesh_size_is_optional..`.

## Task 2: failing quadratic cantilever test

Test: `fem2d_engine::component::tests::quadratic::quadratic_cantilever_beats_linear_at_equal_dof_against_timoshenko`.

Symptom: quadratic 4.651 % against linear 4.613 % at 668 against 674 dofs; the quadratic mesh converged non-monotonically (sizes 2, 1, 0.5, 0.25: 4.4, 7.5, 4.65, 1.9 %), worse than the same-dof linear mesh.

Cause: not the T6 element, not the ws7 controls. The conforming mesher makes every document node a forced mesh vertex. The test clamped the left edge by meshing a preview and adding a supported document node at every preview point on `x = 0`, including the midside nodes of the quadratic preview. In the final mesh those midside points are corner vertices, the mesher splits the edge between them, and the new midside nodes have no document node, so no support. Left-edge nodes against supports: 5 / 3, 13 / 7, 25 / 13, 45 / 23 for quadratic, i.e. the clamp held only half of the edge nodes, so the Tri6 beam was too soft (tip 20.93 against a limit near 20.0). The linear mesh lost a few nodes the same way (14 / 12 at size 0.125), much less. The point set also cannot be iterated to a fixed point: every added midside node creates new midsides.

A fully clamped quadratic edge is not expressible with point supports under forced vertices, and the document has no edge support. So the clamp, not the assertion logic, was the broken part of the test.

Fix (test only, no engine change needed): the equal-dof comparison now uses a simply supported beam (pin at `(0, 0)`, roller at `(L, 0)`, uniform area pressure, `mid` sensor node at `(L/2, 0)`), which needs supports on corner vertices only; the reference is the Timoshenko midspan deflection `5qL⁴/(384EI) + qL²/(8κGA)`. Test `quadratic_beam_beats_linear_at_equal_dof_against_timoshenko` replaces it and passes; `a_quadratic_edge_between_supported_vertices_keeps_its_midside_nodes_free` documents the cause. `cantilever()` stays for the modal, buckling and plane-strain tests, whose tolerances do not depend on the clamp.

Open: if the product should offer a clamped edge on quadratic regions, it needs an edge support (a support addressing a region edge), not point supports.

## Results (native, `-j 4`, target `C:\semio\.cache\t\mt`)
- `semio-s-fem-mesh` (from the `✏️s` workspace): `automatic_size` test passes.
- 2D engine: 62 passed, 0 failed (includes the 2 new settings tests and the new beam test).
- 2D root package (`semio-s-artifact-fem-2d`, SQLite adapters, round trips): 13 passed; the region size round-trip, the DSL/pack round-trip and the erased-words test pass. Remaining failure `sqlite_snapshot_fem2d_independent_bun_file_queries_and_edits` expects 19 tables (another workstream's schema).
- 2D editor panels (8), terminology (4), io (10), model cold/dialect tests pass. Editor app tests filtered on region/mesh_size/sqlite/clipboard: the new `patch_region` and `add_region` tests pass. Seen failing and not caused here: `original_fem_receiving` (2, heap accounting), `add_point_load`/`add_edge_load`/`patch_mesh_size` (loads and mesh-size workstreams), `declared_verbs` (mesh-size command args).
- TypeScript SQLite twins: 2D 21/21 (`bun test ./🟦️.ts`), 3D 30/31. The failing 3D case writes a raw 6-value `fem3d_document` row into a table that now has 55 columns (stale before this work). Two latent 3D adapter bugs fixed on the way: `write` threw for any null float cell and `entities` read null float companions; both now skip nulls like the 2D twin.
- 3D Rust: the 3D model crate compiles with these edits. The 3D engine tests could not be built in this window because another workstream's test files (`conforming`, `loads-supports`) did not compile yet (`FemSupport.spring`, `Node.x`); the new 3D engine tests (`the_solids_own_size_beats_...`, `the_global_size_refines_...`) and the commands tests were therefore not run. Run `cargo test -p semio-s-artifact-fem-3d-engine settings` and `-p semio-s-artifact-fem-3d-editor solid` from `🧊️3d` once they compile.

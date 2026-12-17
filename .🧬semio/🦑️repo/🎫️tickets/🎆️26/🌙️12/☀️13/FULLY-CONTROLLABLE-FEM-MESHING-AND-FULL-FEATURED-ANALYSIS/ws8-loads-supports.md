# 🏋️ Workstream 8: continuum loads, prescribed displacements, springs and thermal loads (2026-12-13)

The contract below is the single source every layer follows. The engine part is done and tested; the 2D document layer follows it. Status of each layer is in the last section.

## Contract (2D; the 3D mirror adds the third axis and the out-of-plane DOFs)

### Document (`🧬️schema/🏗️structure/🦀️.rs`, schema-first: `🧬️schema/🔣️.json` and its facets carry the same shape)

New `FemLoad` variants (JSON tag `kind`, camelCase, all numbers finite):

| kind | fields | meaning |
|---|---|---|
| `edge` | `id, regionId, edge: usize, fx0, fy0, fx1, fy1` | traction in N/m (global axes) varying linearly from the first to the second vertex of the boundary edge `edge` of a region. Edge `i` runs `outline[i] → outline[(i+1) mod n]`; the edges of hole `h` follow those of the outline in order. |
| `point` | `id, regionId, x, y, fx, fy` | force in N at the global point `(x, y)` inside a region; the mesher gets it as a forced node (`MeshControls.load_points`) |
| `thermal` | `id, regionId, deltaT` | uniform temperature change in K of every element of a region |
| `memberThermal` | `id, elementId, deltaT` | uniform temperature change in K of one bar or beam |
| `prescribed` | `id, nodeId, dof, value` | non-zero displacement (m, rad) of a DOF that a support of the same node restrains. It lives in a load case, so a settlement is a case and combinations superpose it. |

`FemSupport` gains `spring: FemSupportSpring { tx, ty, rz }` (N/m, N·m/rad), all default 0, the whole record omitted from the wire when all are 0. A DOF is either restrained (`fixed`) or sprung, never both. Rotational stiffness is accepted wherever the node has a rotation.

`FemMaterial` gains `alpha` (thermal expansion coefficient in 1/K, default 0, omitted when 0 so no existing document changes).

The thermal strain of an element is `alpha(material) · deltaT`. A thermal load on an element whose material has `alpha = 0` is refused by the command with `fem2d.thermal.alpha-zero`.

Validation lives in `FemLoad::violation()`, `FemSupport::violation()` and `FemSupportSpring`.

### Engine (done, `✏️s/🔨️modules/🏗️fem/⚙️engine`)

- `semio-s-fem-model`: `Element::thermal_nodal_loads(ctx, strain)` and `recover_thermal(ctx, u, udl, strain)` (default: none / `recover`); `GroundSpring` (one node, one DOF, `k`; `recover` gives the spring force); `PrescribedDisplacement`, `ThermalStrain`; `FemError::{PrescribedNotRestrained, UnknownElement}`.
- `semio-s-fem-elements2d`: thermal loads and thermal-free stress recovery for `Bar2`, `BeamEb2` (axial), `Tri3Cst`, `Tri6Lst`, `Quad4`, `Quad8` in plane stress and plane strain; `Tri3Cst::{edge_load, barycentric, point_load}` next to the existing `Tri6Lst` ones; `TRI3_EDGES`.
- `semio-s-fem-static`: `Elements::GroundSpring`.
- `semio-s-fem-analyses(-model/-assembly)`: `LoadCase.{thermal, prescribed}`; `case_rhs_old` adds the thermal loads; `solve_multi_case` lifts the prescribed values by elimination (`rhs_free −= K_fc·u_c`, `u_c` restored into `u`, reactions `K·u − f` at the constrained DOFs, residual over the free rows); combinations superpose displacements, reactions and the thermal strains, then recover the elements again; `validate_case` refuses an unknown element and a prescribed DOF without a support.
- Tests (`semio-s-fem-analyses`, module `loads_supports_tests`, 14 tests): bar between fixed ends under `ΔT` gives `σ = −EαΔT`, a free bar grows `αΔT·L` without stress, a restrained and a free beam, a spring in series with a bar gives `1/k_s + 1/k_bar`, a rotational root spring adds `P·L²/k_r` to the cantilever tip, prescribed displacement strain and reaction `EAδ/L`, superposition in a combination, refusals, the iterative solver, Tri3/Tri6 thermal loads and stresses (plane stress and strain) and CST edge and point loads against NumPy, fully restrained plate `σ = −Eα ΔT/(1−ν)` (plane stress) and `−Eα ΔT/(1−2ν)` (plane strain), a free plate expanding by `α ΔT x`, and a mixed model (edge traction, point load, thermal strain, settlement and spring) against a dense NumPy solve. Oracle: `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🌡️loads-supports/🐍️.py`, fixture `🧪️tests/🧫️fixtures/🌡️loads-supports/🔣️.json`.

## Schema and persistence (fork B)

Scope: every schema and persistence facet of the 2D artifact (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets`) for the five new `FemLoad` kinds and `FemSupport.spring`.

Files changed (paths relative to `…/🪆️subsets`):
- Native receiving: `🌐️any/🧬️schema/📸️snapshot/receive-record.rs` (`LoadKind::{Edge, Point, Thermal, MemberThermal, Prescribed}`, record kinds `edge`, `point`, `thermal`, `member-thermal`, `prescribed`; a support record of 3 fields still decodes, a 4th field is the `spring` record with `tx, ty, rz`).
- SQLite TS adapter `🌐️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` (five load tables read and written, support spring columns, the new tables are created after `fem2d_mesh_size` so the table indices of the old tables stay); `🗄️.sql` ordering (my earlier tables moved to the end, hand-checked against the TS indices).
- Snapshot TS types and guards `🌐️any/🧬️schema/📸️snapshot/🟦️.ts` (`FemSupportSpring`, eight `FemLoad` kinds, `spring` optional on `FemSupport`, `edge` an unsigned 64-bit count), re-exports in `🧬️schema/🟦️.ts`, patch types and guards in `🧬️schema/🔺️diff/🟦️.ts` (`springTx|Ty|Rz`, five load patch kinds).
- Generated schema files edited by a script that rewrites only the matching unions (`🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto}`, `📸️snapshot/{🔣️.json,🔗️.graphql,🛰️.proto}`, `🔺️diff/{🔣️.json,🔗️.graphql,🛰️.proto}`) and the mutation subset schemas `🏋️load/…/{add-load,create-load-case,replace-load,change-load}` and `🛡️boundary/…/{create-support,replace-support,change-support}`. New JSON variants carry en and de labels and descriptions; the files round-trip byte-identically through the writer.
- Guards `🧬️schema/🛡️guards/🦀️.rs`: `load_reference`, `load_magnitudes`, `element_referrers`, `region_referrers` cover every kind, new `support_plausibility` (wraps `FemSupport::violation`), called from `create-support`, `replace-support` and `change-support` diffs (`🛡️boundary/…`).
- Tests: sqlite fixture `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json` gains `continuum` (one load of each new kind with exact IEEE words, a support spring including `-0.0`, a maximal `edge`) and the five new tables in `tableRowCounts`; Rust test `sqlite_snapshot_fem2d_continuum_loads_and_support_springs_roundtrip_bit_exactly` and the TS test of the same intent.

Results: `bun test ./🧪️tests/🟦️.ts` in the sqlite snapshot folder 20/20 (new test included). The Rust side compiles only once fork D finishes `alpha` (the model crate fails on `missing field alpha` in `native.rs`, `cold.rs`, `receive-record.rs` and the sqlite adapter, all material rows).

Not done: no JSON fixtures of the mutation subsets (`🏋️load/🧪️tests/🧫️fixtures`) were added for the new kinds; the TS packages mirror (`📦️packages/🟦️typescript`) only re-exports and needed no change.

## Commands and editor UI (fork C)

Root: `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor` (`EDITOR`).

### Commands (payload field `caseId` as in the existing load commands; omitted means the first case)
- `add-edge-load` (`regionId, edge, fx0, fy0, fx1?, fy1?`; an omitted end repeats the start), `add-point-load` (`regionId, x, y, fx, fy`; the point must lie in the region, boundary included, holes excluded), `add-thermal-load` (`regionId` xor `elementId`, `deltaT`), `add-prescribed-displacement` (`nodeId, dof, value`). New folders under `EDITOR/🎮️commands/`: `〰️add-edge-load`, `🔘️add-point-load`, `🌡️add-thermal-load`, `⏬️add-prescribed-displacement`.
- `add-support` gained `springTx, springTy, springRz` (wire bytes of `AddSupport` changed, greenfield); `patch-support` gained the fields `springTx|springTy|springRz`; `patch-load` edits every field of the five new load kinds; `remove-selection` drops edge/point/thermal loads of a removed region, member thermal loads of a removed element, and prescribed loads of a removed node or whose DOF no remaining support restrains.
- Refusal notices (en and de, in `🎛️play-app-editor` next to the mesh ones): `fem2d.load.invalid`, `fem2d.edge-load.edge-unknown`, `fem2d.point-load.outside`, `fem2d.thermal.target`, `fem2d.thermal.alpha-zero`, `fem2d.prescribed.unrestrained`, `fem2d.support.invalid`, plus the existing `fem2d.reference.{region,element,node}-unknown`.
- Registered in: `🦀️.rs` (appended rows, so the binary ordinals of the old rows are unchanged), `🎮️commands/📦️packages`, `🎛️play-app-editor` (tool contracts, argument parsing), `🚀️ui-helpers-and-app-assembly` (labels, typed args, interactive-job class, descriptions, en+de), `🧾️retained-command-contracts-and-work` (tool ids, one-shot ids, publication lanes), the declared-verb example fixture, and the unit surface list (`every_command`, count 37 -> 45; the old 37 was already stale at 41).

### UI
- `🗣️terminology`: 15 new label pairs (edge, fx0..fy1, fx, fy, delta_t, spring_tx/ty/rz, load kind names); `fx`, `fy` are identical by design.
- Inspection panel: spring rows on a support, rows for each new load kind, load pick rows; artifact panel: load and support summaries, dangling checks.
- Drawing: `🎭️modes/.../🖼️structure-and-live-layers` (edge: three arrows along the edge; point: arrow at the point; thermal: up/down arrow at the region or member; settlement: green arrow at the node), `🧵️visual-job` glyph vectors, `🕹️interaction` glyph anchors and model points, gumball transform targets; new pub helper `fem2d_region_edge(region, edge)` in `🕹️interaction/🦀️.rs`.
- Minimum arms outside my scope to keep the build green: `⚙️engine/◻️2d/🕸️meshing/🦀️.rs` `translate_loads` (no-op arm for the five new loads, to be replaced by the real lowering) and `🧵️session/📍️snapshot-admission-and-registry/🦀️.rs` (string capacities).

### Tests (written, not yet run green)
New unit modules, registered in `🧪️tests/🔬️app-2`: one per new command plus `🛡️add-support` (add with springs, refusals, patch-support spring set/undo/overlap refusal). Each covers the happy path, undo through history, and the refusal notice codes. `inside()` has a pure geometry test.

### Status
- `cargo check --workspace --tests` from the 2D artifact: all library crates, including mine, compile. Test targets are blocked by other workers' in-flight edits: `Fem2dLiveVisual.mesh_reports` missing in the model-window tests, `SetAnalysisSettings` field types in `set-analysis-settings` tests, the sqlite snapshot test's `FemLoad` match (fork B), and every demo-based test fails with "missing required table column 'alpha'" because the demo DSL (`🖼️assets/🎬️demo/🗣️.dsl.semio`) has not gained the `alpha` column that fork D's grammar requires. Re-run `cargo test -p semio-s-artifact-fem-2d-editor` once those land.
- Open: the hex vectors of `every_command_matches_declared_wire_bytes` for `AddSupport` must be re-derived from the actual bytes; the declared-verb example for `addSupport` (`fixed: rz` with `springTx`, `springTy`) may need `springRz` exercised if the law probes every argument; `addThermalLoad` acts only after the demo materials carry an `alpha`.

## Material alpha (fork D)

`alpha` (thermal expansion coefficient, 1/K, finite, `0 <= alpha <= 1e-3`, default 0) is a plain `f64` on `FemMaterialValue` and on the native `FemMaterial` row of both dimensions. Decoding from JSON/`FromValue` treats an absent `alpha` as 0 (`#[value(default)]`) and encoding omits a 0 (`skip_serializing_if = "crate::is_zero"`), so the ~950 existing documents and fixtures stay valid unchanged. An `Option<f64>` was tried first and dropped: the retained patch macro `retained_row_patch!` needs the row field type to equal the patch payload type, and a DSL record only makes `Option` scalars optional (a plain `f64` is required in the DSL text and the binary record, so those two forms always carry the sixth/seventh material field, which is generated, never hand-written).

Files changed (2D; the 3D mirror has the same files with `fem3d` names, one extra `g` ordinal):
- Material crate `✏️s/🔌️plugins/🏗️fem/⚙️engine/🧱️material`: `🦀️.rs` (macro `native_material_row!` takes a trailing `alpha:<ordinal>`; `is_zero`, `alpha_admitted`, `MAXIMUM_ALPHA`; `validate` gains the alpha range), `🧬️schema/◻️2d/🦀️.rs`, `🧬️schema/🧊️3d/🦀️.rs`, `🧪️tests/🦀️.rs` and `🧪️tests/🧫️fixtures/🔣️.json` (accepted rows with alpha 1.2e-5, refused rows with -1e-6 and 2e-3).
- Snapshot (`🧬️schema/📸️snapshot`): `cold.rs`, `native.rs` (range check), `record.rs` and `projection.rs` (material record always has the alpha field), `receive-record.rs` (exact count), `cold-tests.rs`, `🟦️.ts` (optional `alpha`), `🔣️.json`, `🔗️.graphql`, `🛰️.proto`.
- Schema: `🧬️schema/🔣️.json`, `🔗️.graphql`, `🛰️.proto`; diff `🔺️diff/🦀️.rs` (`Fem2dMaterialPatch.alpha`, retained patch, `NativeMaterialPatch<4>` / 3D `<5>`), `🔺️diff/🔣️.json`, `🟦️.ts`, `🔗️.graphql`, `🛰️.proto`; mutation subsets `🧱️material/🧬️schema/🧬️mutations/{create,replace,change}-material/🧬️schema/🔣️.json`; guards `🛡️guards/🦀️.rs` (`material_plausibility` and `material_breach` refuse an inadmissible alpha).
- sqlite (`🚪️io/🪶️sqlite/📸️snapshot`): `🗄️.sql` (`alpha REAL` plus its bits and class columns), `🦀️.rs`, `🟦️.ts` (an absent alpha is written as 0), tests `🧪️tests/🦀️.rs` and fixture key `thermalMaterial` (exact IEEE words of 1.2e-5 and four refused words: -1e-9, 2e-3, NaN, +inf).
- Editor: `patch-material` accepts field `alpha` (refusal `fem2d.patch.material-value` / `fem3d.patch.material-value`, already en/de), `add-material` builds `alpha: 0.0`, inspection panel row `material.alpha` with label `thermal_expansion` ("Thermal Expansion" / "Wärmeausdehnung") in `🗣️terminology`.
- Every `FemMaterialValue { .. }` / `FemMaterial { .. }` struct literal in 2D and 3D sources and tests got `alpha: 0.0` (71 sites, scripted, compile-checked).

Tests and results:
- `semio-s-fem-material` (own workspace `⚙️engine/🧱️material`): all but the two `native_material_sparse_patch_*` tests pass (14 of 16); the new `native_material_carries_alpha_only_when_it_is_not_zero_and_refuses_an_inadmissible_one` passes for both dimensions. The two patch-cursor tests stall in phase 6 (`SealedSharedBirth::publish` needs more copy bytes than the demand the cursor quotes, `size_of::<T>()` against `size_of::<T>() + Arc/Option headers`), which does not depend on the row size, so it predates alpha; not re-verified at the old commit.
- 3D sqlite (`semio-s-artifact-fem-3d`, `sqlite_snapshot_fem3d`): 14/14 pass, including `..._material_alpha_roundtrips_exactly_and_zero_stays_zero` and `..._material_alpha_outside_its_range_is_refused` (fixture key `thermalMaterial`). The native record encoder declares its workload per material field, so `record.rs` `begin_stage` counts one more step per material (2D 5 to 6, 3D 6 to 7).
- 2D sqlite (`semio-s-artifact-fem-2d`, `sqlite_snapshot_fem2d`): 12/13 pass, including the two alpha tests. The failing one, `..._independent_bun_file_queries_and_edits`, asserts 19 tables and fork B's five load tables make it 24: its constant needs B's update. I only added a `_=>{}` arm to B's `every_word` helper in that file so it compiles.
- 3D `cargo check --workspace --tests --keep-going`: everything compiles except the 3D engine unit tests (`PersistentList<FemNode>` `push`/`iter_mut` errors in `⚙️engine/🧊️3d/🧪️tests/🔬️unit/🦀️.rs`, not material related). 2D `cargo check --workspace --tests --keep-going`: no material error; the only errors left are the eigen worker's (`SecondaryAssembly::elements_done`, private `AssemblyCsrBuild.assembly` in `🎼️eigen-stages`).

What remains:
- `add-material` has no `alpha` argument: adding a field changes the binary wire of the command (a hex vector in `✏️editor/🧪️tests/🔬️unit/🦀️.rs` and the declared-verb fixtures). Set alpha with `patch-material` field `alpha` instead.
- The generator documents (`🏭️generator/🧩️json`) and the examples carry no alpha; no thermal logic was added to the bridges (the thermal worker reads `material.alpha`, a plain `f64`, 0 means no expansion).
- Update the table count (19) in the Bun test of `sqlite_snapshot_fem2d` for the new load tables (fork B).

## Engine bridge, mesh controls and demo (coordinator)

- `⚙️engine/◻️2d/🕸️meshing`: `translate_loads(doc, loads, regions)` returns `TranslatedLoads { nodal_loads, member_loads, thermal, prescribed }` and feeds all four `LoadCase` constructors (`fem2d_solve_all`, the frozen dense `fem2d_solve`, buckling; modal has none). Edge tractions become consistent loads on every mesh edge lying on the region edge (`region_edges`), point loads go to the containing element (barycentric / Newton inverse map), `thermal` becomes `α(material)·ΔT` per `{region}_t{i}` element, `memberThermal` per bar or beam, `prescribed` passes through. Supports with a `spring` add `GroundSpring` elements `{support}_k{tx|ty|rz}`. New `Fem2dError::{UnknownElementId, UnknownEdge, PointOutsideRegion}`.
- The dense `semio_s_fem_static::Model` also carries `thermal` and `prescribed` (same elimination and thermal recovery as the sparse path).
- `region_mesh_controls`: point loads inside the region and the end points of edge loads join `load_points` (singularity refinement) and `anchor_points` (forced mesh nodes); supports, with springs and prescribed displacements, were already point-support candidates.
- Demo documents carry `alpha` (2D, 3D demo, house, concrete forest) and the 2D demo supports carry the `spring` record cell.
- Tests: `fem2d_engine::component::loads_supports_tests` (spring series, rotational spring, prescribed settlement, member thermal `σ = −EαΔT`, free plate expansion linear and quadratic, edge traction equilibrium, trapezoid resultant, point load becomes a mesh node and equilibrates, refusals, mesher controls).

## Not done

- Mounted session path (`🧵️session`): not wired. The staged model build has no spring elements, the staged load build has no edge/point/thermal rows (they need allocation-free row functions like `Tri3Cst::mounted_load_row`) and no prescribed lift (`free -= K_fc·u_c`, reactions and displayed `u_c`). A mounted document with these features currently ignores them in the live preview; the cold solve is correct.
- 3D mirror: only material alpha. No `FemLoad`/`FemSupport` extension, bridges or commands in 3D yet.
- Fork B's Rust persistence tests and fork C's command tests were written but blocked by concurrent in-flight edits; run them once the workspace compiles. Open: `AddSupport` hex vector in `every_command_matches_declared_wire_bytes`, sqlite Bun test table count 19 to 24.

## Verification state (2026-12-14)

- Engine crates (`✏️s` workspace): `semio-s-fem-analyses` 75 and `semio-s-fem-static` 66 tests pass, including the 14 new `loads_supports_tests` (NumPy oracle).
- 2D engine (`semio-s-artifact-fem-2d-engine`): all 11 new `loads_supports_tests` and the bundled-demo modal test pass; 59/61 pass overall. The two failures belong to other workstreams: `the_global_size_refines_regions_without_an_own_size...` (152 against 891) and `quadratic_cantilever_beats_linear_at_equal_dof_against_timoshenko` (0.04651 against 0.04613).
- `cargo check --workspace --tests` in the 2D artifact is green after three trivial test-literal fixes (`mesh_reports`, `Option` region `mesh_size`, `Retiring` deref).
- The editor, diff, guards, mutations, io and model test run (`ws8-tests.log`) compiled but had not finished when this was written (the `editor_app_2` binary was still running with no output), so fork B's Rust persistence tests and fork C's command tests are still UNRUN. Rerun: `cargo test --no-fail-fast -p semio-s-artifact-fem-2d-{editor,diff,guards,mutations,io,model}` from the 2D artifact with `CARGO_TARGET_DIR=C:\semio\.cache\t\mt`.

## Mounted path (ws12)

The mounted 2D session (`✏️editor/🧵️session`) carries the five new load kinds and the support `spring` through the live preview. The cold solve stays the oracle: every mounted stage reproduces what `translate_loads` and the cold model build do.

### Model build (`🏗️model-build-job`)
- New stages `SpringNext`, `SpringId`, `SpringCommit` run once after the supports (region 0 only, like the document nodes, elements and supports). Every support component with `spring.{tx,ty,rz} > 0` becomes a `GroundSpring` `{support}_k{tx|ty|rz}` on the support's node, pushed after the document elements and before the region elements, the cold order. Ids are built in the bounded `pending_element_id` owner (capacity checks, close lanes unchanged). `ReserveElements` counts the springs into the element admission target (`spring_count`).

### Load build (`🦀️.rs`, `MountedLoadBuild`)
- Row functions without allocation in `semio-s-fem-elements2d`: `Tri3Cst` and `Tri6Lst` `mounted_edge_load_row`, `mounted_point_load_row`, `mounted_thermal_load_row`; `Bar2` and `BeamEb2` `mounted_thermal_load_row`. They are the row-wise twins of `edge_load`, `point_load` and `thermal_nodal_loads` (plane stress and strain through `PlaneKind::thermal_in_plane_strain`).
- Edge: for each region triangle the element edges lying on the boundary edge (`segment_parameter`, now `pub`, and the new `region_edge(region, index)` next to `region_edges`) add the traction at their two ends into the fixed `edges: [Option<(start, end)>; 3]`; the sum is linear in start and end, so several edge loads share a slot.
- Point: first-element-wins like the cold `point_force_loads`: a `point_taken` bitset (4096 point loads per case, 8 per element; refusals `fem2d.load-point-capacity` and `fem2d.load-element-point-capacity`) marks the point as taken by the first containing element of its region; a point no element takes is refused at the end of the case with `fem2d.load-point-outside`.
- Thermal: `α(material)·ΔT` of the region material (`Thermal`) or of the member material (`MemberThermal`), summed per element, enters through `continuum_row` into F next to udl, pressure and gravity. `GroundSpring` rows are zero.
- Prescribed: a `prescribed` scalar lane (admitted only when a selected case holds a `Prescribed` load) keeps the settlement per full equation; an unrestrained DOF is refused with `fem2d.load-prescribed-unrestrained`. The new stage `Lift` walks the merged stiffness triplets of the finished assembly (`AssemblyJob::visual_merged_entry`, `visual_compact_index`; the symmetric assembly holds the upper triangle, so the mirror entry is lifted too) and applies `free[row] -= K[row, col]·u_c[col]`, 512 entries per step, yielding on `should_yield`. Combination factors scale the settlement like every other load.
- Reactions: `MountedLoadBuild::reaction_step` is the former inline `RecoverReactions` body, now testable; a constrained column contributes its prescribed displacement, so `R = K·u − f` includes settlement, thermal and edge loads. The live field of a restrained DOF shows its prescribed displacement.
- Stress recovery: the mounted path has no element stress stage (it publishes displacements, residual, reactions and the contour), so the thermal strain enters the loads only; the cold `recover_thermal` is what removes the free strain from the stress.

### Tests (`🧪️tests/🔬️unit`)
`mounted_run` drives the real chain (model build, symmetric assembly, loads with lift, CSR, PCG at 1e-13, reaction recovery); `assert_mounted_matches_cold` compares every displacement and reaction with `fem2d_solve_all` of the same source:
- `mounted_support_springs_match_the_closed_form_and_the_cold_solve`: spring parallel to a bar (`P/(k_bar + k_s)`), rotational root spring on a cantilever (`P·L³/(3EI) + P·L³/k_r`).
- `mounted_edge_and_point_loads_match_the_cold_solve_for_both_orders`: uniform and trapezoidal edge tractions, interior and on-edge point loads (two loads on one point are each taken once), linear and quadratic triangles, reactions carry the resultant.
- `mounted_thermal_loads_match_the_cold_solve_and_the_closed_form`: member thermal on a bar and a beam (`E·A·α·ΔT` reaction), region thermal on both orders.
- `mounted_prescribed_displacements_are_eliminated_and_their_reactions_recovered`: settlement of a bar chain (`u`, reaction `EAδ/2L`), a combination with factors `-2` and `1`, the unloaded case.
- `mounted_loads_refuse_an_unrestrained_settlement_and_a_point_outside_the_region`.

### Test fallout
- sqlite Bun test `sqlite_snapshot_fem2d_independent_bun_file_queries_and_edits`: the hard-coded `19` is replaced by the table count of the fixture (`tableRowCounts`, 24), substituted into the script.

### Status
Written and compile-checked up to the session library; the test run stopped when the C: volume filled up (0 bytes free, `os error 112`), so the new tests and the fallout runs (AddSupport hex vector, fork B sqlite, fork C commands, editor/diff/guards/mutations/io) were not executed. Rerun the `-p semio-s-artifact-fem-2d-editor-session mounted_` filter and the crate list of the verification section once space is free.

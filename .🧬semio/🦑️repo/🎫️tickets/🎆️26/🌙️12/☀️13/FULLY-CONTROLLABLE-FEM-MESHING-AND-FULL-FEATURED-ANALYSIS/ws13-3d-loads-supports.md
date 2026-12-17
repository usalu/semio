# 🧊️ Workstream 13: 3D loads, thermal loads, settlements and springs (2026-12-14)

Mirror of `ws8-loads-supports.md` in the 3D FEM artifact (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d`) and the engine (`✏️s/🔨️modules/🏗️fem/⚙️engine`). Material `alpha` was already done (fork D of ws8). Per-fork write-ups: `ws13-c-editor.md`, `ws13-m-mounted.md`, `ws13-p2-diff-guards-io.md`.

## Contract (3D)

Document (`🧬️schema/🏗️structure/🦀️.rs`, tag `kind`, camelCase, all numbers finite):

| kind | fields | meaning |
|---|---|---|
| `face` | `id, solidId, face: usize, fx, fy, fz` | uniform traction in Pa (global axes) on one face of a solid: `0` the base, `1` the top, `2 + i` the side wall over footprint edge `i` (outline edges in order, then every hole's) |
| `point` | `id, solidId, x, y, z, fx, fy, fz` | force in N at a global point inside a solid (boundary included); its footprint position joins the mesher's `load_points` and `anchor_points`, so the footprint gets a vertex there |
| `thermal` | `id, solidId, deltaT` | uniform temperature change in K of every tetrahedron of a solid, strain `alpha(material)·deltaT` |
| `memberThermal` | `id, elementId, deltaT` | the same for one `Bar` or `Frame` |
| `prescribed` | `id, nodeId, dof, value` | non-zero displacement (m, rad) of a DOF a support of that node restrains (a load, so a settlement is a case and combinations superpose it) |

`FemSupport.spring: FemSupportSpring { tx, ty, tz, rx, ry, rz }` (N/m, N·m/rad), default 0, the record is omitted from the wire when all are 0. A DOF is fixed or sprung, never both (`FemSupport::violation`). `FemLoad::violation` also covers the new kinds (finite numbers, `deltaT > -273.15`). `Area` and the other old kinds are unchanged. A thermal load on a material with `alpha = 0` is refused by the command (`fem3d.thermal.alpha-zero`).

## Engine (`⚙️engine/🧱️elements3d`, new)

- `Tet4`: `thermal_nodal_loads` (`V·∇Nᵢ·E·ε₀/(1−2ν)`), `recover_thermal` (mechanical stress `D·(ε−ε₀)`), `face_load` (consistent `|A|·t/3` per corner), `barycentric` and `point_load` (`Nᵢ(at)·F`), allocation-free `mounted_thermal_load_row` and `mounted_recover_stress_thermal`; `thermal_normal_stress_solid`.
- `Hex8`: `thermal_nodal_loads`, `recover_thermal` (Gauss integrated, same offset).
- `Bar3`, `Frame3`: axial `thermal_nodal_loads` (`E·A·α·ΔT` along the member axis, no moments) and `recover_thermal` (`n − E·A·ε₀`, all stations for the frame).
- `ShellFacet3` has no thermal expansion (not produced by the 3D document).

Cold lowering (`⚙️engine/🧊️3d/🕸️meshing/🦀️.rs`): `TranslatedLoads { nodal_loads, member_loads, thermal, prescribed }` replaces the tuple; `translate_loads(doc, loads, solids)` lowers `Face` through `solid_face_triangles` (outward boundary triangles classified by the solid's own axis frame: base, top, or on a footprint edge), `Point` to the containing tetrahedron, `Thermal` per `{solid}_c{i}`, `MemberThermal` per element, `Prescribed` pass-through; `resolve_geometry` adds a `GroundSpring` `{support}_k{tx|…|rz}` per positive stiffness; `solid_mesh_controls` adds point-load footprints to `load_points` and `anchor_points`. All three `LoadCase` constructors (`build_model`, `fem3d_solve_all`, buckling) carry `thermal` and `prescribed`. New `Fem3dError::{UnknownElementId, UnknownFace, PointOutsideSolid}`.

## Persistence, schema, TS (fork P1)

- sqlite: support spring columns (six values with IEEE bits and class), five new tables `fem3d_face_load`, `fem3d_point_load`, `fem3d_thermal_load`, `fem3d_member_thermal_load`, `fem3d_prescribed_displacement`, `kind` check extended; new tables appended after `fem3d_mesh_size` so old table indices stay. TS twin, `🗄️.d.ts`, fixture key `continuum` (one load of each kind with exact IEEE words, a support spring with `-0.0`, a maximal `face`) and the new tables in all `tableRowCounts`.
- Native receiving (`receive-record.rs`, `native.rs`): record kinds `face`, `point`, `thermal`, `member-thermal`, `prescribed`; a support record of 3 fields still decodes, a 4th field is the spring record of six numbers; support and load validation call `violation()`.
- TS snapshot/diff types and guards, generated `🔣️.json`/`🔗️.graphql`/`🛰️.proto` of schema, snapshot and diff, mutation subset schemas (`🏋️load` add/create/replace/change, `🛡️boundary` create/replace/change support) with en and de labels (scripts `ws13-schema-files.py`, `ws13-restore-float-spelling.py`, `ws13-add-spring.py` in this folder).
- The three demo DSL assets (`🖼️assets/{🎬️demo,🏠️house,🌲️concrete-forest}/🗣️.dsl.semio`) carry the support `spring` record cell (hand-fixed, all six stiffnesses 0).

## Diff, guards (fork P2)

`Fem3dSupportPatch` carries `springTx|…|springRz`; `Fem3dLoadPatch` covers all eight kinds; guards cover every kind in `load_reference`, `load_magnitudes`, referrer checks and a new `support_breach` (wraps `FemSupport::violation`) called from the create, replace and change support diffs under `🛡️boundary`; scene arrows for the new loads. Tests: sparse patch and inverse for the new load kinds and for a support spring.

## Editor (fork C)

Commands `add-face-load`, `add-point-load`, `add-thermal-load`, `add-prescribed-displacement`; `add-support` and `patch-support` take six spring fields; `patch-load` edits every field of the new kinds; `remove-selection` cascades. En and de refusal notices `fem3d.load.invalid`, `fem3d.face-load.face-unknown`, `fem3d.point-load.outside`, `fem3d.thermal.target`, `fem3d.thermal.alpha-zero`, `fem3d.prescribed.unrestrained`, `fem3d.support.invalid`. Manifest rows appended (old ordinals unchanged), retained-command contracts, declared-verb fixtures, terminology pairs (en/de), inspection and artifact panels, interaction anchors and gumball targets. Details in `ws13-c-editor.md`.

## Mounted session path (fork M)

Staged numerical child: `GroundSpring` stage (incl. rotational springs), `ApplyFaceNode` (base, top, side walls; the side quad is split along the diagonal the tetrahedralisation uses, so loads equal the cold ones exactly), `ApplyPointLoad`, `ApplySolidThermal`, `ApplyMemberThermal`, prescribed lane (`ReservePrescribed`, `InitializePrescribed`, `ApplyPrescribedLoad`, `LiftPrescribed` doing `free −= K_fc·u_c`), reactions and displayed `u_c`, thermal-free Tet4 stress recovery. 12 mounted-vs-cold tests in `🧪️tests/🌡️loads-supports`. Details in `ws13-m-mounted.md`.

## Tests and verification

Run natively from the 3D workspace with the task's cargo line (`-j 4`, `C:\semio\.cache\t\mt`).

| Suite | Result |
|---|---|
| `semio-s-fem-elements3d` `thermal_loads_tests` (NumPy oracle `🧪️tests/🌡️thermal-loads/🐍️.py`: Tet4 thermal loads, thermal-free stress, face load, point load; Hex8 unit cube; Bar3 and Frame3) | 7/7 pass |
| `semio-s-artifact-fem-3d-engine` `loads_supports_tests` (cold path, `⚙️engine/🧊️3d/🧪️tests/🌡️loads-supports`) | 15/15 pass |
| `semio-s-artifact-fem-3d-snapshot-tests`, `-guards`, `-diff` | diff tests incl. the two new ones pass; 11 failures, see below |
| mounted session `loads_supports` (fork M, run before the disk filled) | 12/12 pass |
| 3D editor `editor_app` (fork C tests) | UNRUN, see below |
| sqlite Rust `sqlite_snapshot_fem3d` incl. the new continuum test | UNRUN, see below |

Cold engine tests (all closed forms, 1e-6 or better): fixed-fixed block under `ΔT` gives `σzz = -E·α·ΔT` with zero lateral stress and reactions `±EαΔT·A`; fully restrained block gives `-EαΔT/(1-2ν)` on all three axes; a free block expands by `αΔT` without stress; `alpha = 0` leaves a block unstressed; a top face traction `p` gives `σzz = -p` and the Hooke shortening `-p·h/E`; the traction resultant equals `t·A` on all six faces of the unit block and face 6 is refused; a point force equilibrates in force and moment, its footprint position is a footprint vertex, and a point outside is refused; a base settlement `δ` strains the block to `σ = Eδ/h` with top reaction `E·A·δ/h`; a spring support in series with a `Bar3` gives `1/k + L/EA`; a prescribed bar settlement reacts with `EAδ/L`; member `ΔT` between fixed ends gives `n = -EAαΔT` for `Bar3` and `Frame3` (skew) and a free member grows by `αΔT·L`; a rotational root spring adds `P·L²/k` to a frame cantilever tip; thermal loads survive `fem3d_solve_all` and a combination.

## Open and blocking

- **Disk full.** `C:` hit 100 % twice (os error 112, shared target dir about 59 GB), which killed the editor `editor_app` build and the sqlite Rust test run. Rerun after freeing space: `cargo test -p semio-s-artifact-fem-3d-editor --test editor_app`, `cargo test -p semio-s-artifact-fem-3d-io sqlite_snapshot_fem3d`, plus `bun test` in the sqlite snapshot folder (31 pass, 1 fail before: a hand-written `INSERT INTO fem3d_document` with 6 values for 55 columns, not part of this work).
- **Editor wire vectors** `every_command_keeps_its_current_bytes`: the rows for the four new commands are `TODO0..3` placeholders and the `addSupport` row is the old hex; derive them from the first failing run.
- **Failures in `snapshot-tests`** (11) are in native and pack receiving: `solver.missing field 'solver'` and `Pack Record source field count disagrees with declared authority` on the analysis settings (concurrent eigen-scaling/solver-settings work in the shared 2D model), plus the node `absorb_keeps_a_patch_of_an_inserted_row_as_its_own_entry` diff test; none of them touches a load or support record. Not re-verified at an older tree.
- Mutation subset JSON fixtures (`🏋️load/🧪️tests/🧫️fixtures`) for the new kinds were not added.
- Mounted path: member forces (`Bar3`/`Frame3::recover_thermal`) have no mounted consumer because the mounted path recovers only `Tet4` stress; per-turn fuel of the new stages was not measured against `TURN_FUEL_CEILING`.
- `cold.rs`, `record.rs`, `projection.rs` of the snapshot needed no edit (derives cover the new shapes).

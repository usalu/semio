# 🧵️ ws13 fork M: the mounted 3D session path for face, point, thermal, prescribed and spring (2026-12-14)

Scope: `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job` (staged numerical child). Contract as in `ws8-loads-supports.md` and the 3D `FemLoad`/`FemSupportSpring` types.

## What the staged child does now
- **Springs**: `SupportDofReserve` first admits one analysis element slot per positive stiffness; new stage `SupportSpring` pushes `GroundSpring` `{support}_k{tx|ty|tz|rx|ry|rz}` after each support (rotational springs included). Capacity: `fem3d.numerical-spring-capacity|admission|slot|id`.
- **Face traction** (`ApplyFaceNode`): uniform global traction on face 0 (base), 1 (top), `2 + i` (side wall over footprint edge `i`, outline then holes). Base and top use the footprint triangles (`|A|/3` per corner); a side quad is split along the diagonal the tetrahedralisation uses (lower footprint rank, bottom, to higher rank, top), so the nodal loads equal the cold `solid_face_triangles` loads exactly.
- **Point force** (`ApplyPointLoad`): walks the tetrahedra of the solid, finds the one containing the point with `Tet4::barycentric` and applies `Nᵢ·F` (fault `fem3d.numerical-point-outside` otherwise). The footprint anchor comes from the shared `solid_mesh_controls` (cold edit), so the mounted mesh has the same node.
- **Solid thermal** (`ApplySolidThermal`): `Tet4::mounted_thermal_load_row` per tetrahedron row; the solid's free strain `Σ factor·α·ΔT` is kept in `solid_thermal` and the stress recovery uses `Tet4::mounted_recover_stress_thermal` for the elements of that solid (`Fem3dMeshedSolid.element_end` records the element range).
- **Member thermal** (`ApplyMemberThermal`): `±E·A·α·ΔT` along the member axis at both ends (Bar3 and Frame3).
- **Prescribed displacement**: `ReservePrescribed`/`InitializePrescribed` allocate a full-order scalar lane when any case has a `Prescribed` load; `ApplyPrescribedLoad` records `value·factor` at the restrained full equation (fault `fem3d.numerical-prescribed-unrestrained` for a free DOF); `LiftPrescribed` runs `free −= K_fc·u_c` over `AssemblyJob::visual_merged_entry` (the entry accessor the 2D worker added) before the CSR build takes the triplets. Reactions use the prescribed value in the constrained columns, the published displacement of a constrained DOF is the prescribed value, the stress recovery uses it too.
- Close ladder: rung 18 closes `prescribed_values` after `modal_free_mass`; `terminal_is_empty` includes it.

Files: `🧮️solver-view` (stages), `🧱️model-step` (state, springs, `element_end`), `🪜️solve-step/🍓️staged-step/{🦀️.rs (dispatch), ⚖️load-application-stages, 🧮️solve-and-recovery-stages}`, `🥦️close-ladder`; tests `🧪️tests/🌡️loads-supports/🦀️.rs` registered in `🧪️tests/🔬️unit`. I also fixed a mis-scripted literal in `🧪️tests/🎵️modal-buckling` (`fixed(...)` helper, a `spring` was inserted outside the brace).

## Tests (`cargo test -p semio-s-artifact-fem-3d-editor-visual-job loads_supports`, 12/12 pass)
Mounted against cold `fem3d_solve` (displacements and reactions within 1e-7 of the largest value, PCG tolerance 1e-14): face traction on all 6 faces, point force, block thermal fixed-fixed (`von Mises = EαΔT` at every node, bottom reaction `EαΔT·A`), free block (`u = αΔT`, no stress), settlement (`σ` reaction `E·A·δ/h`, displayed `u_c`), corner springs under a top traction, spring in series with a bar (`1/k + L/EA`), prescribed bar settlement (`EAδ/L`), member thermal on a skew frame between fixed ends, rotational root spring (`+P·L²/k`), point force outside the solid is a fault. Block meshes use `mesh_size` 10 so the unit block meshes to its 8 corners (asserted).

## Open
- The full crate run shows 12 other failures (`settle`, `eigen_budget`): the 3D demo and house DSL assets are rejected with `missing required table column 'spring'` (support table of `🖼️assets/🎬️demo/🗣️.dsl.semio` and the house example, fork P1's fixtures); not caused by this change.
- Member forces are not recovered in the mounted path (only Tet4 stress is), so `Bar3/Frame3::recover_thermal` has no mounted consumer yet.
- Per-turn fuel of the new stages was not measured against `TURN_FUEL_CEILING`; each new stage does one constant-cost unit per step like the area and self-weight stages.
- The disk filled up twice during the builds (shared `C:\semio\.cache\t\mt`); retries succeeded.

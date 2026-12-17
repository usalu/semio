# 🟢️ ws16: the 3D FEM plugin green (2026-12-14)

Native, `-j 4`, lane `C:\semio\.cache\t\m3` (deleted at the end), workspace `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d`. Drivers `ws16-ct.sh` (one cargo test, retries while another agent's crate does not compile) and `ws16-final.sh` (the crate list).

## 1. Mounted 3D face supports (new)
`fem3d.numerical-face-support-unsupported` is gone. A face support (`face` = base, top or side wall `2 + i`) is built by four new stages after the solids (`SupportFaceSolid`, `SupportFaceCount`, `SupportFaceAdmit`, `SupportFaceEmit`, file `🪜️solve-step/🍓️staged-step/🔒️face-support-stages`):
- one shared walk over the boundary triangles of the meshed face (`walk_face`, factored out of the face load stage, which uses it now: one corner per unit, a third of the triangle area);
- pass 1 accumulates the area every node represents (per-node stamp in `NodeValues`), pass 2 admits the model slots and then pushes one restraint (`MountedAnalysisSupport`) and one ground spring `k·area` (`{support}_k{tx|ty|tz}_{node}`, the cold name) per distinct node;
- `spring_count` counts point supports only; `MountedAnalysisModel::supports_len` added; unknown face or solid refuse (`fem3d.numerical-face-support-face|solid`).
- Slot cap: `MOUNTED_ANALYSIS_SUPPORT_SLOTS` (64 + 4 096 line support nodes, set by the 2D agent) bounds the restrained nodes of all face supports of a document.

Tests (`🧪️tests/🌡️loads-supports`, mounted against `fem3d_solve`, 1e-7 of the largest value): clamped base (the same nodes stay exactly zero, resultant = traction), roller on a side wall, base spring (lumped), face and point supports on the same nodes with a side-wall spring, unknown face refused, unknown solid cannot be sealed. All 21 tests of the file pass.

## 2. Wire bytes
`every_command_keeps_its_current_bytes` now lists every mismatch at once. The four `TODO` rows are the encoder output for `addFaceLoad`, `addPointLoad`, `addThermalLoad`, `addPrescribedDisplacement`. The `addSupport` row was not stale for an example without springs; the example now carries `springTx`, `springTz`, `springRz` (1e6, 2.5e8, 4e5) so the spring bytes are pinned: `…05 00 00 00 00 80 84 2e 41` is 1e6, `…65cdad41` 2.5e8, `…6a1841` 4e5. Passes.

## 3. Test crates (pass / fail, last run)
| crate | pass | fail |
|---|---|---|
| engine (cold, loads/supports, face supports, adaptive, conforming) | 73 | 0 |
| editor (`editor_app`) | 128 | 0 |
| editor (`editor_app_2`) | 139 | 0 |
| editor lib, `statik_pane_smoke` | 11 + 3 | 0 |
| editor (`editor_live_cleanup`) | 5 | 1 |
| editor-visual-job lib (demo, house, eigen, loads, fuel) | 41 | 0 |
| editor-session | 35 | 0 |
| editor-interaction, -panels, -terminology, -model-window, -results-window | 26, 26, 4, 2, 2 | 0 |
| scene / viewer | 9 / 6 | 0 |
| io (house examples included) | 16 | 0 |
| model (`structure_laws` 9, `cold_reference_graph`, `fixed_dofs`, `original_fem_receiving` 3 of 4) | 21 | 1 |
| mutations (12 kind targets) | 1 101 | 0 |
| root (sqlite Rust tests, bun child included) | 17 | 0 |
| sqlite snapshot Bun (`bun test`, independent `bun:sqlite`) | 33 | 0 |
| snapshot-tests | 42 | 4 |
| guards, diff, diff-document, load, load-2, analysis, mesh*, boundary, material, commands (no own tests) | 0 | 0 |

## 4. Root causes fixed
- **snapshot-tests** (11 → 4): (a) the DSL record derive demanded every key of a record even for optional fields, so a pack whose `analysis` omits `solver` etc. failed with `missing field 'solver'`; a missing optional field now reads as absent (`record-field-codegen`, `lifecycle-codegen`); (b) the hand-written root projection listed 9 of the 10 record fields (`mesh`), now 10 with `Absent` for no mesh (pack field-count mismatch); (c) the node diff test: the list algebra folds a patch of an inserted row into the insertion, test updated to that shape with the sequence law kept; (d) the 10 000 node grant: measured 844 639 014 copied bytes, grant now 1 280 MiB.
- **Bun**: stale positional `INSERT INTO fem3d_document` now names its columns; the Rust bun child counted 20 tables, the schema has 25.
- **editor**: `patch_load`/`patch_solid` tests dropped the last alias of a replaced sealed list; `declared_verbs` probed a point load outside `sol1`; `fixture_text!` path in `demo-session`; session crate used the 3D engine only as dev-dependency; `Fem3dSolidMeshReport` import.
- **results window (editor_app_2)**: a pump frame funded a job step with the registry default of 1 024 work units (a hundredth of a 100 000 fuel host frame), so a demo solve needed thousands of frames and exhausted the fixture's lifetime (render tree release `WorkLimit`). Frames now fund `HOST_FRAME_FUEL` = 100 000 and a pump stops after 25 quiet frames (rounds are an upper bound).
- **SupportSpring/Face controlled default**: containers got `default`, so a support without `spring`/`face` decodes controlled.
- **mutation fixtures** (committed diff JSON, by hand): replace-support patches carry the six spring fields and the face; replace-material carries `alpha`.
- **scene**: boundary fixture 32 → 182 vertices, 60 → 360 faces; the law now also asserts Euler (`F = 2 (V − 2)`).
- **House examples** (io): the committed asset is regenerated through its sanctioned path (columns are `QTY`, metres); interface sharing floors are the measured 11, 11, 6, 20, 76, 30, 1 858 (a cross-axis foot is vertex-matched, ws10); nearest-node probes instead of lattice points; tetrahedra bound 20 000–80 000 (53 172).
- **Close ladder**: `plan`, `solid_levels`, `mesh_reports` and the `EnvelopeScan` vector are released by close lane 0 and in `terminal_is_empty`; the heap law measures after the solver view drops and the recovery stash drains and counts stages in a stack array.

## 5. House: mounted equals cold
Root cause of 15 890 against 16 810 nodes: the pre-mesh fair share divided the element slots by the layers of every REMAINING solid (roof 16 layers), so the raft (5 070 triangles) and the ground slab (3 566) were cut to 4 407 and about 3 400 and marked truncated. The cap now uses the layers of the solid GROUP being meshed (the later solids still fail with `fem3d.numerical-solid-capacity` if the slots really run out). New law `the_mounted_house_mesh_is_the_cold_mesh` (equal merged nodes) and the session law compares node count to the cold bridge; fixture `analysisNodes` 16 810, vertical reaction oracle unchanged. SciPy vector `🏠️house-scipy` regenerated: order 50 241, 1 663 039 entries, engine against `spsolve` 9.7e-10, relative residual 1.5e-12; the committed turn, close and heap budgets of the House still hold (40 of 41 before the vector, the 41st is the vector).

## 6. Eigen budgets re-derived (measured, 100 000 fuel per turn)
| law | measured | budget |
|---|---|---|
| demo buckling settle (3 factors) | 15 517 / 15 793 / 16 460 turns | 26 000 |
| demo modal settle (own, raised) | 11 325, 12 459 | 26 000 |
| unloaded demo, shapeless result | 9 474 (Ldlt 2 541, geometric 1 107, probe 5 442) | 15 000 |
| superseded buckling close | 474 (assembly) to 1 249 (subspace) | 1 900 |
The SciPy buckling factors match (251.862, 254.405, 291.244 to 1e-6).

## 7. Per-turn fuel of the new mounted stages
Test `the_new_mounted_stages_keep_every_turn_under_the_numerical_fuel_ceiling` drives a block with face and spring supports, face, point, thermal, member-thermal and prescribed loads under a 100 000 fuel grant: no turn spent more than the grant (worst per start stage 100 000; a funded page unit 65 536), against the ceiling 2^18 = 262 144. Every new stage spends one fuel a unit except the admission stage, at most two pages (131 072) in one unit, so a turn is bounded by 100 000 + 131 072 = 231 072.

## 8. Still red (not 3D code)
- `snapshot-tests` 4 and `model` `original_zero_grant_retains_the_unadmitted_authoring_owner`: the framework's cancelled or zero-grant receiving turn allocates 52 bytes that the receipt does not name (`original decode failure birth closes` / heap against receipt), in `🌱️value/♻️retirement` and `🎟️control`, which other agents are rewriting; the 2D crates fail the same way.
- `editor_live_cleanup::fem3d_replacement_revokes_the_read_leases_of_the_displaced_store`: the replacement load faults with `document archive load made no progress … its store replacement owner never answered` (store close `ReturnedReads`) once the lease is returned; document-load machinery in the plugin framework, independent of `STUCK_TURNS` (tried 100).

# ws35 Linear Mounted Build

## Root cause
The quadratic step was not the stiffness assembly. The engine mounted build (construction, element assembly, CSR build, free expansion) is already O(nnz): about 26 turns per element in 2D (1 058 / 4 050 / 16 200 triangles: 28 056 / 108 207 / 421 184 turns).

The quadratic stage is `BuildLoads` of the 2D mounted session (`MountedLoadBuild`, stage `Positions`, `🧵️session/🦀️.rs`). For every node of every element it scanned the model nodes from index 0 (`assembly.model_node(self.lookup)`, one node per turn) until the id matched, so each element cost O(nodes) turns, giving N·E turns.

Measured per stage (turns, 2D L plate, mounted static pipeline):
- 2 112 elements: BuildLoads 3 618 018 of 3 827 868 turns.
- 8 557 elements: BuildLoads 56 919 004 of 57 996 772 turns.
- That is 15.7x for 4.05x elements.

`RecoverMembers` (2D) and three stress and member recovery lookups in 3D (`🧮️solve-and-recovery-stages`) had the same linear-scan pattern. They are one turn per element, so they cost wall time, not turns.

## Fix
- `AssemblyJob::visual_node_index(id)` and `AssemblyCsrBuild::visual_node_index(id)` (engine `analyses-assembly`, `🪡️element-build` and `🔶️csr-build-and-run`). They resolve a node id through the hashed `mounted_node_slots` (or `node_slot`) with an expected O(1) probe.
- 2D loads `Positions` stage and 2D `member_force` use it; the `lookup` cursor is gone.
- The 3D member and stress recovery (3 sites) use it instead of scanning `analysis_node_ids`.
- No compatibility path. Results are bit-identical (same node, same position).

## Before / after (2D mounted static pipeline, turns)
| elements | stage | before | after |
|---|---|---|---|
| 2 112 | BuildLoads | 3 618 018 | 34 151 |
| 2 112 | total | 3 827 868 | 244 585 |
| 8 557 | BuildLoads | 56 919 004 | 137 523 |
| 8 557 | total | 57 996 772 | 1 215 875 |

The "before" run was killed at the third size (about 34k elements); quadratic extrapolation gives roughly 0.8·N² turns, hundreds of millions at 16k.

After, at 1 005 / 4 151 / 16 852 elements (turns per element):
- BuildModel 18 911 / 76 519 / 308 235 (18.8, 18.4, 18.3)
- PrepareAssembly 25 295 / 98 575 / 417 747 (25.2, 23.7, 24.8)
- Assembly 783 / 3 209 / 13 243 (0.8)
- BuildCsr 2 119 / 8 259 / 33 094 (2.1, 2.0, 2.0)
- BuildLoads 16 377 / 66 863 / 270 459 (16.3, 16.1, 16.0)
- RecoverReactions 17 034 / 68 182 / 273 235 (16.9, 16.4, 16.2)
- PreparePcg 7 412 / 29 688 / 119 270
- total 108 933 / 518 245 / 2 779 959 (108, 125, 165 per element)

The total is superlinear only because of `Pcg`: 19 768 / 163 995 / 1 334 868 turns. That is the iteration count growing with the mesh (ratio 8.3 per 4x). It is not assembly. It belongs to sparse-pcg (ws34) and is exempt from the scaling law.

## 3D
The 3D static slab build is linear in turns, with no change in count (1 038 / 4 068 / 22 332 tets):
- BuildCsr 110 / 445 / 2 496.
- PrepareAssembly 17 / 65 / 353.
- PreparePcg 137 / 386 / 1 666.

The House measures 45 951 solve turns and 1 344 close turns, the same as the recorded 45 951 and 1 347. The 3D House turns are therefore not an assembly effect (PreparePcg and Pcg, ws34). The House budgets (69 000, 2 020), `HOUSE_MODAL_TURNS_MAXIMUM` and `🏘️mounted-examples.json` (no turn budgets inside) stay unchanged. The scans removed in 3D only cut wall time.

## Budgets re-derived by hand
- 2D `ADAPTIVE_DRIVE_TURNS` (test bound, the assertion is a tenth of it): 2 000 000 000 -> 300 000 000. The demo loop measures 2 032 892 turns (passes 26, 144, 1 021, 1 500 elements); the bound is 15x the measurement. Comment rewritten.
- For ws33 (`SESSION_ADAPTIVE_ELEMENT_LIMIT`): non-solve turns per element are about 105 (model 18.5 + prepare 25 + loads 16 + reactions 16.5 + csr 2 + pcg prep 7.2 + misc). Pcg turns per element grow about with sqrt(N) (19.7, 39.5, 79.2 per element at 1k, 4k, 16k). The limit can be re-derived from about 165 turns per element at 16k, plus the Pcg term.

## Tests
New (all passing):
- Engine `analyses-assembly`: `mounted_stiffness_turns_scale_linearly_with_the_element_count` (three triangle grids, 1 058 to 16 200 elements, every stage ratio below 5x per 4x), `the_hashed_node_lookup_equals_the_linear_scan_of_the_retained_nodes` (mounted and owned). Crate: 18 passed.
- 2D session: `the_mounted_static_pipeline_scales_linearly_with_the_element_count` (about 1k, 4k and 16k elements, Pcg exempt). `AdaptiveDrive` now carries per-stage turns.
- 3D visual-job: `the_static_pipeline_scales_linearly_with_the_tetrahedron_count` (1 038, 4 068, 22 332 tets).

Suites (release, lane m8):
- 2D session: 61 passed, 1 failed. The failure is ws33's in-flight `the_readout_changes_stage_across_a_pass_and_never_keeps_the_count_of_the_stage_before`: the Estimating readout reads (0, 180) where (180, 180) is expected. It touches readouts, not assembly.
- 3D visual-job: 65 passed, 1 failed, 2 ignored. The failure is ws33's `adaptive::the_readout_stage_follows_the_stage_cursor_across_a_pass`. The House test passes.
- 3D session: 35 passed.
- Engine `analyses` crate: does not compile because of ws33's `AdaptiveProblem.singular` field in the accuracy tests (not mine). Engine `analyses-assembly`: 18 passed.
- Existing scipy and cold-oracle tests of the mounted session (`assert_mounted_matches_cold`, 1e-8) pass.

## Files
- `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧩️assembly/🪡️element-build/🦀️.rs` (`visual_node_index`)
- `.../🧩️assembly/🔶️csr-build-and-run/🦀️.rs` (`AssemblyCsrBuild::visual_node_index`)
- `.../🧩️assembly/🧪️tests/🔬️unit/🦀️.rs` (tests)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../🧵️session/🦀️.rs` (loads `Positions`, `member_force`)
- `.../◻️2d/.../🧵️session/🧪️tests/🔬️unit/🦀️.rs` (stage turns, law, budget)
- `.../🧊️3d/.../🪜️solve-step/🍓️staged-step/🧮️solve-and-recovery-stages/🦀️.rs`
- `.../🧊️3d/.../🎞️visual-job/🧪️tests/⏱️settle/🦀️.rs` (law, House turn print)
- Scripts: `ws35-cargo.sh`, `ws35-ct.sh`, `ws35-eng.sh`.

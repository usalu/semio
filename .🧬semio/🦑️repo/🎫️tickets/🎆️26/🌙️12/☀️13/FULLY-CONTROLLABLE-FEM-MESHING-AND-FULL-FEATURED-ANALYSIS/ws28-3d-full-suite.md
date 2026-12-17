# 🧪️ ws28: full 3D FEM plugin and FEM engine suites (2026-12-14/15)

Native, `-j 4`. 3D lane `C:\semio\.cache\t\m3` (kept), engine lane `m4` (deleted). Drivers: `ws28-ct.sh` (3D, engine), `ws28-engine.sh` (every engine crate through `ws21-cargo.sh`), `ws28-summary.py` (log digest). Debug for the workspace; the House-scale crates (editor, session, io, visual-job, engine lib) in `--release` because their debug runs exceed 20 min (session and io House tests were stopped after ~10 min in debug and rerun in release).

## Result: everything green, no production code was red

| group / crate | pass | fail | ignored | profile |
|---|---|---|---|---|
| 3D engine lib (incl. new conformity refusal test) | 90 | 0 | 2 (oracle dumps) | release |
| 3D model: lib 6, cold_reference_graph 2, fixed_dofs_laws 1, original_fem_receiving 4, structure_laws 9 | 22 | 0 | 0 | debug |
| editor lib / editor_app / editor_app_2 / editor_live_cleanup / statik_pane_smoke | 11 / 128 / 139 / 6 / 3 | 0 | 0 | debug and release (both green) |
| editor-visual-job lib | 61 | 0 | 0 | release |
| editor-session lib | 35 | 0 | 0 | release |
| io lib (House examples) | 16 | 0 | 0 | release |
| mutations (lib 42 + 12 kind/grammar targets) | 1 101 | 0 | 0 | debug |
| scene / viewer | 10 / 6 | 0 | 0 | debug |
| snapshot-tests | 46 | 0 | 0 | debug |
| interaction / panels / terminology / model-window / results-window | 26 / 26 / 4 / 2 / 2 | 0 | 0 | debug |
| root `semio-s-artifact-fem-3d` (sqlite, bun child) | 17 | 0 | 0 | debug |
| mesh crates (mesh 3, elements 3), diff, guards, load, material, analysis, boundary, commands, ... | 6 | 0 | 0 | debug |
| `bun test` (sqlite snapshot, `bun:sqlite`) | 33 | 0 | 0 | bun 1.4.2 |
| engine: mesh 45, mesh-derived 16, analyses 97, analyses-assembly 16, analyses-model 10, static 66, elements2d 1, elements3d 7, sparse 14, sparse-pcg 31, sparse-subspace 24, sparse-ldlt 11, formulation 13, model/algebra/payload-turns 0 | 351 | 0 | 0 | debug |

Totals: 3D Rust 1 724 distinct tests (the debug and release editor runs counted once) pass, 0 fail, 2 ignored (by design); bun 33; engine 351. Zero failures.

## Findings and fixes
- No failing test was found in any crate. The reds listed in the earlier reports are all gone.
- Environmental, not code: (1) `rustc` hit `STATUS_ACCESS_VIOLATION` once in the editor-commands lib with `-Z threads=0`; the plain retry compiled. (2) The disk reached 0 bytes free during a release link; older duplicate artefacts in the lane were deleted (38 GB) and the build resumed. (3) A mid-flight framework change of the other agent (`Canvas2dSnapshotStore`, `visual-job` call arity) broke the 2D model-window compile once; the retry after it landed compiled, and visual-job and editor passed on the new tree. (4) `semio-s-fem-mesh-derived` `complete_portable_region_surface_corpus` needs `SEMIO_FEM_NEUTRAL_RESULTS` from its owning command; with the variable set (ticket generated folder) it passes.

## New test (conformity refusal path)
`P3/⚙️engine/🧊️3d/🧪️tests/🔗️conforming/🦀️.rs::a_contact_the_rounds_cannot_settle_is_refused_with_the_labelled_reason_for_both_solids`: a column and a beam of different axes whose side contact needs completion. With the default four rounds `SolidPlan::new(&doc).refused` is empty; with zero rounds (`SolidPlan::new_rounded(&doc, &[], 0)`) it holds the one contact, and `footprints_of` returns `Fem3dError::MeshFailed` for both solids (`solid_id` column and beam) whose reason carries the `en: the contact of column and beam could not be made conforming` and the `de: der Kontakt von column und beam liess sich nicht konform machen` halves. Passes.

To make the path reachable without a pathological document, `SolidPlan::new_refined` now delegates to the new `SolidPlan::new_rounded(doc, refinement, rounds)` (`conform_lateral` takes the rounds; `LATERAL_ROUNDS` stays the production value 4), and `footprints_of` is `pub(crate)`. Files: `P3/⚙️engine/🧊️3d/🕸️meshing/🦀️.rs`, `P3/⚙️engine/🧊️3d/🧪️tests/🔗️conforming/🦀️.rs`.

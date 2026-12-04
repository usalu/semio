# Result H475: H388e split into five stages

Source /Users/ueli/semio-wave-sp/1201/H436/H388 (27 files; 1 already live and dropped, 1 refreshed against live: typed-operations). All bases verified OK by H411/stale.py. Crate and dependent counts via rustGraphV1/rustClosureV1 (H475/dep.ts) and rustClassifyV1 (H475/cls.ts).

| Stage | Files | Crates (closure dependents; classify) |
|---|---|---|
| H388f1 | 4 Rust | draw-drawing-model, draw-drawing-geometry (3619 closure, names=0, so callers mode adds none), renderer-wgpu-engine-graph (63, names=0) |
| H388f2 | 2 Rust | s-artifact-procedural-3d-editor (21, 1 name), plugin-tests-01 (3, 8 names) |
| H388f3 | 1 Rust | plugin-runtime-ops (typed-operations; 3619 closure, 5 names; one line removed) |
| H388f4 | 1 Rust | plugin-reactor-lifecycle (cleanup-pumps; 3619 closure, 84 names; unused import plus one line removed) |
| H388f5 | 18 TS/JS/sty | no Rust |

hub open-space was already live (dropped). f3 and f4 are the only stages whose callers-mode scope could stay large (the surface parse flags the removal as interface change); they are isolated so the others cannot be blocked. If the gate still refuses f3/f4, the lines are pure eprintln removals (f4 also drops the now-unused LAST_MAINTENANCE_STAGE import) and need a body-only gate fix or a cap exemption, not further splitting (one file each).

# 🧪️ Stack B: native verification, in run order

Basis: the `apply-b.sh` list as of 2026-12-23 06:45, **36 patches including `3d:310-cluster-paste`** (37 entries since `3d:414-show-mode-descriptions`) (`185b` and `188b` are optional and do not exist). Applied with `-F0 -E`, without a reject, to a scratch copy of the touched files of the live tree (stack A applied). Counts come from that copy. **Nothing was compiled or run.** A later change to a B patch or to the live tree invalidates the counts.

## Before C1
1. Only after stack A compiles and its tests are green. From the repo root: `sh "$T/generation3d-next/apply-b.sh" --check`, then without `--check` (`T` = the ticket folder).
2. **Content patches `c1`, `c1b`, `c3`:** 2D reported `c1b` rebased and approved as step 1; the older "do not apply" wording on `c1`/`c3` is obsolete.
3. Lock refresh (follow-up 1), then the job runner in the coordinating session: `python3 "$T/one-local-cargo.py" run`.

```sh
J="$T/one-local-cargo.py"   # each call prints a job number; python3 "$J" wait <number>
```

## How to read the counts
Test attributes in files reachable from each package's targets. **Unlike TESTS-A they include `#[semio_framework_async_macros::async_test]`**, which TESTS-A's method skips; so for the same crate A's figure can be much lower than here (e.g. brep-tests 194 there is 265 before B here). `(+n)`/`(-n)` is B's change against today's live tree. `cfg`-gated or macro-generated tests can still shift cargo's totals. Crates without tests are compiled only. A crate is listed when B touches its manifest or a file its targets include; downstream consumers are not listed, except five unchanged B-rep test crates that are the baseline for the rewritten kernel.

`semio-plugin` needs the three features in the command, else some test targets are skipped silently.

## Phase 1: compile
Solids first, then leaf to heavy. Each job also builds its dependencies; `check` keeps going.

**C1** — framework B-rep (solids), with the unchanged B-rep test crates; 19 crate(s)
```sh
python3 "$J" check "🧰️framework" -p semio-framework-3d-brep-curve -p semio-framework-3d-brep-curve-tests -p semio-framework-3d-brep-surface -p semio-framework-3d-brep-intersect-tests -p semio-framework-3d-brep-queries -p semio-framework-3d-brep-queries-location -p semio-framework-3d-brep-queries-tests -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-boolean-unit-tests -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-boolean -p semio-framework-3d-brep-boolean-stitch -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-arena -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-construction-editors -p semio-framework-3d-brep-engine -p semio-framework-3d-brep-engine-session -p semio-framework-3d-brep-engine-tests --tests
```

**C2** — framework, the rest; 4 crate(s)
```sh
python3 "$J" check "🧰️framework" -p semio-framework-expression -p semio-framework-value-control-physical -p semio-framework-diagnostic -p semio-framework-kernel --tests
```

**C3** — flow brep extension (solids); 6 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-original-jobs -p semio-s-plugin-flow-brep-mesh -p semio-s-plugin-flow-brep-modelling -p semio-s-plugin-flow-brep-operators -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

**C4** — repo root workspace (os, renderer, plugin, content); 10 crate(s)
```sh
python3 "$J" check "." -p semio-framework-content -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-os-flow-drawing -p semio-os-flow-preview -p semio-plugin-extension -p semio-plugin-tests-06-2 -p semio-plugin -p semio-os-flow -p semio-renderer-wgpu-program-bridge --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**C5** — `…/🗄️stdio/🖋️dxf`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**C6** — `…/🗄️stdio/🎨️svg`; 2 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-snapshot -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests --tests
```

**C7** — `…/🗄️stdio/🖊️dwg`; 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-geometry -p semio-s-artifact-stdio-dwg-snapshot-drawing -p semio-s-artifact-stdio-dwg-write --tests
```

**C8** — `…/🌊️flow/🧩️extensions/🖍️draw`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**C9** — `…/🌀️procedural/🫀️foundation`; 4 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-procedural-core-generation-sqlite -p semio-s-procedural-core-generation-sqlite-native -p semio-s-procedural-core-graph-authoring -p semio-s-artifact-procedural-retained-source --tests
```

**C10** — `…/🗄️stdio/🧿️semio`; 4 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing --tests
```

**C11** — `…/🌍️gis/🗺️gismap`; 3 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-tests --tests
```

**C12** — `…/🗒️note/🗒️note`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**C13** — `…/🖨️raster/🖨️raster`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**C14** — `…/🌀️procedural/🌀️generation2d`; 19 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-mut-document -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-retained-provisional -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-generation2d-pdf-export --tests
```

**C15** — `…/🎞️animate/🎬️presentation`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**C16** — `…/🌀️procedural/🧊️generation3d`; 15 crate(s)
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-schema-descriptor -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-3d-io -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-viewer-commands -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-dispatch -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-generation3d --tests
```

**C17** — `✏️s/🧑‍💻dev/🧩️composition`; 1 crate(s)
```sh
python3 "$J" check "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**C18** — `✏️s`; 2 crate(s)
```sh
python3 "$J" check "✏️s" -p semio-s-spatial-kernel-semio-session -p semio-s-declared-inference --tests
```

## Phase 2: tests
**Totals: 2775 run, 3 ignored** (net +66 from B). Do not force ignored tests.

**T1** — framework B-rep (solids), with the unchanged B-rep test crates; after C1; expect **586 run, 2 ignored**: framework-3d-brep-curve 73, framework-3d-brep-curve-tests 73 (unchanged), framework-3d-brep-surface 43, framework-3d-brep-intersect-tests 39 (unchanged), framework-3d-brep-queries 15, framework-3d-brep-queries-location 35, framework-3d-brep-queries-tests 21 (unchanged), framework-3d-brep-construction-unit-tests 43 (unchanged), framework-3d-brep-boolean-unit-tests 27 (unchanged), framework-3d-brep-analysis 29, framework-3d-brep-boolean 23 (+4), framework-3d-brep-boolean-stitch 2, framework-3d-brep-representation 18, framework-3d-brep-arena 13, framework-3d-brep-construction 6, framework-3d-brep-construction-editors 8, framework-3d-brep-engine 45, framework-3d-brep-engine-session 4, framework-3d-brep-engine-tests 69 (+1) (+2 ignored)
```sh
python3 "$J" test "🧰️framework" -p semio-framework-3d-brep-curve -p semio-framework-3d-brep-curve-tests -p semio-framework-3d-brep-surface -p semio-framework-3d-brep-intersect-tests -p semio-framework-3d-brep-queries -p semio-framework-3d-brep-queries-location -p semio-framework-3d-brep-queries-tests -p semio-framework-3d-brep-construction-unit-tests -p semio-framework-3d-brep-boolean-unit-tests -p semio-framework-3d-brep-analysis -p semio-framework-3d-brep-boolean -p semio-framework-3d-brep-boolean-stitch -p semio-framework-3d-brep-representation -p semio-framework-3d-brep-arena -p semio-framework-3d-brep-construction -p semio-framework-3d-brep-construction-editors -p semio-framework-3d-brep-engine -p semio-framework-3d-brep-engine-session -p semio-framework-3d-brep-engine-tests --tests
```

**T2** — framework, the rest; after C2; expect **188 run, 0 ignored**: framework-expression 96 (+2), framework-value-control-physical 16 (+1), framework-diagnostic 27, framework-kernel 49 (+2)
```sh
python3 "$J" test "🧰️framework" -p semio-framework-expression -p semio-framework-value-control-physical -p semio-framework-diagnostic -p semio-framework-kernel --tests
```

**T3** — flow brep extension (solids); after C3; expect **285 run, 0 ignored**: s-plugin-flow-brep-operators 1, s-plugin-flow-brep 3, s-plugin-flow-brep-tests 281 (+16)
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep-operators -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-tests --tests
```

**T4** — repo root workspace (os, renderer, plugin, content); after C4; expect **260 run, 0 ignored**: framework-content 12 (+7), os-kernel-neural-engine-model 20, os-kernel-neural-engine-registry 20, os-flow-drawing 83 (-2), os-flow-preview 10, plugin-extension 18, plugin-tests-06-2 30 (+1), plugin 35 (+6), os-flow 9, renderer-wgpu-program-bridge 23
```sh
python3 "$J" test "." -p semio-framework-content -p semio-os-kernel-neural-engine-model -p semio-os-kernel-neural-engine-registry -p semio-os-flow-drawing -p semio-os-flow-preview -p semio-plugin-extension -p semio-plugin-tests-06-2 -p semio-plugin -p semio-os-flow -p semio-renderer-wgpu-program-bridge --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**T5** — `…/🗄️stdio/🖋️dxf`; after C5; expect **3 run, 0 ignored**: s-artifact-stdio-dxf-snapshot 3
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**T6** — `…/🗄️stdio/🎨️svg`; after C6; expect **6 run, 0 ignored**: s-artifact-stdio-svg-handcrafted-diff-codec-tests 6
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests --tests
```

**T7** — `…/🗄️stdio/🖊️dwg`; after C7; expect **48 run, 1 ignored**: s-artifact-stdio-dwg-write 48 (+1) (+1 ignored)
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-write --tests
```

**T8** — `…/🌊️flow/🧩️extensions/🖍️draw`; after C8; expect **27 run, 0 ignored**: s-plugin-flow-draw 27 (-11)
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**T9** — `…/🌀️procedural/🫀️foundation`; after C9; expect **5 run, 0 ignored**: s-artifact-procedural-retained-source 5 (-1)
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-artifact-procedural-retained-source --tests
```

**T10** — `…/🗄️stdio/🧿️semio`; after C10; expect **68 run, 0 ignored**: s-artifact-stdio-drawing-import 19 (+7), s-artifact-stdio-drawing-export 37 (+6), s-artifact-stdio-cad-export 4, s-artifact-stdio-drawing 8
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing --tests
```

**T11** — `…/🌍️gis/🗺️gismap`; after C11; expect **113 run, 0 ignored**: s-artifact-gis-gismap-mutations 15, s-artifact-gis-gismap-gismap 13, s-artifact-gis-gismap-tests 85 (+1)
```sh
python3 "$J" test "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-tests --tests
```

**T12** — `…/🗒️note/🗒️note`; after C12; expect **15 run, 0 ignored**: s-artifact-note-note-v1 15
```sh
python3 "$J" test "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**T13** — `…/🖨️raster/🖨️raster`; after C13; expect **9 run, 0 ignored**: s-artifact-raster-raster-io-formats 9
```sh
python3 "$J" test "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**T14** — `…/🌀️procedural/🌀️generation2d`; after C14; expect **422 run, 0 ignored**: s-artifact-procedural-2d-model 11, s-artifact-procedural-2d-preview-eval 19 (-4), s-artifact-procedural-2d-mutations 221 (+10), s-artifact-procedural-2d-examples 3, s-artifact-procedural-2d-io-text 16, s-artifact-procedural-2d-io-binary 7, s-artifact-procedural-2d-mode-edit 3, s-artifact-procedural-2d-mode-generate 3 (-1), s-artifact-procedural-2d-host 4, s-artifact-procedural-2d-editor-commands 1, s-artifact-procedural-2d-io 13 (+1), s-artifact-procedural-2d-svg-publication 4, s-artifact-procedural-2d-editor 93 (+3), s-artifact-procedural-2d-retained-source-laws 8, s-artifact-procedural-2d-io-sqlite 14, s-artifact-procedural-generation2d-pdf-export 2
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-generation2d-pdf-export --tests
```

**T15** — `…/🎞️animate/🎬️presentation`; after C15; expect **105 run, 0 ignored**: s-artifact-animate-presentation-mutations 105
```sh
python3 "$J" test "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**T16** — `…/🌀️procedural/🧊️generation3d`; after C16; expect **237 run, 0 ignored**: s-artifact-procedural-3d-editor-config 10 (+1), s-artifact-procedural-3d-model 12 (+2), s-artifact-procedural-3d-preview-eval 21, s-artifact-procedural-3d-viewer 7, s-artifact-procedural-3d-editor-commands-2 6, s-artifact-procedural-3d-editor-commands 1, s-artifact-procedural-3d-import-document 2 (+1), s-artifact-procedural-3d-editor-dispatch 1, s-artifact-procedural-3d-editor 3, s-artifact-procedural-generation3d 174 (+12)
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-dispatch -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-generation3d --tests
```

**T17** — `✏️s/🧑‍💻dev/🧩️composition`; after C17; expect **365 run, 0 ignored**: s-composition-laws 365
```sh
python3 "$J" test "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**T18** — `✏️s`; after C18; expect **33 run, 0 ignored**: s-spatial-kernel-session 27, s-declared-inference 6
```sh
python3 "$J" test "✏️s" -p semio-s-spatial-kernel-semio-session -p semio-s-declared-inference --tests
```

## Stepped operators and booleans: what to compare
The new "direct" forms drain the same stages as the stepped route, so direct == stepped proves no correctness. The independent references are the third-party values in each table and the A-era suites below, which must give the same results as in the A run. All brep-tests names are in `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/`.

| Patch | New tests (cases) | A baseline to compare with |
|---|---|---|
| 185 boolean machine | boolean `🔬️stepped`: `stepped_equals_blocking`, `cancel_and_close_leave_the_body_unchanged`, `a_compound_operand_is_united_in_the_same_unit_stream` | `semio-framework-3d-brep-boolean-unit-tests` (exact volumes), boolean `differential`, engine-tests `🔀️booleans`, brep-tests `🔗️original-booleans.rs` |
| 186 sweeps | `sweeps_run_in_stages` (4) | `sweeps_follow_the_direct_path`, `🛤️original-straight-sweeps.rs` |
| 187 sew, heal, validate | `utilities_run_in_stages` (3) | `exchange_follows_the_direct_path`, `measures_follow_the_direct_path`, `🩹️retained-heal.rs` |
| 188 surface∩surface, mass | `queries_run_in_stages` (3), `a_stepped_mass_is_the_analytic_mass` (32 − π/2) | `curves_and_surfaces_follow_the_direct_path`, `measures_follow_the_direct_path`, analysis and engine mass tests |
| 189, 189b publication | boolean `cancel_at_every_publication_step_writes_nothing`; engine-tests `a_boolean_admission_over_a_compound_leaves_the_session_byte_identical`; `three_radii_at_every_box_corner_are_the_same_on_the_direct_and_the_retained_path` | `📣️retained-notices.rs`, engine-tests `⏱️operation-jobs` and `a_boolean_cancelled_halfway_to_publication_leaves_the_session_unchanged` |
| 190b modelling | `modelling_operations_run_in_stages` (6) | `features_…`, `sweeps_follow_the_direct_path`, the route-stock law |
| 191 union of a list | `a_union_of_a_list_runs_one_boolean_unit_per_turn` (2) | `🧭️modelling.rs` `every_case_answers_its_expected_values_or_refusal` (union rows) |
| 192 sections, contours | `sections_and_contours_run_one_section_unit_per_turn` (2) | same modelling test (section and contour rows) |
| 193 volume, area, centre | `volume_area_and_centre_integrate_one_face_per_turn` (6) | `measures_follow_the_direct_path`, `original_volume_integrates_a_live_polygonal_solid_one_coedge_at_a_time` |
| 194 placements | `placements_copy_and_map_one_slice_per_turn` (6) | `transforms_follow_the_direct_path`, `🧰️original-box-placement.rs` |
| 195 convex hull | `a_convex_hull_runs_one_engine_unit_per_turn` (1) | `curves_and_surfaces_follow_the_direct_path` |
| 196 bounding box, distance, closest, length, classify | `measures_that_walk_a_shape_run_one_unit_per_turn` (5) | `measures_follow_the_direct_path`; `original_solid_distance_measures_supported_solid_pairs`, `original_certified_solid_queries_cover_contact_and_exact_box_distance`, `original_classify_reads_retained_orthogonal_boolean_material`, `original_bounding_box_uses_exact_analytic_world_axes` |
| 197 fits | `curve_and_surface_fits_run_one_unit_per_turn` (4) | `curves_and_surfaces_follow_the_direct_path` |

## Expected or possible failures
- `300.md` expected the retained TXT-import law to fail: it wants a chunked parse, `Err` after cancel and several cancel hops; 308 still says unmet.
- `300.md` also named export-option rosters, command-surface verbs, "Import/Export Artifact" labels and brep catalogue/descriptor laws; 308 says they were updated. Unverified.
- `b4-notes.md`: PDF sampling in the export-steps law and the usvg page-size law are unproven; a production ingress law still asserts 14 mutation variants of 18.
- Retained grant quotes are unmeasured (`GRANTS.md`; `190-grant-measurement` is not in B): read a grant failure as a quote problem first.

## Follow-ups, in order
1. **Locks** (before C1): `"$T/refresh-locks.sh" <minutes since apply, with margin>`, then `cargo metadata --locked` for hub, root, `✏️s`, framework (`bridge-crates.py` first if another machine's crate is missing).
   - New crates: `semio-framework-content` (root member), `semio-s-procedural-core-graph-authoring` (procedural foundation member, used by generation2d and 3d).
   - New external dependency: `dxf 0.6` (dev, drawing import) — needs network.
   - New edges: generation2d model → `expression`; 3d `node-graph-edit` → `mut-synapses`; `import-document` → `flow-flow`, `mut-synapses`.
   - Removed: draw → `value-native-owned` (and `pack` becomes dev-only); flow drawing → `value-source-hold`; 2d `node-graph-edit` → `diagnostic`.
2. **Compile** C1–C18.
3. **Schema document index**: B adds lines by hand (`c3`, `b6`, `310`); regenerate if its law complains. `c1` also adds folders that no taxonomy check has seen.
4. **Descriptors and extension repackaging** (wasm builds; before the descriptor and packaged-component tests in T3, T4, T14, T16, T17):
   ```sh
   repo run workspace:components --output=stream -- describe flow-extension-brep flow-extension-draw procedural --profile prototype
   ```
   Why: brep `exportShapes` and `length`/`lengths` outputs; draw loses `readText`; generation2d/3d gain `setClusterView`, lose `flowDrawText*`, change export actions; `99` edited the hub procedural descriptor by hand, so check that the regeneration agrees. The command form is from `../generation2d-next/tests-a-answers.md`, not run.
5. **Regenerations**: no B note names a write-mode fixture step (`b4`: no committed generation2d binary fixture changes). If the drawing record-spec or pack laws fail, use steps c–e of `tests-a-answers.md`.
6. **Tests** T1–T18.
7. **Outside cargo** (run through `repo`): `stepped-*.test.ts` oracles in brep-tests; `305` command-arguments, `303` piece-lengths, content, extension-lane, graph-authoring `🔬️oracle`, length-units, sqlite and svg-page TS tests; Python `🌀️mutate-procedural-2d-1`; the `mutate-…-editor-config` feature test (310). The dxf `🧪️tests/🐍️.py` (ezdxf) has no runner and was never run.
8. **Wasm and browser** (no native test reads it):
   ```sh
   repo run semio-framework-os-flow-browser-package:wasm --configuration=prototype
   repo run @semio-tech/framework-os-node-graph-rs:wasm --configuration=prototype
   ```
   Then the journeys (`303`: `export-step-file`, `import-stl-file`) and, for `c4a`, `await semioMeasureExtensionLane()` (`c4a-notes.md`).

## The five riskiest patches
1. **`185` + `189`/`189b` boolean machine and atomic publication.** The core boolean is rewritten and every caller drives it. On failure: compare volumes with boolean-unit-tests first; then unit order against `stepped_equals_blocking`; byte-identity failures → `BodyTransfer::absorb` (only its last step may write); grant failures → the last publication unit grows with the result (16 MiB quote); compile errors → `Send` and the removed retirement impl of `BrepBooleanJob`.
2. **`b4-length-unit`** (required field, ~19 crates, every codec). On failure: missing-field/decode errors → a hand-written fixture or a codec lacking `lengthUnit` (binary tag 17, record field 8); byte-size laws → the census counting the unit; page-size mismatches → SVG/PDF unit conversion; 3D sqlite failures → `project_document`/`reconstruct_document`.
3. **`b7` + `306` + `310` graph authoring and cluster paste.** A new never type-checked crate replaces both apps' modules; 310 adds a config field and command to 3D. On failure: errors in `🕸️graph-authoring` surface first in C9; encoding failures at runtime → a mutation missing from the window/config mutation text list; paste laws → `clusterPath` handling in `paste_emit`; config fixture failures → the schema lanes of `set-cluster-path`.
4. **`300`–`309` 3D file import/export.** Written against a sketch, then rewired to `b6`; `309` rewrites it again. On failure: compile → dispatch macros and `shapes_resolve`, `HostOnly` lane carrying an extension call; capacity refusals → route extent and the 30 720-byte note / 64 KiB payload limits; STEP export refusal → brep bundle must use `geometry_session()`; roster and label laws → the lists in "Expected or possible failures".
5. **`190b`–`197` stepped direct route.** Many operators moved onto new plans with no notes. On failure: a wrong value → the stage plan of that operator (compare the A baseline above, not "direct"); wrong turn count → the table's expectation versus units per face/slice; live-handle mismatch after cancel → ledger/release in `staged`; hang → a stage that never reports done; compile → `engine/⏱️operation-jobs/🪜️staged` and `Send`.

## 2D

Every `2d:` patch of `apply-b.sh` (`99`, `c1`, `c1b`, `c3`, `18`, `b4`, `c4a`, `b3`, `b5`, `b6`, `b7`). These are **subsets of the C/T jobs above**: use them to verify the 2D part alone or to re-run it after a fix; do not add their counts to the totals above. Counted 2026-12-23 from a scratch copy with all of B applied (including `310` as of 06:55; `-F0 -E`, no reject); nothing compiled or run. A crate is listed when a `2d:` patch touches its manifest or a file its targets include (`mod`, `#[path]`, `include!`, `include_str!`). Behaviour notes: `../generation2d-next/{99,18,b3,b4,b5,b6,b7,c,c4a}-notes.md`.

**Count correction to the jobs above:** they include `async_test` but not the tests a macro expands to. `semio_plugin::history_edit_acceptance_law!` adds 5 each to `s-artifact-procedural-2d-editor` (**98**, not 93) and `s-artifact-procedural-generation3d` (**180**: 175 after the current `310`, +5), so T14 is 427 and T16 243. Other macro-generated tests in 3D-only crates were not checked. `../native-tests-2d.md` (stack A) already counts both.

### Prerequisites
1. `apply-b.sh` after stack A is green (`--check` first).
2. Lock refresh (`"$T/refresh-locks.sh" <minutes>`): new crates `semio-framework-content`, `semio-s-procedural-core-graph-authoring`; new `dxf 0.6` dev-dependency (network); edges as in follow-up 1 above. Then `python3 "$J" run` in the coordinating session.
3. Descriptors before the descriptor and packaged-component laws (draw, generation2d/3d, editor routes): `repo run workspace:components --output=stream -- describe flow-extension-brep flow-extension-draw procedural --profile prototype`; check the hand-edited hub procedural descriptor (`99`) against the result.
4. No 2D patch of B needs a write-mode fixture step; regenerate the schema document index only if its law complains (`c3`, `b6`).
5. Browser only: `repo run semio-framework-os-flow-browser-package:wasm --configuration=prototype`, `repo run @semio-tech/framework-os-node-graph-rs:wasm --configuration=prototype`.

### Compile checks (smallest first, 16 jobs; `J` as above)

**2C1** — framework, the rest
```sh
python3 "$J" check "🧰️framework" -p semio-framework-expression -p semio-framework-diagnostic -p semio-framework-kernel --tests
```

**2C2** — repo root workspace (os, renderer, plugin, content)
```sh
python3 "$J" check "." -p semio-framework-content -p semio-os-flow-drawing -p semio-os-flow-preview -p semio-plugin-extension -p semio-plugin-tests-06-2 -p semio-plugin -p semio-os-flow -p semio-renderer-wgpu-program-bridge --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**2C3** — `…/🗄️stdio/🖋️dxf`
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**2C4** — `…/🗄️stdio/🎨️svg`
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-snapshot -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests --tests
```

**2C5** — `…/🗄️stdio/🖊️dwg`
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-geometry -p semio-s-artifact-stdio-dwg-snapshot-drawing -p semio-s-artifact-stdio-dwg-write --tests
```

**2C6** — `…/🌊️flow/🧩️extensions/🖍️draw`
```sh
python3 "$J" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**2C7** — `…/🌀️procedural/🫀️foundation`
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-procedural-core-generation-sqlite -p semio-s-procedural-core-generation-sqlite-native -p semio-s-procedural-core-graph-authoring -p semio-s-artifact-procedural-retained-source --tests
```

**2C8** — `…/🗄️stdio/🧿️semio`
```sh
python3 "$J" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing --tests
```

**2C9** — `…/🌍️gis/🗺️gismap`
```sh
python3 "$J" check "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-tests --tests
```

**2C10** — `…/🗒️note/🗒️note`
```sh
python3 "$J" check "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**2C11** — `…/🖨️raster/🖨️raster`
```sh
python3 "$J" check "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**2C12** — `…/🌀️procedural/🌀️generation2d`
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-mut-document -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-retained-provisional -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-generation2d-pdf-export --tests
```

**2C13** — `…/🎞️animate/🎬️presentation`
```sh
python3 "$J" check "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**2C14** — `…/🌀️procedural/🧊️generation3d`
```sh
python3 "$J" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-generation3d --tests
```

**2C15** — `✏️s/🧑‍💻dev/🧩️composition`
```sh
python3 "$J" check "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

**2C16** — `✏️s`
```sh
python3 "$J" check "✏️s" -p semio-s-declared-inference --tests
```

### Tests (after their checks): **1425 run, 1 ignored** in 16 commands

**2T1** — framework, the rest: **172 run, 0 ignored** — framework-expression 96, framework-diagnostic 27, framework-kernel 49
```sh
python3 "$J" test "🧰️framework" -p semio-framework-expression -p semio-framework-diagnostic -p semio-framework-kernel --tests
```

**2T2** — repo root workspace (os, renderer, plugin, content): **220 run, 0 ignored** — framework-content 12, os-flow-drawing 83, os-flow-preview 10, plugin-extension 18, plugin-tests-06-2 30, plugin 35, os-flow 9, renderer-wgpu-program-bridge 23
```sh
python3 "$J" test "." -p semio-framework-content -p semio-os-flow-drawing -p semio-os-flow-preview -p semio-plugin-extension -p semio-plugin-tests-06-2 -p semio-plugin -p semio-os-flow -p semio-renderer-wgpu-program-bridge --tests --features semio-plugin/artifact-app-testing,semio-plugin/original-actor-context-testing,semio-plugin/reserved-producer-testing
```

**2T3** — `…/🗄️stdio/🖋️dxf`: **3 run, 0 ignored** — s-artifact-stdio-dxf-snapshot 3
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf" -p semio-s-artifact-stdio-dxf-snapshot --tests
```

**2T4** — `…/🗄️stdio/🎨️svg`: **6 run, 0 ignored** — s-artifact-stdio-svg-handcrafted-diff-codec-tests 6
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg" -p semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests --tests
```

**2T5** — `…/🗄️stdio/🖊️dwg`: **48 run, 1 ignored** — s-artifact-stdio-dwg-write 48 (+1 ignored)
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-write --tests
```

**2T6** — `…/🌊️flow/🧩️extensions/🖍️draw`: **27 run, 0 ignored** — s-plugin-flow-draw 27
```sh
python3 "$J" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw --tests
```

**2T7** — `…/🌀️procedural/🫀️foundation`: **5 run, 0 ignored** — s-artifact-procedural-retained-source 5
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🫀️foundation" -p semio-s-artifact-procedural-retained-source --tests
```

**2T8** — `…/🗄️stdio/🧿️semio`: **68 run, 0 ignored** — s-artifact-stdio-drawing-import 19, s-artifact-stdio-drawing-export 37, s-artifact-stdio-cad-export 4, s-artifact-stdio-drawing 8
```sh
python3 "$J" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-cad-export -p semio-s-artifact-stdio-semio-drawing --tests
```

**2T9** — `…/🌍️gis/🗺️gismap`: **113 run, 0 ignored** — s-artifact-gis-gismap-mutations 15, s-artifact-gis-gismap-gismap 13, s-artifact-gis-gismap-tests 85
```sh
python3 "$J" test "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-mutations -p semio-s-artifact-gis-gismap-gismap -p semio-s-artifact-gis-gismap-tests --tests
```

**2T10** — `…/🗒️note/🗒️note`: **15 run, 0 ignored** — s-artifact-note-note-v1 15
```sh
python3 "$J" test "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```

**2T11** — `…/🖨️raster/🖨️raster`: **9 run, 0 ignored** — s-artifact-raster-raster-io-formats 9
```sh
python3 "$J" test "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```

**2T12** — `…/🌀️procedural/🌀️generation2d`: **427 run, 0 ignored** — s-artifact-procedural-2d-model 11, s-artifact-procedural-2d-preview-eval 19, s-artifact-procedural-2d-mutations 221, s-artifact-procedural-2d-examples 3, s-artifact-procedural-2d-io-text 16, s-artifact-procedural-2d-io-binary 7, s-artifact-procedural-2d-mode-edit 3, s-artifact-procedural-2d-mode-generate 3, s-artifact-procedural-2d-host 4, s-artifact-procedural-2d-editor-commands 1, s-artifact-procedural-2d-io 13, s-artifact-procedural-2d-svg-publication 4, s-artifact-procedural-2d-editor 98, s-artifact-procedural-2d-retained-source-laws 8, s-artifact-procedural-2d-io-sqlite 14, s-artifact-procedural-generation2d-pdf-export 2
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-mutations -p semio-s-artifact-procedural-2d-examples -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-io-binary -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-retained-source-laws -p semio-s-artifact-procedural-2d-io-sqlite -p semio-s-artifact-procedural-generation2d-pdf-export --tests
```

**2T13** — `…/🎞️animate/🎬️presentation`: **105 run, 0 ignored** — s-artifact-animate-presentation-mutations 105
```sh
python3 "$J" test "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation-mutations --tests
```

**2T14** — `…/🌀️procedural/🧊️generation3d`: **195 run, 0 ignored** — s-artifact-procedural-3d-model 12, s-artifact-procedural-3d-editor 3, s-artifact-procedural-generation3d 180
```sh
python3 "$J" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-model -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-generation3d --tests
```

**2T15** — `✏️s/🧑‍💻dev/🧩️composition`: **6 run, 0 ignored** — composition-laws 6 (the four generation2d targets; T17 of 3D runs all of them)
```sh
python3 "$J" test "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --test generation2d-mounted-viewer --test generation2d-mounted-svg --test generation2d-mounted-text --test generation2d-example-export
```

**2T16** — `✏️s`: **6 run, 0 ignored** — s-declared-inference 6
```sh
python3 "$J" test "✏️s" -p semio-s-declared-inference --tests
```

### TypeScript and Python
Run after the lock refresh, one `repo test-file` call per file (not run; command form from `../generation2d-next` notes):
```sh
F="🧰️framework/🔨️modules"; O="🧰️framework/🛍️products/💻️os/🔨️modules"; G="✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any"; P="✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🕸️graph-authoring/🧪️tests/🔬️oracle"
for f in "$F/📦️content/🧪️tests/🟦️.ts" "$F/📦️content/📖️read/🧪️tests/🟦️.ts" "$F/🧮️expression/🧪️tests/🔬️length-units/🟦️.test.ts" \
  "$O/🌊️flow/🖼️preview/✏️drawing/🧪️tests/🔬️unit/🖼️scene-layers.test.ts" "$O/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts" \
  "$O/📺️renderer/🧑‍🎨engine/🧪️tests/🚚️extension-lane/🟦️.ts" "$O/🔌️plugin/📂️file-transfer/🧪️tests/🟦️.ts" \
  "$P/🟦️.test.ts" "$P/📋️clipboard.test.ts" \
  "$G/✏️editor/🧪️tests/🪟️generation2d-window-camera-ownership/🟦️.ts" "$G/🚪️io/🧪️tests/🖼️svg-page/🟦️.test.ts" "$G/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts" \
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts" \
  "✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🟦️.test.ts"; do repo test-file -- "$f"; done
```
Python: `$G/🧪️tests/🌀️mutate-procedural-2d-1/🐍️.py` (`b4`); the drawing DXF `🧪️tests/🐍️.py` (ezdxf, `18`) has no runner. Journey helper `🧭️journeys/🌀️generation2d/🧪️tests/📤️export/📐️svg.ts` (`b4`) runs only inside the browser export journey. `99` deletes the text-reply, text-scan, scene-read text and preview-scope TS tests, `b7` the two apps' `node-graph-edit/🧪️tests/🔬️oracle` files (moved to `$P`): do not run them.

## Count corrections (from the 2D lane)

- The counts above miss 5 `history_edit_acceptance_law!` tests per editor: 2D editor 98 not 93 (T14 = 427), generation3d 180 (T16 = 243).
- `310` changed while the counts were taken and later B edits move them: treat expected counts as lower bounds.
- The 2D section (16 check, 16 test commands, 1425 run + 1 ignored) lists subsets of the C/T jobs; do not add them.

## 2026-12-23: rebase on the crate splits of the day
- C1/T1 and C3/T3 name the split crates and are recounted on a scratch copy of the live tree with all of B applied; the other groups were not recounted (`…/🖍️draw` was split on the live tree after the count).
- The rebased `308` adds `semio-s-artifact-stdio-step-geometry` and `309` adds `semio-framework-3d-brep-engine` to the flow brep extension manifest (refresh the locks).
- `3d:` patches of B and C apply with `-F0 -E`. `apply-b.sh --check` stops at `2d:99-remove-readtext`; `2d:b3`, `2d:b7`, `2d:c-1`, `2d:c-4` do not apply either (2D's to rebase).
- B puts `semio-s-artifact-procedural-3d-editor` over its limits: 4252 lines and 275992 bytes after B, 4467 and 290143 after C (limits 4000 and 262144). It needs a split before compile-time limits are enforced.

## 2026-12-23: brep boolean split into two crates
The stepped-imprint laws now run under `-p semio-framework-3d-brep-boolean-stitch` (all other boolean laws stay under `-p semio-framework-3d-brep-boolean`). Lock files that name the boolean crate need the new crate. `185-boolean-machine.patch` was rebased on the split (path of the imprint module, `🪜️stage` removed instead of the stage region of `📏️aabb-math-and-stage`, imports from the new crate); the lower functions 185 marked `#[cfg(test)]` stay public there.

`308b-editor-instance-split` adds `-p semio-s-artifact-procedural-3d-editor-instance` to check C16.

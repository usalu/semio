# 📝️ sonnet-tests-final (2026-12-12, interim 3)

Lane takes over sonnet-test-parity and sonnet-test-migrate. Detached runners (`🧰️sonnet-tests-final/run-list.sh`) write `🗑️generated/sonnet-tests-final/runs/index.txt` and one json per folder; each run captures its own source snapshot (sha in the table, so a row is a live-tree result at that time, not the 10:03 promoted tool snapshot; the tool code itself is the pinned one).

## Fixed
- Typecheck: 94 to 0 errors (generic `it.each` shims, union narrowing, mathjs `diff` typing in `🧰️support/mathjs-diff.d.ts`, no any, no ts-ignore).
- DWG wasm freshness: `🔏️digest/🟦️.ts` in the crate hashes the library sources (`.rs` outside `🧪️cargo`) and the package, lib, bin, dependencies and profile parts of Cargo.toml (not test targets, dev dependencies); `📜️script.ts wasm` records it as `staffage_dwg.wasm.source-digest`; `ensureDwgWasm` compares it instead of mtime. Rule tested by `🧰️sonnet-tests-final/freshness.ts`: edited cargo test, test path and dev dependency stay fresh; edited package part and edited library source are stale. Digest recorded for the existing module on this evidence: `git diff HEAD` in the crate shows only Cargo.toml [[test]] paths and dev-dependencies, project.json and the new cargo test `🖊️dwg-reopen.rs`; no library `.rs` differs from HEAD; the wasm was built Dec 10 21:21. The queued 6200 MB request was cancelled; no build ran.
- dwg-format: subject asserted `LAYER = scene has layers`; the writer always has layer 0 (fixed object), ezdwg sees it: now `true`. quick pass.
- multiview-sheet: oracle compared DXF layers including ezdxf's `Defpoints` with the DWG layers; now excluded as in dxf-reopen and flow-exports. long pass.
- lateral-rest: it called the dxf-reopen oracle as a script, which is a contract adapter now (empty output, JSON EOF); new `🧰️support/🐍️oracles/📐️dxf-polylines.py`. long pass.
- style-schema oracle: `fanned` pickled a function (module not registered): forked workers without pickling. The oracle side now passes.

## Red, not fixed
- style-schema long `catalog-documents`: asset defect, house goofy renditions with string `provenance.notes` (goofy lane, seven of eight fixed per coordinator); rerun last.
- Silhouette guard, 27 failing rows over 8 assets, see `📝️silhouette-failing-rows.md` (scan finished: 238 assets outside houses/people/plants, 152 in them): dairy-cow, fig-tree, honey-locust (silhouette lane); houses: corner-football-house (1:500 to 1:100 elevation 0.77 to 1.61 m), twin-cantilever-house (front 0.20 m), garden-veranda-house (0.076 to 0.082 m), courtyard-pool-house, hillside-badminton-house, street-court-house (0.02 to 0.034 m). The test itself (`catalog-silhouette`) is not rerun.
- model-catalog and its shards: taken over by another Sonnet agent; not in this table.
- dwg crate cargo tests (dwg-format, dwg-reopen): NOT RUN. The compiler broker estimates 6144 MiB for the unit; a 3100 MB request queued 100 s without admission and the 1200 MB attempt was refused (`parent-memory`); this Mac cannot grant it. The wasm-level TS cases pass.
- Order: folders depending on in-flux files (style-*, house-*, cast-export/style-paint dots, catalog-silhouette) run last in the current runner (list5); quick results of the rest are in the table.

## Table
| Folder | Level | Result | Pass | Fail | Seconds | Snapshot |
| --- | --- | --- | --- | --- | --- | --- |
| ⏳️thermal-transient | quick | pass | 20 | 0 | 63 | d880c3e71813 |
| ☁️condensation | quick | pass | 10 | 0 | 45 | d880c3e71813 |
| ♾️physical-invariance | quick | pass | 10 | 0 | 57 | 513e7fc061b6 |
| ⚖️equilibrium | quick | pass | 12 | 0 | 46 | 513e7fc061b6 |
| ⚡️asset-power | quick | pass | 24 | 0 | 64 | 509b0ec45204 |
| ✂️section-views | quick | pass | 24 | 0 | 83 | 509b0ec45204 |
| ✅️asset-validation | quick | pass | 10 | 0 | 57 | 2886d3da2df6 |
| 〰️path-flattening | quick | pass | 8 | 0 | 36 | 2886d3da2df6 |
| 🌀️parcel-jet | quick | pass | 10 | 0 | 42 | 2886d3da2df6 |
| 🌉️simply-supported | quick | pass | 12 | 0 | 52 | d822d562346a |
| 🌊️flow-environments | quick | pass | 8 | 0 | 70 | 21b12463aa96 |
| 🌊️flow-exports | long | pass | 14 | 0 | 160 | 10e41ec6a1bb |
| 🌊️flow-field | quick | pass | 12 | 0 | 195 | 21b12463aa96 |
| 🌊️flow-model | quick | pass | 18 | 0 | 73 | 126209ab7d54 |
| 🌊️flow-obstacles | quick | pass | 18 | 0 | 68 | 126209ab7d54 |
| 🌊️flow-view | quick | pass | 26 | 0 | 59 | 126209ab7d54 |
| 🌊️smooth-continuity | quick | pass | 20 | 0 | 44 | 33d00fa0b6a9 |
| 🌐️thermal-multiview | quick | pass | 38 | 0 | 45 | 33d00fa0b6a9 |
| 🌡️blackbody-exchange | quick | pass | 14 | 0 | 53 | 33d00fa0b6a9 |
| 🌡️catalog-physics | quick | pass | 8 | 0 | 75 | 33d00fa0b6a9 |
| 🌡️thermal-span | quick | pass | 16 | 0 | 32 | 33d00fa0b6a9 |
| 🌤️reference-environment | quick | pass | 22 | 0 | 69 | 28acba2a97da |
| 🍃️leaf-transpiration | quick | pass | 14 | 0 | 59 | eb7b527ee840 |
| 🍃️penman-monteith | quick | pass | 6 | 0 | 36 | efa5f9cf2020 |
| 🎓️course-coverage | quick | pass | 14 | 0 | 107 | efa5f9cf2020 |
| 🎞️clip-sampling | quick | pass | 24 | 0 | 53 | efa5f9cf2020 |
| 🎞️frame-timing | quick | pass | 16 | 0 | 71 | efa5f9cf2020 |
| 🎨️seven-modes | quick | pass | 8 | 0 | 47 | d5eea0fc2ade |
| 🎨️structure-legend | quick | pass | 10 | 0 | 43 | d5eea0fc2ade |
| 🎨️thermal-legend | quick | pass | 16 | 0 | 40 | 917997039fff |
| 🎨️view-synchrony | quick | pass | 12 | 0 | 56 | 790b5634fb4d |
| 🎬️playback-clock | quick | pass | 8 | 0 | 131 | 790b5634fb4d |
| 🎭️cast-export | quick | pass | 36 | 0 | 204 | 18c1d5ef4a07 |
| 🎭️style-paint | quick | not run yet (queued) | | | | |
| 🎭️style-scales | quick | not run yet (queued) | | | | |
| 🎭️style-schema | long | RED | 7 | 3 | 629 | e6e6d517c89c |
| 🎭️style-volumes | quick | not run yet (queued) | | | | |
| 🎯️bounded-catalog-load | quick | pass | 6 | 0 | 26 | 18c1d5ef4a07 |
| 🏃️inertial-consistency | quick | pass | 16 | 0 | 34 | 93af8ef52b38 |
| 🏗️cantilever | quick | pass | 12 | 0 | 34 | 93af8ef52b38 |
| 🏗️rigid-trees-3d | quick | pass | 10 | 0 | 36 | 93af8ef52b38 |
| 🏗️structure-projection | quick | pass | 20 | 0 | 89 | 93af8ef52b38 |
| 🏠️house-building | quick | not run yet (queued) | | | | |
| 🏠️house-drawing-set | quick | not run yet (queued) | | | | |
| 🏠️house-drawings | quick | not run yet (queued) | | | | |
| 🏷️cast-provenance | quick | pass | 14 | 0 | 60 | e3780c8ee147 |
| 🏷️revision | quick | pass | 10 | 0 | 28 | e3780c8ee147 |
| 🏷️tag-titles | quick | pass | 8 | 0 | 35 | e3780c8ee147 |
| 💧️vapour-pressure | quick | pass | 6 | 0 | 44 | e3780c8ee147 |
| 💨️transport-assets | quick | pass | 14 | 0 | 114 | e3780c8ee147 |
| 💨️transport-field | quick | pass | 38 | 0 | 61 | 2d0ac87823e8 |
| 📏️print-size | quick | pass | 8 | 0 | 32 | 3fc5bb6b4e0c |
| 📏️print-suitability | quick | pass | 16 | 0 | 53 | 3fc5bb6b4e0c |
| 📐️dimension-clearance | quick | pass | 4 | 0 | 39 | 3fc5bb6b4e0c |
| 📐️dimension-leader | quick | pass | 6 | 0 | 43 | 3fc5bb6b4e0c |
| 📐️dxf-reopen | quick | pass | 8 | 0 | 40 | 3fc5bb6b4e0c |
| 📐️paper-dimensions | quick | pass | 10 | 0 | 43 | 3fc5bb6b4e0c |
| 📐️plan-dimension | quick | pass | 4 | 0 | 45 | 3fc5bb6b4e0c |
| 📑️multiview-sheet | long | pass | 44 | 0 | 66 | a43139c92c97 |
| 📕️pdf-reopen | quick | pass | 10 | 0 | 40 | 3fc5bb6b4e0c |
| 🔄️continuous-rotation | quick | pass | 10 | 0 | 294 | 3fc5bb6b4e0c |
| 🔗️region-merge | quick | pass | 8 | 0 | 52 | 09afe38c21ab |
| 🔤️caption-fit | quick | pass | 14 | 0 | 37 | c07bba4aad21 |
| 🔬️feature-width | quick | pass | 10 | 0 | 489 | 6aae4fee6aed |
| 🔭️multiview-coverage | quick | not run yet (queued) | | | | |
| 🔺️polygon-union | quick | not run yet (queued) | | | | |
| 🕳️fill-rule | quick | not run yet (queued) | | | | |
| 🕳️valid-range-coverage | quick | not run yet (queued) | | | | |
| 🖊️dwg-format | quick | pass | 12 | 0 | 47 | a43139c92c97 |
| 🖊️dwg-reopen | quick | pass | 16 | 0 | 98 | 427215efdf4a |
| 🖊️line-hierarchy | quick | not run yet (queued) | | | | |
| 🗜️zip-reopen | quick | not run yet (queued) | | | | |
| 🙈️visible-feature | quick | not run yet (queued) | | | | |
| 🚀️export-performance | quick | not run yet (queued) | | | | |
| 🚰️hydronic-coupling | quick | not run yet (queued) | | | | |
| 🛋️pmv-comfort | quick | not run yet (queued) | | | | |
| 🤐️textless-depiction | quick | not run yet (queued) | | | | |
| 🥇️force-first | quick | not run yet (queued) | | | | |
| 🦥️axonometric-lazy | quick | not run yet (queued) | | | | |
| 🦴️forward-kinematics | quick | not run yet (queued) | | | | |
| 🦴️lateral-rest | long | pass | 14 | 0 | 53 | a43139c92c97 |
| 🦶️centre-of-pressure | quick | not run yet (queued) | | | | |
| 🦶️foot-plant | quick | not run yet (queued) | | | | |
| 🧊️axial-twist | quick | not run yet (queued) | | | | |
| 🧊️axonometric-depiction | quick | not run yet (queued) | | | | |
| 🧊️axonometric-exports | long | pass | 16 | 0 | 116 | e6e6d517c89c |
| 🧊️axonometric-projection | quick | not run yet (queued) | | | | |
| 🧊️axonometric-visibility | quick | not run yet (queued) | | | | |
| 🧊️body-shape | quick | not run yet (queued) | | | | |
| 🧊️cast-lod | quick | not run yet (queued) | | | | |
| 🧊️catalog-silhouette | quick | not run yet (queued) | | | | |
| 🧊️chain-state | quick | not run yet (queued) | | | | |
| 🧊️depth-order | quick | not run yet (queued) | | | | |
| 🧊️lateral-spread | quick | not run yet (queued) | | | | |
| 🧊️loft-depth | quick | not run yet (queued) | | | | |
| 🧊️loft-shape | quick | not run yet (queued) | | | | |
| 🧊️member-solid | quick | not run yet (queued) | | | | |
| 🧊️model-batch | quick | not run yet (queued) | | | | |
| 🧊️model-bounds | quick | not run yet (queued) | | | | |
| 🧊️model-digests | quick | not run yet (queued) | | | | |
| 🧊️model-exports | quick | not run yet (queued) | | | | |
| 🧊️model-frame | quick | not run yet (queued) | | | | |
| 🧊️model-glyph-edges | quick | not run yet (queued) | | | | |
| 🧊️model-glyph-size | quick | not run yet (queued) | | | | |
| 🧊️model-looks | quick | not run yet (queued) | | | | |
| 🧊️model-roundness | quick | not run yet (queued) | | | | |
| 🧊️model-scale-files | quick | not run yet (queued) | | | | |
| 🧊️model-scales | quick | not run yet (queued) | | | | |
| 🧊️model-silhouette | quick | not run yet (queued) | | | | |
| 🧊️model-skeleton | quick | not run yet (queued) | | | | |
| 🧊️solid-placements | quick | not run yet (queued) | | | | |
| 🧊️solid-sweep | quick | not run yet (queued) | | | | |
| 🧊️thermal-scenarios | quick | not run yet (queued) | | | | |
| 🧊️three-views | quick | not run yet (queued) | | | | |
| 🧊️volume-schema | quick | not run yet (queued) | | | | |
| 🧊️volumes-connected | quick | not run yet (queued) | | | | |
| 🧊️volumes-flood | quick | not run yet (queued) | | | | |
| 🧊️volumes-rules | quick | not run yet (queued) | | | | |
| 🧊️volumes-thermal | quick | not run yet (queued) | | | | |
| 🧍️front-projection | quick | not run yet (queued) | | | | |
| 🧍️plan-projection | quick | not run yet (queued) | | | | |
| 🧍️two-foot-stance | quick | not run yet (queued) | | | | |
| 🧬️schema-conformance | quick | not run yet (queued) | | | | |
| 🧬️schema-twin | quick | not run yet (queued) | | | | |
| 🧭️representation-resolution | quick | not run yet (queued) | | | | |
| 🧮️evaluation-state | quick | not run yet (queued) | | | | |
| 🧵️indeterminate-member | quick | not run yet (queued) | | | | |
| 🧾️legend-units | quick | not run yet (queued) | | | | |
| 🧿️exposed-normals | quick | not run yet (queued) | | | | |
| 🪞️representation-copied | quick | not run yet (queued) | | | | |
| 🪢️tied-canopy | quick | not run yet (queued) | | | | |
| 🪤️volume-traps | quick | not run yet (queued) | | | | |
| 🪪️scoped-ids | quick | not run yet (queued) | | | | |
| 🫀️two-node-gagge | quick | not run yet (queued) | | | | |
| 🫁️breathing-catalog | quick | not run yet (queued) | | | | |
| 🫁️respiration | quick | not run yet (queued) | | | | |
| 🫕️phase-change | quick | not run yet (queued) | | | | |
| 🫗️bounded-model-export | quick | not run yet (queued) | | | | |

## Three-views long sweep (2026-12-13)

Failure: `three-views` long, 912 s running, "Original resource loan deadline exhausted" (not an assertion).

Where the time goes (`🧰️sonnet-tests-final/three-views-profile.ts`, `three-views-measure.ts`, 1500 MB runs):
- Reading the asset document is negligible (2 to 10 ms). The cost is `evaluate` per pose or clip instant: bar-stool 0.4 s, standing-adult 6.7 s, dairy-cow 35 s per asset.
- Whole catalog, one pass: 390 assets, 1230 s. volleyball-player alone 540 to 630 s (1194 instants per scale, 260 ms each at 1:50 as elevation 69 + front 77 + plan 88 ms; per scale 306, 181, 73, 52 s). The next are beach-volleyball-player 73 to 91 s, bamboo-clump 38 to 51 s, agave 30 to 44 s.
- CPU profile of volleyball 1:50: 60 % polygon union (genuine work per pose), 17 % `pow` in `loftRings`.

Repeated work removed (nothing dropped):
1. `every-instant` evaluated every pose and clip instant twice per scale (once in `sweep`, once for the raw rows). `sweep` now hands each evaluated state to the caller (`observe`), the rows come from the same evaluation: one pass. Measured on bar-stool, standing-adult, dairy-cow: second evaluation was 82, 71 and 100 % of the sweep.
2. `default-pose-one-object` and `dimensions-read` evaluated the default pose twice (consistency and the row); `defaultState` is evaluated once and passed to `consistency` and `rowOf`.
3. `loftRings` (pose independent, 17 % of an evaluation) is memoised per authored sections array in `evaluation/🟦️.ts` (`loftRingsOf`, read only).
Same findings: old two-pass versus single pass on bar-stool, standing-adult, dairy-cow gave identical findings and identical rows (96, 88 and 148 rows, `identical: true`). A deliberately broken asset (bar-stool with its 1:n elevation geometry emptied) still gives `elevation-missing`, the clean asset gives none.

Shards (same pattern as model-catalog, shared code in `🧰️support/🧩️shards/🟦️.ts`, `packUnits`, `packCoverageChecks`):
- Unit of work = one authored scale of one asset (1476 units), so volleyball-player no longer needs one shard alone. Estimated seconds per unit in `🧫️fixtures/🧊️three-views-budget/🔣️.json` (20 measured units at or above 5 s, 0.4 s for the rest), target 400 s of the 900 s budget: 4 shards.
- `🧊️three-views` keeps the quick scenarios plus the new quick `shards-cover-every-asset-once` (python oracle packs independently; folders equal the one shared definition `🧊️three-views/🏭️folders/🟦️.ts`). `🧊️three-views-shard-1` to `-4` hold `every-instant` and `default-pose-one-object` at long level, python oracle reused from `three-views`.
- No asset, pose, clip, scale, view or assertion dropped, no tolerance or deadline changed.

Other long runs near the limit (runner list, running seconds): style-schema long 765 s (passed on the re-run; subject reads one rendition at a time now; candidate for the same packing), model-batch long 383 s, model-glyph-size quick 282 s (quick budget 300 s, close). No other folder ran above 300 s.

### Three-views run record (route used)
- `three-views` quick (with the new `shards-cover-every-asset-once`): PASS, 1/1 in 33 s, `repo test-file` (subject and python oracle).
- `three-views-shard-1` long: PASS, 190 s, `repo test-file`. `three-views-shard-2` long: PASS, 291 s, `repo test-file`.
- Shards 3 and 4: `repo test-file` failed in 0.1 s on tool import errors of other lanes (`publishBuiltArtifactsV1`, `openRepositoryProductsLayoutV1`, test-file policy `/pool`), never on an assertion; my retry loop wrongly repeated it (shard 3: 2822 s wasted, recorded as exit 1, not a test result). They are run directly (subject only, the python oracle needs `repo test-file`): see the next lines once finished.
- style-schema long: PASS 10/10, 765 s running, `repo test-file`, after reading one rendition at a time; sampled peak of the whole process tree 2688 MB (before the change the coordinator saw 4.4 to 6.5 GB); the per-process peak is not yet separated, so the 1500 MB target is NOT yet shown.

### Result record, final (2026-12-13)
| case | level | result | route |
|---|---|---|---|
| three-views (with `shards-cover-every-asset-once`) | quick | PASS 1/1, 33 s | `repo test-file`, subject and python oracle |
| three-views-shard-1 | long | PASS, 190 s | `repo test-file`, subject and python oracle |
| three-views-shard-2 | long | PASS, 291 s | same |
| three-views-shard-3 | long | PASS, 203 s | same (after the tool repair) |
| three-views-shard-4 | long | PASS, 201 s | same |
| forward-kinematics | quick | PASS, 17 s | same |
| style-schema | long | PASS 1/1, 618 s (earlier run 765 s) | same |
| overview-layout, mount-archive | quick | features written and run by the coordinator, not by me | |

Longest shard 291 s of the 900 s budget (planned target 400 s): about three times the headroom of the unsharded 912 s failure.

style-schema peak (per process, sampled every 2 s, processes whose command line names style-schema, which includes the `repo test-file` runner itself): largest 2145 MB, then 1414, 1106, 914, 523, 277 MB; sum of all at one moment 4421 MB. Before the change the coordinator saw 4.4 to 6.5 GB. The 1500 MB target is therefore NOT met for the largest process; I cannot tell from the command lines whether that process is the case subject or the runner (the sampler records command and pid, not the role). Next step: sample the subject alone with `repo capacity run` around the case adapter, then stream the remaining whole-catalog loads (`loadStyles`, `availableStylesByAsset`) the same way.

### style-schema subject alone, and model-glyph-size (2026-12-13, later)
- style-schema long, subject alone under `repo capacity run --memory=2000` (`🧰️sonnet-tests-final/subject-only.ts`, scenarios `catalog-documents` and `manifest-styles`, `/usr/bin/time -l`): maximum resident set 880 MB, peak footprint 582 MB, 372 s, both projections produced, exit 0. The 2145 MB seen earlier therefore belong to the `repo test-file` runner (or the Python oracle), not to the subject; the subject is below 1500 MB. Nothing more to stream. Stopped there as instructed.
- model-glyph-size quick (282 s of 300 s): profile (`glyph-profile.ts`, 1500 MB run). No repeated work inside the case: `model-space-sizes` builds the forces model once per asset and scale, the subject role does nothing heavy, only the oracle role builds. The cost is electric-fan-heater: 6 to 9.5 s per `modelOf` forces call, 4 scales, about 33 s; sample-figure 0.5 s; cantilever-balcony 1 s; tied-canopy 0.8 s. About 40 s of pure compute, so the 282 s was host load (load average 5 to 7) and not the case. A second `modelOf` call with identical options costs the same (no result cache), but the case never repeats a call, except `coarse-arrow` re-building the sample figure at 1:50 and 1:500, 0.1 s. No split made; no budget change.
- Re-run of model-glyph-size quick through `repo test-file` at 04:47: RED in 26 s, not an assertion: both roles exit 75 on "Export named 'tabulate' not found in module 🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts" (another lane is editing that module). Not retried. Needs a re-run once the export is back.

## Turned texts in DXF and DWG (2026-12-13)
- DXF (`🧪️tests/📐️dxf-reopen`, new scenario `turned-texts`): one text without rotation, one at 90, one at -30 degrees; ezdxf reports content, height, insertion point and rotation. PASS (10/10, parity 5/5). Red proof without touching the writer: `🧰️sonnet-tests-final/turned-text-red.ts` and `.py` write the same scene with the rotation removed from the scene (what a writer without group code 50 emits) and read both with ezdxf: with rotation [0, 90, -30] GREEN, without [0, 0, 0] RED.
- DWG: no version with rotation existed in HEAD, in `.cache/f/lost` or in the shared store (13 stored versions of the Rust files searched). Implemented: `🗂️scene/🦀️.rs` reads optional `rotationDeg` into `Text.rotation_deg` (finite number only, else "rotationDeg must be a finite number" with the text index); `🧱️objects/🦀️.rs` writes the TEXT with data flags 0xF7 and the rotation in radians before the height (0xFF as before when not turned). No dependency added.
- Wasm rebuilt: `repo capacity run --memory=2000 -- repo ./📜️script.ts wasm` (prototype configuration, as the script records; the release build recompiles through its own configuration check). The broker asked for 6144 MB, the grant grew after 55 s, build 57 s, exit 0, 2478136 B; digest `1869a781f8267958c781024412f40ae1050fc105ccd9bf8875e794e85f38cd5b` written beside it. The previous module is kept in the generated folder as `staffage_dwg.wasm.before`. Nothing refused.
- `🧪️tests/🖊️dwg-reopen`: text rows now carry `rotation` (ezdwg reads degrees); new scenarios `turned-texts` (three texts, NaN and Infinity refused) and `house-turned-texts` (street-court-house, 1:50, second-floor-plan: 52 texts, 7 turned by 90 degrees; subject asserts the DXF has as many turned texts as the scene, ezdwg reports the same count in the DWG). PASS 20/20, parity 10/10; dwg-format PASS 12/12.
- lateral-rest long: PASS, 38.8 s.
- `collections-favorites`: scenario for `fitGround` added to its `🥒️.feature`; vitest result below.
- collections-favorites vitest (`repo test-file` on the `🟦️.tsx`): PASS, 5 of 5, 1.8 s, including the `fitGround` test; the new feature scenario sits beside it.

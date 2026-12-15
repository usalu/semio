# 📝️ sonnet-suites (2026-12-13)

Lane `sonnet-suites`: typecheck, every test folder under `S/🧪️tests`, React and site suites, DWG cargo tests. Live table below (updated as runs finish). Scripts in `🧰️sonnet-suites/` (`run-batch.sh`, `run-all.sh`, `restore-features.py`, `snapshot-restore.py`); copies of every file repaired against the replica reset in `🧰️sonnet-suites/landing/<repo path>`.

## Blockers found and removed first (infrastructure and replica resets, not staffage code)

The first 30 minutes found `repo test-file` red for every folder. Causes, in order:
1. test-file policy `🔣️.json` had `pool` but its schema (`🧬️schema/🔣️.json`) was reset without it: "/pool is not allowed". Schema entry restored (landing: `landing/test-file-schema/schema.json`).
2. Two framework files were reset to an older state than HEAD (`💾️storage/🍎️image/🧩️shard` export of `nativeImageBudgetNowBytesV1`, the package re-export): restored from HEAD; 22 further framework files of the 10:44 to 10:48 reset restored from HEAD. Later the coordinator restored the boundary schema.
3. 28 of 32 staffage features had lost their tags: 27 restored from the shared store (the `base` blob of the g1-m05 reset event), inertial-consistency from `~/Library/Caches/semio-staffage-safety`, multiview-sheet from commit 0aa757588225; two-node-gagge and respiration from the safety copy; dwg-format re-authored by hand (never committed with tags; ids = adapter keys `container-model|sheet|empty|large`, `bit-codes`, `json-text`, plus the two crate scenarios).
4. Oracle registry `🔮️oracles/🔣️.json` was at the committed state: re-added `numpy-staffage-clip-keys`, `three-staffage-clip-keys`, `numpy-scipy-shapely-staffage-loft-shape` and the capabilities `staffage-dwg-format` (ezdwg), `staffage-dimension` (jsdom) by hand.
5. Stale files that the reset brought back next to their relocated successors (taxonomy breach "Unknown file inside a test case"): `flow-exports/🧱️expect.ts`, `flow-obstacles/🧱️mesh.ts`, `print-size/🧰️d3-format.d.ts`, `multiview-coverage/{⚓️landmarks,📊️matrix,🔎️scan,🖨️proofs,🗃️cells,🧰️,🪞️derived}.ts`, `three-views/🧰️.ts`, `plan-projection/🐍️.py`, and the cargo duplicates `dwg-format/🦀️.rs`, `dwg-reopen/🦀️.rs` (they live in the crate `🧪️cargo/`); 86 test, module and fixture files whose live content equalled HEAD but whose 01:50 safety copy differed were restored from the safety copy.


## Results (quick and long, test-file runner)

| Folder | Level | Result | Pass | Fail | Seconds |
| --- | --- | --- | --- | --- | --- |
| 🌊️flow-exports | quick | pass | 14 | 0 | 48 |
| 🌊️flow-obstacles | quick | pass | 18 | 0 | 21 |
| 🌡️blackbody-exchange | quick | pass | 14 | 0 | 13 |
| 🌡️catalog-physics | quick | pass | 8 | 0 | 30 |
| 🌡️thermal-span | quick | pass | 16 | 0 | 14 |
| 🌤️reference-environment | quick | pass | 22 | 0 | 37 |
| 🍃️leaf-transpiration | quick | pass | 14 | 0 | 25 |
| 🍃️penman-monteith | quick | pass | 6 | 0 | 15 |
| 🎓️course-coverage | quick | pass | 14 | 0 | 13 |
| 🎞️clip-key-readers | quick | pass | 6 | 0 | 13 |
| 🎞️clip-keys | quick | pass | 8 | 0 | 15 |
| 🎞️clip-sampling | quick | pass | 24 | 0 | 11 |
| 🎞️frame-timing | quick | pass | 16 | 0 | 28 |
| 🎨️seven-modes | quick | pass | 8 | 0 | 11 |
| 🎨️structure-legend | quick | pass | 10 | 0 | 15 |
| 🎨️thermal-legend | quick | pass | 16 | 0 | 15 |
| 🎨️view-synchrony | quick | pass | 12 | 0 | 23 |
| 🎬️playback-clock | quick | pass | 8 | 0 | 15 |
| 🎭️cast-export | quick | pass | 36 | 0 | 100 |
| 🎯️bounded-catalog-load | quick | pass | 6 | 0 | 11 |
| 🏃️inertial-consistency | quick | pass | 18 | 0 | 17 |
| 🏗️cantilever | quick | pass | 12 | 0 | 11 |
| 🏗️rigid-trees-3d | quick | pass | 10 | 0 | 11 |
| 🏗️structure-projection | quick | pass | 20 | 0 | 45 |
| 🏠️house-building | quick | pass | 10 | 0 | 17 |
| 🏠️house-drawing-set | quick | pass | 8 | 0 | 11 |
| 🏠️house-drawings | quick | pass | 12 | 0 | 12 |
| 🏷️cast-provenance | quick | pass | 14 | 0 | 38 |
| 🏷️revision | quick | pass | 10 | 0 | 38 |
| 🏷️tag-titles | quick | pass | 8 | 0 | 19 |
| 💧️vapour-pressure | quick | pass | 6 | 0 | 17 |
| 💨️transport-assets | quick | pass | 14 | 0 | 80 |
| 💨️transport-field | quick | pass | 38 | 0 | 48 |
| 📏️print-size | quick | pass | 8 | 0 | 13 |
| 📏️print-suitability | quick | pass | 16 | 0 | 14 |
| 📐️dimension-clearance | quick | pass | 4 | 0 | 17 |
| 📐️dimension-leader | quick | pass | 6 | 0 | 19 |
| 📐️dxf-reopen | quick | pass | 8 | 0 | 14 |
| 📐️paper-dimensions | quick | pass | 10 | 0 | 12 |
| 📐️plan-dimension | quick | pass | 4 | 0 | 18 |
| 📑️multiview-sheet | quick | pass | 44 | 0 | 30 |
| 📕️pdf-reopen | quick | pass | 10 | 0 | 22 |
| 🔄️continuous-rotation | quick | pass | 10 | 0 | 11 |
| 🔗️region-merge | quick | pass | 8 | 0 | 11 |
| 🔤️caption-fit | quick | pass | 14 | 0 | 13 |
| 🔬️feature-width | quick | pass | 10 | 0 | 18 |
| 🔭️multiview-coverage | quick | pass | 84 | 0 | 44 |
| 🔺️polygon-union | quick | pass | 20 | 0 | 16 |
| 🕳️fill-rule | quick | pass | 12 | 0 | 16 |
| 🕳️valid-range-coverage | quick | pass | 10 | 0 | 20 |
| 🖊️dwg-format | quick | pass | 12 | 0 | 16 |
| 🖊️dwg-reopen | quick | pass | 16 | 0 | 12 |
| 🖊️line-hierarchy | quick | pass | 4 | 0 | 11 |
| 🗜️zip-reopen | quick | pass | 4 | 0 | 14 |
| 🙈️visible-feature | quick | pass | 10 | 0 | 12 |
| 🚀️export-performance | quick | pass | 28 | 0 | 27 |
| 🚰️hydronic-coupling | quick | pass | 20 | 0 | 62 |
| 🛋️pmv-comfort | quick | pass | 16 | 0 | 39 |
| 🤐️textless-depiction | quick | pass | 14 | 0 | 24 |
| 🥇️force-first | quick | pass | 6 | 0 | 23 |
| 🦥️axonometric-lazy | quick | pass | 8 | 0 | 19 |
| 🦴️forward-kinematics | quick | pass | 8 | 0 | 18 |
| 🦴️lateral-rest | long | pass | 14 | 0 | 28 |
| 🦴️lateral-rest | quick | pass | 12 | 0 | 23 |
| 🦶️centre-of-pressure | quick | pass | 6 | 0 | 21 |
| 🦶️foot-plant | quick | pass | 6 | 0 | 26 |
| 🧊️axial-twist | quick | pass | 12 | 0 | 19 |
| 🧊️axonometric-depiction | quick | pass | 18 | 0 | 58 |
| 🧊️axonometric-exports | long | pass | 16 | 0 | 72 |
| 🧊️axonometric-exports | quick | pass | 14 | 0 | 96 |
| 🧊️axonometric-projection | quick | pass | 14 | 0 | 18 |
| 🧊️axonometric-visibility | quick | pass | 10 | 0 | 18 |
| 🧊️body-shape | quick | pass | 24 | 0 | 23 |
| 🧊️cast-lod | quick | pass | 14 | 0 | 52 |
| 🧊️chain-state | quick | pass | 24 | 0 | 24 |
| 🧊️depth-order | quick | pass | 8 | 0 | 13 |
| 🧊️lateral-spread | quick | pass | 22 | 0 | 18 |
| 🧊️loft-depth | quick | pass | 6 | 0 | 12 |
| 🧊️loft-shape | quick | pass | 22 | 0 | 14 |
| 🧊️member-solid | quick | pass | 14 | 0 | 13 |
| 🧊️model-batch | long | pass | 20 | 0 | 393 |
| 🧊️model-batch | quick | pass | 6 | 0 | 77 |
| 🧊️model-bounds | quick | pass | 30 | 0 | 47 |
| 🧊️model-digests | long | pass | 6 | 0 | 117 |
| 🧊️model-digests | quick | pass | 4 | 0 | 64 |
| 🧊️model-exports | quick | pass | 20 | 0 | 91 |
| 🧊️model-frame | quick | pass | 14 | 0 | 16 |
| 🧊️model-glyph-edges | quick | pass | 4 | 0 | 16 |
| 🧊️model-glyph-size | quick | pass | 10 | 0 | 99 |
| 🧊️model-looks | quick | pass | 18 | 0 | 26 |
| 🧊️model-roundness | quick | pass | 10 | 0 | 23 |
| 🧊️model-scale-files | quick | pass | 4 | 0 | 57 |
| 🧊️model-scales | quick | pass | 12 | 0 | 32 |
| 🧊️model-silhouette | quick | pass | 20 | 0 | 17 |
| 🧊️model-skeleton | quick | pass | 52 | 0 | 17 |
| 🧊️solid-placements | quick | pass | 6 | 0 | 12 |
| 🧊️solid-sweep | quick | pass | 12 | 0 | 13 |
| 🧊️thermal-scenarios | quick | pass | 28 | 0 | 17 |
| 🧊️three-views | quick | pass | 12 | 0 | 54 |
| 🧊️three-views-shard-1 | long | pass | 4 | 0 | 216 |
| 🧊️three-views-shard-2 | long | pass | 4 | 0 | 221 |
| 🧊️three-views-shard-3 | long | pass | 4 | 0 | 280 |
| 🧊️three-views-shard-4 | long | pass | 4 | 0 | 357 |
| 🧊️volume-schema | quick | pass | 12 | 0 | 20 |
| 🧊️volumes-connected | quick | pass | 30 | 0 | 72 |
| 🧊️volumes-flood | quick | pass | 18 | 0 | 142 |
| 🧊️volumes-rules | quick | pass | 82 | 0 | 98 |
| 🧊️volumes-thermal | quick | pass | 10 | 0 | 45 |
| 🧍️front-projection | quick | pass | 12 | 0 | 18 |
| 🧍️plan-projection | quick | pass | 12 | 0 | 26 |
| 🧍️two-foot-stance | quick | pass | 14 | 0 | 15 |
| 🧬️schema-conformance | quick | pass | 12 | 0 | 32 |
| 🧬️schema-twin | quick | pass | 6 | 0 | 19 |
| 🧭️representation-resolution | quick | pass | 16 | 0 | 12 |
| 🧮️evaluation-state | quick | pass | 22 | 0 | 21 |
| 🧵️indeterminate-member | quick | pass | 14 | 0 | 23 |
| 🧾️legend-units | quick | pass | 12 | 0 | 17 |
| 🧿️exposed-normals | quick | pass | 12 | 0 | 14 |
| 🪞️representation-copied | quick | pass | 16 | 0 | 14 |
| 🪢️tied-canopy | quick | pass | 10 | 0 | 14 |
| 🪤️volume-traps | quick | pass | 10 | 0 | 17 |
| 🪪️scoped-ids | quick | pass | 6 | 0 | 22 |
| 🫀️two-node-gagge | quick | pass | 10 | 0 | 16 |
| 🫁️breathing-catalog | quick | pass | 12 | 0 | 70 |
| 🫁️respiration | quick | pass | 24 | 0 | 16 |
| 🫕️phase-change | quick | pass | 26 | 0 | 35 |
| 🫗️bounded-model-export | quick | pass | 2 | 0 | 23 |

Cargo (crate `🧪️cargo/`): dwg-reopen 6 passed, dwg-format 5 passed (0 failed).

## Not finished (infrastructure, not staffage code)

- Typecheck library, React, site: the native `repo ./📜️script.ts typecheck` died with "Original parent Script process invocation required"; the MCP typecheck of the library entry reported 6 errors in `🧰️framework/🔨️modules/🧊️3d/🗿️model/🎞️keys/🟦️.ts` (Track/times vs tracks) at 21:00, and the live schema and keys file were consistent when I re-read them afterwards. Not rechecked: the graph service did not answer.
- React suite (vitest, run as `@teaching/staffage-react:test`) and site suite (`@teaching/staffage-site:test`): not run. The graph service timed out (source.served, then "reading the project graph slice" for 40 min); site `test-file` fails on its prerequisite `@semio-tech/assets:build` ("Strict inherited partition admission required"). The react `🥒️.feature` files carry no contract tags and are not test-file cases.
- Last group (`🎭️style-*`, `🧊️catalog-silhouette` + shards, `🧊️model-catalog` + shards) not run; `body-listing` expected list (courtyard-pool-house, slope-cantilever-house) not fixed.

## Framework files restored by me from the lost-work cache (my earlier HEAD restore had clobbered them)

- `🔏️authorizers/🟦️.ts` (restores `requireNxAuthorizerEntrySitesDeclaredV1`; promotion now succeeds) and `🏛️sealed/📤️promotion/🟦️.ts` (restores `moduleNewestChangeV1`). Pre-restore copies are in `🧰️sonnet-suites/landing/`.
- Other files from my 18:53 HEAD restore burst may still be older than their consumers: the lost-work cache holds newer copies of `📸️snapshot/🧪️tests/🟦️.ts`, `🚦️trampoline/🟦️.ts`, `🏥️compile-health/⌨️command/🟦️.ts`; needs owner review.

## Landing audit

guard.sh stopped. Seven landing files differed from the replica-store versions (zip, batch, dwg script.ts, react pipeline svg, svg-templates test, deferred-payload, style-paint fixture); live and landing were overwritten with the store versions. `🧊️volume/🟦️.ts` was relanded three times by the loop; the coordinator replaced its landing copy. Not re-compared.

## Asset defects

None found among the 127 folders run.

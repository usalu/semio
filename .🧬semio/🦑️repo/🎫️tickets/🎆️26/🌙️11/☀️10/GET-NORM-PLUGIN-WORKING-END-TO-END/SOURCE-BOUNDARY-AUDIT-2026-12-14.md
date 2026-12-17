# Source Boundary Audit 2026-12-14

Ticket: `GET-NORM-PLUGIN-WORKING-END-TO-END`. Script: `source-boundary-audit.test.ts` (run with `repo test-file -- <ticket>/source-boundary-audit.test.ts`; companions `source-boundary-closure.test.ts`, `source-boundary-files.test.ts`, `source-boundary-register.test.ts` and the plans in `boundary-split-plans/`).

## Method

The script walks every `Cargo.toml` with a `[package]` (5281 crates measured, 150 skipped), and for every lib/bin/build entry under the host and wasm32 cfg sets follows the same source closure as admission (`readRustSourceClosureV1`, `#[path]` mounts, `mod` files and `include_str!`/`include_bytes!` inputs). Counted as in `admitOnceV1`: files = all closure inputs, bytes = all inputs including embedded ones, lines = cfg-active lines. Limits come from the crate's `rust-source-boundary` metadata tightened against the repo policy (262144 bytes, 32 files, 4000 lines). The percentage is the worst of the three. A second peak (`all`) also includes test, example and bench entries; admission of the release build uses the first.

## Finding

Admission counts embedded (`include_str!`) files and bytes toward the boundary. The doc comments and `repo limits` (`rustSourceCountsV1`) exclude them, so `repo limits` under-reports crates that embed fixtures or schemas. This is why `repo limits` was green while the release build failed. The admission code was not changed; decide whether to align it with `rustSourceCountsV1` or fix `repo limits`.

## Crates at 90% or more of any limit (after the splits)

| % | files | bytes | lines | crate | release closure |
|---:|---:|---:|---:|---|---|
| 100.0 | 32/32 | 90061 | 1367 | `semio-s-artifact-stdio-bmp-mutations` |  |
| 100.0 | 32/32 | 176744 | 2745 | `semio-s-artifact-gis-gisterrain-inferences` |  |
| 100.0 | 32/32 | 161763 | 2892 | `semio-s-artifact-layout-layout-editor-commands` |  |
| 100.0 | 32/32 | 259501 | 3694 | `semio-s-artifact-stdio-xlsx-base-mutations` |  |
| 100.0 | 32/32 | 134777 | 2857 | `semio-s-artifact-trinity-jack-language-service` | yes |
| 100.0 | 32/32 | 256831 | 2269 | `semio-s-artifact-stdio-xml-schema` |  |
| 100.0 | 4/4 | 27120 | 456 | `semio-framework-io-base64` | yes |
| 99.9 | 1/32 | 261968 | 87 | `semio-s-artifact-stdio-ifc4-catalog-entities-05` |  |
| 99.9 | 1/32 | 261838 | 97 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-01` |  |
| 99.8 | 1/32 | 261667 | 99 | `semio-s-artifact-stdio-ifc4-catalog-entities-01` |  |
| 99.8 | 1/32 | 261649 | 95 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-07` |  |
| 99.8 | 18/32 | 209401 | 3992 | `semio-s-artifact-stdio-pdf-native-save` |  |
| 99.8 | 1/32 | 261610 | 91 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-02` |  |
| 99.8 | 1/32 | 261581 | 99 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-03` |  |
| 99.8 | 1/32 | 261555 | 116 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-03` |  |
| 99.8 | 23/32 | 205718 | 3991 | `semio-s-artifact-stdio-xlsx-base-vocabulary` |  |
| 99.8 | 1/32 | 261550 | 97 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-01` |  |
| 99.7 | 1/32 | 261421 | 102 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-02` |  |
| 99.7 | 1/32 | 261338 | 113 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-00` |  |
| 99.7 | 1/32 | 261285 | 110 | `semio-s-artifact-stdio-ifc4-catalog-entities-04` |  |
| 99.6 | 15/32 | 261180 | 2203 | `semio-plugin-host-guest-runtime` | yes |
| 99.6 | 15/32 | 199459 | 3983 | `semio-s-artifact-bim-model-gbxml` | yes |
| 99.5 | 20/32 | 260938 | 1801 | `semio-framework-repo-capacity-command` |  |
| 99.4 | 1/32 | 260688 | 83 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-06` |  |
| 99.4 | 1/32 | 260596 | 94 | `semio-s-artifact-stdio-ifc4-catalog-entities-06` |  |
| 99.4 | 17/32 | 260574 | 1346 | `semio-framework-repo-cache-status` |  |
| 99.4 | 25/32 | 260548 | 3876 | `semio-renderer-wgpu-shell-actions` | yes |
| 99.4 | 1/32 | 260487 | 91 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-05` |  |
| 99.3 | 1/32 | 260280 | 99 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-04` |  |
| 99.3 | 1/32 | 260250 | 95 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-08` |  |
| 99.3 | 1/32 | 260208 | 94 | `semio-s-artifact-stdio-ifc4-catalog-entities-07` |  |
| 99.2 | 22/32 | 260125 | 2470 | `semio-s-artifact-stdio-xlsx-base-retained-store` |  |
| 99.2 | 1/32 | 259955 | 89 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-00` |  |
| 99.2 | 15/32 | 259919 | 2570 | `semio-framework-replication-history` | yes |
| 99.2 | 19/32 | 249894 | 3966 | `semio-s-artifact-stdio-xlsx-base-worksheet-foundation` |  |
| 99.1 | 1/32 | 259724 | 91 | `semio-s-artifact-stdio-ifc4-catalog-entities-00` |  |
| 99.1 | 1/32 | 259686 | 97 | `semio-s-artifact-stdio-ifc2x3-catalog-entities-04` |  |
| 99.0 | 1/32 | 259529 | 108 | `semio-s-artifact-stdio-ifc4x3-add2-catalog-entities-05` |  |
| 99.0 | 1/32 | 259490 | 92 | `semio-s-artifact-stdio-ifc4-catalog-entities-02` |  |
| 98.7 | 19/32 | 258716 | 1551 | `semio-framework-value-native-decoding` | yes |
| 98.6 | 1/32 | 258512 | 95 | `semio-s-artifact-stdio-ifc4-catalog-entities-03` |  |
| 98.6 | 13/32 | 258492 | 2230 | `semio-s-artifact-stdio-xlsx-base-worksheet-edit` |  |
| 98.3 | 30/32 | 257780 | 3299 | `semio-s-artifact-puzzle-2d-mutations` |  |
| 98.2 | 15/32 | 257468 | 3234 | `semio-framework-3d` | yes |
| 98.2 | 23/32 | 257345 | 2026 | `semio-s-artifact-layout-layout-mutations` |  |
| 98.0 | 27/32 | 256946 | 3264 | `semio-plugin-decl-app` | yes |
| 97.9 | 22/32 | 256675 | 2208 | `semio-plugin-surface-fixture` |  |
| 97.7 | 14/32 | 256245 | 2149 | `semio-plugin-tests-01` |  |
| 97.4 | 22/32 | 243145 | 3895 | `semio-renderer-wgpu-shell-pointer` | yes |
| 97.1 | 22/32 | 254642 | 3707 | `semio-s-artifact-stdio-xlsx-base-commands` |  |
| 96.9 | 31/32 | 229652 | 3200 | `semio-s-artifact-stdio-ifc-4-model` |  |
| 96.9 | 31/32 | 224085 | 3053 | `semio-s-artifact-norm-din18599-editor` |  |
| 96.9 | 31/32 | 74336 | 954 | `semio-s-artifact-stdio-binary-snapshot` |  |
| 96.9 | 31/32 | 243492 | 2847 | `semio-s-artifact-layout-layout-model` |  |
| 96.9 | 31/32 | 48234 | 1053 | `semio-s-artifact-shooting-shooting-mut-any-2` |  |
| 96.9 | 31/32 | 44778 | 985 | `semio-s-artifact-shooting-shooting-mut-any` |  |
| 96.9 | 31/32 | 38712 | 671 | `semio-s-artifact-norm-din18599-mut-zone-rows` |  |
| 96.9 | 31/32 | 232261 | 2294 | `semio-s-artifact-draw-drawing-model` |  |
| 96.9 | 31/32 | 147432 | 1275 | `semio-s-artifact-stdio-gltf-model-snapshot-root` | yes |
| 96.9 | 31/32 | 116934 | 2452 | `semio-os-config` | yes |
| 96.9 | 18/32 | 253242 | 3874 | `semio-s-artifact-stdio-xlsx-base-retained-inverse` |  |
| 96.7 | 22/32 | 224207 | 3867 | `semio-s-artifact-norm-din4108-checks` |  |
| 96.6 | 10/32 | 253349 | 937 | `semio-s-artifact-norm-din16798-model` |  |
| 96.6 | 20/32 | 253276 | 3431 | `semio-s-artifact-puzzle-2d-text-inverse` |  |
| 96.6 | 24/32 | 253261 | 1038 | `semio-framework-repo-cli-replica-verbs` |  |
| 96.6 | 10/32 | 219372 | 3864 | `semio-s-artifact-fem-2d-editor-session` |  |
| 96.4 | 14/32 | 252769 | 2136 | `semio-plugin-window-config` | yes |
| 96.3 | 15/32 | 252538 | 3237 | `semio-s-artifact-layout-layout-editor` |  |
| 96.3 | 27/32 | 252398 | 3229 | `semio-plugin-decl-views` | yes |
| 96.3 | 3/32 | 252386 | 242 | `semio-s-artifact-stdio-ifc4x3-templates` |  |
| 96.2 | 10/32 | 252130 | 3508 | `semio-plugin-decl-surface` | yes |
| 96.0 | 16/32 | 186587 | 3839 | `semio-framework-3d-brep-intersect` |  |
| 95.9 | 21/32 | 251294 | 3699 | `semio-ui-contract-values` | yes |
| 95.7 | 2/32 | 250893 | 6 | `semio-s-artifact-stdio-pdf-cmyk-image-clut` |  |
| 95.7 | 5/32 | 250750 | 215 | `semio-s-artifact-norm-en1993-schema` |  |
| 95.5 | 6/32 | 207451 | 3819 | `semio-s-artifact-stdio-dwg-read-records` |  |
| 95.3 | 26/32 | 249712 | 2877 | `semio-s-artifact-layout-layout-diff` |  |
| 95.2 | 25/32 | 242767 | 3806 | `semio-s-artifact-stdio-xlsx-base` |  |
| 94.4 | 5/32 | 247499 | 6 | `semio-s-artifact-stdio-pdf-base14-sans` |  |
| 94.3 | 12/32 | 247100 | 3166 | `semio-plugin-document-media` | yes |
| 94.1 | 29/32 | 246788 | 3284 | `semio-s-artifact-raster-raster-model` |  |
| 94.1 | 6/32 | 246629 | 3334 | `semio-os-infinite-world-interaction` | yes |
| 94.1 | 18/32 | 233075 | 3763 | `semio-s-artifact-norm-en1997-scene-core` |  |
| 94.1 | 21/32 | 246548 | 244 | `semio-s-artifact-puzzle-5d-schema` |  |
| 93.8 | 18/32 | 246000 | 2461 | `semio-plugin-instance-jobs` | yes |
| 93.8 | 30/32 | 120437 | 1608 | `semio-s-artifact-flow-flow-mutations` |  |
| 93.8 | 30/32 | 144195 | 2171 | `semio-s-artifact-sourcing-curation-domain` |  |
| 93.8 | 30/32 | 46576 | 938 | `semio-s-artifact-energy-model-mut-zone` |  |
| 93.7 | 7/32 | 245724 | 1877 | `semio-s-artifact-norm-en1998-model` |  |
| 93.6 | 11/32 | 245361 | 2885 | `semio-plugin-job` | yes |
| 93.2 | 27/32 | 240963 | 3730 | `semio-s-artifact-stdio-xlsx-base-inferences` |  |
| 93.1 | 22/32 | 244118 | 3215 | `semio-s-artifact-bim-model-entities` | yes |
| 93.0 | 21/32 | 149736 | 3722 | `semio-s-plugin-norm-mechanics` |  |
| 93.0 | 2/32 | 243819 | 5 | `semio-s-artifact-gis-gismap-demo-asset` |  |
| 93.0 | 26/32 | 243719 | 2331 | `semio-s-artifact-raster-raster-editor-commands` |  |
| 92.8 | 15/32 | 243295 | 3559 | `semio-plugin-host-shard` | yes |
| 92.5 | 15/32 | 242511 | 3687 | `semio-s-artifact-norm-en1995-kernel` |  |
| 92.5 | 19/32 | 210818 | 3699 | `semio-s-artifact-stdio-step` |  |
| 92.2 | 25/32 | 241781 | 2269 | `semio-framework-repo-dashboard-fleet` |  |
| 91.9 | 20/32 | 213797 | 3675 | `semio-s-artifact-puzzle-5d-interaction` |  |
| 91.8 | 23/32 | 240715 | 3416 | `semio-s-artifact-norm-din16798-checks` |  |
| 91.5 | 29/32 | 239785 | 3408 | `semio-s-artifact-process-process3d-model` |  |
| 91.4 | 21/32 | 202493 | 3657 | `semio-s-artifact-stdio-dxf-diff` |  |
| 91.3 | 7/32 | 239234 | 3062 | `semio-framework-replica-engine` |  |
| 91.2 | 16/32 | 239157 | 2966 | `semio-s-artifact-norm-en1993-checks-core` |  |
| 91.2 | 22/32 | 237828 | 3648 | `semio-plugin-decl-media` | yes |
| 91.1 | 12/32 | 238798 | 1881 | `semio-framework-job-context-step` |  |
| 91.1 | 11/32 | 238770 | 3002 | `semio-s-spatial-kernel-semio-session` | yes |
| 91.0 | 21/32 | 211281 | 3640 | `semio-os-channel` | yes |
| 90.9 | 13/32 | 184352 | 3637 | `semio-s-artifact-fem-3d-editor-visual-job` |  |
| 90.7 | 14/32 | 237691 | 1567 | `semio-framework-io-sqlite-snapshot` | yes |
| 90.6 | 29/32 | 196054 | 2939 | `semio-s-artifact-norm-iso16757-editor` |  |
| 90.6 | 29/32 | 233119 | 2184 | `semio-s-artifact-layout-layout-io` |  |
| 90.6 | 29/32 | 59104 | 972 | `semio-s-artifact-vcs-vcs-inferences` |  |
| 90.6 | 29/32 | 41779 | 689 | `semio-s-artifact-space-home-inferences` |  |
| 90.6 | 29/32 | 45974 | 674 | `semio-s-artifact-norm-en1998-mut-silos-tanks-tank` |  |
| 90.6 | 29/32 | 51027 | 941 | `semio-s-artifact-energy-model-mut-thermostat` |  |
| 90.6 | 29/32 | 47879 | 907 | `semio-s-artifact-energy-model-mut-ventilation` |  |
| 90.6 | 29/32 | 51557 | 939 | `semio-s-artifact-energy-model-mut-humidistat` |  |
| 90.6 | 29/32 | 47127 | 956 | `semio-s-artifact-energy-model-mut-infiltration` |  |
| 90.6 | 29/32 | 45738 | 878 | `semio-s-artifact-energy-model-mut-load-center` |  |
| 90.6 | 29/32 | 45274 | 873 | `semio-s-artifact-energy-model-mut-glazing` |  |
| 90.6 | 29/32 | 43805 | 853 | `semio-s-artifact-energy-model-mut-solar-thermal` |  |
| 90.6 | 29/32 | 43298 | 878 | `semio-s-artifact-energy-model-mut-zone-equipment` |  |
| 90.6 | 29/32 | 47682 | 885 | `semio-s-artifact-energy-model-mut-leakage` |  |
| 90.6 | 29/32 | 44719 | 882 | `semio-s-artifact-energy-model-mut-equipment-gain` |  |
| 90.6 | 29/32 | 42532 | 902 | `semio-s-artifact-energy-model-mut-material` |  |
| 90.6 | 11/32 | 237374 | 1487 | `semio-framework-capacity-run-admission` |  |
| 90.5 | 17/32 | 237354 | 35 | `semio-s-artifact-cad-cad-catalog-shape-edits` |  |
| 90.5 | 21/32 | 237142 | 3569 | `semio-os-mcp-plugin-runtime` |  |
| 90.3 | 12/32 | 236669 | 3002 | `semio-plugin-instance-ladders` | yes |
| 90.2 | 17/32 | 205700 | 3609 | `semio-ui-retained-tree-tree` | yes |
| 90.1 | 18/32 | 212507 | 3603 | `semio-s-artifact-architect-program-inferences` |  |
| 90.0 | 11/32 | 182663 | 3600 | `semio-framework-3d-brep-tessellation` | yes |

## Before the splits (over 100%)

| crate | before | after |
|---|---|---|
| `semio-s-artifact-norm-en1998-schema-formulas-catalogue` | 142% (372331 B, 3780 lines) | root 15.6%; evaluators 65.4%; evaluators-tank 25.0%; evaluators-pipe 34.4%; inputs 52.6% |
| `semio-s-artifact-norm-iso16757-editor` | 117% (307634 B, 4303 lines, 37 files) | 90.6% (196054 B, 2939 lines, 29/32 files) |
| `semio-s-artifact-norm-din16798-mut-zones` | 115.6% (37 files) | 40.6%; zones-evidence 78.1% |
| `semio-dashboard-journey-driver` | 104.2% (273264 B) | driver 43.8%; journeys 61.1% |
| `semio-s-artifact-norm-vdi3805-inferences` (97.5%) | 97.5% | 50.0%; sheet-checks 44.2%; check-evidence 8.0% |

No crate is over 100% any more. Crates at exactly 100% of the file limit before the audit (bmp-mutations, gis-gisterrain-inferences, layout-editor-commands, stdio-xlsx-base-mutations, jack-language-service, stdio-xml-schema) are in the table above; see "Not done".

## Splits made (all registered by hand-crafted manifests, no compilation was possible)

Re-exports keep the old paths (`pub use new_crate as old_mod;`), so consumers needed no change except the dashboard journeys host.

1. din16798 mut-zones: new `semio-s-artifact-norm-din16798-mut-zones-evidence` (`🗺️zones-evidence`) carrying the 8 vent/zone evidence and effectiveness mutation leaves; `🗺️zones/🦀️.rs` re-exports them.
2. en1998 formulas-catalogue: new crates `-catalogue-inputs`, `-catalogue-evaluators` (shim root re-mounting the existing evaluators root, kernel modules stay reachable as `crate::part_1` etc.), `-evaluators-tank` and `-evaluators-pipe` (leaf evaluators; `pub(super)` raised to `pub`). The catalogue root re-exports `evaluators` and `case_inputs`.
3. iso16757 editor: new crates `-handcrafted`, `-field-meta` and `-spec-trace`, re-exported under the old module names. The export pipeline is too entangled with `Iso16757PlayApp` to extract; the editor stays at 29/32 files (the weak spot).
4. vdi3805 inferences: new crates `-inferences-check-evidence` and `-inferences-sheet-checks`, each with a shim root that rebuilds the root namespace the glob-importing modules read through `super`. `pub(super)`/`pub(crate)` raised to `pub` in check-evidence and for `check_part1`/`check_sheet_product`. The root descriptor `concat!(include_str!(...))` lost the four moved sources, otherwise admission would count them as embedded inputs and put the bytes back.
5. dashboard journey-driver: new `semio-dashboard-journey-driver-journeys` (standalone workspace like the driver, path dependency on it) holding `🧭️journeys`; the driver root no longer mounts it. Consumer `🧪️tests/🧭️journeys/🦀️.rs` now re-exports `semio_dashboard_journey_driver_journeys as journeys`; added to `subjectHostPackages` of the dashboard oracles JSON and to `📋️build-owners.json`.

Registration was done with `source-boundary-register.test.ts` (idempotent): `Cargo.lock` of the family, bridge, hub and fixture-sweep (new `[[package]]` blocks, dependency lists re-derived from manifests, workspace dependencies resolved), `📋️build-owners.json`, family `Cargo.toml` (member plus `[workspace.dependencies.*]`) and the family `📜️script.ts` package lists. Norm crates are not in the profile-constraints JSON, and none of these are framework crates, so root `Cargo.toml` and `🧰️framework/Cargo.toml` needed no change.

## Not done (release closure crates at 97% or more, framework family)

Not split because registering a framework crate touches the root and framework workspace, about 30 `Cargo.lock` files, `📋️build-owners.json`, `📋️project.json` and the profile-constraints JSON, and nothing can be compiled or checked in this session: `semio-framework-host-guest-runtime` 99.6%, `semio-s-bim-model-gbxml` 99.6%, wgpu `shell-actions` 99.4% and `shell-pointer` 97.4%, `replication-history` 99.2% (one 114K fold file), `framework-value-native-decoding` 98.7%, `framework-3d` 98.2%, `plugin-decl-app` 98.0% (an earlier ticket concluded it cannot be split further), `trinity-jack-language-service` (32/32 files) and `semio-framework-io-base64` (own limit 4/4 files). They pass admission today (below 100%) but have almost no headroom. The IFC catalog-entities crates (94.9 to 99.9%, one data file each) need a data split. The six file-count-limited crates above and the many 90 to 97% crates are listed in the table.

## Caveats

Nothing was compiled and no tests were run (machine memory constraints): every `use` path, visibility and manifest was checked by reading and by re-running the audit script, which confirms the new closures resolve and measures them. The orphan unit tests `🧪️tests/🔬️unit/🦀️.rs` of the en1998 catalogue are unmounted and untouched. A first `cargo check` of the five affected families (din16798, en1998, iso16757, vdi3805 and the dashboard journey driver) is the next step; likely fixes are missing glob imports in the shim roots or `pub` on an item used across the new crate boundary. Lock files were patched by hand and may be re-derived by cargo.

## Verification 2026-12-14
`cargo check --tests` of every split crate (en1998, iso16757, din16798, vdi3805, journey-driver, journeys) is green after small fixes; see CARGO-VERIFY-2026-12-14.md.

# 🩺 ART2 Audit: OPEN REPAIR-*-TEST-BUILD tickets vs current board

Read-only audit, lane ART2, 2026-12-13. Scope: 88 `REPAIR-*` folders under `🎆️26/🌙️12/*` whose `🎫️ticket.json` status is `open` (of 248 total, 160 closed). Board: `repo fleet status --section=health --json` at revision `tree-20261213T0000`. Crate and first error come from each ticket description; the cited file is resolved from the repo root and the cited line read.

Caveat: the board is partial (`complete: false`, 22 of 830 jobs done). It lists only 36 broken/blocked rows (10 broken, 26 blocked). A crate absent from the list is only counted as `ok` in aggregate, so absence is weak evidence. Verdicts below rely on the cited source line, not on board absence alone. No build was run.

Verdict rules: `still-broken` = crate is `broken` on the board. `fixed` = not broken on the board and the cited symbol is now defined or resolved at the cited line. `unknown` = everything else, mainly the cited file no longer exists at that path (74 tickets) or a trait-bound error that needs a compile.

## Table

| Ticket id | Crate | Code | Cited line | Board | Cited file | Verdict | Evidence |
|---|---|---|---|---|---|---|---|
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPLICA-GIT-WASM-BUILD | semio-framework-replica-git | E0425 | 32 | not listed (ok in aggregate) | yes | fixed | cited line 32 binds `made` in both cfg arms of `probe_symlinks` |
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-STATUS-WASM-BUILD | semio-framework-repo-cache-status | E0425 | 103 | not listed (ok in aggregate) | yes | fixed | `identity` now defined (cfg-gated unix/windows) in anchor module |
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-LAUNCHER-WORKSPACES-WASM-BUILD | semio-framework-repo-launcher-workspaces | E0432 | 2 | not listed (ok in aggregate) | yes | fixed | `same_file` now defined (cfg-gated unix/windows) in workspaces module |
| 26/12/08/REPAIR-SEMIO-OS-STORE-DURABLE-GROUP-TESTS-TEST-BUILD | semio-os-store-durable-group-tests | E0050 | 101 | broken | yes | still-broken | crate is `broken` on the current board: unresolved import `semio_os_store_canonical_json` |
| 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-ENGINE-ATTACH-TEST-BUILD | semio-renderer-wgpu-engine-attach | E0432 | 7 | broken | yes | still-broken | crate is `broken` on the current board: unresolved import `semio_renderer_wgpu_engine_registry::fixtures` |
| 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-SHELL-WINDOWS-TEST-BUILD | semio-renderer-wgpu-shell-windows | E0432 | 6 | broken | yes | still-broken | crate is `broken` on the current board: unresolved import `replication` |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-2D-HOST-TEST-BUILD | semio-s-artifact-procedural-2d-host | E0432 | 40 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-BCF-TEST-ORACLE-WASM-BUILD | semio-s-artifact-stdio-bcf-test-oracle | - | 32 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-DOCX-TEST-ORACLE-WASM-BUILD | semio-s-artifact-stdio-docx-test-oracle | - | 11 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/08/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD | semio-s-spatial-kernel-semio-session | E0308 | 11 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-MUTATIONS-TEST-BUILD | semio-s-artifact-animate-presentation-mutations | E0277 | 16 | not listed (ok in aggregate) | yes | still-broken (likely) | no `impl DslOwnedReceivingVariants for PresentationMutation` found in any .rs file (repo-wide grep); compile not run |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-TILE-GRID-TEST-BUILD | semio-s-artifact-animate-presentation-tile-grid | E0308 | 32 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-BIM-MODEL-INFERENCES-TEST-BUILD | semio-s-artifact-bim-model-inferences | E0576 | 195 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-DEMONSTRATOR-PLAYGROUND-TEST-BUILD | semio-s-artifact-demonstrator-playground | E0061 | 70 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-DEMONSTRATOR-PLAYGROUND-EDITOR-TEST-BUILD | semio-s-artifact-demonstrator-playground-editor | E0599 | 47 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FEM-2D-EDITOR-RESULT-COMMANDS-TEST-BUILD | semio-s-artifact-fem-2d-editor-result-commands | E0433 | 17 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-TEST-BUILD | semio-s-artifact-flow-flow | E0432 | 8 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-COMMAND-RETIREMENT-TESTS-TEST-BUILD | semio-s-artifact-flow-flow-command-retirement-tests | E0061 | 69 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-TEST-BUILD | semio-s-artifact-flow-flow-editor | - | 6 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-LEAVES-TEST-BUILD | semio-s-artifact-flow-flow-editor-leaves | E0532 | 59 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-PUBLICATION-TEST-BUILD | semio-s-artifact-flow-flow-editor-publication | E0425 | 8 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-RETAINED-TEST-BUILD | semio-s-artifact-flow-flow-editor-retained | E0425 | 18 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-MUTATIONS-TEST-BUILD | semio-s-artifact-flow-flow-mutations | E0407 | 29 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-UNIT-TESTS-TEST-BUILD | semio-s-artifact-flow-flow-unit-tests | E0308 | 52 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-VIEWER-TEST-BUILD | semio-s-artifact-flow-flow-viewer | E0432 | 41 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-INFERENCES-TEST-BUILD | semio-s-artifact-gis-gismap-inferences | E0308 | 123 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-TESTS-TEST-BUILD | semio-s-artifact-gis-gismap-tests | E0533 | 70 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-WINDOWS-TEST-BUILD | semio-s-artifact-gis-gismap-windows | E0533 | 70 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-EDITOR-TEST-BUILD | semio-s-artifact-gis-gisterrain-editor | E0624 | 84 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-OPERATIONS-TEST-BUILD | semio-s-artifact-gis-gisterrain-operations | E0277 | 16 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-RELOCATED-ENGINE-TESTS-TEST-BUILD | semio-s-artifact-gis-gisterrain-relocated-engine-tests | E0599 | 179 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-TEST-BUILD | semio-s-artifact-mathematical-equation | E0061 | 162 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-INFERENCES-TEST-BUILD | semio-s-artifact-mathematical-equation-inferences | E0599 | 22 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-LEAF-TESTS-TEST-BUILD | semio-s-artifact-mathematical-equation-leaf-tests | E0609 | 131 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-MUTATIONS-TEST-BUILD | semio-s-artifact-mathematical-equation-mutations | E0433 | 27 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-CONNECTIONS-TEST-BUILD | semio-s-artifact-norm-en1993-mut-connections | E0277 | 5 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-FIRE-FATIGUE-TEST-BUILD | semio-s-artifact-norm-en1993-mut-fire-fatigue | E0277 | 5 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ACTIONS-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-actions | E0277 | 7 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-BEAM-MORE-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-beam-more | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-CATEGORY-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-category | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ROW-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-row | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-PARAM-SECTION-TEST-BUILD | semio-s-artifact-norm-en1993-mut-param-section | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-2D-HOST-TEST-BUILD | semio-s-artifact-procedural-2d-host | E0432 | 40 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-RETAINED-SOURCE-TEST-BUILD | semio-s-artifact-procedural-retained-source | E0432 | 2 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TEST-BUILD | semio-s-artifact-sequence-sequence | E0433 | 25 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-EDITOR-TEST-BUILD | semio-s-artifact-sequence-sequence-editor | E0433 | 42 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TESTS-TEST-BUILD | semio-s-artifact-sequence-sequence-tests | E0433 | 11 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-V1-TEST-BUILD | semio-s-artifact-sequence-sequence-v1 | E0308 | 35 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-2-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any-2 | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-3-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any-3 | E0277 | 26 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-FAMILY-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-family | E0277 | 9 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUTATIONS-TEST-BUILD | semio-s-artifact-shooting-shooting-mutations | E0277 | 23 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-SCHEMA-TEST-BUILD | semio-s-artifact-shooting-shooting-schema | E0277 | 375 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-TESTS-DIMS-SUN-TEST-BUILD | semio-s-artifact-shooting-shooting-tests-dims-sun | E0277 | 26 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-STDIO-CSV-IO-REGISTRY-TEST-BUILD | semio-s-artifact-stdio-csv-io-registry | E0061 | 79 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-STDIO-CSV-MUTATIONS-TEST-BUILD | semio-s-artifact-stdio-csv-mutations | E0433 | 68 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-TEST-BUILD | semio-s-artifact-vcs-vcs | E0061 | 35 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-EDITOR-UNIT-TESTS-TEST-BUILD | semio-s-artifact-vcs-vcs-editor-unit-tests | E0425 | 604 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-SCHEMA-TEST-BUILD | semio-s-artifact-vcs-vcs-schema | E0277 | 19 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-TESTS-TEST-BUILD | semio-s-artifact-vcs-vcs-tests | E0425 | 20 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-MUTATIONS-TEST-BUILD | semio-s-artifact-wfc-2d-mutations | E0782 | 56 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-PIN-SLOT-TEST-BUILD | semio-s-artifact-wfc-2d-pin-slot | E0432 | 4 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-TESTS-TEST-BUILD | semio-s-artifact-wfc-2d-tests | E0061 | 64 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-MUTATIONS-TEST-BUILD | semio-s-artifact-wfc-3d-mutations | E0782 | 132 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-SET-SLOT-POSITIONS-TEST-BUILD | semio-s-artifact-wfc-3d-set-slot-positions | E0432 | 4 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-TESTS-TEST-BUILD | semio-s-artifact-wfc-3d-tests | E0061 | 81 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-FILL-TEST-BUILD | semio-s-artifact-wfc-bitmap-fill | E0463 | 3 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-SCHEMA-TEST-BUILD | semio-s-artifact-wfc-bitmap-schema | E0433 | 64 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-TESTS-SHRINKS-OUTPUT-PIN-TEST-BUILD | semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin | E0616 | 405 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-GRID2D-V1-TEST-BUILD | semio-s-artifact-wfc-grid2d-v1 | E0425 | 128 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-INFERENCES-TEST-BUILD | semio-s-artifact-writer-writer-inferences | E0425 | 10 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-OPERATIONS-TEST-BUILD | semio-s-artifact-writer-writer-operations | E0609 | 102 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-RENAME-WRITER-TEST-BUILD | semio-s-artifact-writer-writer-rename-writer | E0061 | 16 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-TESTS-2-TEST-BUILD | semio-s-artifact-writer-writer-tests-2 | E0050 | 44 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-V1-TEST-BUILD | semio-s-artifact-writer-writer-v1 | E0308 | 79 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-PLUGIN-FLOW-BREP-TESTS-TEST-BUILD | semio-s-plugin-flow-brep-tests | E0282 | 21 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-PLUGIN-WFC-ENGINE-JOB-TEST-BUILD | semio-s-plugin-wfc-engine-job | E0425 | 39 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/09/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD | semio-s-spatial-kernel-semio-session | E0308 | 11 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/10/REPAIR-SEMIO-S-ARTIFACT-PROCESS-PROCESS3D-VIEWER-TEST-BUILD | semio-s-artifact-process-process3d-viewer | E0063 | 28 | not listed (ok in aggregate) | no | unknown | cited file missing at path |
| 26/12/12/REPAIR-SEMIO-FRAMEWORK-NATIVE-STORAGE-VERIFICATION-TEST-BUILD | semio-framework-native-storage-verification | E0308 | 26 | broken | yes | still-broken | crate is `broken` on the current board: mismatched types |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-DRAWING-TEST-BUILD | semio-os-flow-drawing | E0433 | 411 | broken | yes | still-broken | crate is `broken` on the current board: cannot find module or crate `usvg` in this scope |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-HOST-TEST-BUILD | semio-os-flow-host | - | 66 | broken | yes | still-broken | crate is `broken` on the current board: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️ |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-VCS-TEST-BUILD | semio-os-flow-vcs | E0004 | 17 | broken | yes | still-broken | crate is `broken` on the current board: non-exhaustive patterns: `ArtifactCanonicalJsonText::Octets(_)` not covered |
| 26/12/12/REPAIR-SEMIO-OS-MCP-DISPATCH-TEST-BUILD | semio-os-mcp-dispatch | E0599 | 158 | broken | yes | still-broken | crate is `broken` on the current board: no method named `as_ref` found for enum `serde_json::Value` in the current scope |
| 26/12/12/REPAIR-SEMIO-OS-STORE-SYNC-TESTS-1-TEST-BUILD | semio-os-store-sync-tests-1 | E0277 | 478 | broken | yes | still-broken | crate is `broken` on the current board: the trait bound `sync_tests::DemoMutation: OpBinaryReceiving` is not satisfied |
| 26/12/13/REPAIR-SEMIO-RENDERER-WGPU-ENGINE-ATTACH-TESTS-2-TEST-BUILD | semio-renderer-wgpu-engine-attach-tests-2 | - | 402 | broken | yes | still-broken | crate is `broken` on the current board: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targ |

## Counts

- open repair tickets audited: 88
- fixed: 3
- still-broken: 11 (10 board-broken, 1 likely: animate-presentation-mutations)
- unknown: 74

## Fixed ticket ids

- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPLICA-GIT-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-STATUS-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-LAUNCHER-WORKSPACES-WASM-BUILD


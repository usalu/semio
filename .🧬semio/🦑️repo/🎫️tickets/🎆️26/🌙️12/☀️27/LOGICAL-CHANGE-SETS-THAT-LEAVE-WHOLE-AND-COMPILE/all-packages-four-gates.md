# All machines' ready packages together: the four gates (29 December, 18:05)

84 packages, 12,993 files that live lacks or has differently (8,036 new), laid over live as one. By reading only, nothing compiled. No file stands in two packages with different texts. The packages' own deletions are not part of it.

## Names whose source is in no package

Import and target stand in `~/.local/share/semio/unsealed-2026-12-29/gates-all-open.json` with full paths.

| Machine | Where the source is | Names |
|---|---|---|
| m01 | set aside before or after 24 December | 3: `encodeDocumentArchiveBlob`, `navbarRailSpanV1`, `worldSelectedBorderLookupV1` |
| m02 | nowhere on the hub | 1: `FILE` |
| m02 | set aside before or after 24 December | 3: `bindScrollEdges`, `scrollEdge`, `watchScrollEdges` |
| m03 | nowhere on the hub | 41: `CompilerLaunchPlanV1`, `DependencyGenerationPinsV1`, `REMOTE_EXECUTION_FLEET_QUEUE_V1`, `buildOperationMayInstallV1`, `buildProjectOrderV1`, `cacheImageBackingV1` … |
| m03 | set aside before or after 24 December | 7: `ensureWardenOrSayV1`, `ledgerCollectorArgumentsV1`, `selectionDirectTaskRowsV1`, `snapshotRewrittenV1`, `snapshotSourceStatV1`, `wardenExcludedAncestorsV1` … |
| m06 | nowhere on the hub | 8: `CuratedSlot`, `FocusRevisionLedgerV1`, `MAXIMUM_STORED_TEXT_BYTES`, `applyFocusRevisionV1`, `focusRevisionFieldReadyV1`, `focusRevisionReturnTargetV1` … |
| m06 | set aside before or after 24 December | 34: `BrowserBindingV1`, `BrowserProgramOwnerV1`, `OPEN_JACK_QUERY_COMMAND_ID`, `OPERATION_PROGRESS_REVEAL_MS`, `ORDINARY_TURN_REFUSAL_CODES`, `SUPERSEDED_OPERATION_FAULT_CODES` … |
| m11 | set aside before or after 24 December | 1: `browserReplacementMatchesV1` |
| m15 | saved text of m22 | 1: `noteCanvasReleaseV1` |
| m17 | nowhere on the hub | 1: `FILE` |
| m17 | set aside before or after 24 December | 3: `detachedFundedMountIdentityV1`, `isStdioPublicationProjectionV1`, `showPendingOriginalPictureV1` |

m03's sources: the files on m03 are the same as live today. Some of the sources exist as `.patch` files in m03's ticket `REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports`; others may lie in the texts m03 set aside before 24 December, which are being listed now.

## Names a package takes away while live files outside still use them

| Name | Files that use it | Package | File that drops it |
|---|---|---|---|
| `mutations_codec` | 235 | m17-bring-plugin-layout | `…artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🧬️mutations/🦀️.rs` |
| `view_model` | 16 | m06-bring-plugin-sourcing | `…n/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🏊️pool/🦀️.rs` |
| `InkSignature` | 5 | m12-bring-framework | `…🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🖋️ink-canvas-scene/🦀️.rs` |
| `DrawingRasterizer` | 5 | m12-bring-plugin-stdio | `…ubsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` |
| `INK_SIGNATURE_MAX_BYTES` | 4 | m12-bring-framework | `…🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🖋️ink-canvas-scene/🦀️.rs` |
| `encode_raster_png` | 4 | m12-bring-plugin-stdio | `…ubsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` |
| `page_viewports` | 4 | m12-bring-plugin-stdio | `…artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🦀️.rs` |
| `navigator_engagement_input` | 4 | m12-bring-plugin-note | `…mutations/👁️change-grid-visible/🧪️tests/🙈️hides/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` |
| `runsDirectoryV1` | 3 | m12-bring-framework | `…🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts` |
| `lower_document` | 3 | m12-bring-plugin-stdio | `…standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/⬆️lower/🎛️options-and-lowering/🦀️.rs` |
| `mounted_pack_session` | 2 | m01-bring-os-rest | `…🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/🦀️.rs` |
| `activeInputReaderV1` | 2 | m02-bring-os-renderer | `…odules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts` |
| `InkPendingLive` | 2 | m12-bring-os-renderer | `…💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts` |
| `png_source` | 2 | m12-bring-plugin-stdio | `…tifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📦️foreign-artifacts/🦀️.rs` |
| `SOURCING_CURATION_WINDOW_PREVIEW` | 2 | m06-bring-plugin-sourcing | `…️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` |
| `owning_layer` | 2 | m17-bring-plugin-layout | `…out/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖼️canvas/🦀️.rs` |
| `loadCompositeInputFixtures` | 1 | m12-bring-framework | `…🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🟦️.ts` |
| `NativeQueryPublication` | 1 | m02-bring-os-renderer | `…🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs` |
| `InkTableEditState` | 1 | m12-bring-os-renderer | `…🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧲️ink-host-state/🟦️.ts` |
| `InkTextEditState` | 1 | m12-bring-os-renderer | `…🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧲️ink-host-state/🟦️.ts` |
| `EARLY_INTERACTIVE_REGISTRATION_INLIER_SHARE` | 1 | m01-bring-plugin-remodel | `…️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📸️sfm/🧱️incremental-state/🦀️.rs` |
| `PNG_GRAPH_MAXIMUM_BYTES` | 1 | m12-bring-plugin-stdio | `…tifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📦️foreign-artifacts/🦀️.rs` |
| `await_drawing_export` | 1 | m02-bring-os-rest | `…🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📨️scene-pages/🦀️.rs` |
| `SOURCING_CURATION_BODY_PREVIEW` | 1 | m06-bring-plugin-sourcing | `…️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` |
| `PDF_UNICODE_PREFIX` | 1 | m17-bring-plugin-layout | `…/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🔤️unicode/🟦️.ts` |
| `unicode_range` | 1 | m17-bring-plugin-layout | `…/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🔤️unicode/🦀️.rs` |
| `PDF_ENCODING_CMAP` | 1 | m17-bring-plugin-layout | `…/✳️any/✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🔤️unicode/🟦️.ts` |

A name in this table is a suspicion: another file may have a name of its own that is spelled the same (`mutations_codec`, 235 files, and `view_model` look like that). Each needs one look.

## Without a finding in the joint run

51 packages, 5,748 files. This is not "ready to land": a package can still need another one beside it, names in Rust `use` lines are not checked, and the compiler has seen none of them.

`m01-bring-os-plugin` (81), `m01-bring-plugin-nest` (855), `m01-bring-plugins-rest` (33), `m01-bring-products` (2), `m01-bring-repo-library` (50), `m02-bring-framework` (110), `m02-bring-os-plugin` (66), `m02-bring-plugin-architect` (449), `m02-bring-plugin-procedural` (178), `m02-bring-plugin-stdio` (95), `m02-bring-plugins-rest` (38), `m03-bring-os-plugin` (1), `m03-bring-os-renderer` (3), `m03-bring-os-rest` (12), `m03-bring-plugins-rest` (15), `m03-bring-products` (89), `m06-bring-figures` (51), `m06-bring-os-plugin` (47), `m06-bring-plugin-trinity` (53), `m06-bring-plugins-rest` (28), `m06-bring-products` (75), `m08-bring-framework-rest` (100), `m08-bring-framework-ui` (31), `m08-bring-layered-overview` (9), `m08-bring-os-plugin` (90), `m08-bring-os-renderer` (50), `m08-bring-os-rest` (32), `m08-bring-plugins` (139), `m08-bring-repo-rest` (16), `m11-bring-framework` (65), `m11-bring-os-plugin` (26), `m11-bring-os-rest` (13), `m11-bring-plugin-lowpoly` (94), `m11-bring-plugin-stdio` (144), `m11-bring-plugins-rest` (4), `m11-bring-products` (20), `m12-bring-os-plugin` (53), `m12-bring-plugins-rest` (31), `m12-bring-products` (20), `m12-bring-rest` (4), `m15-bring-framework` (9), `m15-bring-os-plugin` (5), `m15-bring-os-rest` (7), `m15-bring-plugin-energy` (1621), `m15-bring-plugins-rest` (15), `m15-bring-products` (6), `m15-bring-repo-library` (14), `m17-bring-os-plugin` (45), `m17-bring-plugins-rest` (13), `m17-bring-repo-library` (74), `m08-tender` (667)

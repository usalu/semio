# Pairs torn apart, part 2: g1-m11, g1-m17, g1-m20 (31 December)

## Result

Seven small stages are ready under `~/.local/share/semio/` (six topics, one of them split in two). Nothing landed, nothing was compiled, type-checked or tested. They cure pairs on g1-m20 and one on g1-m17. Nothing is staged for g1-m11: its unsent work (artifact result receipt, window read lease, tree image preview, app-channel generation) is large or has files that are in no copy read here.

Of 96 set-aside texts judged: 20 JOINS CLEANLY, 69 AUTHOR'S HALF ONLY, 6 CONTRADICTS, 1 OVERTAKEN. The four rows of my area without a text are listed at the end and not judged.

## Stages

| Stage | after | Sum (stage-sum.py) | Cures | Run |
|---|---|---|---|---|
| pairs-worker-opening-owner | - | bcc264dab60452f737a75192254e460ce3a3ff5f925c6bd609535c568ab620e0 (3 new files) | m20: lands the holder first | typecheck of the renderer |
| pairs-worker-opening | pairs-worker-opening-owner | 816eb7fcc2cc65f8720eff3dfc7e0cc6ab0608ab051ad1b03197f15a6d29b5f5 (6) | m20: its tests ask `open-document` for the holder and the byte release, which the arrived text lacks | `worker-opening.test.ts`, `close-document/🧪️tests/🧹️release/cancel.test.ts` (bun), typecheck |
| pairs-tool-run-activity | - | 3c5f100215c31946980a07c3940fdce8b93bda6ce87b742b7aedf353267fbd40 (6) | m20: its `activity.tsx` imports `toolRunPanelActivitiesV1`. Live too: the component test expects `0 units`, the live fixture says `Units: 0` | `⏯️tool-run-panel/🧪️tests/🧩️component`, `activity.test.tsx`, typecheck. No program mounts the new band yet |
| pairs-paged-png | - | 821e8fabc670c3899af3d35f315f859a2eda7c7bcabe8fdc0236bbfff08f0fb4 (3) | m20: its companion law uses `PagedPngRasterSource for PagedRaster` | crates `semio-framework-pixels-png`, `semio-framework-pixels` (`paged_sources`) |
| pairs-retirement-laws | - | 1237eed1711b50b93caed97695f10ddaf22ac68ea3f494c298a1e931415885ea (4) | m20: its law file had no test target any more | crate `semio-plugin-retained-command-operation`: `retirement-owner-laws` and lib |
| pairs-viewer-refresh | - | 1f795bdbbd607a00e25d8bc0e8bce0a6346e6e243b7e5a472f38de4ed389e6c3 (3) | m17: its layout viewer overrides two trait methods the arrived trait lacks | crate `semio-plugin` (surface fixture tests) |
| pairs-wfc3d-fill | - | 88af4c8179b0eae3c3c95656b93f40c202c58ce7b682facba0fa4bf73f78c1bc (4) | m20: its new laws and fixtures expect the source and revision admission | `semio-s-artifact-wfc-3d-fill` unit tests, typecheck of the 3d editor |

Reach (stage-reach.py, 15:05): all clean (contract, rust, native, worktree 0). Other machines hold unsent texts of some of these files (look before landing): `open-document` (m05, m20), the tool-run panel (m20), `png/✍️encode` (m20), `full-operation` and its owner `Cargo.toml` (m02, m08, m11, m20), viewer trait and viewer app (m17), viewer fixtures (m01), 3d fill (m20). Bases matched live at 15:06.

## Named, not staged

- **Slow-device law (m20), nearest to ready.** The trace ledger, watchdog, contention law, budget tests, `slow-device.json`, job context and facade, wgpu draw and frame-job, turn-budget, remodel, fem, wfc job and equation tests (about 20 files) all join without a conflict, and g1-m20 does not compile them against the arrived budget tests (inferred). Three parts are in no copy read: `🧵️job/👷️worker/🎟️authority/🦀️.rs` never calls `with_progress` (so `a_slow_job_that_progresses_is_recorded_and_never_ended` would fail), and `⏱️wgpu-ui-turn-budget/🟦️.ts` (line 106) and `🔬️tool-job-telemetry-contention/🟦️.ts` still follow the old name and law. `frame-job` shows the form the authority needs. For g1-m20's author.
- **Original-media Save (m17)**, **artifact result receipt and window read lease (m11)**, **bitmap 16 bit counts and grid3d fill (m20)**, **2d wfc fill tool crates**, **tool-run port transfer (m20)**: large unsent work.
- **Tree image preview (m11):** `image-preview/contract.ts` and its component are not in the m11 copy (only the test).
- **Last picture and deferred 3d host (m17):** `painted-probe` is not in the copy.
- **Measure-controls refusal (m17):** the test reads a `🔣️.json` that is on no copy and not in the journals.
- Join cleanly and tear nothing today: actor wire turn (`11-2`, `11-4`, `17-39`), channel archive decode, bare fault code, png density helper, budgeted archive compare, panel store keys, wasm-opt options, nest rounding law.

## Contradictions (not decided)

1. `📡️spr/🧵️channel/🦀️.rs`, `CHANNEL_VERSION`. Base `28`; live `29`; m11 `31`; m17 `30`. Whoever lands next takes the next free number with its own frames.
2. `ShellHost/🆕️new-document/🟦️.ts`, `newDocumentBySwitchV1` (m11).
   - live: `if (!ports.library || ports.examples === 0) return null;`
   - m11: `if (!port.library) return null; if (port.examples <= 0) return false;`
3. `🔌️plugin/🏛️ownership/🧱️owner/🦀️.rs`, module `identity_work`, declared twice.
   - m11: `#[path = "identity-work.rs"] pub mod identity_work;` (plus `mounted_ui_copy`, `view_retirement`, `bounded_json`)
   - m17: `#[path = "🪪️identity-work.rs"] pub mod identity_work;`
   - Live has neither file there; live's `MountedIdentityWork` lives in `full-operation`.
4. `🔲️pixels/🖼️image/🧭️orientation/🦀️.rs` (m17): live reads orientation with `EncodedOrientationCursor` over a state enum `OrientationRead`; m17 has its own reader type `TiffOrientationReader` that `pixels/📸️jpeg/…/🧭️exif.rs` and the layout import use on m17.

Overtaken: `s/🪺️nest/⚙️engine/🧊️spatial/📍️place/🦀️.rs`. m20 `let far = [0, 1].map(|i| (space.max[i] - inflated[i]).max(space.min[i]));`; live `let far = [x, y];` from `fit_far`. Keep live. m20's rounding law and fixture join cleanly and are worth running against live.

Two designs, for the author: `🌳️Tree/🎨️chrome/🟦️.tsx` (m20). Live shrinks the description first (`secondary ? "shrink-[999]" : "shrink-0"`); m20 adds `className` and four `treeDescribed…ClassName` row classes that no file in its copy uses.

## Per file

| Machine | File | Verdict | Stage | Conflicts | Crates or tests | Note |
|---|---|---|---|---|---|---|
| 11 | `Cargo.toml` | AUTHOR'S HALF ONLY | - | - | Cargo manifests only | workspace members whose crates live lacks |
| 11 | `s/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | dependency on the xlsx print crate live lacks |
| 11 | `s/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧭️edit-rules/🦀️.rs` | AUTHOR'S HALF ONLY | - | 1 | stdio gltf | gltf edit rules belong to the crate split (contract::editing, own viewer crate) |
| 11 | `🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `fw/🎭️actor/📦️packages/🟦️typescript/🖼️wire-turn/🔖️turn-result/🟦️.ts` | JOINS CLEANLY | - | 1, union of two lists | actor wire-turn tests | re-export needs 11-4; tears nothing |
| 11 | `fw/🎭️actor/📮️shard-client/📜️wire/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `fw/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts` | JOINS CLEANLY | - | - | actor wire-turn tests | artifact commit lane constant and re-export; tears nothing until the receipt work lands |
| 11 | `fw/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `fw/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🔬️unit/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | replication ingress unit | needs set_generic_metadata and generic-metadata.json, not in any copy checked |
| 11 | `fw/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 11-9, 11-10: 1 each | ui Tree, image-preview.test.tsx | tree image preview: contract.ts and the component are not in the m11 copy (only its test) |
| 11 | `fw/🖱️ui/🧱️elements/🌳️Tree/📋️data/🟦️.ts` | AUTHOR'S HALF ONLY | - | 11-9, 11-10: 1 each | ui Tree, image-preview.test.tsx | tree image preview: contract.ts and the component are not in the m11 copy (only its test) |
| 11 | `fw/🖱️ui/🧱️elements/🌳️Tree/🧩️props/🟦️.ts` | AUTHOR'S HALF ONLY | - | 11-9, 11-10: 1 each | ui Tree, image-preview.test.tsx | tree image preview: contract.ts and the component are not in the m11 copy (only its test) |
| 11 | `fw/🖱️ui/🧱️elements/🌳️Tree/🪢️views/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 11-9, 11-10: 1 each | ui Tree, image-preview.test.tsx | tree image preview: contract.ts and the component are not in the m11 copy (only its test) |
| 11 | `fw/🧾️app-channel/🎛️command-codec/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | app-channel | needs the codec-primitives change stayed on m11 |
| 11 | `os/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🟦️.test.ts` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/📡️spr/🧵️channel/🦀️.rs` | CONTRADICTS | - | 1 | spr channel | CHANNEL_VERSION live 29, m11 31 (m17 30) |
| 11 | `os/📡️spr/🧵️channel/🧩️command-decode/📦️archive-decode/🦀️.rs` | JOINS CLEANLY | - | - | spr channel build | derive lines merged; tears nothing |
| 11 | `os/📺️…/🏛️ShellHost/🆕️new-document/🟦️.ts` | CONTRADICTS | - | 1 | ShellHost new-document | two newDocumentBySwitchV1: live returns null without examples, m11 returns false |
| 11 | `os/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🏛️ownership/🧱️owner/🦀️.rs` | CONTRADICTS | - | 1 | semio-plugin ownership | declares identity_work (identity-work.rs); m17 declares it too from 🪪️identity-work.rs; both files stayed on their machines |
| 11 | `os/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/📜️declaration/📨️emission/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs` | AUTHOR'S HALF ONLY | - | 1 | semio-plugin | uses semio_plugin_decl_child_row::project_child_read and drops the child_read test module; live renamed that test since |
| 11 | `os/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | semio-plugin | part of the artifact result work (canonical_revision, child receiving) |
| 11 | `os/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🧵️instance/🧾️typed-operations/🧮️child-turn/🦀️.rs` | AUTHOR'S HALF ONLY | - | 1, two additions | semio-plugin | child receiving module; receiving file stayed on m11 |
| 11 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` | AUTHOR'S HALF ONLY | - | 12 | semio-plugin-retained-command-operation | full-operation; large unsent work, not judged hunk by hunk |
| 11 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | dependency on the diagnostics crate live lacks |
| 11 | `os/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `os/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | actor, replication, semio-plugin, store | artifact result receipt and window read lease; large unsent work |
| 11 | `🧰️framework/🛍️products/💻️os/🧪️tests/📞️app-channel-client/🎛️composer-surface-and-outcome-streams/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | app-channel client tests | OperationCompleted generation and canonical_revision; codec side stayed on m11 |
| 11 | `🧰️framework/🛍️products/💻️os/🧪️tests/📞️app-channel-client/🏁️typed-operation-completion/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | app-channel client tests | OperationCompleted generation and canonical_revision; codec side stayed on m11 |
| 17 | `✏️s/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | spatial-kernel box crate live lacks |
| 17 | `s/📏️layout/🗿️artifacts/📏️layout/…/✏️editor/⚙️engine/📤️export/🧱️primitives/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | layout export primitives gain pixels/job deps: belongs to the layout Save work |
| 17 | `🌎️hub/🧩️compositions/📏️layout/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | hub layout crate moves into the hub workspace; needs the matching hub manifest |
| 17 | `🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | AUTHOR'S HALF ONLY | - | 1 | browser-bundle | Save output export missing on live |
| 17 | `fw/♾️infinite/🌍️world/🎨️r3f/📐️projection/🏷️projection-templates/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | ui infinite | r3f split: ../🎚️defaults and graphics entry from stayed files (17-37 entry not verified) |
| 17 | `fw/♾️infinite/🌍️world/🎨️r3f/🟦️.tsx` | AUTHOR'S HALF ONLY | - | - | ui infinite | r3f split: ../🎚️defaults and graphics entry from stayed files (17-37 entry not verified) |
| 17 | `fw/🌐️browser-bundle/🎯️action-handoff/original-media.ts` | AUTHOR'S HALF ONLY | - | 1 | browser-bundle | Save purpose; live renamed parseTextDraft |
| 17 | `fw/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts` | JOINS CLEANLY | - | - | actor wire-turn | exact wire counter helpers; tears nothing |
| 17 | `fw/🔲️pixels/📷️png/✍️encode/🦀️.rs` | JOINS CLEANLY | - | - | semio-framework-pixels-png | density helper; tears nothing |
| 17 | `fw/🔲️pixels/🖼️image/📥️decode/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest | feature icc-normalization of the png decode crate live lacks |
| 17 | `fw/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs` | CONTRADICTS | - | 1 | semio-framework-pixels | live has its own incremental orientation reader (EncodedOrientationCursor); m17 has TiffOrientationReader |
| 17 | `fw/🔲️pixels/🖼️image/🧱️raster/🦀️.rs` | AUTHOR'S HALF ONLY | - | 1 | pixels | re-exports TiffOrientationReader from 17-41 |
| 17 | `fw/🗜️deflate/🛫️encode/⏳️cursor/🧪️tests/🦀️.rs` | AUTHOR'S HALF ONLY | - | 1 | semio-framework-deflate | RetainedDeflateBlockMode: cursor implementation and aligned-blocks.json not in the copy |
| 17 | `os/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/crossing.ts` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/📡️spr/🧵️channel/🦀️.rs` | CONTRADICTS | - | 1 | spr channel | CHANNEL_VERSION live 29, m17 30 (m11 31) |
| 17 | `os/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️window-measure-controls/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 17-47: 1 | renderer measure-controls | refused select drops its draft; the test reads a 🔣️.json that exists nowhere. 17-61 alone joins |
| 17 | `os/📺️renderer/🧑‍🎨engine/🧪️tests/💾️natural-scope/🔣️.json` | AUTHOR'S HALF ONLY | - | - | renderer natural-scope | originalNative cases of the Save work |
| 17 | `os/📺️…/🌐️World3dHost/🖼️last-picture/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 17-50: 6, 17-51: 1 | renderer World3dHost | last picture / deferred World3d host: painted-probe not in the copy; live took part of it and renamed differently |
| 17 | `os/📺️…/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts` | AUTHOR'S HALF ONLY | - | 17-50: 6, 17-51: 1 | renderer World3dHost | last picture / deferred World3d host: painted-probe not in the copy; live took part of it and renamed differently |
| 17 | `os/📺️…/🌐️World3dHost/🧪️tests/🖼️last-picture/🎞️painted.test.tsx` | AUTHOR'S HALF ONLY | - | 17-50: 6, 17-51: 1 | renderer World3dHost | last picture / deferred World3d host: painted-probe not in the copy; live took part of it and renamed differently |
| 17 | `os/📺️…/🌐️World3dHost/🧪️tests/🖼️last-picture/🟦️.test.tsx` | AUTHOR'S HALF ONLY | - | 17-50: 6, 17-51: 1 | renderer World3dHost | last picture / deferred World3d host: painted-probe not in the copy; live took part of it and renamed differently |
| 17 | `os/📺️…/🌐️World3dHost/🪟️window-view-store/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 17-50: 6, 17-51: 1 | renderer World3dHost | last picture / deferred World3d host: painted-probe not in the copy; live took part of it and renamed differently |
| 17 | `os/📺️…/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts` | JOINS CLEANLY | - | - | renderer archive-owner compare.test.ts | compare in budgeted turns; tears nothing |
| 17 | `os/📺️…/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🧪️tests/🟦️.ts` | AUTHOR'S HALF ONLY | - | 1 | renderer archive-owner | test expects memberCount in bytes.json; live bytes.json has another shape |
| 17 | `os/📺️…/🏛️ShellHost/🧱️built-node-stores/🟦️.ts` | JOINS CLEANLY | - | - | renderer ShellHost | panel stores keyed by session; signature change, callers not verified: not staged |
| 17 | `os/📺️…/🔌️PluginRuntime/📬️typed-result/🟦️.ts` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/📺️…/🔌️PluginRuntime/🔗️channel-adapter/archive-copy.test.ts` | AUTHOR'S HALF ONLY | - | 1 | renderer channel-adapter | needs adapter openFreshInstance |
| 17 | `os/📺️…/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts` | AUTHOR'S HALF ONLY | - | 2 | renderer PluginRuntime | Save output wire |
| 17 | `os/📺️…/🛠️ShellHelpers/🎚️measure-controls/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 17-47: 1 | renderer measure-controls | refused select drops its draft; the test reads a 🔣️.json that exists nowhere. 17-61 alone joins |
| 17 | `os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🧬️schema/🔣️.json` | JOINS CLEANLY | - | - | plugin materialization | wasm-opt schema gains bounded options; users not verified: not staged |
| 17 | `os/🔌️plugin/🏛️ownership/🧱️owner/🦀️.rs` | CONTRADICTS | - | 1 | semio-plugin ownership | see 11-17 |
| 17 | `os/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/🔌️plugin/📜️declaration/🪟️surface/👁️artifact-viewer-trait/🦀️.rs` | JOINS CLEANLY | pairs-viewer-refresh | - | semio-plugin surface fixture tests | viewer repaint request; the m17 layout viewer overrides these two |
| 17 | `os/🔌️plugin/📜️declaration/🪟️surface/📖️viewer-app/🦀️.rs` | JOINS CLEANLY | pairs-viewer-refresh | - | semio-plugin surface fixture tests | viewer repaint request; the m17 layout viewer overrides these two |
| 17 | `os/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts` | AUTHOR'S HALF ONLY | - | 17-69: 1 | plugin describe | descriptor emitter release pin and predecessor request; implementation stayed, not sized |
| 17 | `os/🔌️plugin/🖨️describe/🛠️emitter/🧪️tests/📏️request/🟦️.ts` | AUTHOR'S HALF ONLY | - | 17-69: 1 | plugin describe | descriptor emitter release pin and predecessor request; implementation stayed, not sized |
| 17 | `os/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs` | JOINS CLEANLY | pairs-viewer-refresh | 1, two additions | same | viewer fixture overrides next to live child-content overrides |
| 17 | `os/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | browser-bundle, store, renderer, semio-plugin | original-media Save; original-save-output.ts, generation-receipts.ts and more are not in the copy; large work |
| 17 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` | AUTHOR'S HALF ONLY | - | 2 | semio-plugin-retained-command-operation | needs MountedDownloadPrearm and owner identity_work; live has its own MountedIdentityWork |
| 17 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/📦️packages/🦀️rust/Cargo.toml` | AUTHOR'S HALF ONLY | - | 1, two additions | manifest | two test targets whose files live lacks |
| 20 | `s/🀄️wfc/🗿️artifacts/◻️2d/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | - | needs the split 2d crates (schema, transient, inferences, view, tool); large unsent work |
| 20 | `s/🀄️wfc/🗿️artifacts/🖼️bitmap/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | semio-s-artifact-wfc-bitmap-fill, bitmap editor | 16 bit candidate counts also need the stayed output window, board, inspection, editor and their tests; large. A stage with the fill files alone was built and withdrawn |
| 20 | `s/🀄️wfc/🗿️artifacts/🧊️3d/…/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs` | JOINS CLEANLY | pairs-wfc3d-fill | - | semio-s-artifact-wfc-3d-fill: unit 🦀️.rs; 3d editor | source revision admission |
| 20 | `s/🀄️wfc/🗿️artifacts/🧱️grid3d/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | grid3d fill and editor | cell_count becomes u128, new() returns Result, joined_payload goes: resize and pin diffs, editor tests and an examples crate stayed on m20; large |
| 20 | `s/📸️remodel/🗿️artifacts/📸️remodeling/…/✏️editor/🧵️reconstruction-session/🧪️tests/🔬️unit/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | trace, job, ui wgpu, renderer frame-job, fem, wfc job, remodel, equation | slow-device law: the worker authority never passes with_progress and two TS tests still read the old name; no copy holds those three changes |
| 20 | `s/🪺️nest/⚙️engine/🧊️spatial/📍️place/🦀️.rs` | OVERTAKEN | - | 1, live replaced it | nest unit tests | live solves the same place bug with fit_far; keep live |
| 20 | `s/🪺️nest/⚙️engine/🧊️spatial/🧪️tests/🔬️unit/🦀️.rs` | JOINS CLEANLY | - | - | nest unit tests | rounding law for the stayed fixture; tears nothing; worth running against live fit_far |
| 20 | `🌎️hub/Cargo.toml` | AUTHOR'S HALF ONLY | - | - | manifest only, build nothing | hub members: most listed crates are not on live (acoustic component is) |
| 20 | `fw/🔲️pixels/📷️png/✍️encode/🦀️.rs` | JOINS CLEANLY | pairs-paged-png | 1, two additions | semio-framework-pixels-png, semio-framework-pixels (paged_sources) | PagedRaster source next to live RasterImage source (both kept) |
| 20 | `fw/🖱️ui/🧱️elements/🌳️Tree/🎨️chrome/🟦️.tsx` | AUTHOR'S HALF ONLY | - | 1, both designs | ui Tree | described-row classes have no user in any copy; live also changed TreeValueText (shrink order) |
| 20 | `fw/🖱️ui/🧱️elements/🌳️Tree/🪢️views/🟦️.tsx` | AUTHOR'S HALF ONLY | - | - | ui Tree | same topic as 20-87 |
| 20 | `fw/🧵️job/👷️worker/🎟️authority/⏱️budget/🧪️tests/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | trace, job, ui wgpu, renderer frame-job, fem, wfc job, remodel, equation | slow-device law: the worker authority never passes with_progress and two TS tests still read the old name; no copy holds those three changes |
| 20 | `os/📺️…/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts` | JOINS CLEANLY | pairs-worker-opening (after -owner) | - | renderer: worker-opening.test.ts, release/cancel.test.ts, typecheck | worker opening held until commit or close |
| 20 | `os/📺️…/🔌️PluginRuntime/📬️typed-result/🟦️.ts` | JOINS CLEANLY | - | - | renderer typecheck | bare fault code; tears nothing |
| 20 | `os/📺️…/🛠️ShellHelpers/⏯️tool-run-panel/🟦️.ts` | JOINS CLEANLY | pairs-tool-run-activity | - | renderer: tool-run-panel component test, activity.test.tsx, typecheck | ToolRun activities; live component test still expects "0 units" while the live fixture says "Units: 0" |
| 20 | `os/📺️…/🛠️ShellHelpers/⏯️tool-run-panel/🧪️tests/🧩️component/🟦️.tsx` | JOINS CLEANLY | pairs-tool-run-activity | - | renderer: tool-run-panel component test, activity.test.tsx, typecheck | ToolRun activities; live component test still expects "0 units" while the live fixture says "Units: 0" |
| 20 | `os/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs` | AUTHOR'S HALF ONLY | - | - | - | needs ToolRunPortTransfer, kernel host-effect and reactor exchange changes; large unsent work |
| 20 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` | JOINS CLEANLY | pairs-retirement-laws | - | semio-plugin-retained-command-operation: retirement-owner-laws, lib | incarnation gate tests move to their own target |
| 20 | `os/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/📦️packages/🦀️rust/Cargo.toml` | JOINS CLEANLY | pairs-retirement-laws | 1, two additions | same | test target added next to live forwarded-identity-work |

Paths: `os/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`, `fw/` = `🧰️framework/🔨️modules/`, `s/` = `✏️s/🔌️plugins/`, `📺️…/` = `📺️renderer/🧑‍🎨engine/🧱️elements/`. Conflicts = hunks of `git merge-file --diff3` over live, base, set-aside.

## Rows without a text

- m11: 12 rows without text: 10 `Cargo.lock`, `s/🀄️wfc/🗿️artifacts/◻️2d/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs`, `s/🀄️wfc/🗿️artifacts/🔲️grid2d/…/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs`
- m17: 12 rows without text: 10 `Cargo.lock`, `os/📺️…/🏛️ShellHost/📂️picked-file-opening/🟦️.ts`, `🌎️hub/Cargo.toml`
- m20: 0 rows without text: 0 `Cargo.lock`

The `.rs` and `.ts` rows among them (two wfc fill tools of m11, `picked-file-opening` and `🌎️hub/Cargo.toml` of m17) are not judged.

Not judged because they are another worker's or outside the list: `local-site`, driver stages, `🦑️repo`, `🏃️process`, `🧑‍💻dev` (also `✏️s/🧑‍💻dev`), root `📜️script.ts`, the two generated `schema-document-index` JSON files, two ticket files.

## How far this holds

- Measured: hashes, join results and conflict counts, stage sums, reach, base hashes.
- Read: the diffs and the callers that decide a stage; the verdict AUTHOR'S HALF ONLY for large topics rests on names that live lacks, not on a full reading of every hunk (notably `full-operation` of m11).
- Inferred: what does not compile or is red on a machine, and that each stage cures it.
- Base = the journal version nearest to the set-aside text (for stayed files: the live hash recorded in the machine's copy).
- The copies of unsent files are of 30 December (m11 12:02, m17 06:58, m20 13:11); a file "in no copy" may still lie on its machine.
- Not run: every test, typecheck and compile.

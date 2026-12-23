# 📓️ `~/.rb/rm`: hub crate consistency (2026-12-23, no build run)

## Neural module

`rm` neural is a snapshot older than `HEAD` (fc3819f4) and live, not a half refactor: the check compiled every neural file and reported exactly two omissions. Both are fixed in `rm` (`🩹️rm-neural-evaluation.patch`, not yet recompiled):

- `⏱️evaluation/🦀️.rs`: `#[value(send_only)]` on `CallerFrame` (as in `HEAD` and live).
- `⏱️evaluation/🧩️function/🦀️.rs`: `let mut answers`.

Replacing the module by `HEAD`'s was not done: `HEAD` adds the reuse feature (`♻️reuse`, absent in `rm`) and rewrites the evaluator, none of it verifiable without a build against `rm`'s older crates.

Manifests in `rm` that name the evaluation engines:

- `Cargo.toml`
- `✏️s/🧑‍💻dev/🧩️composition`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`

## Crates of `semio-hub` equal to neither `HEAD` nor live

Method: path dependencies followed from `rm/🌎️hub/📦️packages/🦀️rust` through the manifests (1497 local crates, no broken path); per crate its `.rs` files (without tests) and manifest compared with `git` blobs of `HEAD` and with live. No `#[path]` or `include!` in them points at a file that live has and `rm` lacks. Differing from both is expected for a frozen copy with later offers; only a build proves consistency. `never built` = no artifact in the ticket target folder when this was written.

| Crate | folder | files equal to neither | never built |
| --- | --- | --- | --- |
| `semio-framework-surface-paint` | `🧰️framework/🔨️modules/🗺️surface/🎨️paint` | 20 | yes |
| `semio-hub` | `🌎️hub/🏗️bootstrap` | 10 | yes |
| `semio-framework-2d-text` | `🧰️framework/🔨️modules/◻️2d/📝️text` | 9 | yes |
| `semio-os-store-sync` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync` | 9 | yes |
| `semio-os-store-sync-native` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native` | 7 | yes |
| `semio-os-kernel-neural-engine-model` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧱️model` | 6 | yes |
| `semio-framework-pixels-png` | `🧰️framework/🔨️modules/🔲️pixels/📷️png` | 5 | yes |
| `semio-hub-inference-runtime` | `🌎️hub/💡️inference/🏃️runtime` | 5 | yes |
| `semio-framework-3d-brep-engine` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine` | 4 | yes |
| `semio-framework-3d-brep-sweep` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/➡️sweep` | 4 | yes |
| `semio-s-artifact-stdio-semio-drawing-export` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export` | 4 | yes |
| `semio-framework-3d-brep-tessellation` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation` | 3 | yes |
| `semio-os-store-sync-wasm` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🌐️wasm` | 3 | yes |
| `semio-s-artifact-stdio-semio-drawing-import` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import` | 3 | yes |
| `semio-s-artifact-vcs-vcs` | `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs` | 3 | yes |
| `semio-framework-3d-brep-curve` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve` | 2 | yes |
| `semio-framework-pixels` | `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust` | 2 | yes |
| `semio-os-kernel-neural-engine-budgeted` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation` | 2 | yes |
| `semio-plugin-host-wake` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake` | 2 | yes |
| `semio-s-artifact-gis-gismap` | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap` | 2 | yes |
| `semio-s-artifact-stdio-step` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step` | 2 | yes |
| `semio-framework-3d-brep-boolean` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean` | 1 | yes |
| `semio-framework-3d-brep-boolean-arrangement` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧭️arrangement` | 1 | yes |
| `semio-framework-3d-brep-construction` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations` | 1 | yes |
| `semio-framework-3d-brep-native-registry` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry` | 1 | yes |
| `semio-framework-3d-brep-representation` | `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation` | 1 | yes |
| `semio-framework-canvas` | `🧰️framework/🔨️modules/🖼️canvas` | 1 | yes |
| `semio-framework-canvas-assets` | `🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets` | 1 | yes |
| `semio-framework-canvas-icons` | `🧰️framework/🔨️modules/🖼️canvas/🪪️icon-codec` | 1 | yes |
| `semio-framework-compiler` | `🧰️framework/🔨️modules/📚️compiler/📦️packages/🦀️rust` | 1 | yes |
| `semio-hub-artifact-authority` | `🌎️hub/🗿️artifact-authority` | 1 | yes |
| `semio-hub-document-routes` | `🌎️hub/🏗️bootstrap/📨️document-routes` | 1 | yes |
| `semio-hub-gis` | `🌎️hub/🧩️compositions/🌍️gis` | 1 | yes |
| `semio-hub-inference-binding` | `🌎️hub/💡️inference/🔗️binding` | 1 | yes |
| `semio-hub-inference-committer` | `🌎️hub/💡️inference/🏃️runtime/🔐️committer` | 1 | yes |
| `semio-hub-trusted-catalog` | `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog` | 1 | yes |
| `semio-os-kernel-db` | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db` | 1 | yes |
| `semio-os-kernel-db-artifact-contract` | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract` | 1 | yes |
| `semio-os-kernel-db-artifact-engine` | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine` | 1 | yes |
| `semio-os-kernel-db-artifact-history` | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📜️history` | 1 | yes |
| `semio-os-kernel-neural-engine` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust` | 1 | yes |
| `semio-os-kernel-neural-engine-registry` | `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📔️registry` | 1 | yes |
| `semio-s-artifact-stdio-binary` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary` | 1 | yes |
| `semio-s-artifact-stdio-idml` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml` | 1 | yes |
| `semio-s-artifact-stdio-pdf` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf` | 1 | yes |
| `semio-s-artifact-stdio-semio-brep` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep` | 1 | yes |
| `semio-s-artifact-stdio-semio-drawing` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing` | 1 | yes |
| `semio-s-artifact-stdio-semio-flow` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow` | 1 | yes |
| `semio-s-artifact-stdio-semio-model` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model` | 1 | yes |
| `semio-s-fem-material` | `✏️s/🔌️plugins/🏗️fem/⚙️engine/🧱️material` | 1 | yes |
| `semio-s-fem-model` | `✏️s/🔨️modules/🏗️fem/⚙️engine/🏗️model` | 1 | yes |
| `semio-plugin-testing-laws` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing` | 5 | no |
| `semio-framework-replication-frames` | `🧰️framework/🔨️modules/📡️replication/📡️wire` | 4 | no |
| `semio-os-store-engine-core` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components` | 4 | no |
| `semio-os-store-engine-live` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🎞️live` | 4 | no |
| `semio-plugin-extension` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension` | 4 | no |
| `semio-os-store-operation-wire` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire` | 3 | no |
| `semio-plugin-decl-surface` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface` | 3 | no |
| `semio-ui-layout` | `🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout` | 3 | no |
| `semio-framework-manifest-app-surface` | `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface` | 2 | no |
| `semio-framework-replication-history` | `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition` | 2 | no |
| `semio-framework-replication-mutation` | `🧰️framework/🔨️modules/📡️replication/🎮️mutation` | 2 | no |
| `semio-os-dsl` | `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl` | 2 | no |
| `semio-os-store-engine` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine` | 2 | no |
| `semio-os-store-engine-bundle` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle` | 2 | no |
| `semio-plugin-abi` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🚪️io` | 2 | no |
| `semio-plugin-decl-app` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app` | 2 | no |
| `semio-plugin-decl-registry` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration` | 2 | no |
| `semio-plugin-decl-views` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view` | 2 | no |
| `semio-plugin-instance-app` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance` | 2 | no |
| `semio-plugin-instance-render` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render` | 2 | no |
| `semio-ui-contract-window-resource` | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource` | 2 | no |
| `semio-ui-scene-plane` | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane` | 2 | no |
| `semio-framework` | `🧰️framework/📦️packages/🦀️rust` | 1 | no |
| `semio-framework-kernel` | `🧰️framework/🔨️modules/🎠️kernel` | 1 | no |
| `semio-framework-kernel-history` | `🧰️framework/🔨️modules/🎠️kernel/📜️history` | 1 | no |
| `semio-framework-kernel-media-jobs` | `🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs` | 1 | no |
| `semio-framework-manifest-arg-schema` | `🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema` | 1 | no |
| `semio-framework-mesh-model` | `🧰️framework/🔨️modules/🏗️mesh-engine/📋️model` | 1 | no |
| `semio-framework-replication` | `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust` | 1 | no |
| `semio-framework-replication-edit` | `🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit` | 1 | no |
| `semio-framework-replication-history-index` | `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🗂️index` | 1 | no |
| `semio-framework-tool-run` | `🧰️framework/🔨️modules/⏯️tool-run/📦️packages/🦀️rust` | 1 | no |
| `semio-framework-value-native-decoding-loan` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement` | 1 | no |
| `semio-os-channel` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel` | 1 | no |
| `semio-os-command` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command` | 1 | no |
| `semio-os-history` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history` | 1 | no |
| `semio-os-history-schema` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧬️schema` | 1 | no |
| `semio-os-spr` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr` | 1 | no |
| `semio-os-store-backbone` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone` | 1 | no |
| `semio-os-store-canonical-json` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit` | 1 | no |
| `semio-os-store-command` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️command` | 1 | no |
| `semio-os-store-engine-branch` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🌿️branch` | 1 | no |
| `semio-os-store-engine-replay` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay` | 1 | no |
| `semio-os-store-one-item` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item` | 1 | no |
| `semio-os-store-one-item-operation-wire` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted` | 1 | no |
| `semio-os-store-one-item-publication` | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication` | 1 | no |
| `semio-os-vcs` | `🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs` | 1 | no |
| `semio-plugin-actor-host` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host` | 1 | no |
| `semio-plugin-decl-child-row` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay` | 1 | no |
| `semio-plugin-decl-emission` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📨️emission` | 1 | no |
| `semio-plugin-decl-media` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media` | 1 | no |
| `semio-plugin-document-media` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document` | 1 | no |
| `semio-plugin-instance-commands` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes` | 1 | no |
| `semio-plugin-instance-members` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members` | 1 | no |
| `semio-plugin-job` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job` | 1 | no |
| `semio-plugin-original-job-ownership` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership` | 1 | no |
| `semio-plugin-peer` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👥️peer` | 1 | no |
| `semio-plugin-reactor-tasks` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/⏲️tasks` | 1 | no |
| `semio-plugin-reactor-turn` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn` | 1 | no |
| `semio-plugin-runtime-exchange` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange` | 1 | no |
| `semio-plugin-tool-machine` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛠️tool-machine` | 1 | no |
| `semio-ui-scene` | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📦️packages/🦀️rust` | 1 | no |
| `semio-ui-styling` | `🧰️framework/🔨️modules/🖱️ui/🎨️styling` | 1 | no |

Total: 114, never built: 51.

## Choices per crate (hub check green, 2026-12-23)

`check -p semio-hub -p semio-hub-artifact-authority -p semio-hub-document-routes` passes in `~/.rb/rm` (lib and bin; test targets still open).

| Crate or file | Choice | Script |
| --- | --- | --- |
| `semio-hub-trusted-catalog` | source kept; framework ported: actor id re-export, `check_wait`, settle observer, `original_query`, child slots | `🐍️port-hub-framework.py` |
| `semio-hub-document-routes` | member query, original upload, original-query evidence and check-in from live; originals served from pages because the payload stream of the DB is mounted nowhere (live included); `semio-framework-value` added | `🐍️align-rm-hub-routes.py` |
| `semio-hub-pair-blob-routes` | GET serves pages; ledgers export `receive_http_blob_upload` | `🐍️align-rm-hub-routes.py` |
| `semio-hub-route-models` | `share_envelopes` exists nowhere (HEAD and live): envelopes are cloned; fixed in live and `rm` | — |
| test-only (`--tests`) | `paged-result` copied; guest document codec takes the reactor from `store::sync`; fixture descriptor gets the two receipt fields; MCP plugin runtime manifest from live; `read_child_heads` is `pub(crate)`; vcs xlsx `date_1904` | — |

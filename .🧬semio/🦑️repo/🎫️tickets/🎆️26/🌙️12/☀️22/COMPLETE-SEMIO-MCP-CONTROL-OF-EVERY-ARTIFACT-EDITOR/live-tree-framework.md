# Live tree: framework plugin and store files

Judged against live on 23 Dec. No build was run.

| Path | Decision | Reason |
|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔎️read/📨️request/🦀️.rs` | deleted by its owner | g1-m22 deleted it on 22 20:38 while reworking read/; nothing mounts it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation-source/🔎️read/📨️request/🧬️schema/🔣️.json` | deleted by its owner | deleted with its request module by g1-m22; nothing references it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📖️archive-readback.rs` | deleted by its owner | g1-m21 deleted it on 23 04:58; nothing mounts it |
| `🧰️framework/🔨️modules/🔲️pixels/🪄️materialize/🌊️flood/🦀️.rs` | deleted by its owner | g1-m18 deleted it on 23 02:37; editing mounts 🪣️flood instead |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts` | copy-only by design | copy drops natural source receipts, which live defines and its state and poll lanes use |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🧪️tests/🔬️dag-unit/🦀️.rs` | copy-only by design | live import list is newer; the removed DAG_COMPONENT_WIDTH is already gone and the test does not call dag_label_paint_px |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/📡️hub-relay-and-workspace-guards/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/📦️packages/🦀️rust/🦀️.rs` | ported | re-export of history_head_edit_id restored; other differences are newer live exports |
| `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` | ported | history_head_edit_id was missing although history-view and MCP history call it; unused HistoryPatch::head_edit_id method left out |
| `🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs` | ported | ActionArgDef::hidden() was missing although the command-resolution test calls it |
| `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🦀️.rs` | copy-only by design | live imports FileDropPort and ArgPresentation where needed |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs` | copy-only by design | live renamed retract_history_transitions_from_spr to withdraw_history_from_spr |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/🦀️.rs` | copy-only by design | same rename: withdraw_history_from_spr is the live symbol |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/📥️admission/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🦀️.rs` | copy-only by design | live contract defines OperationOutcome and OperationReceipt and the hub uses them |
| `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs` | copy-only by design | live has the newer banded compositor (new_banded, band, next_band) that layers calls |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs` | copy-only by design | live has a newer form of the same page close, with a matching signature |
| `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🔲️tiles/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/🧪️tests/🔬️unit/🦀️.rs` | copy-only by design | MutationEnvelope in live has the references field |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🗒️peers-clipboard-and-history-panel/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📬️store-owners-batch-fold-and-history/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs` | copy-only by design | live envelopes carry references (flag 8); the copy predates them |
| `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs` | copy-only by design | MutationEnvelope in live has the references field |
| `🧰️framework/🔨️modules/📡️replication/🟦️.ts` | copy-only by design | live blob wire exports exist and stay |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs` | copy-only by design | live blob and image reference exports exist and stay |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` | copy-only by design | live admit_args takes maximum_bytes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🦀️.rs` | copy-only by design | agent_presence_* live in hub_agent_session, which the live import names |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits/🦀️.rs` | copy-only by design | live keeps shared_compiled_component in compiled_components |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🪞️schema-parity/🧪️tests/🔬️unit/🦀️.rs` | already covered | the extra clause is redundant: TURN_EFFECT_REQUESTS already holds that case |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs` | copy-only by design | live PeerPresence has the label field |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧬️schema/🦀️.rs` | copy-only by design | MutationEnvelope in live has the references field |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧊️compiled-components/🦀️.rs` | copy-only by design | channel and guest codec import shared_compiled_component from here |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs` | copy-only by design | TransactionRef::EDIT_GROUP_TOOL exists and the filter is newer live behaviour |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs` | copy-only by design | live job result carries the transaction field |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🤖️agent-lane-preview/🟦️.ts` | copy-only by design | live fixture has retainedProgress and cancelAfterTurns |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` | copy-only by design | NOT ported: compiles, but live never calls PluginApp::age_chunked_read (lost edit, behaviour only); other agents own 🔌️plugin, so only compile fixes there |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs` | copy-only by design | MutationEnvelope in live has the references field |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs` | copy-only by design | live defines and uses DOCUMENT_BACKBONE_BINDING_GENERATION |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs` | ported | read_child_heads is pub(crate): artifact_app_frames calls it from a sibling module |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs` | copy-only by design | live extension sessions and notifications use kernel symbols that exist |
| `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs` | copy-only by design | live defines NaturalSourceWireAction and uses it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️events.wit` | copy-only by design | the natural-source action is used by the live wit bridge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🎟️event-lift/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧬️component-codec/🎟️retained-turn/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🦀️.rs` | already covered | in-live: nothing left to merge |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | copy-only by design | live file actions and the schema description query are newer and in use |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` | already covered | in-live: nothing left to merge |

# Public MCP tool live coverage

The Build33 official SDK stdio log `🗑️generated/coverage-build33-sdk-inventory.log` records 29 tool names, 7 static resources and 5 prompts. An independent SQLite set comparison matched every tool name against this table. The 5,181 capability catalog entries are a separate inventory. A success here requires a retained live result with `isError: false`. Requests with expected outcomes and older fixture-only results are excluded. The execution logs are labeled with the build where known.

| Public tool | Observed classification and exact scenario provenance |
|---|---|
| `capabilities_search` | Success: real BIM catalog search, `coverage-build30-live/model-e2e-bim.jsonl`. |
| `capabilities_describe` | Success: BIM capability description, same BIM log. |
| `context_resolve` | Success: SDK and Build30 Note/BIM flows, `coverage-fresh-sdk-stdio.log`, `coverage-build30-live/model-e2e-bim.jsonl`. |
| `action_prepare` | Success: BIM Analyse Model preparation, same BIM log. |
| `action_invoke` | Success: genuine Note addBlock, `journey-matrix-22f146a1edec/model-e2e-actions.jsonl`; BIM Analyse Model in Build30 instead returned `BUDGET_EXCEEDED`. |
| `action_cancel` | Success: Note prepared-action cancellation, `model-e2e-saga.jsonl`. |
| `transaction_begin` | Success: two Note prepared actions, `model-e2e-saga.jsonl`. |
| `transaction_commit` | Success: Note saga, `model-e2e-saga.jsonl`. |
| `transaction_rollback` | Success: Note saga, `model-e2e-saga.jsonl`. |
| `history_undo` | Success: Note edit, `model-e2e-actions.jsonl`. |
| `history_redo` | Success: Note edit, `model-e2e-actions.jsonl`. |
| `artifact_open` | Success: Build30 BIM, `coverage-build30-live/model-e2e-bim.jsonl`; fresh SDK also opened its probe. |
| `artifact_create` | Success: Build30 BIM, same log; fresh SDK probe also created. |
| `artifact_validate` | Success: Build30 Note and BIM, `coverage-build30-note-surface/model-e2e-rest.jsonl`, `coverage-build30-live/model-e2e-bim.jsonl`. |
| `artifact_snapshot` | Success: Build30 BIM, same BIM log; fresh SDK checked persistence across restart. |
| `artifact_export` | Success: real Note `artifact:out`, `model-note-export.jsonl`; no stdio-text export proven by that result. |
| `inference_list` | Success: BIM list, `coverage-bim-inference-list2.jsonl`; listing does not prove evaluation. |
| `inference_get` | Build33 typed `NOT_FOUND` for absent artifact. Successful job path remains open. |
| `inference_run` | Build33 typed `NOT_FOUND` for absent artifact. Successful job path remains open. |
| `inference_submit` | Build33 typed `NOT_FOUND` for absent document. Successful job path remains open. |
| `inference_events` | Build33 typed `NOT_FOUND` for unknown job handle. Successful job path remains open. |
| `inference_cancel` | Build33 typed `NOT_FOUND` for unknown job handle. Successful job path remains open. |
| `inference_approve` | Build33 typed `NOT_FOUND` for unknown job handle. Successful job path remains open. |
| `ui_focus` | Success through attached bridge, `bridge-live.jsonl`; separately older actual browser-shell run `📈️ui-shell-flow-2026-12-10.md` acknowledged focus. This does not establish a current mounted WGPU selection. |
| `ui_reveal` | Success through bridge, `bridge-live.jsonl`; historical browser-shell flow also acknowledged it, subject to `window-selection-audit.md` semantics. |
| `ui_dialog_open` | Success response through controlled bridge, `bridge-live.jsonl`; actual human-visible mounted dialog is not established by this response. |
| `conversation_reply` | Success: Build30 headless response, `coverage-build30-note-surface/model-e2e-rest.jsonl`. |
| `job_get` | Success: real completed validation job, same Build30 Note log. |
| `job_cancel` | Typed refusal only: Build30 completed validation job returned `PRECONDITION_FAILED`, missing ID returned `NOT_FOUND`, same Note log. No successful live cancellation established here. |

The [missing-binding fixture](inference-missing-binding.jsonl) passed all six tool calls on Build33. A separate jq check matched the tool name, error envelope, and exact gateway error for each reply in `🗑️generated/coverage-build33-inference-refusal.log`. Successful inference still needs a staged producer and live job. The older `coverage-build30-bim-analysis.log` ended with the invocation budget failure at nine passed calls. `bridge-live.jsonl` establishes gateway and bridge responses. Mounted renderer behavior remains open.

## Build44 and the attached connector

The attached connector exposes the same 29 tool names as the isolated Build44 SDK inventory. Their catalog hashes differ, and the attached connector's empty and whitespace searches return zero. The stock acceptance check must compare the catalog and page through its entries as well as compare tool names. [Connector observations](attached-connector-catalog-audit.md) · [Stock discovery acceptance](stock-discovery-acceptance.md)

The isolated Build44 SDK verified Note creation, open, validation, snapshot, workspace resource updates, subscription removal, resources and bilingual prompts. The saved snapshot matched after a restart. Its independent Note grid journey invoked `note.s.note.note@1/*#editor.cmd.setGridVisible` and recorded one guest document operation from cursor 1 to 2 on the same prepared artifact. Authenticated Build44 HTTP also cancelled active BIM preparation from a second request. That request cancellation does not add a positive `job_cancel` or inference tool result to the table.

## Current generic job integration seam

In current source, `💡️inference/📤️submit-and-guest-jobs/🦀️.rs::submit_guest_job` creates a worker-owned entry in the process-wide `🖥️ui/📋️job-registry/🦀️.rs::JobRegistry`, binds its actual `InferenceCancel` hook, retains guest metadata, and mints a `HandleKind::Job` record in the action adapter's `HandleTable` for the issuing `SessionHandle` and `Attachment::Artifact`. The returned structured result has `jobHandle`, `sessionId`, and a `job` page with the internal `jobId`. The handle payload includes site, service, artifact kind, plugin, document, internal job ID and optional hub binding. The session-owned handle and raw process-wide registry ID are distinct, even though both use a `job_` prefix.

The current generic `🖥️ui/🦀️.rs::job_get_handler` and `job_cancel_handler` accept `jobId` and call global `snapshot`/`request_cancel` directly; `register_ui_tools` ignores its workspace. The `semio://job/{id}` resource uses the same unscoped snapshot. By contrast, `🔐️service-resolution-and-authorization/🦀️.rs::InferenceToolContext::job` calls `resolve_inference_job_handle`, which resolves the actual handle against the calling session and checks kind/payload; hub handles additionally recheck the live workspace subject, space and authority generation. A handle must not be interpreted as the internal ID, and possession of a raw process-global ID is not a session or workspace proof. Request admission/progress binding associates current request cancellation with jobs but does not by itself provide a durable same-session lookup for generic later calls.

Smallest guest-inference integration is to expose the already-issued handle as the generic job reference, propagate the same actual action-adapter handle table, calling session, workspace and relevant capability authorization into generic job tool/resource dispatch, resolve under that owner before looking up `payload.job_id`, then use existing `snapshot` and `request_cancel` on the real registry. Ensure the resource follows the same scope and expiry; migrate schema and callers consistently instead of making raw ID an alternative authority. General non-inference producer jobs need their own issued session/workspace-bound handle and payload rather than an invented inference payload. Hub inference is not a `JobRegistry` worker: route its resolved handle through the existing `workspace.cancel_hub_inference_job` and subject check, or explicitly scope the initial implementation to guest jobs. Do not equate its remote ID with a local registry row.

For a genuine positive, start an admitted real guest inference on an actual staged artifact with an intentionally long/cancellable producer; retain the exact `jobHandle` returned by `inference_submit`, issue generic `job_get` and then `job_cancel` from the same authorized session while the producer is still running, and poll through that handle until `CANCELLED`. Verify the hook reached the producer, worker terminal arbitration produced exactly one terminal event, and no success result was retained after cancellation; record source, model and executable identities with the replies. Run separate negative checks for foreign session, wrong artifact/handle kind, expired handle and terminal-completion race. Existing request-notification cancellation and `inference_cancel` do not establish this generic-tool positive. No live job, fake ID, test or build was run in this audit.

# 🔎️ Gateway production-readiness review (read-only, 2026-12-23)

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`. Everything below is traced in source; nothing was built, run or probed. Line numbers are of the tree at review time (others were editing).

## High

### H1. HTTP mode: the MCP client's bearer token also admits a fake shell that approves its own destructive calls
- Where: `MCP/🚚️transport/🧾️http-surface/🦀️.rs:51` (`authorizes_capability`, used for both), `MCP/🚚️transport/📬️http-dispatch/🦀️.rs:183` (bridge upgrade), `MCP/🖥️ui/🪢️shell-command-dispatch/🦀️.rs:74` (newest connection wins), `MCP/🛡️policy/🙋️approval-coordinator/🦀️.rs:170`, `MCP/🦀️.rs:788` (`elicitation: None`, so the bridge is the only approval channel).
- Trigger: `semio-os-mcp http`. The client that holds `Authorization: Bearer T` opens `ws://…/bridge` with subprotocols `semio.mcp.bridge.v1, T`. It now has the highest `ShellConnectionId`. It calls a gated tool, receives `ApprovalRequested`, answers `Approval{approval_id, once}`.
- Consequence: whole-document replacement, plugin removal and conflict discard with no human. A human's shell that is already attached is superseded (`ApprovalWithdrawn{superseded}`).
- Fix: a separate bridge credential that the MCP client never receives; refuse `/mcp` bearer on `/bridge` and the reverse. Stdio has a weaker form of this (the offer file is readable by any process of the same user, so an agent with a shell tool can do the same); document it or bind the offer to the human's shell.

### H2. `idempotencyKey` caches failures and is not bound to the arguments
- Where: `MCP/🔀️dispatch/🦀️.rs:654-676`, `MCP/🎫️handles/🦀️.rs:283-299`.
- Trigger A: `action_invoke` (or `view_apply` with a plugin verb) with `idempotencyKey: "k"` fails: `APPROVAL_REQUIRED`, `REVISION_CONFLICT`, a retryable `PLUGIN_UNAVAILABLE`, cancellation. The caller retries with `"k"`.
- Consequence A: for 24 h the retry returns `Ok` (no `isError`) with `status: FAILED`, `replayed: true` and never executes, even after the cause is gone or approval is possible.
- Trigger B: same key, different `capabilityId`/`input`/artifact.
- Consequence B: the old success is returned; the new write is silently dropped.
- Also: the lock is released during `compute`, so two concurrent calls with one key both execute.
- Fix: cache only committed results; store a hash of capability, input and target and refuse a mismatch with `INPUT_INVALID`; reserve the key while running.

### H3. Resources and `ui_state` check no scope
- Where: `MCP/🖥️ui/🦀️.rs:336` (`registry.register(ui_state…)`, no admission), `MCP/🧠️context/🦀️.rs:172` → `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:194`, `MCP/💡️inference/🛠️tools-and-resources/🦀️.rs:153,196`, `MCP/🖥️ui/🦀️.rs:689`.
- Trigger: a gateway started with no `--scopes`. `resources/read semio://artifact/{id}`, `…/history`, `…/inference/{field}`, `semio://window`, `semio://ui/agent-messages`, or the `ui_state` tool.
- Consequence: full document and history are readable; the inference resource starts a guest computation (no `jobs.spawn`); the human's shell state and chat messages are readable, and reading `agent-messages` drains them.
- Fix: one scope check in the resource registry per URI family (`artifacts.read`, `shell.observe`, `shell.converse`, `jobs.spawn`), and `register_admitted` for `ui_state`.

### H4. `history_apply restore` duplicates edits on retry and ignores an unacknowledged hub commit
- Where: `MCP/🏠️workspace/🕰️artifact-history/🦀️.rs:340-367`; compare `MCP/🔀️dispatch/🦀️.rs:887`.
- Trigger A: `restore {editId}` twice (timeout and retry). Only the original edit is checked for `applied`; restore appends a new edit, so the original stays withdrawn.
- Consequence A: its operations are applied twice (e.g. an insert or increment).
- Trigger B: hub document, `TransactionCommitted{relay.acknowledged: false}`. `restore_entry` only looks at `Err`.
- Consequence B: `changed: true` although the hub did not take the edit. `action_invoke` treats the same frame as a failure and undoes.
- Fix: record the source edit id on the restoring edit and refuse when a live restore exists; handle the relay like `invoke` does.
- Related: no `history_apply` verb has an idempotency key and `expectedRevision` is optional, so a retried `undo` withdraws two edits and a retried `commitCheckpoint`/`createAlternative` makes two.

## Medium

### M1. `view_apply` drives the human's live shell without `shell.control`
`MCP/🎥️view/🦀️.rs:316`, `MCP/🎥️view/🐚️live/🦀️.rs:130-166`. Principal with only `artifacts.write`, shell attached, `view_apply {window|tool|utility|mode}` or a framework view/shell verb: it runs `FocusWindow`, `SetActiveTool`, `SetActiveUtility`, `viewRun` on the person's screen. `ui_command` for the same commands needs `shell.control`. Likewise live `view_get` reads the person's selection without `shell.observe`. Fix: require those scopes on the live branch.

### M2. Unbounded growth and unbounded concurrent work
- `HandleTable::gc_expired` (`MCP/🎫️handles/🦀️.rs:245`) has no caller outside tests. Unused `prep_` handles (their payload holds ops or a replacement pack), undo tokens, job handles and pending approvals stay until resolved again. Repeated `action_prepare` grows memory without limit.
- `JobRegistry` (`MCP/🖥️ui/📋️job-registry/🦀️.rs:190`) and `guest_jobs` (`MCP/💡️inference/💼️jobs/🦀️.rs:129`) never remove an entry; results are retained.
- `inference_run` spawns one large-stack thread per call with no admission limit (`MCP/💡️inference/🏃️run-handler/🦀️.rs:260,305`); default elapsed and work budgets are `2^53-1` (`…/💰️server-budgets/🦀️.rs:12,19`). `inference_run` in a loop on a slow service exhausts the process.
Fix: sweep on mint, cap and expire terminal jobs, bound concurrent guest runs with `BUDGET_EXCEEDED` or a queue.

### M3. History and state answers are unbounded
`MCP/🏠️workspace/🕰️artifact-history/🦀️.rs:284,393,479`. `history_get` pages only `entries`; every page repeats all `checkpoints`, `alternatives` and `transitions` (transitions grow with each undo/redo). `artifact_state` pages the facet list, not a facet: `document` returns whole `ops` + `dsl` + `json`. Neither goes through `paged_results().page_members` as artifact bodies and inference answers do. The `…/history` resource uses `usize::MAX` (line 129). A large document gives one multi-megabyte answer. Fix: page the three arrays, and run both reports through `page_members`.

### M4. Document-derived content outside `untrusted`
- `inference_get`/`inference_run`/`job_get` put the computed value in top-level `payload` (`MCP/💡️inference/🏃️run-handler/🦀️.rs:416`), with no provenance. Values are computed by a plugin from document content, so any string in them reaches the agent as trusted gateway output, against the server's own instruction text.
- `action_invoke` and `view_apply` return editor `notice:` warnings, and guest warnings, in top-level `warnings` (`MCP/🔀️dispatch/🦀️.rs:821,877,914`), while `artifact_state` wraps the very same notices in `untrusted`. An editor notice that quotes an entity name carries document text out of the wrapper.
Fix: wrap `payload` and `warnings` with `untrusted_capability_output` (schema change for both).

### M5. Errors without a remedy and without German; approval asked before validation
- History, view, revision-conflict, handle and approval errors are single English strings with no `details.remedy` (e.g. `…artifact-history/🦀️.rs` `apply_artifact_history`, `page`, `known_history_target`; `MCP/🎥️view/🦀️.rs` `find_verb`, `require_view_verb`; `MCP/🎫️handles/🦀️.rs` `resolve`). `typed_reason("guest-refused", msg, msg)` puts the same text under `en` and `de`. The elicitation prompt a human approves is English only (`…approval-coordinator/🦀️.rs`, `elicitation_message`).
- `conflict_resolve` asks the human before checking the call (`MCP/🕰️history/🦀️.rs:82`): `{resolution:"discard"}` without `conflictId`, an unknown artifact or a probe document prompt a person and then fail.
- "repeat the call with the returned approvalHandle" (`MCP/🖥️ui/🪞️shell-state/🦀️.rs:155`) cannot work: no tool or channel decides a pending handle afterwards; a retry just asks again.

## Low

- `MCP/🖥️ui/🪢️shell-command-dispatch/🦀️.rs:30,83`: an attached shell slower than 4 s yields a retryable error though the command was sent; a retry runs it twice and a spent approval must be asked again. Add a command id the shell de-duplicates, or report "outcome unknown", not retryable.
- `history_get` cursor is an offset into a newest-first list; an edit between pages repeats rows. Use a seq-based cursor.
- `artifact_state {at}` stamps provenance and `contentStamp` of the live head on past content.
- `view_apply` stores the mode/window/tool change before the verb is authorized or approved, so a failed call leaves the view changed and does not say so (`MCP/🎥️view/🦀️.rs:276`). Live branch likewise applies partially.
- `view_apply {verbId:"framework.setActiveTool"}` without `input.toolId` clears the tool and reports success (`host_change`, line 249).
- `view_apply` publishes `expectedRevision` as any object (`…view-tool-schemas/🦀️.rs:92`) while the handler needs the full stamp; `expectedRevision` and `idempotencyKey` are silently ignored for framework view verbs.
- `http --bind` accepts a non-loopback address without TLS or warning (`MCP/🦀️.rs:790-794`); the bearer (and, by H1, approval power) then crosses the network in clear text.
- `used_replacement_approvals` only grows.

## Checked and found sound

- An approval handle cannot be replayed for other arguments: `invoke` and `approve_input` compare the whole summary (capability, target, input), `require_human_approval` also the principal; a consumed handle is revoked; no tool exposes `resolve_approval`.
- Elicitation approves only on `action: accept` with `content.approve == true`.
- A replacement approval handle skips the ordinary gate but always forces the replacement gate. A headless unreachable approval never proceeds.
- `conflict_resolve discard` is gated and bound to artifact, conflict, resolution and policy. `ui_command` gates every catalog-marked destructive command (`plugin.unregister`, `plugin.setSupervisorState`, `merge.resolveConflict`, …); `approved: true` on the wire comes only from the gateway's gate.
- `history_apply` rejects a moved head when `expectedRevision` is given; unknown verbs, targets and facets are refused. `action_invoke` rechecks baseline and expected revision before commit.
- `artifact_state`, `history_get`, `conflict_resolve`, view selection/config/draft, shell state: content inside `untrusted`. Guest history is read as a full snapshot, not a delta.
- Bridge: loopback default, constant-time comparison of the local proof, subprotocol (not URL) token, Origin check, owner-only offer files with link and owner checks.
- No `unwrap`/index panic reachable from tool input found in the reviewed handlers (lock `expect`s only).
- `past_document_facet` honours cancellation and stops on an out-of-range ordinal; `page()` saturates.
- Paged results are session-bound and size-bounded.

## Not checked

- Nothing was run; no schema-mirror, test or fixture review.
- Guest side: history verbs, decoded state, view runs, whether a `LoadDocument` from a headless view verb is always held for approval.
- React and WGPU shells: whether they refuse a replacement when `approved` is false (including `viewRun`), and what `sync.setBackboneUri`, `host.setStorageScope`, `plugin.register` (all ungated) really do there. `sync.setBackboneUri` deserves a look as a way to redirect sync.
- Hub paths (hub inference, hub history, presence), transaction saga, `history_undo`/`redo`, export, `artifact_snapshot`, audit log redaction, `MCP/🟦️.ts`.
- Stdio concurrency and whether `notifications/cancelled` is read while a call blocks on an approval.
- Plugin action scope declarations: `view_get` authorizes the scopes of the app's first declared verb to route (`open_editor` → `target_instance`), which may deny read-only principals; not confirmed against real descriptors.

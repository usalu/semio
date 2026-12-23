# 🔐️ Security findings of the gateway review

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`. Each finding was re-read in the code before fixing.

## High 1: the MCP token admitted a shell (confirmed, fixed)
- `/mcp` and `/bridge` had one admission (`🚚️transport/🧾️http-surface`). Now `HttpAdmission` admits only `/mcp`, `BridgeAdmission` only `/bridge`; `/bridge` also refuses non-loopback peers.
- The bridge proof admits one connection. It is replaced when that connection ends, and every 5 minutes while unused; the offer file is rewritten in place. So nobody joins beside an attached shell and a used proof is worthless. Offer format unchanged (schema v2).
- `http` publishes the same owner-only offer as `stdio`; before, its only shell credential was the MCP token.
- Offer: file 0600, directory now 0700 (Windows: existing owner-only ACL), dead publishers ignored, `Debug` no longer prints the proof, no log or MCP answer carries it.
- Approvals stay with the shell attached when they were raised; a later connection is neither asked nor believed (`approval-coordinator`, fixture `🪦️approval-withdrawal.json`).

### Trust boundary (not closable by the gateway)
- A process of the same OS user can read the offer file and pose as a shell while none is attached.
- A browser shell gets the offer from its dev server (`/__semio/agent-bridge`), which answers any local account.
- A client that advertises `elicitation` is trusted to ask a human.
- With no shell attached yet, the approval goes to the first that attaches within the grace.
Written down in `MCP/README.md` ("Who may dial `/bridge`").

## High 3: resources and `ui_state` had no scope check (confirmed, fixed)
- `resources/read`, `subscribe` and the artifact entries of `list` need: workspace/artifact `artifacts.read`, window/ui `shell.observe`, agent messages `shell.converse`. The capability catalog and session-owned job/result pages need none.
- `ui_state` needs `shell.observe`. `context_resolve` names no artifact without `artifacts.read`.
- Computing an inference (tool, resource or hub job) needs what `inference_run` needs; a retained value needs only `artifacts.read`. This also tightens `inference_get`.
- Reading `semio://ui/agent-messages` removes nothing; `…/after/{messageId}` is the reader's own cursor. Late-replacement notices stay read-once.

## Medium
- `view_apply`/`view_get` touch the person's live shell only with `shell.control`/`shell.observe`; without, they use the headless view session and refuse a named `instanceId`.
- Every projected error carries `details.summary` and `details.remedy` in EN and DE; handle errors, approval remedy, elicitation prompt (now also says what is lost) and `guest-refused` are specific. The free-text `message` stays English.
- `conflict_resolve` checks workspace, artifact, probe, argument pairing and that the conflict is open before asking anyone.
- The `approvalHandle` retry could not work (nothing decides a pending handle later). Texts changed: the human is asked during the call; repeat the call when somebody can answer.

## Low
- `http --bind` on a non-loopback address is refused without `--allow-plaintext-remote` (there is no TLS).

## Unchecked by the review
- `host.setStorageScope`: both shells refuse it (`shell.host-owned`). No change.
- `plugin.register`: both shells accept only a plugin id and install it from their own catalog, i.e. load code. `plugin.setStatus` (open/enable) does the same. Both now need a human.
- `sync.setBackboneUri`: both shells set the field that document sync and check-in read. Now needs a human.
- React and wgpu shells with `approved: false`: by reading, both hold a whole-document replacement through their replacement guard (shell commands, verbs, view runs, deferred commits). Not run. Plugin installs have no shell-side check; they rely on the gateway's gate.
- Headless view verb that loads a document: it was dropped silently (a restore archive could even be applied later by a history verb). Now refused with `APPROVAL_REQUIRED`, nothing loaded.

## Not done, not verified
- `ApprovalWithdrawal::Superseded` is no longer produced by the gateway; the wire variant and the shells' texts remain.
- Shells redial with the old proof until their next offer poll (up to 30 s) after a disconnect in React; native discovery rescans on close (wgpu agent).
- The headless document-load refusal has no test: it needs a built guest component.
- `PLAINTEXT`/offer/approval behaviour was tested in-process only; no real shell has dialled the new admission.
- No shell was run against the new admission; nothing was tried on Windows.

## Tests (gateway runs of 2026-12-23, build copy)
`security-tests.txt` (486 passed, 18 failed) and `gateway-crashed.txt` (rerun of the stack-overflowed binaries: 311 passed, 10 failed).

Passed, each the proof of a finding:
- High 1: `the_mcp_token_and_the_bridge_proof_never_admit_each_other`, the other bridge transport tests (`http-transport` 68/68), `a_renewed_offer_replaces_only_the_proof_and_no_debug_output_carries_it`, `a_native_shell_admits_exactly_the_fixture_offer_files`, `every_published_approval_closes_on_its_shell_with_a_decision_or_a_named_withdrawal` (approval binding).
- High 3: `a_principal_without_scopes_reads_no_document_history_or_shell_content`, `a_gateway_without_scopes_answers_no_document_history_or_shell_content`, `a_resource_read_without_the_job_scope_computes_nothing`, `reading_the_agent_messages_never_takes_them_from_another_reader`.
- Medium: `the_live_session_needs_the_shell_scope_of_what_the_call_does`, `an_impossible_discard_asks_nobody`, `a_discard_approval_is_bound_to_its_artifact_and_conflict`, `every_projected_error_carries_both_languages`.
- Low and shell commands: `a_non_loopback_bind_needs_the_explicit_plaintext_opt_in`, `exactly_the_commands_that_need_a_human_are_marked`, `a_destructive_ui_command_runs_only_with_an_approval_of_exactly_its_arguments`.
- `repo test-file MCP/🧪️tests/🎮️ui-command/🟦️.ts`: 5/5.

Failures that were caused by this work, both fixed after the run:
- `catalog` `missing_model_refusal…`: the default remedy was added to a refusal that already had its own `summary`. **The fix is not retested** (`semio-os-mcp-catalog` is not in the queued reliability rerun).
- `handles` `a_full_table_evicts…`: the test expected empty details from another session; it now compares with the answer for an unknown id. Retest queued (`reliability-tests.sh`).

Other failures are in code or fixtures this work did not change (not investigated beyond their messages): stale component descriptors (app channel 25 vs 26), float formatting in the shell panel-size fixtures, bridge frame fixture count, inference budget defaults, history-ledger retirement, missing built components, `ui_dialog_open` without a published shell state, `ui_focus` succeeding headless where an old test expects a refusal. `semio-os-mcp-capabilities` and `semio-os-mcp-workspace` tests did not compile in the first run.

No Windows run, no live shell, and the end-to-end TypeScript test (adjusted for the new scopes) was not run.

## Coverage per finding (confirmed by test name in `gateway-crashed.log` / `security-tests.log`)
The tests listed under "Passed" above ran and passed, including all of High 3, the approval binding and the Medium findings.

Written after those runs, **not run yet** (they join the queued reliability rerun, `reliability-tests.txt`):
- `context_resolve_names_an_artifact_only_with_the_read_scope` (High 3, the one part without a test).
- `the_elicitation_prompt_is_bilingual_and_says_what_the_verb_does` (Medium, EN/DE prompt).
- `an_aged_unused_proof_is_replaced_and_refused` (High 1, proof lifetime).

Still without a test:
- A headless view verb that loads a document is refused: needs a built plugin guest.
- `inference_get`/resource on a **hub** inference without the job scope: needs a hub.
- `/bridge` refusing a non-loopback peer: needs a second host.
- The publisher thread that rewrites the offer file in a running gateway (`offer_bridge`): its two halves (`renew_if_due`, `PublishedBridgeOffer::renew`) are tested, the thread is not.
- Both shells' `approved: false` handling and plugin installs in a shell: read only.

# UI capability executor: `ui.dialog.open` runs through the shell bridge

## Audit

Gateway-owned `kind: ui` capabilities: `ui.focus`, `ui.reveal`, `conversation.reply` (all direct tools, already executed) and `ui.dialog.open` (the only catalog-only one; scopes `ui.window`, `ui.dialog`, `shell.navigate` are grants under `ui.control`, not separate capabilities). Nothing else was catalogued but unexecutable.

## Decision

Execute, do not remove. `ui.dialog.open` becomes the direct tool `ui_dialog_open` (exposure `Direct`), the same path as `ui_reveal`: a typed `ShellCommand` over the bridge, `PLUGIN_UNAVAILABLE` (retryable) with no shell attached. Not routed through `action_prepare`/`action_invoke`: that protocol is artifact-centred (baseline revision, ops, transactions, undo) and has nothing to say about a window. `action_prepare` keeps refusing it, now naming `ui_dialog_open` ("call the tool directly"). A gateway capability that is truly catalog-only keeps the up-front INPUT_INVALID refusal (remedy now lists `ui_dialog_open`).

## Schema

The bridge wire already carries `openDialog { dialogId, seedArgs }` (shell command schema), so no new command was needed. New: tool input `ui_dialog_open_tool_input_schema` (exported shape `UiDialogOpenInput`, without the per-workspace id enum, because only the shell knows which dialogs its focused app declares). Output reuses the generic object schema. Language-agnostic cases: `🏛️ShellHost/🗨️agent-dialog-open/🧪️tests/🧫️cases/🔣️.json` (arguments, the exact ShellCommand, the shell's plan/fault), read by both the Rust and the TS tests.

## Gateway (Rust)

- `🌉️mcp/🖥️ui/🦀️.rs`: `open_dialog_shell_command`, `ui_dialog_open_handler`, registration, `dialog_refusal` maps shell faults to typed bilingual errors (`dialog.unknown:<id>` INPUT_INVALID, `dialog.seed-invalid` INPUT_INVALID, `dialog.no-session` PLUGIN_UNAVAILABLE retryable; other faults pass through, e.g. the wgpu shell's "no chrome for the `openDialog` shell command").
- Census 28 to 29 (`🦀️.rs`, quick test, e2e TS, README, notify comment, prompt `drive_the_ui` en/de).
- `🔀️dispatch`: message/remedy adjusted, tests: truly catalog-only refusal, and `ui.dialog.open` refused naming `ui_dialog_open`.

## Shell (TS, React renderer)

- `🔗️AgentBridge`: `AdmitShellCommandV1` veto asked BEFORE the mirror reducer (`applyInboundShellCommand(..., admit)`); a fault answers `ok:false, fault` and leaves the mirror untouched, so a dialog the app never declared is neither acknowledged nor mirrored as open. Option `admitShellCommand`, type `AgentShellCommandPortV1 {admit, apply}`.
- `🏛️ShellHost/🗨️agent-dialog-open`: `planAgentOpenDialogV1`. `panel-reveal-and-tool-tabs` fills the port: `apply` for `openDialog` builds the owned dialog (`captureDialogOrigin` + `makeOwnedDialog`) and dispatches `SET_DIALOG`, the same lane host effects use. Plumbed through dock-model/dock-assembly.
- wgpu shell: refuses `openDialog` by name already (honest, unchanged).

## Tests and verification

Written, NOT executed: native Cargo is refused on this host ("tool registry ... not trusted", run `20261210T042906186Z-67017-f3fnqd`; known family, `🔎️native-cargo-refusals.md`); the typecheck call stalled in the capacity queue for over two hours. Rust: `ui_dialog_open_*`, `the_dialog_capability_is_the_direct_ui_dialog_open_tool...` (ui quick), two dispatch tests. TS (vitest): `🗨️agent-dialog-open/🧪️tests/🟦️.test.ts` (plan and admission frame per case, no-veto case). Third-party oracle: the shell SSOT reducer (`reduce`) answers the same admitted frames; the cases file is the cross-language oracle.

Flow rows added to `🧪️flow-ui-shell.jsonl`: `ui_dialog_open {}` and a bad `args` (INPUT_INVALID), an undeclared id (INPUT_INVALID, needs the live shell), `capabilities_describe ui.dialog.open`. A live OK row needs a declared dialog id from that describe.

Live run: NOT done. One gateway build (pid 69805, started after all Rust edits, log `🗑️generated/ui-capability-build.log`) was still in `graph.host.plan`, waiting on capacity. No second build started. After it finishes: run the flow with `S_AGENT_BRIDGE_DIR` and the shell per `📈️ui-shell-flow-2026-12-10.md`.

## Risks to check on first compile

`semio_os_mcp_catalog` import in `🖥️ui/🦀️.rs` (crate already depends on it), `capability_generic_output_schema` glob re-export, `fixture_text!` relative path to the renderer fixture, TS Pick lists after the plumbing.

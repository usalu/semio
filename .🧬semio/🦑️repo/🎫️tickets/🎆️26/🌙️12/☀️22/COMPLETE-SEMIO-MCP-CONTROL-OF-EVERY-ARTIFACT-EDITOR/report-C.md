# Owner C: `ui_state` / `ui_command`

## State

Code written on all three surfaces. **Nothing of this work is verified: no compile, type check or test has a result.** My own builds were cancelled while still waiting. Shared round 1 failed only on memory refusals in dependency crates; round 2 (started 04:26) has no errors in its log so far and had not reached these crates. No shell (React, WGPU, headless gateway) was run. The live scripts were only syntax-checked.

## Changed

`OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `MCP` = `OS/🌉️mcp`, `EL` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements`.

- Shell schema (`OS/🖥️shell/`, TS twin `🧰️framework/🔨️modules/🐚️shell/🟦️.ts`): 8 anchors, stack layout node, `uiLocale`/`uiThemeId`/`uiAppearance` with `ui.locale.set`/`ui.theme.set`/`ui.appearance.set`, merge policy aligned to the kernel (`LaissezFaire|Normal|Vigilant`), fixtures. The test now asserts 59 capabilities / 73 fixtures (at HEAD the asserted 65/77 did not match its 56 commands / 68 fixtures).
- Gateway: `MCP/🖥️ui/🪞️shell-state/🦀️.rs`, `MCP/🖥️ui/🦀️.rs`, capability declarations, tool shapes, schema catalog and exports, tool name list, gateway `Cargo.toml`, `drive_the_ui` prompt, package re-exports.
- Gateway tests: fixture `MCP/🖥️ui/🧪️tests/🧫️fixtures/🎮️ui-command/🔣️.json`, Rust cases in `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs`, TS replay with Ajv and the TS reducer `MCP/🧪️tests/🎮️ui-command/🟦️.ts`, end-to-end tool list, input-gate fixture.
- React: `EL/🏛️ShellHost/🪞️agent-shell-state/` (executor, projection, port, tests), AgentBridge (port instead of mirror state; state published before the command result).
- WGPU: `EL/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs` (executor and projection), typed inbound command in AgentBridge, `open_display_window_as`, dock pump reduced to pumping, Cargo dependencies of `shell-frame-pumps` and `agent-elements`. At HEAD both `pump_agent_bridge` call sites passed four arguments to a three-parameter method; fixed.

## Human approval for destructive commands

The mark is `ShellCapability.destructive` (schema first: `OS/🖥️shell/🧬️schema/`); `ui_command` derives its gate from it and `ui_state` with `includeCommands` shows it. A marked command goes through the same path as `action_invoke` (`ActionAdapter::approve_input` shares the gate, coordinator and audit): `APPROVAL_REQUIRED` with an `approvalHandle`, headless and attached. The handle counts for exactly that command and those arguments, once.

| Marked | What is lost |
| --- | --- |
| `plugin.unregister` | uninstalls the plugin with its status and supervisor record |
| `plugin.setSupervisorState` | an unhealthy state quarantines, which uninstalls the plugin (the whole command is gated) |
| `ui.example.setActive` | loads the example as a document reset, replacing the content |
| `inference.clearDocumentPort` | cancels a running inference service operation |
| `merge.resolveConflict` | applies or discards the conflicting change for good |

Not marked, judged reversible from the previous `ui_state`: `merge.setPolicy`, `ui.dock.reset` (both as instructed), dock overrides, extra windows, label overrides, driver and theme drafts, staged arguments. `ui.dialog.close` is also unmarked although it drops text a person typed into an open dialog and has not submitted: change the mark if that counts as loss. `merge.setConflicts` is unmarked because no shell accepts it.

For owner B / the coordinator: an app verb `setActiveExample` reached through `view_apply` or `action_invoke` causes the same document reset and is gated only if the app's own capability is marked destructive. I did not check or change that.

Fixture: `MCP/🖥️ui/🧪️tests/🧫️fixtures/⛩️ui-command-approval/🔣️.json` (refused without approval, refused for other arguments, runs with it, refused again), run by the gateway quick test and the TypeScript reducer. New test-only dependency `semio-os-mcp-routing` in the gateway tools `Cargo.toml`. Policy change: new `PolicyEngine::approval_summary`. Route signatures used by owner B are unchanged; `register_ui_tools` gained `actions` and `session`.

## WGPU and completeness

- The WGPU shell now executes and publishes panel path memory, open-with focus role, extra windows with params, plugin status and supervisor, per-document sync and inference, storage scope, auto-started introduction keys and conflict document ids. `shell.unsupported` is no longer used.
- New command `merge.resolveConflict`; capability titles and descriptions are `{en, de}`; all `ui_command` errors are typed with EN/DE remedies.
- Shared executor fixture `OS/🖥️shell/🧪️tests/🧫️executor-cases/🔣️.json`, run by the React tests and by `EL/🐚️Shell/🧪️tests/🪞️wgpu-agent-shell/🦀️.rs` (mounted in `shell-tests-docs-3`).
- The committed `🤖️generated/🟦️.ts` was regenerated with a re-implementation of the renderer; typegen must confirm it.
- Capability and fixture counts in the shell tests are now 60 and 75.

## Kept refusals (`shell.host-owned`): nobody can set these from the UI

Document sync status, inference port assignment, conflict roster replacement (resolving works through `merge.resolveConflict`), storage scope, clearing the session to null, plugin status `errored`, supervisor restart count and last signal, registering a plugin with a module URL or label. All are readable in `ui_state`. A non-extension plugin set to `collapsed` answers `shell.unknown-target`.

## Limits

- React acknowledges `merge.resolveConflict` before the new conflict list arrives.
- The React projection is lossy: plugin `moduleUrl` empty, conflict `documentId` empty, supervisor `restartCount` 0, storage scope always `localStorage`. React extra windows keep only the `title` param.

## Live check (not run)

`ui-live-react.mjs` (needs `SEMIO_SHELL_URL`, `SEMIO_LIVE_FOLDER`) and `ui-live-wgpu.mjs` (needs `SEMIO_WGPU_MCP_URL`, `SEMIO_WGPU_MCP_TOKEN`), cases in `ui-live-common.mjs`: all 60 capabilities, read back, pass or exact error. Destructive ones are left out unless `SEMIO_APPROVE_DESTRUCTIVE` is set, and then a person approves each in the shell.

## Commands to run (all NOT RUN), in order

1. `repo run @semio-tech/framework-os-shell-rs:typegen` (the committed `🤖️generated/🟦️.ts` is stale until then)
2. `repo run @semio-tech/framework-os-mcp-rs:schema-mirror` (`MCP/🧬️schema/🔣️.json` and `🟦️.ts` lack the new shapes until then)
3. `repo run @semio-tech/framework-os-shell-rs:schema-check`
4. `repo cargo --store=shared --configuration=prototype -- test -p semio-os-shell`
5. `repo cargo --store=shared --configuration=prototype -- test -p semio-os-mcp-schema -p semio-os-mcp-capabilities -p semio-os-mcp-tools-gateway -p semio-os-mcp`
6. `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-shell-tests-windows-1`
7. `repo cargo --store=shared --configuration=prototype -- check --target wasm32-unknown-unknown -p semio-renderer-wgpu-shell-frame-pumps`
8. `repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-agent-elements`
9. `repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-shell-tests-docs-3 agent_commands`
10. `repo run @semio-tech/framework-os-shell:test`
11. `repo run @semio-tech/framework-renderer-react:typecheck`
12. `SEMIO_INCLUDE_AGENT_BRIDGE=1 repo run @semio-tech/framework-renderer-react:test`
13. `repo run @semio-tech/framework-os-mcp:test`

Rust crates gained dependencies, so `Cargo.lock` needs updating by the first build. Still open after these pass: the live check on both shells.

## TypeScript verification for owners A, B, C, E (interim)

Run with `repo test-file`, one invocation at a time, no cargo build. Paths are under `🧰️framework/🛍️products/💻️os/`; `EL` = `🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `MCP` = `🔨️modules/🌉️mcp`.

| Test | Result | Fix |
|---|---|---|
| `🧪️tests/🧾️app-channel-codec/🟦️.ts` | 96/96 (was 5 failing) | Fixture `documentArchive` and the wire test now author `Uint8Array`, the documented decoded form. Failure existed at HEAD. |
| `EL/🏛️ShellHost/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts` | 36/36 (was: load error, then 2 failing) | SDK entry `🤖️mcp/🐚️channel` re-exports `LIVE_REPLACEMENT_WARNING_V1`; `transactionCommit` drops a plan that fails validation again (it was retained); media-export wire schema `channelVersion` 25 → 26. |
| `EL/🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🟦️.test.ts` | 4/4 | none |
| `…/🚧️agent-replacement-guard/🧪️tests/🎯️end-to-end.test.ts` (new) | 5/5 (was 1 failing) | Found a real bug: two shells of one page both numbered inputs from 1, so an agent run in one held a person's load in the other. Each shell now claims its own sequence base; a later non-agent cause clears the operation entry. The test emulates the one line of `useShellActions.onAction` that records the cause. |
| `EL/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts` | 70/70 (was: load error, then 2 failing) | Fixture path; `setWindowTitle`/`setWindowIcon` refuse an empty window id; both shared reducers (TS and Rust `🖥️shell/🦀️.rs`) now set step 0 on `autoStartIntroduction` as both shells do; fixture updated. |
| `…/🪞️agent-shell-state/🧪️tests/🎯️chrome.test.ts` | 2/2 | none |
| `EL/🔗️AgentBridge/🧪️tests/🚏️artifact-routes/🟦️.ts` | 26/26 | none |
| `🔨️modules/🔌️plugin/🧪️tests/🤖️agent-lane-preview/🟦️.ts` (temporary wrapper, removed) | pass (was failing) | A replacement beside a view change was answered `viewOnly`; fixed in the oracle and in Rust `👷️job/🦀️.rs`. |
| `MCP/💡️inference/💰️server-budgets` | 2/2 | none |
| `MCP/💡️inference/🧪️tests/🔬️inference-jobs` | 1/1 | none |
| `MCP/🧬️schema/🧪️tests/💡️inference-request/🟦️.ts` | 1/1 (was failing) | Fixture row count 6 → 9 in its schema; removed `artifactKind`, which the closed input schema never admitted, from 4 fixture rows. |
| `MCP/💡️inference/🧪️tests/retained-reader.test.ts` | FAILS, left to E | It expects `bind_artifact_document_cancellably(` in `💡️inference/🛠️tools-and-resources/🦀️.rs`, which E changed at 05:12 and which no longer calls it. |
| `MCP/🧬️schema/🧪️tests/🕰️history-tools/🟦️.ts` | needs schema mirror | `$defs` for the history and state tools are not in `🔣️.json` yet. |
| `MCP/🧪️tests/🎮️ui-command/🟦️.ts` | 2/4; 2 need schema mirror | `$defs.UiCommandInput` is not in the mirror yet. |

Rust sources changed during round 3 (not compiled by me): `🔨️modules/🖥️shell/🦀️.rs` (introduction auto start), `🔨️modules/🔌️plugin/👷️job/🦀️.rs` (view-only verdict).

Still open: typecheck; the rest of owners' test lists.

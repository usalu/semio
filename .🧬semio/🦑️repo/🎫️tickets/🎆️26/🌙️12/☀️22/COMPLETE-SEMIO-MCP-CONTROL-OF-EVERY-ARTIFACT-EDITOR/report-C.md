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

## TypeScript verification for all owners (runner: Bun directly, 2026-12-22)

`repo test-file` failed before starting tests, so every file ran with `bun test ./<path>` (Vitest where the file needs it), one at a time. 125 files; logs in `🗑️generated/C/bun/`. No `repo` command, no cargo, no typecheck.

### Fixed by C
| Time | File or test | Failure | Fix |
|---|---|---|---|
| 07:06 | `MCP/🏠️workspace/🧊️compiled-components/🧪️tests/cold-image.test.ts` (1/1) | Fixture still patched channel version 25. | `cold-image.json` follows 26; the Rust test reads the same file. |
| earlier | app-channel codec (96/96) | Decoded archives are `Uint8Array`, fixtures authored arrays. | Fixture authors the decoded form. |
| earlier | agent-artifact route (36/36) | Missing SDK re-export; a plan that failed validation was kept; wire schema at version 25. | All three fixed in source. |
| earlier | replacement guard | Two shells of one page shared input sequences. | Each shell claims its own base. |
| earlier | agent shell state (70/70) | Introduction auto start differed between reducers and shells; empty window id accepted. | Fixed in both reducers and the React executor. |
| earlier | agent-lane oracles (9 + 24 cases, rerun 07:05) | Replacement beside a view change answered `viewOnly`. | Fixed in the oracle and `👷️job/🦀️.rs`. |
| earlier | inference-request (1/1) | Stale row count and `artifactKind` in the fixture. | Fixture and its schema updated. |
| earlier | retained-reader (1/1) | E renamed the reader. | Test follows and still asserts only a current result is read. |

### Vitest suites (fail under `bun test`, pass under Vitest)
| Time | Suite | Result |
|---|---|---|
| 07:04 | 5 AgentBridge suites (`SEMIO_INCLUDE_AGENT_BRIDGE=1`, `SEMIO_TEST_LEVEL=quick`) | 105/105 |
| 07:04 | `MCP/🧪️tests/🧪️resolvemcpbinarypath/🟦️.ts` | 19/19 |

### Waiting for the generated schema mirror
| Time | Test | Failure |
|---|---|---|
| 07:02 | `MCP/🧪️tests/🎮️ui-command/🟦️.ts` | 2/4: `$defs.UiCommandInput` missing. |
| 07:02 | `MCP/🧬️schema/🧪️tests/🕰️history-tools/🟦️.ts` | History and state `$defs` missing. |
| 07:02 | `MCP/🧭️protocol/🧪️tests/🚪️input-gate-law/🟦️.ts` | `UiRevealInput.anchor` still has four values; Rust has the eight dock anchors. |

### Waiting for the built `semio-os-mcp` binary
`MCP/🧪️tests/`: `🔄️end-to-end`, `🌅️modern-era`, `🏛️legacy-conformance`, `🧹️hygiene` (all `🟦️.ts`).

### Not runnable this way
- `✏️s/🧪️tests/💡️declared-inference/🧪️tests/🔮️ajv/🟦️.ts`: an oracle the Rust test feeds on stdin, not a test.
- `MCP/📡️stdio/🎫️session/🧪️tests/🟦️.ts`: 7 pass, 1 needs a repo Script invocation.
- `MCP/📡️stdio/🚪️gateway/⏳️early/🧪️tests/🟦️.test.ts`: skipped, it spawns `repo`.

### Failures outside this ticket, fixed (verified 07:12, Bun directly)
| Test (under `MCP/`) | Was wrong | Cause and fix | Result |
|---|---|---|---|
| `🧪️tests/🔭️publication-observe/🟦️.ts` | test | The extracted launcher gained five lazily imported owners. The test supplies them as ports that throw if reached. | 19/19 |
| `📡️stdio/🩺️publication-error/` (both) | code | The renderer was reduced to `String(error)` and dropped aggregated errors and causes, which one test forbids. It now appends them, bounded to 1024 characters and cycle-safe; a plain error still renders as `String(error)`. | 2/2 and 1/1 |
| `📡️stdio/🏗️staging/🧪️tests/🧾️publication/capacity.test.ts`, `…/🟦️.ts`, `🧪️tests/🟦️.ts` | test | The launcher's catch calls `publicationAdmissionErrorV1`, which the extracted-function ports lacked; the `ReferenceError` surfaced as "Queued service did not progress". The real function is now a port. | 2/2, 34/34, 47/47 |
| `📡️stdio/🎟️capacity/🧪️tests/flight.test.ts` | test | Unverified inputs now go through the scheduler under a unique key (row "unknown inputs": 1 scheduled, was 0), and one run identity has a serial lane of capacity one. The test expected three such runs to overlap; it now asserts they queue, never join, and lead one after another. | 5/5, twice |
| `🖥️ui/🧪️tests/🔬️quick/🦀️.rs` line 221 (Rust, **not run**) | test | Still sent `anchor: "left"`, which the handler refuses since the eight dock anchors. Now `left-middle`. | not run |

### `input-gate-law` and the mirror
Rust is the source: `ui_reveal_input_shape` and the handler name the eight anchors. `UiRevealInput` is in the schema catalog and the export list, as are the state, history, conflict and UI-command shapes, so `schema-mirror` takes them over; nothing else needs preparing. `🧬️schema/🟦️.ts` (four anchors in the TypeScript type) is regenerated with it.

### All passing files under `bun test`
| Time | File | Tests |
|---|---|---|
| 12-22 07:00:40 | `✏️s/🧪️tests/💡️declared-inference/🧪️tests/🪢️runnable/🟦️.ts` | 1 |
| 12-22 07:00:40 | `🧰️framework/🔨️modules/🛂️manifest/🧩️contribution/🖼️inference-frame/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:00:40 | `🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/projection.test.ts` | 2 |
| 12-22 07:00:41 | `MCP/🌱️process-arena/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:00:41 | `MCP/🎚️config/🧪️tests/📥️first-response/🟦️.ts` | 1 |
| 12-22 07:00:41 | `MCP/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🧪️tests/🟦️.ts` | 1 |
| 12-22 07:00:42 | `MCP/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/offered-events.test.ts` | 1 |
| 12-22 07:00:42 | `MCP/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🧪️tests/lifecycle-retry.test.ts` | 1 |
| 12-22 07:00:43 | `MCP/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🧪️tests/scheduling.test.ts` | 1 |
| 12-22 07:00:43 | `MCP/🏠️workspace/🔗️remote/🧩️pair/🧪️tests/🧪️canonical-pair-oracle/🔮️oracle/🟦️.ts` | 1 |
| 12-22 07:00:43 | `MCP/🏠️workspace/🔗️remote/🧩️pair/🧪️tests/🧪️canonical-pair-oracle/🟦️.ts` | 0 |
| 12-22 07:00:44 | `MCP/🏠️workspace/🔬️probe-document/📥️receiving/input.test.ts` | 1 |
| 12-22 07:00:44 | `MCP/🏠️workspace/🗂️guest-document-codec/codec-deadline.test.ts` | 1 |
| 12-22 07:00:44 | `MCP/🏠️workspace/🧊️compiled-components/🧪️tests/crate-boundary.test.ts` | 1 |
| 12-22 07:00:45 | `MCP/🏠️workspace/🧊️compiled-components/🧪️tests/origin-lookup.test.ts` | 1 |
| 12-22 07:00:45 | `MCP/🏠️workspace/🧊️compiled-components/🧪️tests/publication.test.ts` | 1 |
| 12-22 07:00:46 | `MCP/🏠️workspace/🧩️artifact-app-frames/🧪️tests/document-backbone.test.ts` | 1 |
| 12-22 07:00:46 | `MCP/🏠️workspace/🧩️artifact-app-frames/🧪️tests/frame-projection.test.ts` | 1 |
| 12-22 07:00:46 | `MCP/🏠️workspace/🧩️artifact-app-frames/🧪️tests/projection-capture.test.ts` | 1 |
| 12-22 07:00:47 | `MCP/🏠️workspace/🧩️artifact-app-frames/🧪️tests/projection-issuer.test.ts` | 1 |
| 12-22 07:00:47 | `MCP/🏠️workspace/🧩️artifact-app-frames/🧪️tests/projection-pages.test.ts` | 1 |
| 12-22 07:00:47 | `MCP/🏠️workspace/🧪️tests/retained-inference-owner.test.ts` | 1 |
| 12-22 07:00:48 | `MCP/🏠️workspace/🧪️tests/⏱️gis-native-load/gis-native-load.test.ts` | 2 |
| 12-22 07:00:48 | `MCP/🏠️workspace/🧪️tests/🟦️.ts` | 6 |
| 12-22 07:00:49 | `MCP/🏠️workspace/🧪️tests/🧫️fixtures/editor-ownership.test.ts` | 3 |
| 12-22 07:00:49 | `MCP/🏠️workspace/🪶️sqlite/🧪️tests/🟦️.ts` | 6 |
| 12-22 07:00:50 | `MCP/🐚️channel/🧪️tests/🧫️fixtures/shell-exact-target.test.ts` | 1 |
| 12-22 07:00:50 | `MCP/🐚️channel/🧪️tests/🧫️fixtures/🪆️child-heads/🟦️.test.ts` | 1 |
| 12-22 07:00:51 | `MCP/💡️inference/💰️server-budgets/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:00:52 | `MCP/💡️inference/📤️submit-and-guest-jobs/🧪️tests/worker.test.ts` | 1 |
| 12-22 07:00:52 | `MCP/💡️inference/🧪️tests/guest-result.test.ts` | 1 |
| 12-22 07:00:52 | `MCP/💡️inference/🧪️tests/retained-reader.test.ts` | 1 |
| 12-22 07:00:53 | `MCP/💡️inference/🧪️tests/💼️inference-service-law/🟦️.ts` | 0 |
| 12-22 07:00:53 | `MCP/💡️inference/🧪️tests/🔬️inference-jobs/🟦️.ts` | 1 |
| 12-22 07:00:54 | `MCP/💡️inference/🧪️tests/🧯️guest-fault-refusal/🟦️.ts` | 1 |
| 12-22 07:00:54 | `MCP/💡️inference/🧪️tests/🧯️producer-refusal/🟦️.ts` | 1 |
| 12-22 07:01:13 | `MCP/📡️stdio/🎟️capacity/🧪️tests/frame.test.ts` | 1 |
| 12-22 07:01:13 | `MCP/📡️stdio/🎟️capacity/🧪️tests/serving.test.ts` | 9 |
| 12-22 07:01:14 | `MCP/📡️stdio/🎟️capacity/🧪️tests/staging-prerequisite.test.ts` | 2 |
| 12-22 07:01:34 | `MCP/📡️stdio/🎟️capacity/🧪️tests/staging-turn.test.ts` | 1 |
| 12-22 07:01:34 | `MCP/📡️stdio/🎟️capacity/🧪️tests/🟦️.ts` | 3 |
| 12-22 07:01:36 | `MCP/📡️stdio/🏗️staging/🧪️tests/held-lane.test.ts` | 1 |
| 12-22 07:01:36 | `MCP/📡️stdio/🏗️staging/🧪️tests/mcp-checkout.test.ts` | 1 |
| 12-22 07:01:37 | `MCP/📡️stdio/🏗️staging/🧪️tests/mcp-dual.test.ts` | 1 |
| 12-22 07:01:37 | `MCP/📡️stdio/🏗️staging/🧪️tests/progress.test.ts` | 1 |
| 12-22 07:01:56 | `MCP/📡️stdio/📋️protocol/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:01:56 | `MCP/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests/🔁️refresh.test.ts` | 9 |
| 12-22 07:01:56 | `MCP/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests/🟦️.test.ts` | 3 |
| 12-22 07:01:57 | `MCP/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests/🟦️.ts` | 4 |
| 12-22 07:01:57 | `MCP/📡️stdio/📦️component-models/🚀️child/📜️contract/🧪️contract.test.ts` | 4 |
| 12-22 07:01:58 | `MCP/📡️stdio/📦️component-models/🚀️child/📜️contract/🧪️selection.test.ts` | 1 |
| 12-22 07:02:00 | `MCP/📡️stdio/📦️component-models/🚀️child/🧪️tests/🟦️.ts` | 13 |
| 12-22 07:02:00 | `MCP/📡️stdio/📦️component-models/🛡️publisher/🧪️tests/physical-read.test.ts` | 2 |
| 12-22 07:02:01 | `MCP/📡️stdio/📦️component-models/🛡️publisher/🧪️tests/receipt-observation.test.ts` | 1 |
| 12-22 07:02:05 | `MCP/📡️stdio/📦️component-models/🛡️publisher/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:02:05 | `MCP/📡️stdio/📦️component-models/🧩️closure/🧪️tests/🟦️.ts` | 7 |
| 12-22 07:02:06 | `MCP/📡️stdio/📦️component-models/🧪️tests/cut-admission.test.ts` | 1 |
| 12-22 07:02:06 | `MCP/📡️stdio/📦️component-models/🧪️tests/🟦️.ts` | 12 |
| 12-22 07:02:07 | `MCP/📡️stdio/🚪️gateway/🧪️tests/async-settlement.test.ts` | 5 |
| 12-22 07:02:07 | `MCP/📡️stdio/🚪️gateway/🧪️tests/diagnostics.test.ts` | 1 |
| 12-22 07:02:07 | `MCP/📡️stdio/🚪️gateway/🧪️tests/protocol-ready.test.ts` | 8 |
| 12-22 07:02:08 | `MCP/📡️stdio/🚪️gateway/🧪️tests/staging-terminal.test.ts` | 3 |
| 12-22 07:02:08 | `MCP/📡️stdio/🚪️gateway/🧪️tests/stock-staging-ready.test.ts` | 8 |
| 12-22 07:02:08 | `MCP/📡️stdio/🚪️gateway/🧪️tests/version-ingress.test.ts` | 3 |
| 12-22 07:02:09 | `MCP/📡️stdio/🚪️gateway/🧪️tests/warm-readiness.test.ts` | 4 |
| 12-22 07:02:12 | `MCP/📡️stdio/🚪️gateway/🧪️tests/🟦️.ts` | 79 |
| 12-22 07:02:12 | `MCP/📡️stdio/🩺️publication-error/🟦️.test.ts` | 2 |
| 12-22 07:02:12 | `MCP/📦️binary/🧹️temporary/🧪️tests/🟦️.test.ts` | 7 |
| 12-22 07:02:13 | `MCP/🗿️artifact/🧪️tests/🟦️.ts` | 1 |
| 12-22 07:02:13 | `MCP/🧪️tests/✅️approval-request/🟦️.ts` | 1 |
| 12-22 07:02:15 | `MCP/🧪️tests/🌱️process-arena/🟦️.ts` | 2 |
| 12-22 07:02:16 | `MCP/🧪️tests/🎚️config/🟦️.ts` | 0 |
| 12-22 07:02:17 | `MCP/🧪️tests/🎯️target/🟦️.test.ts` | 5 |
| 12-22 07:02:17 | `MCP/🧪️tests/🏛️host-driver-policy/implicit-editor-request.test.ts` | 1 |
| 12-22 07:02:17 | `MCP/🧪️tests/🏛️host-driver-policy/🟦️.ts` | 7 |
| 12-22 07:02:18 | `MCP/🧪️tests/🏛️host-driver-policy/🧹️infrastructure/🟦️.ts` | 1 |
| 12-22 07:02:19 | `MCP/🧪️tests/💬️capability-description/🟦️.ts` | 2 |
| 12-22 07:02:21 | `MCP/🧪️tests/📇️plugin-catalog-argument/🟦️.ts` | 6 |
| 12-22 07:02:23 | `MCP/🧪️tests/🔐️authenticated-hub-workspace/🟦️.ts` | 7 |
| 12-22 07:02:23 | `MCP/🧪️tests/🔬️bin-quick/pending-bridge.test.ts` | 1 |
| 12-22 07:02:27 | `MCP/🧪️tests/🔭️publication-revalidate/serving-receipt.test.ts` | 2 |
| 12-22 07:02:28 | `MCP/🧪️tests/🔭️publication-revalidate/🟦️.ts` | 9 |
| 12-22 07:02:28 | `MCP/🧪️tests/🚪️canonical/🟦️.ts` | 0 |
| 12-22 07:02:31 | `MCP/🧪️tests/🤝️client-journey/🟦️.test.ts` | 13 |
| 12-22 07:02:32 | `MCP/🧬️schema/🧪️tests/🆔️artifact-id/🟦️.ts` | 2 |
| 12-22 07:02:32 | `MCP/🧬️schema/🧪️tests/💡️borrowed-wire/🟦️.ts` | 1 |
| 12-22 07:02:32 | `MCP/🧬️schema/🧪️tests/💡️inference-request/🟦️.ts` | 1 |
| 12-22 07:02:33 | `MCP/🧬️schema/🧪️tests/🧷️capability-output/🟦️.ts` | 2 |
| 12-22 07:02:33 | `MCP/🧵️bridge/🧪️tests/🗂️app-replies/🎯️shell.test.ts` | 1 |
| 12-22 07:02:33 | `MCP/🧵️bridge/🧪️tests/🗂️app-replies/🟦️.test.ts` | 1 |
| 12-22 07:02:33 | `MCP/🧵️bridge/🧪️tests/🟦️.ts` | 2 |
| 12-22 07:02:36 | `EL/🏛️ShellHost/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts` | 36 |
| 12-22 07:02:39 | `EL/🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🎯️end-to-end.test.ts` | 5 |
| 12-22 07:02:39 | `EL/🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🟦️.test.ts` | 10 |
| 12-22 07:02:40 | `EL/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🎯️chrome.test.ts` | 2 |
| 12-22 07:02:41 | `EL/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts` | 70 |
| 12-22 07:02:42 | `EL/🏛️ShellHost/🪪️hub-actor/🧪️tests/🟦️.test.ts` | 9 |
| 12-22 07:02:49 | `🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/📤️output/🧪️tests/🟦️.ts` | 3 |
| 12-22 07:02:49 | `🧪️tests/🧾️app-channel-codec/🔶️round-trips-app-typed/🟦️.ts` | 0 |
| 12-22 07:02:50 | `🧪️tests/🧾️app-channel-codec/🔸️tags-appframe-variant-per/🟦️.ts` | 0 |
| 12-22 07:02:50 | `🧪️tests/🧾️app-channel-codec/🟠️pins-app-channel-version/🟦️.ts` | 0 |
| 12-22 07:02:50 | `🧪️tests/🧾️app-channel-codec/🟢️shared/🟦️.ts` | 0 |
| 12-22 07:02:50 | `🧪️tests/🧾️app-channel-codec/🟦️.ts` | 96 |

### Typecheck: not done
Left for the fleet: `repo typecheck` loads the whole program (9 GB for 10 files, blocker g1-m14-421), `stage_typecheck` needs a staged changeset, `framework-os-shell` has no typecheck script.

### After the Rust round
Run `schema-mirror` and typegen, then the three mirror tests and `schema-mirror-check`; with the binary built, the four binary tests.

### Known limits
A `LoadDocument` arriving after the agent was told `transactionCommitted` is held, so the agent hears success. The end-to-end guard test imitates the one line of `useShellActions.onAction` that records an input's cause.

## Rust compile round (plain Cargo, `native-cargo.sh`)

### `semio-renderer-wgpu-program-exchange`: surface view receipt

Only the two ends existed: the actor's `SurfaceViewReceipt` (Rust + TypeScript) and a kernel test. Kernel `Event::SurfaceVisible`, the WIT `surface-visible-event` and kernel-core never got `view_sequence` / `receipt_required`. The two arguments and `SURFACE_VIEW_SEQUENCE` are removed, so the ABI is unchanged. `🎠️kernel/🧪️tests/🎯️surface-view-receipt.rs` stays unwired.

### Other half-wired features that blocked the wgpu crates (all finished)

- Gateway transaction: `native_transaction` and `transaction_owner` modules declared, `ProgramBridgeEntry::transaction_turn`, `GatewayTransaction::{matches_owner, close_unadmitted}`, `PluginState::{gateway_transactions, gateway_cleanup}`. Nothing inserts into the registry yet: no caller admits a transaction on wgpu.
- Preview and selection reads: `AgentPreviewRead` / `AgentSelectionRead` re-exported, `preview_command`, `preview_gateway_frame` (cases in `preview-cases.json`).
- `finish_document_open` call for a restored local folder passes no hub owner.
- Missing fixture `🧲️plugins/🧬️component/🔣️roster.json` written from the assertions that read it.

`check --tests` passes for every wgpu crate of `crates-framework.txt` and for `semio-os-shell`.

### Observed windows and selection routes

Windows outside `Instances` do exist: wgpu never sends `Instances`, so every wgpu window depended on the unpublished fields and `semio://ui/selection` was always unavailable there. React's `Instances` covers its windows, but spawned programs' windows were missing from `semio://window`.

`ShellState` now has optional `observedWindows` and `selectionRoutesByWindow` (JSON Schema, Rust struct, typegen registry, generated TypeScript). React and wgpu publish both; the gateway lists `observedWindows` when present and falls back to `extraWindows` plus `shellLayout` (headless). The ignored `🤖️generated` TypeScript was edited by hand and needs the next typegen run.

TypeScript: agent-shell-state 71/71 (one new test), chrome 2/2, shell reduce 3/3. No typecheck was run.

### Rust tests: not run

No test result was obtained. The first run was stopped by the low-disk guard, the second by a compile error in `semio-os-store-codec-factory` (missing dependency, since added by another worker), and the third never left the shared build queue; it was withdrawn. `check --tests` did not cover the test targets of `semio-renderer-wgpu-program-bridge` and `-program-exchange` (preview, transaction and terminal cases), nor the gateway crate. To run:

```
sh native-cargo.sh test --offline --no-fail-fast -p semio-renderer-wgpu-agent-elements -p semio-os-shell -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-program-exchange -p semio-renderer-wgpu-shell-dock
sh native-cargo.sh test --offline -p semio-renderer-wgpu-shell-tests-docs-3 agent_commands
sh native-cargo.sh test --offline -p semio-os-mcp-tools-gateway ui_quick
```

## Central rounds 20–23

- Shell TypeScript bindings regenerated by `schema::tests` (2 passed); the output equals the hand edit.
- `semio-renderer-wgpu-program-bridge`: 24/24 passed after three fixes: `semio-framework-io-base64` declared; the four extension-splice tests hold a `UiArenaFixture` (dev-dependency `semio-ui-contract` with `testkit`); reinstalling an identical extension package keeps its `installedAt`.
- `semio-os-shell`: 13/15 passed; the 2 failures read a moved fixture folder. Path corrected to `🧪️tests/🧫️fixtures` (75 files); not rerun.
- `ui_quick` (`semio-os-mcp-tools-gateway`): never ran. The memory guard ended `semio-os-mcp-plugin-runtime` in 6 of 6 attempts (blocker `g1-m14-453`).
- Other `semio-renderer-wgpu-*` test crates: not run (ended when builds moved to the coordinator).
- Round 23 stopped on `AgentRun: Clone` in `semio-renderer-wgpu-agent-elements`; its author fixed it at 13:31.

## Shell settings through `ui_state` / `ui_command`

- New optional `ShellState` fields: `uiLayout`, `uiTerminology`, `operationRevealDelayMs`, `keybindingOverrides`, `observedKeybindings` (every shortcut in force, published by the shell).
- New commands: `ui.layout.set`, `ui.terminology.set`, `ui.revealDelay.set` (`delayMs: null` restores the default), `ui.keybinding.set`, `ui.keybinding.reset`. The catalog has 65 entries.
- Conflict: `ShellError::KeybindingConflict` / fault `shell.keybinding-conflict`, gateway code `PRECONDITION_FAILED` with EN and DE remedy. Chords match with modifiers in any order; `mod` is not expanded to `ctrl`/`meta` (same as the settings panel).
- Persistence: React through `commitUiPreference`, wgpu through the settings actions / the override map the capture control writes; headless keeps it in the gateway state. Locked terminology is refused in React.
- Fixtures: 6 shell fixtures (81), `🎮️ui-command` (7 cases), `🧫️executor-cases` (7 cases, run by React and wgpu).
- `semio-os-config` added to `[dependencies]` of shell-frame-pumps (in `kept-files.txt`).
- Verified with Bun: React agent-shell-state 93/93, plus MCP ui-command and shell reduce, 100/100 together. Not verified: all Rust (no Cargo builds), TS typecheck (`repo typecheck` gave up waiting for capacity).
- Hand-edited: `🐚️shell/🤖️generated/🟦️.ts` and the `SchemaExport` strings. Schemas and typegen need regenerating.

## WFC: reconciliation after g1-server / g1-m20 overwrites (from 19:15)

- 82 conflicts. The modules, fixtures and tests g1-server published over ours are complete and mounted, so they stay as they are.
- Re-applied to live files: `every_declared_action_has_a_handler` in the bitmap, grid2d, grid3d and 3d editor tests; two bitmap `dispatch` calls (selection argument); `slot:` ids in the 3d pick test.
- 2d `restrict-slot` and bitmap `restrict-pixels` used the verb `restrict`, which is not in `APPROVED_VERBS` (a const assertion of `#[derive(Mutations)]`): now `set` / `SetSlot` and `set` / `SetPixels`.
- Removed our leftovers that nothing mounts or reads any more (4 test files, 6 fixtures); copies in the session scratchpad under `removed/`.
- Checked: all mounted files and `include_str!` targets of the 64 wfc libraries exist; changed `.rs` files parse; all five Python mutation oracles pass (bitmap without its Pillow cases). Not checked: no type-check, no Rust tests.

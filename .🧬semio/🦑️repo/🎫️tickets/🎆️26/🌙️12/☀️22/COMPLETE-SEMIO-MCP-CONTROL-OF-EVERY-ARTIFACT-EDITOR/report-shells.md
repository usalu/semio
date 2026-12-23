# 🐚️ Report: both shells through MCP, and the hub

State of 2026-12-23 02:45. Interim: no Rust result of this session exists yet, and neither shell was controlled live.

## Blocked
| What | Cause | Who can clear it |
|---|---|---|
| Dev servers started by the app's preview | macOS holds programs the app starts: `node` sits in `__getcwd` (process sample, 02:32). A session shell can read the folder. | The user: allow `node` under Files & Folders |
| React playground | No activation receipt, staged plugin modules or engine wasm exists for any variant. A page without that pipeline is being looked into. | This session |
| Rerun of the 12 red test files | `🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts` is not in the tree and no version of its path is in the content store. `guest-blob-effect.ts` has arrived. | The machine that published the importers |

The earlier queue stall is over; the hub check and the wgpu tests are queued behind the plugin builds.

## Can a wgpu shell be attached to a gateway?
- Native binary: no. `take_pending_agent_bridge_config` returns `None` off wasm (`⚓️dock/🔑️storage-prefs-and-i18n`), and `🔐️native-handoff` (decoder and rotation) is mounted by no module. An embedder that holds the shell can call `set_agent_bridge_config`.
- Browser: yes, through `semioWgpuSetAgentBridgeConfig`, called by the frame worker (`🎞️frame-worker/📨️receive`). It needs a wasm32 build of the renderer.

## React approval gap (closed, tested in TypeScript)
- `followAgentShellPortV1` (`🔗️AgentBridge/🟢️shared`) replaces an adapter in `🪪️identity-and-directory-state` that passed only `(command, notice)`. `approved` never reached the chrome, so an approved replacement was held too. The bridge hook itself did forward the field.
- `applyInboundShellCommand` waits for the port. `setActiveExample`, the only React shell command that starts a guest run, answers with the outcome of that run (`agentDispatchAnswerV1`): `approval.required`, `shell.failed`, or ok.
- It waits at most 3 s (the gateway waits 4 s). A run still open then is acknowledged, and a later hold is reported as `lateReplacement`, as before.
- Shared cases: `answers` in `🚧️agent-replacement-guard/🧪️tests/🧫️fixtures/🧵️follow-up.json`. The wgpu test reads only `cases` of that file.

## Generated mirrors
Details: `mirrors-shells.md`.
- MCP mirrors rewritten from the gateway of 23:09; `schema-mirror.mjs --check` says current (89 exports). Shell bindings already matched.
- Manifest and ui-contract gaps closed by hand in the generator's row tables and output. Not confirmed by the generators' own Cargo tests.
- `RowNest` is a drag kind, not a contract type: no gap. The clipboard fragment needs no mirror.
- `operationCompletion` is defined once now (the effective definition).
- Open: `UiTreeItemNode.inlineToolbar`, `UiTreeItemNode.detail`, `UiTreeSectionNode.headerToolbar`.

## Hub (edited, not compiled)
- `admit_document_without_plan_for_test` is public under the `testkit` feature; `semio-hub-session-routes` needs it from another crate.
- The member journal test in `🔑️access-grants/🧱️types` names `db::ArtifactId` instead of the unlinked crate `protocol`.

## wgpu (copy only, not compiled)
`🎞️Scenes/…/🪣️pending-raster/🦀️.rs` in the copy was older than its two neighbours and `scene-state`. The live file is pinned with `pin.py`.

## Other shell fixes
- `FRAMEWORK_SETTINGS_PANEL_ID` was imported twice in `🎛️command-registry`, which stops the module from loading.
- The artifact access port shows a kind's localized `label` (`name` no longer exists), and `censusCapacity` has its own message.
- Eight failing tests (agent): `notifyProgramToolChange` restored and wired to the tool effect; `windowUiBodiesV1`, the observable document-load store and its progress band implemented; the retained lifetime retires in the same task; two stale tests and three stand-ins corrected.
- `window-heads` and the two plugin runtime cases passed only with `shell-unpublished-stubs.test.ts`, which stubs the two missing modules. Delete it when they arrive.

## TypeScript results
Before the eight fixes: bridge 109, guard 24, state 110, route 54, MCP 77 + 35 (gateway black-box, with `SEMIO_OS_MCP_BIN` on the native binary), all passing; runtime 179 pass, 2 fail; other ShellHost 202 pass, 7 fail.

After them (2026-12-23 00:39): bridge 109, state 110, route 54 pass. Guard, runtime and other ShellHost suites have 12 failing files, all of which stop at one of the two missing modules (importers published before their files). They need a rerun when the modules arrive.

Type check of the changed files and their importers: failed, mostly `erasableSyntaxOnly` and NodeGraph/Tree errors in files not changed here. Not repeated after the three fixes above.

## How to run
- `bash shells-ts.sh guard bridge state route runtime mcp host` (one part after another; the `mcp` part needs `SEMIO_OS_MCP_BIN` for its four gateway suites)
- `sh shells-hub.sh <log name> check|test <cargo arguments>`
- React live: start `note-react-agent` in the app, open it, then
  `SEMIO_SHELL_OPEN=elsewhere SEMIO_SHELL_URL=http://localhost:6080 SEMIO_LIVE_FOLDER=<T>/🗑️generated/shells/live SEMIO_GATEWAY=.cache/native-mcp/t/debug/semio-os-mcp node ui-live-react.mjs`

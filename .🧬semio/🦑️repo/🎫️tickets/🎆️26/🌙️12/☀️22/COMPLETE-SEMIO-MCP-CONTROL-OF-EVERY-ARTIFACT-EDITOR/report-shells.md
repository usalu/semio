# 🐚️ Report: both shells through MCP, and the hub

State of 2026-12-23 04:50. Native attach section is newer than the rest.

## React shell, controlled live
The real `FrameworkOsShell` ran from the build copy with only the plugin loader replaced by a stand-in with the Note manifest (`react-page/`, `page.mjs`), served by the preview entry `note-react-agent`, driven by headless Chrome and the gateway binary rebuilt at 03:54. `ui-live-react-results.json` holds every row with its arguments and the difference seen on screen.

`ui_command`, 65 capabilities: 53 pass, 4 refused as expected (`shell.host-owned`), 4 without a target (no conflict, opening preference, inference port or removable plugin), 2 left out (destructive: they need a human approval), 2 refused: `plugin.setStatus` and `plugin.register`, because the stand-in page has an empty plugin catalog.

Also checked, in the state and on the page: `ui_focus`, `ui_reveal`, `ui_dialog_open`, dialog close, unknown window, panel, theme and dialog refusals, keybinding conflict.

"Pass" means the value reads back from `ui_state`. Many rows change nothing visible in this page (tree state, path memory, drafts, sync fields, introduction step), so for them the page confirms nothing.

### Defects found and fixed
| Defect | Fix |
|---|---|
| The gateway left a bridge frame unparsed when two arrived in one socket read, so most `ui_command` calls timed out after 4 s | `drain_one_bridge_frame` parses buffered frames (the test for this existed; another machine had the fix, later overwritten) |
| `ui_shell.setLayout` sizes read back as 0.7200000286 for 0.72 | `LayoutNode::Split.sizes` is `f64` |
| `ui_reveal` with an unknown tab opened the panel and then failed | path first, then visibility |
| `ui_focus` and `ui_reveal` answered `SIDE_EFFECT_REJECTED` without a remedy | same typed shell faults as `ui_command` |
| An unknown theme id was accepted and published | refused with `shell.unknown-target` |
| A window-kind label override did not retitle windows of a stored layout | `retitleWindowLayoutNode` takes the overlay; retitled on change |

The wgpu shell was not checked for the last two.

### Not verified
- Selection content: `ui_state` publishes `selectionRoutesByWindow`; reading a selection needs a built plugin.
- A real plugin program, and `ui.example.setActive` (destructive).
- `ui_reveal` and `ui_focus` changes have no new Rust test.

### Things to know
- A shell learns of a restarted gateway only on its next offer poll, up to 30 s later.
- The earlier exit code 1 of the dev server: `serve-note.mjs` needs an activation receipt for a built Note component, which does not exist here (`ENOENT .../sessions/note/.semio-artifact.json`). The preview entry now runs `page.mjs serve`. No macOS prompt appeared.
- The preview server was ended twice with exit 143 during the session.

## TypeScript
The live tree still cannot load most shell suites: `🖼️media-clipboard/🧭️route/🟦️.ts` has not arrived (no version in the store), and `📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts` is now missing too. Both are imported (`media-clipboard/🟦️.ts`, `replication/🟦️.ts`), so nothing was written under those paths.

In the build copy, which imports neither (`SHELLS_COPY=1 bash shells-ts.sh …`):
| Part | Result |
|---|---|
| bridge | 109 pass |
| state | 110 pass |
| route | 54 pass |
| guard | 24 pass |
| runtime | 182 pass |
| MCP black box on the new binary | 34 (Vitest) + 78 (bun) pass |
| other ShellHost | 22 (Vitest) + 141 pass, 1 fail on a fixture missing in the copy; 10 of 10 after copying it |
| instance titles (with the new overlay case) | 6 pass |

Not run in the copy, because it does not have them: `🏛️ShellHost/🧪️tests/⌨️gesture-keys` and `🪟️open-window`.
Copy-only syncs of stale files from the live tree: `🔀️snapshot-rebase/🧬️schema/🔣️.json`, `🚚️window-resource/🧬️schema/🔣️.json`, `🗿️artifact-request-effect/🌉️bridge/🧪️tests/🧫️fixtures/🔣️.json`.

## Schema mirrors
- `UiTreeItemNode.inlineToolbar`, `.detail` and `UiTreeSectionNode.headerToolbar` added to the projection rows and the generated file, with the nine node types they need (`UiNode`, `UiStackNode`, …). `detail` uses the hand-written `UiComponentSceneNode`. `tsc` reports no error in the generated file; the Cargo typegen test was not run.
- MCP mirrors: `schema-mirror.mjs --check` current against the new binary (89 exports).

## Native wgpu attach: written, not compiled
The native shell now reads the gateway's offer itself. Nothing Rust here has been compiled or run.

- Admission (`🌉️mcp/🛰️rendezvous`, `read_dialable_offer`): regular file, one hard link, at most 16 KiB, this account's and closed to others (mode/uid on POSIX, DACL on Windows), named `<pid>.json`, publisher process started before `publishedAtMs`, exactly `ws://127.0.0.1:<port>/bridge`, token-shaped proof. Scope selection is React's. Refusals have a code and EN/DE sentences; no proof is logged.
- Discovery (`🔗️AgentBridge/🎯️targets/🧊️wgpu/🔭️offer-discovery`): one thread, 2 s doubling to 30 s, immediate on scope change and after a socket close (proofs are single-use). Only `run_native` arms it. It registers a `wgpu-native` session record. It reads no MCP bearer token; a second shell dialling a held proof is refused by the gateway, so it takes no approvals over.
- Schema and fixture: `🛰️rendezvous/{🧬️schema,🧫️fixtures}/🔐️offer-admission`. Tests: five Rust cases in the rendezvous quick file, one discovery test, and the dev-host test (**7 pass**, including the ajv schema check).
- `🔐️native-handoff` (unmounted decoder, no issuer) is removed; its endpoint and proof rules moved into the admission above.
- React dev host: the file checks (symlink, hard link, size, owner, mode, name) had been overwritten by an older version of the consumer; restored from the store, plus the publisher-start check. Two orphaned fixtures merged into the new one.
- `ui-live-wgpu.mjs` now starts a stdio gateway and the native binary (`SEMIO_WGPU_BINARY`).

### Builds
- `shells-queue.sh hub wgpu wasm transport` and one hold turn (`shells-native-bridge.sh`: apply to the copy, test `semio-os-mcp-foundation`, check `semio-wgpu-native`) wait in the shared queue behind other sessions' builds. Both run detached. Results: `🗑️generated/shells/{hub-check-3,offer-test,native-check,wgpu-test,wasm-check,transport-test}.{log,exit}`, `native-bridge.log`.
- The first transport test run ended with exit 143 while waiting for memory: no result.
- The hold turn copies the live files then. Until then the copy lacks the native bridge, and `wgpu`/`wasm` results only include it if they run after it.

### Not done
- No wgpu shell was driven live, so there is no per-capability result. It needs the native binary to build, plus plugin modules that do not exist on this machine.
- The React live run was not repeated with the restored file checks or with single-use proofs; the dev host's redial after a close is unchanged.
- Windows and Linux paths (DACL, `GetFileInformationByHandle`, `/proc`) are untested.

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

## Rust results
- `semio-os-mcp` gateway build with this session's Rust changes (transport, `LayoutNode` f64): succeeded at 03:54.
- Still not run: hub check, wgpu tests, wasm32 renderer check, transport unit test (see "Builds" above).
- The wgpu side of the `f64` change and the `ui_focus`/`ui_reveal` change in `🖥️ui/🦀️.rs` (compiled as part of the gateway) have no test run.

## How to run
- `node page.mjs build`, start `note-react-agent`, then `SEMIO_BROWSER_CHANNEL=chrome SEMIO_SHELL_URL=http://localhost:6080 SEMIO_LIVE_FOLDER=<absolute T>/🗑️generated/shells/live SEMIO_GATEWAY=.cache/native-mcp/t/debug/semio-os-mcp node ui-live-react.mjs`
- `sh probe.sh '[["ui_state",{},["activeWindowId"]]]'` for single calls
- `sh shells-queue.sh transport gateway hub wgpu wasm`

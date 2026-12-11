# UI shell flow, 2026-12-10

Flow: `🧪️flow-ui-shell.jsonl` run through `🐍️probe-flow.py` against the stdio gateway from `.mcp.json`, with a real React shell attached.

## How the shell was started and attached

- `S_AGENT_BRIDGE_DIR=/tmp/sb-ui repo ./📜️script.ts dev playground note react prototype` (from `🔎️shell-bridge.md`). It needed two attempts: the first was SIGTERMed by someone else after 874 s of native building (host in "danger" memory level, 4.5 GiB swap); the second finished after about 40 minutes (one 4.9 GB unit waited for a grant) and served `http://127.0.0.1:64683/`.
- The page was loaded with the built-in browser. It dialled the gateway offer on its own (first `ui_focus` took 17 to 35 s, the shell's 2 to 30 s offer poll plus handshake).
- The gateway for each run shares the rendezvous dir: `S_AGENT_BRIDGE_DIR=/tmp/sb-ui python3 🐍️probe-flow.py 🧪️flow-ui-shell.jsonl 1500`.
- Stopped at the end: the dev server and the browser tab (see the end of this note).

## Rows (final run, `🗑️generated/ui-flow-4.jsonl`; 16 calls)

| # | Call | Expect | Result |
|---|---|---|---|
| 1 | `ui_focus {}` (polled until the shell attached) | ok | pass, `{"ok":true,"windowId":null}` |
| 2 | read `semio://window` | ok | pass, `activeWindowId`, four panels, `windows` |
| 3 | read `semio://ui/active-context` | ok | pass, `revision` advances with shell state |
| 4 | read `semio://ui/selection` | ok | pass |
| 5 | read `semio://window/missing-window-RUN` | NOT_FOUND | pass |
| 6 | `ui_reveal left ["artifacts"]` | ok | pass |
| 7 | read `semio://window` after the reveal | `artifacts` in the left panel | pass: `left.visible=true`, `path=["artifacts"]`, so the REAL dock moved (checked in a separate run for `right ["history"]`, and visually) |
| 8 | `ui_reveal anchor "sideways"` | INPUT_INVALID | pass |
| 9 | `ui_focus windowId 7` | INPUT_INVALID | pass |
| 10 | `conversation_reply` text | ok, `shells:1` | pass, `shells:1`; the text appears as an AGENT row in the shell's Chat panel |
| 11 | `conversation_reply ""` | INPUT_INVALID | pass |
| 12 | read `semio://ui/agent-messages` after a human typed `ui-flow-human hello gateway` in the shell chat | ok, message present | pass, `drained:true`, one message with `messageId` and `receivedAtMs` |
| 13 | read `semio://ui/agent-messages` again | ok, empty | pass, the first read drained it |
| 14 | `capabilities_search "dialog"` | ok | pass (11 results; UI-scoped capability found: `ui.dialog.open`, kind `ui`, scope `ui.dialog`, catalog-only) |
| 15 | `action_prepare ui.dialog.open {dialogId:"createArtifact"}` | INPUT_INVALID (refused by name) | FAIL on the prebuilt gateway: `PLUGIN_UNAVAILABLE ... names plugin animate ... within 10000ms`. Fixed in source (see below); not re-run because native cargo is refused on this host. |
| 16 | `action_prepare ui.dialog.open {}` | INPUT_INVALID | pass (schema refuses the missing `dialogId`) |

Result of the live run: 15 of 16 pass. Row 15 fails on the gateway binary that existed before the fix.

Also seen live in earlier runs of the same flow:

- `ui_reveal` and `ui_focus` are acknowledged by the shell (`ShellCommandResult`), not fire and forget.
- Tool rows appear in the shell's Chat panel as running and then settle with the gateway's summary.

## Failures found and fixes

### F1. Shell chat rows corrupted when the gateway changes (product, React shell)

Observed: after a second gateway attached, the Chat panel showed `ui_focus` with the result `revealed ["history"] in right`, `ui_reveal` with the result `Open Dialog`, and tool rows from a dead gateway stuck on `Running` with a live Cancel button.

Cause: gateway ids (`inv_N`, `rep_N`) restart at 1 with every gateway process, but the shell keeps its conversation across reconnects. `updateConversationEntry` rewrote every row with a matching id, `agentReply` folded a new turn into an old one with the same `replyId`, and nothing settled rows when the socket closed.

Fix:
- `updateConversationEntry` now updates only the newest row with the id.
- `agentReply` only continues a message that is still `streaming`.
- New `interruptConversation` (shared) runs on socket close: running or cancelling tool calls become `failed` ("connection lost"), streaming replies become `complete`.
- Verified live after the fix: rows of three consecutive gateways with colliding ids stay on their own rows; the last in-flight row of a gone gateway reads `connection lost`.

Test: `useAgentBridge gateway restart` in `🧪️tests/🛠️tool-call-lifecycle/🟦️.ts`. Not executed (see blockers).

### F2. `action_prepare` of a catalog-only gateway capability routed to a random plugin (product, gateway)

`ui.dialog.open` is gateway-owned, `exposure: catalogOnly`. `require_artifact_routable` only refused gateway capabilities exposed as direct tools, so the prepare read a baseline from "the first plugin" and failed after the 10 s instance wait with `PLUGIN_UNAVAILABLE ... animate`.

Fix: `require_artifact_routable` refuses every gateway-owned capability up front with `INPUT_INVALID`, a bilingual remedy, and no plugin involved. Direct tools keep their "call the tool directly" message.

Test: `a_catalog_only_gateway_capability_is_refused_by_name_before_any_plugin_is_asked` in `🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs`. Not executed (see blockers).

### F3. `🐍️probe-flow.py` never polled a call with both `until` and `expect: ok` (flow tool)

`final()` ended the retry loop as soon as the outcome matched `expect`. With `until` present the loop now waits for the substring. Needed for the agent-messages row.

## Open gaps (not fixed)

- UI capabilities have no execution path: `ui.dialog.open` (and the other catalog-only `ui.*` gateway capabilities) can be found and described but not run. The shell understands `OpenDialog` (`ShellCommand`), and the gateway has `dispatch_shell_command`. The missing part is a gateway executor for catalog-only `kind: ui` capabilities in `action_prepare`/`action_invoke` (a UI command port on `ActionAdapter`, like `bind_history_undo_port`). Until then the refusal in F2 is the honest answer, and the only UI-driving tools are `ui_focus` and `ui_reveal`. This is a design decision for the owner, not a quick fix.
- `semio://window` lists `windows: []` and `activeWindowId: null` for this plain `note` shell: only extra windows are listed. `semio://ui/selection` only carries `selectedConflictId`, by design (see the source comment).
- The wgpu shell target (`AgentBridge/🎯️targets/🧊️wgpu`) has its own conversation state and was not checked for the same id collision.

## Blockers for the new tests

- `repo test-file` fails before any test runs, also for an unchanged file (`🧬️frame-codec`): "The Vitest config of ✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript is not loadable". Runs: `.cache/f/runs/20261210T035958583Z-20937-i7jl6f`, `.cache/f/runs/20261210T040119132Z-25075-tr4bz2`.
- `repo test-rust` fails with "Repository Cargo cannot start natively: the tool registry ... is unreadable or not trusted" although `repo tools verify` reports all 22 pins fine (same family as `🔎️native-cargo-refusals.md`). Run `.cache/f/runs/20261210T040754085Z-45513-zyo3pn`.
- `repo typecheck` of the three AgentBridge files did not finish: "The compiler could not run: Original resource loan deadline exhausted", then `ENOSPC: no space left on device` writing under `~/Library/Caches/semio/host-capacity/grants` (run `.cache/f/runs/20261210T040918502Z-47573-qnawgd`). `df` afterwards showed 38 GiB free on the data volume, so the ENOSPC was transient or from another quota; cause unknown. Re-run typecheck and both new tests when the host is idle.
- The second item also kept the gateway from being rebuilt, so F2 was not re-verified live.

## Files

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🟢️shared/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🔸️part2/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🧪️tests/🛠️tool-call-lifecycle/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs`
- Ticket: `🧪️flow-ui-shell.jsonl`, `🐍️probe-flow.py`, this note.

# 🧭 Coverage audit: semio MCP control of every artifact editor (read-only)

Scope: `MCP` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer`. Paths are relative to the repository root. Nothing was built, run, or changed. "not verified" means the item was not checked against code.

## Verdict

The contract's tool surface is largely written, but it is not proven. Most owners' reports say their code was never compiled or run (reports A, B, D, E, F; G has no type check; H has no publish run). The deployed gateway is also behind the code: 29 of 37 declared tools are live, and `view_*`, `artifact_state`, `history_get`/`history_apply`, `conflict_resolve`, `ui_state` and `ui_command` are missing from the live list.

## Live server vs code

| Check | Result | Evidence |
|---|---|---|
| Declared gateway tools | 37 | `MCP/🦀️.rs:65-101` (`GATEWAY_TOOL_NAMES`) |
| Live `mcp__semio__*` tools | 29 | session tool list |
| Declared but not live | `view_get`, `view_apply`, `artifact_state`, `history_get`, `history_apply`, `conflict_resolve`, `ui_state`, `ui_command` | diff of the two lists |

## Requirement table

Columns: requirement | tool or resource | code (file:line) | headless / React shell / WGPU shell | test (file:line) | gap.

| # | Requirement | tool or resource | code | headless / React / WGPU | test | gap |
|---|---|---|---|---|---|---|
| 1 | Window layout and geometry | `ui_state` (layout, windows); `semio://window`, `semio://window/{id}` | `MCP/🖥️ui/🦀️.rs:116` (`ui_state_handler`), `:419` (`layout_window_ids`), `:427` (`window_list`), `:462` (`read_window_resource`) | partial / yes (`R/…/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts:1` projects chrome) / yes (`R/…/🎯️targets/🧊️wgpu/🚰️shell-frame-pumps/🦀️.rs:37` includes the same module; `:164` `observed_shell_state`) | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:299` (calls `ui_state`) | Headless state is gateway-held, not real chrome (`MCP/🖥️ui/🪞️shell-state/🦀️.rs:48`). Report C says React projection is lossy (empty `moduleUrl`, `documentId`, `restartCount` 0). Geometry: not verified. |
| 2 | Focus | `ui_focus` | `MCP/🖥️ui/🦀️.rs:33` | no (returns `bridge_not_running_error`, `:40`) / yes via bridge / yes via bridge | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:36` (error path) | No headless focus. Whether `ui_command` covers `focusWindow` headless: not verified (shell command list is in `semio_os_shell`, outside scope). |
| 3 | Selection | `semio://ui/selection[/{windowId}]`; `artifact_state` facet `interaction` (contract) | `MCP/🖥️ui/🦀️.rs:505` (`read_selection_resource`); `MCP/🕰️history/🦀️.rs:41` (`artifact_state` dispatch) | partial (`interaction` facet implementation: not verified) / yes (bridge) / yes (bridge) | `MCP/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs:284` | Selection resource reads the attached shell only. Headless `interaction` facet is untested, and `artifact_state` is not live. |
| 4 | Hover and preview | `view_apply` replacement preview `output.replacement`; `REPLACEMENT_NOTICE` | `MCP/🔀️dispatch/🔌️channel-port/🦀️.rs:73`; report B, fifth pass | partial / not verified / not verified | none (`view_*` has 0 test refs) | Hover state: not verified. Preview works only on the headless path, and it is untested. |
| 5 | Dialogs (open, stack, approve) | `ui_dialog_open`; `ui_state` `dialogStack` | `MCP/🖥️ui/🦀️.rs:101` (`ui_dialog_open_handler`), `:74` (`open_dialog_shell_command`) | no (needs bridge, `:107`) / yes via bridge / yes (`R/…/🎯️targets/🧊️wgpu/🚰️shell-frame-pumps/🦀️.rs:283` `execute_agent_shell_command`) | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:79` (name list only); `MCP/🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:228-239` (error shape) | No headless dialog open. The approval dialog is human-only by design (`MCP/🖥️ui/🦀️.rs:142-156`). |
| 6 | View and camera | `view_get`, `view_apply`; viewport actions (`viewportSetCamera`, `viewportOrbit`, `viewportPan`, `viewportZoom`, `viewportFrame`, … per report G) | `MCP/🎥️view/🦀️.rs:304`; `MCP/🏠️workspace/📨️plugin-artifact-channel/🎥️view-session/🦀️.rs:21`, `:56`, `:20` (`run_view_verb`) | yes (headless view session, code only) / n/a / n/a | none (0 test refs for `view_get`/`view_apply`) | Not compiled and not run (report B: "Nothing was compiled or run"). Viewport action code lives in plugin crates, outside the search scope: not verified. |
| 7 | Modes | `view_get` (`active_mode_id`); `view_apply` sets `action.address.mode_id` | `MCP/🏠️workspace/📨️plugin-artifact-channel/🎥️view-session/🦀️.rs:26-28` | partial (code) / not verified / not verified | none | Untested. |
| 8 | Tool runs (active tool, utility) | `ui_command` tool command; `view_get` tool field | `MCP/🖥️ui/🦀️.rs:158` (`ui_command_handler`); `MCP/🖥️ui/🪞️shell-state/🦀️.rs:172` (`execute_shell_command`) | yes (headless `reduce`) / yes (`R/…/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts:1`) / yes (`execute_agent_shell_command`, `R/…/🚰️shell-frame-pumps/🦀️.rs:283`) | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:289` (fixture loop over `ui_command`) | Report C: 60 capabilities with a shared fixture, run in React and WGPU. The fixture is in `OS/🖥️shell/🧪️tests/🧫️executor-cases/🔣️.json`, outside scope: not verified. |
| 9 | Notices | structured `app.notice`; `REPLACEMENT_NOTICE`, `LIVE_REPLACEMENT_WARNING` | `MCP/🔀️dispatch/🔌️channel-port/🦀️.rs:644`, `:663` | not verified | not verified | No notices facet in the contract's `artifact_state` facet list (`document`, `config`, `windowConfigs`, `interaction`, `children`, `conflicts`, `presence`). Read route for notices: not found. |
| 10 | Presence | `artifact_state` facet `presence` | `MCP/🏠️workspace/🕰️artifact-history/🦀️.rs:518` (`presence_value(relay.peers())`); `MCP/🏠️workspace/🤝️hub-relay/🦀️.rs:312-318` | hub-only (no relay → no roster) / n/a / n/a | `MCP/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs:488` | Only with a hub. `artifact_state` not live. |
| 11 | Document list | `semio://workspace/artifacts`; `artifact_open` | `MCP/🗿️artifact/🦀️.rs:521` (`artifact.open`); resource `semio://workspace/artifacts` | yes / not verified / not verified | `MCP/🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:21`; `MCP/🏠️workspace/🧪️tests/📂️folder-reopen/🦀️.rs:61` | Shell document directory UI: not verified. |
| 12 | Snapshot | `artifact_snapshot`; `semio://artifact/{id}`; facet `document` | `MCP/🗿️artifact/🦀️.rs` (registration); `MCP/🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:208` | yes / n/a / n/a | `MCP/🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:120`, `:208` | Report E says snapshot now reads the head, not genesis. Not compiled (report E). |
| 13 | Drafts | `view_get` (draft field, report B); not an `artifact_state` facet | `MCP/🎥️view/🦀️.rs:304` | partial / n/a / n/a | none | Drafts are absent from `artifact_state` facets. Only `view_get` carries them, untested. |
| 14 | Schema | `semio://artifact/{id}/schema` | grep: `MCP/**` resource templates | not verified | not verified | Whether a schema facet is exposed through `artifact_state`: not verified. |
| 15 | Validation | `artifact_validate`; `semio://artifact/{id}/validation` | `MCP/🗿️artifact/🦀️.rs:523` (`artifact.validate`) | yes / n/a / n/a | `MCP/🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:119` | Covered. |
| 16 | Import and export | `artifact_export`; `artifact_create`/`artifact_open` with a document | `MCP/🗿️artifact/🦀️.rs:525` (`artifact.export`), `:522` (`artifact.create`) | yes / n/a / n/a | `MCP/🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:121`; `MCP/🏠️workspace/🧪️tests/📂️folder-reopen/🦀️.rs:38` | Report F's Note export (647 polls, budget hit): fix claimed, not run ("Tests (not run)", report F). Import input shape: not verified. |
| 17 | Transactions | `transaction_begin`, `transaction_commit`, `transaction_rollback` | `MCP/🦀️.rs:312`, `:319`; commit effect `MCP/📣️notify/🦀️.rs:249` | not verified | **none** (0 test refs) | No tests. Not verified whether they work headless. |
| 18 | Actions | `action_prepare`, `action_invoke`, `action_cancel` | `MCP/🦀️.rs:291`, `:298`, `:305` | yes / n/a / n/a | `action_prepare`: `MCP/🧪️tests/🔬️quick/🦀️.rs:175-196`; `action_invoke`: 4 refs; `action_cancel`: **none** | `action_cancel` untested. Roster: 5771 actions, 3856 agent-visible, 1101 input-audience and 814 chrome-audience excluded (`editor-roster.json` summary). Whether `view_apply` reaches the excluded ones: report G says it does not filter by audience (not verified in code). |
| 19 | Inferences: list, get, run, submit, approve | `inference_list`, `inference_get`, `inference_run`, `inference_submit`, `inference_approve` | `MCP/💡️inference/🔭️job-tool-registration-and-hub-read/🦀️.rs:12-16`; `MCP/🏠️workspace/💡️inference-facade/🦀️.rs:123`, `:181` | yes / n/a / n/a | `MCP/💡️inference/🧪️tests/🔬️quick/🦀️.rs:104-110`; `…/🧪️tests/🔬️on-demand/🦀️.rs:205`; `…/🧪️tests/🔬️inference-jobs/🦀️.rs:196` | Report D: every `.inferences` declaration runnable, **not compiled, not run**. Roster: 74 of 75 plugins have no published component model (`editor-roster.json` summary). Most inferences are unverified against real guests. |
| 20 | Inference progress and events | `inference_events`; `job_get` (progress) | `MCP/💡️inference/📡️events-cancel-and-approval/🦀️.rs:11`; `MCP/🖥️ui/🦀️.rs:255` | yes / n/a / n/a | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:580` | Partial partials (report E: `complete: false`, 1 MiB cap): not run. |
| 21 | Inference cancel | `inference_cancel`; `job_cancel` | `MCP/🏠️workspace/💡️inference-facade/🦀️.rs:159`; `MCP/🖥️ui/🦀️.rs:264` | yes / n/a / n/a | `MCP/💡️inference/🧪️tests/🔬️on-demand/🦀️.rs:205`; `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:603` | Covered in tests, not compiled in this round. |
| 22 | Compute-on-demand (`inference_get` computes) | `inference_get` | `MCP/💡️inference/🔭️…/🦀️.rs:12`; report E | not verified / n/a / n/a | `MCP/💡️inference/🧪️tests/🔬️quick/🦀️.rs:110` | Report E: "not compiled, not run". |
| 23 | History read | `history_get`; `semio://artifact/{id}/history` | `MCP/🕰️history/🦀️.rs:47` | not verified / n/a / n/a | **none** (0 test refs for `history_get`) | Not live. Untested. |
| 24 | Undo and redo | `history_undo`, `history_redo` (require `undoToken`) | `MCP/🦀️.rs:333`, `:340`; `MCP/🏠️workspace/💡️inference-facade/🦀️.rs:209-214` | undo/redo tied to a token, so headless undo is not verified | none in the history tree (only `MCP/📣️notify/🦀️.rs:251-252`) | Gap: `history_undo` needs an `undoToken`. Contract says `history_apply` covers any edit, including humans' and earlier sessions, but undo does not. |
| 25 | Restore: `checkoutCheckpoint`, `revertToCommand` | `history_apply` verbs | `MCP/🕰️history/🦀️.rs:48` (dispatch), verbs in `MCP/🏠️workspace/🕰️artifact-history/`: 3 and 4 source refs | not verified / n/a / n/a | `checkoutCheckpoint`: **0**; `revertToCommand`: 1 | Report B: a whole-document replacement discards earlier checkpoints, so `checkoutCheckpoint` cannot restore them (store has no whole-snapshot event). Gap. |
| 26 | Checkpoints | `history_apply` verb `commitCheckpoint` | 4 source refs | not verified | 1 test ref | Partial. |
| 27 | Branches (alternatives) | `history_apply` verbs `createAlternative`, `switchAlternative` | 4 and 3 source refs | not verified | `createAlternative`: 2; `switchAlternative`: **0** | `switchAlternative` untested. |
| 28 | History filter | `history_apply` verb `setHistoryCommandFilter` | 5 source refs | not verified | **0** | Untested. |
| 29 | Conflicts | `conflict_resolve`, facet `conflicts` | `MCP/🕰️history/🦀️.rs:71`; `MCP/🏠️workspace/🕰️artifact-history/🦀️.rs:63` | not verified / n/a / n/a | `MCP/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs:155`, `:319` | Not live. Discard needs human approval (`:63`). Shell's conflict list: report C says `merge.resolveConflict` works through UI; `conflicts` facet not verified. |
| 30 | Approvals | `inference_approve`; destructive `ui_command` gate | `MCP/🖥️ui/🦀️.rs:142-156` (`ShellApprovals::require`) | gate on every shell | `MCP/🏠️workspace/…/🦀️` approval tests: not verified | Whether an agent can approve a destructive gate: the gate's `approve_input` needs a human approval handle; the human-only path in the shell UI: not verified. |
| 31 | Hub state | resources `semio://workspace`, `semio://workspace/scopes/{space}/{doc}/…` | `MCP/🏠️workspace/🔗️remote/🧩️pair/🦀️.rs` (subscribe refs); hub code in `MCP/🏠️workspace/🤝️hub-relay/` | partial (hub only) / not verified / not verified | `MCP/🏠️workspace/🧪️tests/🔬️quick/🔐️authenticated-hub-workspace/🦀️.rs:88-103` (inference only) | Hub state tests for the shell side: not verified. |
| 32 | Settings (locale, theme, preferences) | `ui_state` reads `uiLocale`, `uiThemeId` (`MCP/🖥️ui/🦀️.rs:488-489`); no settings tool or resource | none (grep `setting`: 0 non-test hits in `MCP/`) | not verified / not verified / not verified | none | **Gap.** No route to read or set user settings. Whether `ui_command` sets locale/theme: not verified (capability list is in `semio_os_shell`, outside scope). |
| 33 | Events and subscriptions | MCP protocol `subscribe`; `ToolResourceEffect` rows in `MCP/📣️notify/🦀️.rs` | `MCP/🧭️protocol/🎯️mcp-server/🦀️.rs`, `MCP/📡️stdio/🚪️gateway/🦀️.rs` (subscribe refs) | not verified | `MCP/📣️notify/…` tests: not verified | Not verified end to end. Whether an agent receives change notices for every artifact: not verified. |
| 34 | Cancellation of jobs | `job_cancel`, `action_cancel`, `inference_cancel` | `MCP/🖥️ui/🦀️.rs:264`; `MCP/🦀️.rs:305` | yes / n/a / n/a | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:603`; `action_cancel`: **0** | `action_cancel` untested. |
| 35 | Conversation with the agent | `conversation_reply`; resource `semio://ui/agent-messages` | `MCP/🖥️ui/🦀️.rs:345`, `:389` | yes / yes (`R/…/🧱️elements/🤖️AgentApprovals/🟦️.tsx`, `💬️AgentChatPanel`) / not verified | `MCP/🖥️ui/🧪️tests/🔬️quick/🦀️.rs:912` | Covered in tests; WGPU chat: not verified. |

## Shell UI actions with no agent route (found)

1. **Keyboard nudges, Enter on a focused grip, cycle-selection, search, help.** Report G (lines 161-171) says these "do nothing instead of failing" and the shortcut map still lists them. Nudging needs a command that reads the current value from the document; no agent route exists. Source of the shortcut map: not verified (plugin crates, outside scope).
2. **Replacement approval** (`approveReplacement`, report B, sixth pass) is human-only by design. Agents get `approval.required`. Intentional, not a gap, but it has no agent-side completion path.
3. **Destructive shell commands** are gated (`MCP/🖥️ui/🦀️.rs:142-156`). The approval handle is human-issued; no agent route to complete it.
4. **Settings** (locale, theme, preferences): no tool and no resource (see row 32).
5. **Hover** state: no route found; not verified.
6. **Pointer and gesture input** (roster: 1101 input-audience actions, 814 chrome-audience actions, excluded from the agent-visible catalog). Report G says `view_apply` does not filter by audience, so these may be reachable; not verified in code.
7. **Panel navigation** `ui_reveal` and **dialog open** `ui_dialog_open` have no headless path (`MCP/🖥️ui/🦀️.rs:49`, `:101`), unlike `ui_command`.

## Gaps, most important first

1. **Deployed gateway lacks 8 of the 37 declared tools** (`view_get`, `view_apply`, `artifact_state`, `history_get`, `history_apply`, `conflict_resolve`, `ui_state`, `ui_command`). Control of editors through the live server is incomplete. Not verified whether the running binary matches the source.
2. **Nothing new was compiled or run.** Reports A, B, D, E, F have "not compiled/not run" statements; G has no type check; H has no publish run.
3. **74 of 75 plugins have no published component model** (`editor-roster.json` summary `pluginsWithoutModel: 74`). Inferences and headless editing against real guests are unverified for most editors.
4. **No tests** for `view_get`, `view_apply`, `transaction_*`, `action_cancel`, `checkoutCheckpoint`, `switchAlternative`, `setHistoryCommandFilter`.
5. **`history_undo`/`history_redo` need an `undoToken`**, so earlier or human edits cannot be undone through them; only `history_apply` covers those (`MCP/🦀️.rs:333`, `:340`).
6. **Whole-document replacement** (`LoadDocument`) discards earlier checkpoints, so `checkoutCheckpoint` cannot restore prior states (report B, fifth pass).
7. **No settings route** (locale, theme, preferences) beyond read-only `uiLocale`/`uiThemeId` in `ui_state`.
8. **`ui_focus`, `ui_reveal`, `ui_dialog_open` fail without an attached shell** (`MCP/🖥️ui/🦀️.rs:40`, `:62`, `:107`), so focus and dialogs are not headless.
9. **Drafts and notices** are not `artifact_state` facets (contract list); only `view_get` carries drafts, and no notices route was found.
10. **Shell keyboard actions with no route** (nudge, grip Enter, cycle-selection, search, help), per report G.

## Not verified

- Shell capability list (`shell_capabilities()`, imported at `MCP/🖥️ui/🦀️.rs:10` from `semio_os_shell`) and the shared executor fixture `OS/🖥️shell/🧪️tests/🧫️executor-cases/🔣️.json`: outside the allowed search scope.
- Plugin crates' viewport actions, pointer and gesture routes, and hover state: outside scope or not checked.
- Whether the running gateway binary matches the source (live list is 29 tools, source declares 37).
- Report C's Rust compile round (`report-C.md:239`) and the TypeScript results it cites were not re-run.
- Report F's Note export fix and report E's paging claims: not run.
- Resource subscription delivery end to end.
- Hub behaviour beyond the inference tests.
- Report B and report C disagree on WGPU: B says the WGPU bridge answers only read commands for artifacts (`R/…/🌉️ProgramBridge/…/📖️reads.rs:22`); C says WGPU executes shell commands (`R/…/🚰️shell-frame-pumps/🦀️.rs:283`). Both exist, so the WGPU artifact-verb path is partial; not verified further.

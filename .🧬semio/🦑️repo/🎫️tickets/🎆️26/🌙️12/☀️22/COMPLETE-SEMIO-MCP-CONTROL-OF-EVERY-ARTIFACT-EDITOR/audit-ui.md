# 🔎️ audit-ui: what MCP can read and set of the editor UI

Read-only audit. No source edited, no build run, no git command run. Line numbers are from the working tree as read on this date.

Path aliases (repo-relative):
- `MCP` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`
- `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`
- `SHELL` = `OS/🖥️shell`
- `EL` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements` (React shell and WGPU shell)
- `MAN` = `🧰️framework/🔨️modules/🛂️manifest`
- `SAMPLES` = `✏️s/🔌️plugins`

## 1. Tools and resources today

Tools (`MCP/🖥️ui/🦀️.rs`, registered at 171–206):

| Tool | Sends | Returns | Code |
|---|---|---|---|
| `ui_focus` `{windowId?}` | `focusWindow` | `{ok, windowId}` | 27–41 |
| `ui_reveal` `{anchor, path[]}` | `setPanelVisible(true)` then `setPanelPath` | `{ok, anchor, path}` | 43–66 |
| `ui_dialog_open` `{dialogId, args?}` | `openDialog` | `{ok, dialogId}`; shell refusals mapped at 82–93 | 68–107 |

There is no close-dialog, close-panel, hide-panel, or close-window tool. `ui_reveal` always sets visible to true (`🖥️ui/🦀️.rs:50–53`).

Resources (`MCP/🖥️ui/🦀️.rs`):
- Listed always, in every tier: `ui_resources` 447–486, with the comment at 442–446 saying presence never depends on tier.
- `semio://window` and `semio://window/{id}`: `{activeWindowId, windows[], panels{left,right,top,bottom}{visible,size,path}}`. `windows` is built from `extraWindows` only (322–340). The base window is not listed; it appears only as `activeWindowId`.
- `semio://ui/active-context`: `revision, activeWindowId, activeToolId, activeUtilityByWindow, activeExampleId, openWithFocusRole, activeTutorialId, uiLocale, uiThemeId` (357–371).
- `semio://ui/selection` and `semio://ui/selection/{windowId}`: `revision, selectedConflictId, activeWindowId, activeToolId, windowId, selectionStatus, untrusted{instanceId, artifactRef?, capture}` (383–432). The capture is the guest's own `readLocalInteraction` answer.
- `semio://ui/agent-messages`: drains the chat queue (521 onward).
- Every shell-state read goes through `full_shell_state` (293–305), which decodes the last full `ShellState` frame as raw JSON.

Headless and bare modes:
- Bare (`--no-bridge`, no bridge slot): every UI tool and read returns `PLUGIN_UNAVAILABLE` from `bridge_not_running_error` (`MCP/🖥️ui/🪢️shell-command-dispatch/🦀️.rs:43–62`).
- Bridge up, no shell dialed in: `no_shell_attached_error` (`…/🦀️.rs:64–68`), retryable.
- Shell attached, no full snapshot yet (only patches so far): `PLUGIN_UNAVAILABLE`, "has not published a ShellState snapshot yet" (`MCP/🖥️ui/🦀️.rs:299–305`), retryable.
- Artifact tools still work headless. Only UI state is missing.

## 2. What the shell publishes, and what reaches MCP

- The shell's `ShellState` schema (`SHELL/🧬️schema/🔣️.json:1825`) has more than MCP projects: `shellLayout`, `dockOverride`, `dialogStack`, `searchOpen`, `findOpen`, `mobilePanelPath`, `mobilePanelVisible`, `commandPanelExpanded`, `activeSession`, `transientNotice`. No resource exposes any of these.
- `uiLocale` and `uiThemeId` exist in the React state (`EL/🐚️Shell/🗃️state-shapes/🟦️.ts:191–193`, set at `🕹️shell-store/🟦️.ts:154–156`) but not in the Rust/JSON `ShellState` schema. This is schema drift.
- `read_selection_resource` falls back to `observedWindows` and `selectionRoutesByWindow` (`MCP/🖥️ui/🦀️.rs:373–381`). No shell publishes either field (a grep of `OS` and `EL` finds none). That fallback is dead code.
- The React shell sends `buildShellStateFrame` at welcome and after each applied command (`EL/🔗️AgentBridge/🔸️part2/🟦️.tsx:85,97`).
- The WGPU shell decodes only `focusWindow`, `setPanelPath`, and `setPanelVisible`, and the last is acknowledged without effect. Any other command is refused by name (`EL/🔗️AgentBridge/🎯️targets/🧊️wgpu/🧠️bridge-state-and-dialer/🦀️.rs:226–242`). So `ui_dialog_open` fails on WGPU.
- The WGPU shell never publishes a `ShellState`. `publish_observed_shell` (same file, 261) has no caller. So every `semio://window*`, `active-context` and `ui/selection` read fails on a WGPU shell.
- The WGPU shell does answer `readLocalInteraction` (`…/🦀️.rs:340–346`).
- Camera and viewport appear in no shell field and no resource.

## 3. Plugin-held state: selection, camera, tool

Ownership, by state:
- **Active mode, tool, utility (shell-owned).** `ShellState` holds `activeToolId` and `activeUtilityByWindow`. The shell handles `setActiveTool` and `setActiveUtility` (`SHELL/🧬️schema/🛰️capabilities/🦀️.rs:105–165`). The framework registers them as View actions, not in the palette (`MAN/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs:15,27`). Their audience is therefore Chrome (`MAN/🕹️actions/🎯️audience-and-execution/🦀️.rs:43`). The catalog publishes only Agent audience (`MCP/🗂️catalog/🪪️capability-identity/🦀️.rs:192,217`; `MCP/🗂️catalog/🟦️.ts:15,74`). So MCP cannot set them.
- **Plugin view state.** The host pushes `ResolvedPluginViewState` into every guest call: `activeToolId` (28), `activeUtilityByWindowId` (26), `focusedWindowId` (47), `windowInstances` (49), opaque `panelJson` (33), in `MAN/👁️view-state-and-public-invocation/🟦️.ts:20–72`. The guest does not own tool or utility.
- **Selection (guest-owned, mirrored by shell, ephemeral).** The shell keeps a local-interaction store outside `ShellState` (`EL/🏛️ShellHost/🧩️shell-core-state/🟦️.ts:222–224`). Its contract is `LocalInteractionState {selection, activeMode, activeGranularity}` per domain (`🧰️framework/🔨️modules/📡️replication/📡️wire/🏠️local-interaction/🟦️.ts`). The guest answers `readLocalInteraction` (`EL/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:292–307`). The note plugin reads it via `interaction.selection(…)` (`SAMPLES/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:255`). It is not in the document.
  - Read: yes, generically per instance (`MCP/🐚️channel/🦀️.rs:266`, used at `MCP/🖥️ui/🦀️.rs:383–432`).
  - Write: none found. Interaction actions are `Input` audience (`MAN/🕹️actions/🎯️audience-and-execution/🦀️.rs:42`) and are not published.
- **Note marquee (shell utility).** `selectMarquee` is a utility (`SAMPLES/🗒️note/…/✏️editor/🦀️.rs:543`). It is shell-owned and not MCP-settable.
- **Camera (persisted-local window config).** CAD's `setCamera` is a plugin command (`SAMPLES/📐️cad/🗿️artifacts/📐️cad/…/✏️editor/🎮️commands/🎥️camera/🦀️.rs:21–30`). It emits a `WindowConfigMutation` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs:58–61`). The write path is probably the agent command route, but no committed CAD descriptor lists `setCamera`, so this is inferred. Read: none. The store's `ReadWindowConfigs` frame exists (`MCP/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs:27–28`) but is not projected to MCP.

Generic path that would work for ANY plugin:
- Tool and mode state, plus all other shell chrome: forward `ShellCommand` JSON through `dispatch_shell_command` (`MCP/🖥️ui/🪢️shell-command-dispatch/🦀️.rs:99`), with the variant list from `shell_capabilities()` (`SHELL/🧬️schema/🛰️capabilities/🦀️.rs:165`). MCP never calls `shell_capabilities()`.
- Selection read: already generic, keyed by instance (`MCP/🐚️channel/🦀️.rs:266`). Selection write needs a new guest-directed app command. None exists.
- Camera read and write: a generic `window-config` read plus the plugin's command route.

## 4. Human UI actions with no MCP tool

| Human action | Shell command | MCP tool |
|---|---|---|
| Open/spawn window, split, move | `setExtraWindows`, `setShellLayout`, `setDockOverride`, `resetDock` | none |
| Close window | (only via `setExtraWindows`) | none |
| Hide panel | `setPanelVisible(false)` | none (`ui_reveal` forces true) |
| Panel size | `setPanelSize` | none |
| Switch tool or utility | `setActiveTool`, `setActiveUtility` | none (Chrome audience) |
| Close dialog | `closeDialog` | none |
| Open dialog | `openDialog` | `ui_dialog_open` (fails on WGPU) |
| Search or find open | `setSearchOpen`, `setFindOpen` | none |
| Example, tutorial | `setActiveExample`, `setActiveTutorial` | read only |
| Mobile panel | `setMobilePanelPath`, `setMobilePanelVisible` | none |
| Window title | `setWindowTitle` | none |
| Set selection | none in shell (guest Input) | none |
| Set camera | plugin-specific CAD command | plugin command only, no generic path |
| Locale, theme | `setUiThemeDraft` (draft only); no locale command found | read only, React only |
| Focus window | `focusWindow` | `ui_focus` |
| Reply in chat | n/a | `conversation_reply` |

## 5. Prior work, checked against source

- `window-selection-audit.md` says `semio://ui/selection` does not report per-artifact selection. **Stale**: it now reads the per-instance capture (`MCP/🖥️ui/🦀️.rs:383–432`).
- `selection-projection-audit.md` says the shell has no local-interaction read. **Stale**: it exists (`EL/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:292`; `MCP/🐚️channel/🦀️.rs:266`).
- `selection-projection-audit.md` says the WGPU selection route is not implemented. **Stale**: WGPU answers `readLocalInteraction` (`EL/…/🧠️bridge-state-and-dialer/🦀️.rs:340–346`). It still publishes no `ShellState`, so the selection resource fails on WGPU anyway.
- The "WGPU publishes no ShellState" claim **still holds** (`…/🦀️.rs:261`, no caller).

## 6. Not checked

- No runtime test, no live shell or MCP run. Everything above is from reading source.
- Scope definitions for `ui.control` and `ui.observe` (the `🖥️ui` registration uses `ui_focus_capability`, declarations not read).
- How the guest's `interaction` capture is produced, and whether any app-command kind sets selection. Only the AppCommand variant names were read.
- Puzzle and CAD selection and engagement routes. Only grep-level look.
- The full React `ShellHost` command handling and reducer for all 56 variants.
- Whether `artifact_open` and `artifact_create` change windows or panels.
- Locale and theme preference storage, and any setter outside `ShellCommand`.
- `activeModeId` changes (mode switch), which I did not find as a shell command.
- Whether `puzzle3d` engagement routes (README.md:101) are published to agents.
- The HTTP transport bridge path, beyond the bridge-slot logic.

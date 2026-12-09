# Semio plugin window model: API reference and raster mapping

Read-only research. Nothing was edited or built.

**Path prefixes used below (all absolute):**
- `FW` = `/Users/ueli/Documents/semio/🧰️framework`
- `PLUG` = `FW/🛍️products/💻️os/🔨️modules/🔌️plugin` (plugin runtime, builders, `ArtifactApp` trait)
- `MAN` = `FW/🔨️modules/🛂️manifest` (declaration types: ToolDefinition, UtilityDefinition, CommandDefinition, ActionDefinition, WindowKindDefinition, ModeDefinition, ViewModel)
- `RA` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `ED` = `RA/✏️editor` (raster editor app); `VW` = `RA/👁️viewer` (raster viewer app)
- `TK` = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-RASTER-UI-WITH-THE-SEMIO-WINDOW-MODEL`
- `SH` = `FW/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements` (React shell)

The raster declaration types are imported by apps as `semio_plugin::X`. I did not confirm the re-export chain from `MAN` to `semio_plugin`.

## Discrepancy in the ticket notes

`TK/raster-app-tools.md` opens with "Composite alone registers the pan utility." The code contradicts that: `panCanvas` is wired to both windows.
- Editor: `ED/🔌️app-assembly/🦀️.rs:263-264` calls `.window_kind_utilities(composite::...)` and `.window_kind_utilities(navigator::...)`.
- Viewer: `VW/🧱️command-and-manifest/🦀️.rs:61-62` does the same.

The same note's later sentence says "declared for both Composite and Navigator." The first sentence should be corrected.

## 1. Mode-wide tools

**Declaration** (`ED/🔌️app-assembly/🦀️.rs:249-257`):
```rust
.tool(semio_plugin::ToolDefinition { id: "paintBrush".into(), label: LocalizedLabel::native("Brush", "Pinsel"), icon_id: "paintbrush".into(), keys: Some("b".into()), run: None })
```
Nine tools are declared: selectLayers (v), selectMarquee (m), selectEllipse, selectLasso (l), selectWand (w), paintBrush (b), paintEraser (e), paintBucket (g), sampleColor (i).

**Struct** (`MAN/🕹️actions/🧰️utilities-commands-and-tools/🦀️.rs:206-219`): `ToolDefinition { id, label: LocalizedLabel, icon_id: IconName, keys: Option<String>, run: Option<ToolRunDefinition> }`. The doc comment says exactly one tool is active per app and activation is host-owned `ViewModel.active_tool_id`, never a document field. Live options come from `ArtifactApp::tool_measures` keyed by tool id (`PLUG/⚛️reactor/🔌️app/🦀️.rs:562`).

**Builder**: `PLUG/🏗️builder/🧩️app/🎬️actions-commands-and-tools/🦀️.rs:214` (`pub async fn tool(mut self, tool) -> Self`, pushes into `self.tools`).

**Mode membership**: `ModeDefinition.tools: Vec<ToolRef>` (`MAN/🧱️app-surface/🎛️modes-and-non-empty-vec/🦀️.rs:19`). Raster edit mode uses a constant list (`ED/🎭️modes/✏️edit/🦀️.rs:11`, `RASTER_TOOLS: [&str; 9]`) and maps it at line 16 with `ToolRef::from`.

**Shell resolution**: `resolveModeTools` in `FW/🔨️modules/🎯️action-bus/🟦️.ts:130-146` returns tools in declared mode order, with no orphan fallback.

**Shortcuts**: `keys` is stored on the declaration only. I found no TS consumer of `tool.keys`, so tool-shortcut dispatch is unverified. The keyboard path I did trace is command keybindings (below).

## 2. Window utilities and per-window active state

**Declaration**: `ED/🔌️app-assembly/🦀️.rs:258-264`:
```rust
.utility(UtilityDefinition { category: Some(UtilityCategory::Utilities), allows_actions_while_active: true, ..UtilityDefinition::new("panCanvas", LocalizedLabel::native("Pan", "Verschieben"), "hand") })
.window_kind_utilities(composite::RASTER_PLAY_WINDOW_COMPOSITE, vec!["panCanvas".into()])
.window_kind_utilities(navigator::RASTER_PLAY_WINDOW_NAVIGATOR, vec!["panCanvas".into()])
```
- `UtilityDefinition` is at `MAN/🕹️actions/🧰️utilities-commands-and-tools/🦀️.rs:14-44`. `allows_actions_while_active` (line 38) defaults to false. Icon is `icon_id` (line 18).
- `WindowKindDefinition.utilities: Vec<UtilityRef>` (`MAN/🧱️app-surface/🪟️window-kinds-and-panels/🦀️.rs:28`) and `initial_utility_id` (line 32). The builder fills these after the fact: `PLUG/🏗️builder/🧩️app/🪟️window-kinds-and-panels/🦀️.rs:106-118`.
- The composite definition declares `utilities: Vec::new()` (`ED/🎭️modes/✏️edit/🪟️windows/🖼️composite/🦀️.rs:40`). The assembly supplies the list.
- Initial utility: the editor composite has `initial_utility_id: None` (`composite/🦀️.rs:28`). The viewer sets `.window_kind_initial_utility(composite::..., "panCanvas")` (`VW/🧱️command-and-manifest/🦀️.rs:63`). A new editor composite starts with nothing armed.

**Per-window state** (`MAN/🖼️view-model/🦀️.rs`, struct at line 24):
- `active_utility_by_window_id: OrderedMap<Option<String>>` (line 37). The host sends the full map on every refresh; a `null` entry is an explicit clear.
- `active_utility_id: Option<String>` (line 43). A per-call overlay for the `window_id` targeted by this render or action.
- `window_id` (line 109) and `window_instances: Vec<ViewWindowInstance>` (line 114).

**Read during render**, `ED/🖥️app/🦀️.rs:501-504`:
```rust
let active_utility = view_state.active_utility_id.as_deref().or(view_state.active_tool_id.as_deref()).unwrap_or("selectLayers");
```
- The utility wins. If none is armed, the mode tool is used. The default is `selectLayers`.
- The result goes to `composite::render` (line 510) and `navigator::render` (line 512). Both call `raster_scene(..., active_utility, ...)` (`ED/🧰️scene-helpers/🦀️.rs:70-78`), which sets `scene.active_utility`.
- The viewer's equivalent is `VW/🧭️navigation/🦀️.rs:42-44`.

**Shell side**:
- Per-window armed utility is stored in shell state (`SH/🐚️Shell/🕹️shell-store/🟦️.ts:130`, `actionPane.activeUtilityByWindowId`).
- `resolveUtilityNodes` (`SH/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx:105-124`) takes `activeUtilityByWindowId[windowId]`, tags each `setActiveUtility` descriptor with `windowId`, and falls back to `initialUtilityId` when the register is `undefined`.
- `utilityBarNode` (`SH/🛠️ShellHelpers/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx:100`) renders `<UtilityTree id={`ui.utilities.${windowId}`}>`.
- The action id is the constant `setActiveUtility` (`FW/🔨️modules/🛂️manifest/🔘️definitions-action-ids-and-shell-brand/🟦️.ts:55`). The tool equivalent is `setActiveTool` (line 58).

## 3. Commands (app-wide) vs window actions

**Command**: `CommandDefinition` at `MAN/🕹️actions/🧰️utilities-commands-and-tools/🦀️.rs:63-83`. Fields: `id, label, category, icon_id, kind: ActionKind, args, keybindings: Vec<PlatformKeybinding>, in_palette: bool (line 78), semantics`.
- Declared on the app via `.command()` (`PLUG/🏗️builder/🧩️app/🎬️actions-commands-and-tools/🦀️.rs:159`), `.mutation_command()` (line 170) and `.shell_command()` (line 180).
- Declared on a mode via `ModeDefinition.commands` (`MAN/.../modes-and-non-empty-vec/🦀️.rs:26`). These are active only while that mode is active.
- Raster helper: `ED/🔌️app-assembly/🦀️.rs:95-97` sets `in_palette: false`. Examples: `recenterComposite` (line 148, category `view`, `ActionKind::View`), `paintStroke` (line 150, `Mutation`), `setBrushSize` (line 193, `View`).

**Window action**: `ActionDefinition` at `MAN/🕹️actions/📇️action-definition/🦀️.rs:12-39`. Fields include `kind` (line 16), `keys` (25), `in_palette` (28), `category` (31), `staging` (22).
- Declared on `WindowKindDefinition.actions` (`MAN/.../window-kinds-and-panels/🦀️.rs:24`).
- Raster composite (`ED/🎭️modes/✏️edit/🪟️windows/🖼️composite/🦀️.rs:35-39`) declares `setCamera`, `setCameraZoom`, `setCompositeViewport`, `setSelectionMerge`. All are `ActionKind::View`, `in_palette: false`, `interactive_job: Migrated`.
- Raster navigator (`.../🧭️navigator/🦀️.rs:42-46`) declares `setCamera` and `setCameraZoom`.

**Kinds** (`MAN/🕹️actions/🗂️action-kind-and-capability-vocabulary/🦀️.rs:13-28`): `Mutation` (VCS edit with inverse), `View` (ephemeral window or session state, logged but never a VCS edit), `History`, `Clipboard`, `Shell`, `Interaction`.

**Addresses**:
- `CommandAddress { owner: CommandOwnerAddress, command_id }` (`MAN/🧭️address/🦀️.rs:159-163`). Owner is `Os | Plugin | App | Mode`.
- `ActionAddress` (`MAN/🧭️address/🦀️.rs:91`) is window-instance owned.
- Dispatch: `handle_action_invocation` for window actions (`PLUG/⚛️reactor/🔌️app/🦀️.rs:299`), `handle_command` for commands (line 305).

**Descriptor**: `ActionDescriptor { controller_id, action, args }` (`FW/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🎬️action-and-presence/🦀️.rs:12-18`). It carries no window id. The window comes from `ViewModel.window_id` at dispatch. Raster's retained routing reads it this way (`ED/🖥️app/🦀️.rs:301-318`).

**Bridge**: `ED/🔁️action-bridge/🦀️.rs:109` (`command_from_action`) maps window-action names into the closed `RasterCommand` channel: `recenterComposite` (line 137), `setSelectionMerge` (138), `setCamera` (147), `setCameraZoom` (148).

**Publication**: `ED/🎮️commands/🎯️set-selection-merge/🦀️.rs:13-16` returns `Err("raster-selection-merge-requires-retained-work")`. The write happens only through the retained reducer. `ED/🧵️retained-commands/🦀️.rs:114` lists `setSelectionMerge`, `recenterComposite`, `setCompositeViewport`, `setCamera` and `setCameraZoom` on the `WindowConfig` publication lane.

**`targetWindowId`**: used only by `recenterComposite`.
- Payload: `VW/🧱️command-and-manifest/🦀️.rs:20` (`ViewerRecenter { target_window_id, x, y }`).
- Routing: `ED/🖥️app/🦀️.rs:305-308` requires the origin to be the Navigator, then returns `payload.target_window_id` as the Composite to write.
- Shell dispatch: `SH/🖌️Paint2dHost/🟦️.tsx:292` (`dispatch("recenterComposite", { targetWindowId: scene.compositeWindowId, x, y })`).
- Native WGPU dispatch also sets `targetWindowId` (`SH/⚙️EngineCanvas/.../🖌️paint2d/🦀️.rs:429`).

**Command keybindings (TS)**: `SH/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx:150-170` (`handleCommandKeydown`) skips entries with `!inPalette` (line 156) and matches `commandKeybindingChords`.

## 4. Per-window options and config

**Options on the kind**: `WindowKindDefinition.options: WindowOptions` (`MAN/.../window-kinds-and-panels/🦀️.rs:20`). `WindowOptions { measures: Vec<WindowMeasure>, engagement: WindowEngagementSlot }` is at `FW/.../window-engagement/🦀️.rs:201-208`.
- Raster composite uses `WindowOptions::default()` (`composite/🦀️.rs:34`), so no static measures or engagement.
- Measures are dynamic instead. `ArtifactApp::window_measures` (`PLUG/⚛️reactor/🔌️app/🦀️.rs:558`) is implemented at `ED/🖥️app/🦀️.rs:460-470`. It returns the composite selection-merge measure when `active_window_kind_id` is the composite, plus a zoom measure.
- Selection-merge measure (`ED/🎭️modes/✏️edit/🪟️windows/🖼️composite/☑️options/🎯️selection/🦀️.rs:8-25`): `WindowMeasure::Select { id: "raster-selection-merge", value, items: replace/add/subtract/intersect, on_change: raster_measure_action("setSelectionMerge") }`.

**Per-instance store**:
- Trait `WindowConfigOwner` (`PLUG/🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs:9-37`). Associated `WINDOW_KIND_ID` (line 10), `SCHEMA` (11), `MAXIMUM_PUBLICATION_BYTES` (12), `State` (13), `Mutation` (14), `build_retained_edit` (28).
- Registry `WindowConfigOwnerRegistry` (`PLUG/.../🧭️owner-registry/🦀️.rs:10-25`), keyed by window kind id.
- The addressed-mutation constructor is `WindowConfigMutation::of::<Owner>(window_id, mutation)`. Raster's version is `ED/🎭️modes/✏️edit/🪟️windows/🖼️composite/🎚️config/🦀️.rs:13-20` (`addressed`). It checks that the instance exists and has the Composite kind.
- Registration: `composite/🎚️config/🦀️.rs:8-11`. Editor hook: `ED/🖥️app/🦀️.rs`, `fn register_window_config_owners`. Viewer: `RA/👁️viewer/🦀️.rs:91`.

**Raster state struct**: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧭️navigation/🦀️.rs`
- `RasterCompositeWindowConfig` (lines 8-21): `viewport: Viewport2d {x, y, zoom}`, `selection_merge: String` (default `"replace"`), `viewport_width`, `viewport_height`, `camera_initialized`.
- `raster_navigation_owner!` macro (around line 272) implements `WindowConfigOwner` with `SCHEMA = "raster.composite-window.config"` and `MAXIMUM_PUBLICATION_BYTES = 4_096`.
- The mutation is `Set(RasterCompositeWindowConfigSet)` with sparse fields. It applies and reverses only the fields it sets, so unrelated windows and fields are preserved.

**Consumption at render**:
- Composite: `composite::render` takes `window.viewport` as `camera_json` and the merge string (`composite/🦀️.rs:59-65`). The merge is read at `ED/🖥️app/🦀️.rs:509` with `map_or("replace", ...)`.
- Navigator: `navigator/🦀️.rs:61-74` reads `linked: Option<&WindowConfigSnapshot>` via `snapshot.get::<RasterCompositeWindowConfigOwner>()` (line 64). The linked Composite comes from `linked_composite` (lines 22-28): the focused Composite, else the base instance, else the lowest id.

## 5. WindowEngagement

**Type** (`FW/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/🦀️.rs`):
- `WindowEngagement` (lines 135-160): `session_active`, `options: Option<Vec<WindowEngagementOption>>` (the quick-action row, lines 10-27), `input: Option<WindowEngagementInput>` (lines 32-57: `id`, `value`, `placeholder`, `on_change`, `on_submit`, `on_repeat_last`, `on_abort`), `control` (single) and `controls` (lines 115-121: Slider, Stepper, Ring, ToggleGroup, Select), `status` (lines 62-65), `possible_engagements` (lines 70-79, search suggestions), `requested_utility` (lines 127-130, a utility name plus a revision the shell applies once).
- `WindowEngagementSlot` (lines 167-180): `None | Some(WindowEngagement)`.
- `default_viewport_engagement()` (lines 182-193): one status row, text "Viewport".

**Sources**:
- Static: `WindowOptions.engagement` on the kind (lines 201-208).
- Dynamic: `ArtifactApp::window_engagements` (`PLUG/⚛️reactor/🔌️app/🦀️.rs:555`), keyed by window instance id. The default is empty.
- Raster declares neither. Its composite uses `window_measures` instead.
- Shell fallback, `SH/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx:548-552`: `byWindowId[windowId] ?? declaredEngagement ?? (isViewportSurface(surfaceKind) ? defaultViewportEngagement() : undefined)`. Whether a Paint2d surface counts as a viewport surface is unverified.

**Where it renders**: inside the window frame chrome, not the guest body.
- `FW/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx`:
  - Props (lines 61-68): `actionPane`, `engagement?: EngagementSpec`. The comment says it renders above the action pane inside the top-left Actions pane.
  - Pane open state (lines 223-225).
  - Quick-action chip when collapsed (lines 405-420, slot `window-engagement-quick-actions`).
  - Engagement pane (lines 421-441, `stackSlot="window-engagement-zone"`, `bodySlot="window-engagement-body"`). Line 441: `{engagement ? <Engagement {...engagement} /> : null}`.
- The input or search field is a separate overlay. `windowEngagementToSearchSpec` (`route-and-chrome/🟦️.tsx:573-595`) builds the top-middle `SearchSpec`, and Window slots it as `window-search-overlay`.
- Conversion: `windowEngagementToSpec` (`route-and-chrome/🟦️.tsx:554-571`), called from `SH/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx:126` (base windows), `:172` (extra instances) and `:83` (spawned sessions).
- React component: `FW/🔨️modules/🖱️ui/🧱️elements/🎮️Engagement/🟦️.tsx`. `EngagementSpec` is at line 137, props at 148, `Engagement` at 272, export at 336.
- Requested-utility handling: `SH/🏛️ShellHost/🎯️requested-utility/🟦️.ts:12-14`.

## 6. TS/React shell map

| Concern | Component or function | File |
|---|---|---|
| App tools, bottom-middle Tool branch | `buildToolTabs`, `buildToolTree` (`tool.<id>` leaves) | `SH/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx:566-600` |
| Tool resolution | `resolveModeTools` | `FW/🔨️modules/🎯️action-bus/🟦️.ts:130-146` |
| Tool consumer | `useMemo` building `resolvedModeTools` and `toolTabs` | `SH/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx:190-196` |
| Active tool state | reducer `SET_ACTIVE_TOOL` | `SH/🐚️Shell/♻️slice-reducers/🟦️.ts:149-150` |
| Active tool overlay on view state | `hostArmedViewContext`, `activeToolIdRef` | `SH/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx:237-241` |
| Per-window utilities | `resolveUtilityNodes` | `SH/🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx:105-124` |
| Utility bar | `utilityBarNode` renders `UtilityTree` | `SH/🛠️ShellHelpers/🪟️window-panes/🪛️utility-bar-options/🟦️.tsx:100` |
| Utility tree component | `UtilityTree` | `SH/🎛️UtilityTree/🟦️.tsx` |
| Window actions | `resolveWindowActions` (window kind actions, then app actions) | `FW/🔨️modules/🎯️action-bus/🟦️.ts:89-111` |
| Actions pane filter | `resolveWindowPaneActionsV1` (`inPalette` and panel-eligible) | `FW/🔨️modules/🎯️action-bus/🟦️.ts:118-124` |
| Actions pane | `windowActionPaneNode` | `SH/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx:183` |
| Commands | `buildCommandCategoryTabs`, `handleCommandKeydown` | `SH/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx:150-170` |
| Palette search | `inPalette` filter | `SH/📋️panel-hosting/🔸️search-items/🟦️.tsx:39-68` |
| Measures (options) | `windowMeasuresChrome` | `SH/🛠️ShellHelpers/🪟️window-panes/🎚️window-measures/🟦️.tsx:218` |
| Engagement | `Engagement` component, `Window` pane | see section 5 |

## Unverified or open items

1. Tool `keys` dispatch: no TS consumer found.
2. Editor composite has no initial utility, while the viewer arms `panCanvas`. Keep the difference in mind when reasoning about default pointer mode.
3. `ActionDescriptor` carries no window id. Window scoping depends on `ViewModel.window_id` at dispatch, which I traced only in raster.
4. The follow-up note `TK/raster-window-config-followup.md` reports a Navigator focus race and a zoom-before-camera issue. I did not verify either. `TK/📓️progress.md` says recenter authority now comes from the typed command, which I did not trace.
5. Nothing was compiled or tested. Test verdicts in the ticket notes are as reported there.
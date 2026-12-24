# 🧭️ Native shell parity audit: gesture keys, gesture bar, status and options line

Read-only audit (2026-12-22). No build, no cargo, no repo-modifying git command. Every claim is marked **read** (I opened the code) or **inferred** (from a read plus reasoning, not executed). Searches are listed per item so a "missing" can be re-run.

## Roots and abbreviations

- `R` = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`
- `SH` = `R/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging` (native shell staging, the chrome and input code)
- `KB` = `SH/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` (`handle_keyboard`, `handle_keyboard_async`, `handle_engagement_key`)
- `IS` = `R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` (`handle_key`, `board2d_key`)
- `IW` = `R/🎯️targets/🧊️wgpu/🎮️input-wire/🦀️.rs` (`key_action_from_dispatch`)
- `EK` = `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/⌨️keys/🦀️.rs` (`engagement_key_command`)
- `TSG` = `R/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts` (`resolveGestureKeyV1`)
- `TSH` = `R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` (`handleAppKeydown`, L95 to L150)
- `TSB` = `R/🧱️elements/🎛️gesture-bar/🟦️.tsx`
- `CHROME` = `SH/🍱️view-chrome/🧱️chrome-paint-and-navbar/🦀️.rs`
- `WA` = `SH/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs`
- `CMD` = `SH/🎹️commands/🧰️window-actions-and-commands/🦀️.rs`

## Summary table

| # | Item | Verdict | Main gap |
|---|------|---------|----------|
| 1a | Escape (running gesture, idle utility, tool) | partly | no `canvasEscape` action is dispatched; no select-with-cycle branch |
| 1b | Backspace / Delete while a gesture runs | missing | no running-gesture guard, no `gestureBack`; Delete can reach app keybindings |
| 1c | Tab / Shift+Tab (canvas cycle, entry line) | partly | chrome/window ring exists; no cycle flag, no `gestureNext`/`gesturePrevious`, no entry-line steps |
| 1d | Space tap vs hold | partly | hold-to-pan exists; no tap-on-release dispatch of a bound action |
| 1e | Drawing-surface focus representation | partly | per-surface retained focus exists; no `data-drawing-surface` role/flag |
| 1f | Typed entry line (engagement input) | partly | value, submit, abort, placeholder exist; no Tab/Shift+Tab stepping, no focus-stays-on-line rule |
| 2a | Gesture bar (touch) | missing | nothing in native; touch hooks exist only for world touch |
| 2b | Chrome button paint, hit-test, a11y | exists | copy `render_chrome_group` and `chrome_accessibility_nodes` |
| 2c | EN/DE labels for `ui.host.*` | missing | native table is `shell-vocab`; no `ui.host.*` keys |
| 3a | Status line (`engagements` status rows) | exists, partly | rows render, but no live politeness, no step strip |
| 3b | Utility step strip | missing | no painter |
| 3c | Polite live announcements for tool step | missing | polite nodes exist for other bands, not for the step text |
| 3d | Rail unfolding on arming a tool | missing | `setActiveTool` never touches `utility_bar_folded` |

Host-input patch (`T/host-input-1222.patch`): it is an Rust patch for the infinite-world scene bridge and world3d window kit. It adds `engagement_plane`, `engagement_drag`, `engagement_on_selection` and `engagement_session_active` (fields already present in the working tree, `♾️infinite/🌍️world/🌉️bridge/🎞️scene-bridge/🦀️.rs:396-398`, so it is at least partly applied, **read**). It does **not** add `engagement_gesture` or `engagement_cycle` (grep of the patch for `gesture|cycle` finds only one unrelated line, and grep of the framework tree for `engagement_cycle`, `engagement_gesture`, `gesture_cycle`, `gesture_running` returns 0 files, **read**). Without those two flags the native host cannot know a gesture or a Tab target exists, so the native key routing from the host-input contract has no input.

---

## 0. What the TypeScript reference does (the target)

### TSG: pure routing, `resolveGestureKeyV1` (`TSG:64-83`)

Signatures (**read**):
- `export function resolveGestureKeyV1(state: GestureKeyStateV1): GestureKeyDecisionV1` (`TSG:64`)
- `GestureKeyDecisionV1` kinds: `continue | native | swallow | dispatch | tap | cancel-then-disarm` (`TSG:56-61`)
- `GestureKeyStateV1` fields: `key, modified, running, utility, editable, entry, bound, declaresEscape, declaresBack, surface, cycle, previous` (`TSG:33-53`)
- Probes: `registerGestureProbeV1(windowId, probe): () => void` (`TSG:9`), `gestureWindowV1(windowIds): string | null` (`TSG:19`), `cycleWindowV1(windowId): boolean` (`TSG:24`), `drawingSurfaceWindowV1(target): string | null` (`TSG:29`)
- Entry line: `GESTURE_ENTRY_SELECTOR = '[data-slot="search"]'` (`TSG:91`), `entryWindowV1(target)` (`TSG:94`), `createEntryStepsV1()` with `previous/step/reset` (`TSG:100-107`)
- Pointer focus rule: `focusDrawingSurfaceV1` leaves a focused entry line alone (`TSG:86-88`)

Routing rules in order (**read**, `TSG:66-82`):
1. Editable target: Tab on the entry line with running or cycle is dispatched (`gesturePrevious` when Shift and running and previous, else `bound`, else native). Other keys go native unless running and Escape on the entry line.
2. Escape without modifiers and `declaresEscape`: running gives `canvasEscape` dispatch; a non-select utility gives `cancel-then-disarm`; cycle gives dispatch.
3. Running and Backspace or Delete without modifiers: Backspace with `declaresBack` gives `gestureBack`, otherwise `swallow`.
4. Tab on a surface with a modifier: native. Tab with `bound` on a surface with cycle: dispatch. Tab with `bound` otherwise: native.
5. Space without modifiers and `bound`: `tap`.

ShellHost wiring (**read**, `TSH:110-150`): computes `gestureWindowId`, `surfaceWindowId`, `entryWindowId`, `running`, `cycle`, `bound` (from `keybindings` with a `gesture*` action), then calls `resolveGestureKeyV1`. A `tap` is stored on `spaceTapRef` and fired on keyup (`TSH:145-148`).

### Fixture (language-neutral, usable from Rust)

- Path: `R/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json` (**read**)
- Shape: a JSON array of **31** rows, each `{ "name": string, "state": { key, modified, running, utility, editable, entry, bound, declaresEscape, declaresBack, surface, cycle, previous }, "expected": { "kind": string, "actionId"?: string } }` (**read**, first 4 rows and the count).
- Its TS test `R/🧱️elements/🏛️ShellHost/🧪️tests/⌨️gesture-keys/🟦️.test.ts` checks each row twice: once with `resolveGestureKeyV1`, and once with an independent SQLite decision table run by `bun:sqlite` (**read**). That is the "second implementation" pattern the CLAUDE.md asks for.
- Rust can include it as `include_str!` only by a relative path. The path is long: `../../../../../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json` from the Shell tree. The CLAUDE.md 256-character path limit applies. Prefer copying the TS fixture to `R/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json`, which is where the existing native fixture `⌨️native-keyboard-ring` lives, and point both TS and Rust at it. This is a suggestion, not verified against the limit for each machine.

### TSB: gesture bar (`TSB:71-109`)

- `GestureBarV1({ windowId, running, cycle, clear, surface })` (`TSB:73`), a `role="toolbar"` chip row shown only after touch input (`TSB:47-59` tracks `touchY`; `TSB:81` shows when there is a gesture or a clear action).
- Commands from `gestureCommandsOfActionsV1` (`TSB:9-15`): `cancel` (`canvasEscape`), `back` (`gestureBack`), `next` (`gestureNext`), `mirror` (`gestureMirror`), `done` (whatever Enter is bound to).
- "Add to selection" toggle (`TSB:98-100`, `aria-pressed`) and "Clear selection" (`TSB:101-105`).
- Labels: `useLabel("ui.host.gestureBar" | "ui.host.gestureAdd" | "ui.host.gestureClear")` (`TSB:77-79`).

---

## 1. Gesture keys

### 1.0 Native key pipeline (what exists)

Keyboard ingress:
- `key_action_from_dispatch(key, pressed)` (`IW:293-318`): maps DOM key names to `KeyAction`; Space becomes `Space(pressed)` on both edges (`IW:294-296`); everything else fires on keydown only (`IW:297-299`). Backspace, Delete, Enter, Escape, Tab, arrows, and single characters map here (**read**).
- `KeyAction` enum: defined in the crate `semio_ui_wgpu_input`, which I did not locate under `R` or `framework/🔨️modules/🖱️ui` by grep for `pub enum KeyAction` (one hit: `framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/📥️input/🦀️.rs`, not inspected in full). Treat its variant list as read only from its uses.

Ladder (**read**):
- `IS: handle_key` (`IS:219`): Space release clears canvas Space-held (`IS:221-223`). Text and table focus handlers run first (`IS:224-256`). Space press over a focused select or open context menu becomes `Space(true)` into `handle_keyboard_async` (`IS:257-263`). Otherwise Space press sets `space_pressed` and `set_canvas_space_held(pressed)` (`IS:264-269`). `board2d_key` handles Escape and Tab for board panes (`IS:177-198`). Then everything goes to `handle_keyboard_async` (`IS:283`).
- `KB: handle_keyboard_async` (`KB:389`): world3d gesture cancel gate on Escape (`KB:402-409`, uses `world_cancel_gate`, `KB:5-7`); chrome dialog (`KB:410-414`); retained rename (`KB:415-424`); Escape cancels canvas capture (`KB:425-429`); menu bar (`KB:430`); open context menu (`KB:433-448`); Enter or Space(true) presses the focused chrome control (`KB:449-454`); search/find Enter (`KB:455-466`); `handle_engagement_key` (`KB:467-469`); content field commit on Enter or Escape (`KB:470-478`); Escape dismisses dismissable layers and cancels a paint2d selection (`KB:479-494`); context-menu chord (`KB:495-505`); Shift+1/Shift+2 fit (`KB:506-514`); canvas keyboard under pointer (`KB:515-521`); then, only when `idle` (`KB:522`: no focused control, no overlay, no sync card, no dock drag): row focus (`KB:537-546`), shell hooks (`KB:547-580`), shell shortcuts (`KB:581-587`), command palette chords (`KB:588-610`), retained paint2d key (`KB:611-636`), retained keyboard focus dispatch (`KB:637-647`), idle Escape (`KB:648-661`), tool shortcut (`KB:662-674`), app keybinding (`KB:675-683`), undo/redo (`KB:684-694`); fallback `handle_keyboard` (`KB:695`).
- `KB: handle_keyboard` (`KB:77`, sync): Escape (`KB:81-104`); chrome tour (`KB:105-129`); keybinding capture (`KB:132-136`); shell shortcuts (`KB:137-143`); Tab keyboard ring (`KB:144-147`); sync card and check-in draft (`KB:148-203`); palette (`KB:204-248`); focused input Char, Backspace, Delete (`KB:249-261`).

Ring: `KB: advance_keyboard_ring(forward, input)` (`KB:749-777`): chrome stop sets `accessibility_focused_control_id` (`KB:768`), window stop sets the active window (`KB:770-775`).

### 1.1 Escape: PARTLY

- Running gesture: TS dispatches `canvasEscape`, keeps the tool (`TSG:74`). Native `handle_keyboard_async` calls `cancel_canvas_capture(input)` (`KB:425-429`), which calls `cancel_canvas_interactions` (`scene-input/🦀️.rs:734`, `KB:30-38`) and a pointer cancel. The tool stays (no `setActiveTool` in this path). **Missing:** no action is dispatched, so the app's own `canvasEscape` handler does not run (inferred: no `canvasEscape` string anywhere in native, **searched**: `grep -rl 'canvasEscape'` over `R` found 0 files).
- Idle with an armed utility: TS disarms the utility after a cancel (`TSG:75`). Native `KB:648-654` removes `active_utility_by_window` and refreshes UI. **Matches** (no cancel step, see above).
- Idle with an armed tool: native dispatches `setActiveTool` with `toolId: ""` (`KB:655-659`), matching TS `SET_ACTIVE_TOOL` with an empty id (the comment at `KB:300-303` says so).
- Select with a cycle target: TS dispatches `canvasEscape` (`TSG:76`). **Missing** (no cycle flag).
- Escape order: native world3d gesture gate first (`KB:402`), then cancel canvas capture, then dismissable layers. TS order: running, utility, cycle.

### 1.2 Backspace and Delete during a gesture: MISSING

- TS: Backspace with `declaresBack` gives `gestureBack`; otherwise both keys are swallowed (`TSG:78`, `TSH:110-150` fires it).
- Native: Backspace and Delete are only handled when `input.focused_id.is_some()` (`KB:256-257`), in `handle_keyboard`. There is no running-gesture check and no `gestureBack`. Searches: `grep -rl 'gestureBack'` over `R`: 0 files; `grep -rl 'swallow'` over the Shell tree: no gesture-related hits.
- **Inferred risk:** when a canvas gesture runs with no focused control, `idle` (`KB:522`) is true, so Delete reaches `match_app_keybinding` (`KB:676`, `SH/📄️docs/⌨️keyboard-and-palette/🦀️.rs:19`). The app's `deleteSelection` binding (the comment at `SH/📄️docs/⌨️keyboard-and-palette/🦀️.rs:12` names `delete,backspace`) would then run mid-gesture. TS says "Delete is dropped" (`host-input-1222.md`, Keys section). Not executed.
- Delete key name mapping: `KeyAction::Delete => "delete"` (`SH/🕹️input/🧰️window-actions-and-commands/🦀️.rs:32`), chord match `key_token == "delete"` (`SH/📄️docs/🧰️window-actions-and-commands/🦀️.rs:104`).

### 1.3 Tab and Shift+Tab: PARTLY

- Native Tab walks the chrome and window ring when nothing is editing and no palette is open and no dock drag (`KB:144-147`, `advance_keyboard_ring(!modifiers.shift, input)`). This is the framework's own focus order, not a canvas cycle.
- TS canvas Tab with `cycle` on a surface dispatches the bound gesture action (`TSG:80`). **Missing:** no cycle flag from the scene (searched: `engagementCycle`, `gestureCycle`, `engagement_cycle`, `gesture_cycle`: 0 files each). Note `board2d_key` handles Tab for board panes (`IS:177-198`, `board2d_key_into` at `R/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🎲️board2d/🦀️.rs:747`, Tab branch at `:754`), which is a different, pane-specific path (partly equivalent: "brush slot candidates").
- Entry line Tab and Shift+Tab (`gestureNext`, `gesturePrevious`, `entrySteps`): **missing** (0 hits for `gestureNext`, `gesturePrevious`; `createEntryStepsV1` has no native twin). Native `handle_engagement_key` does not handle Tab at all in the typed-line case (`EK:124-126` returns `None` for Tab unless viewport and no shift).

### 1.4 Space: tap versus hold: PARTLY

- Hold and pan: native `Space(true)` sets `set_canvas_space_held(true)` (`IS:257-268`), `Space(false)` clears it (`IS:221-223`). Pan reads it at `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs:508`, and the flag is defined at `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs:166-171`. **Matches** the hold part of "hold and drag pans".
- Tap: TS fires the bound gesture action on release unless the pointer was used (`TSG:81`, `TSH:145-148`). Native has no release-tap dispatch. Space release only clears the flag (`IS:221-223`). **Missing.**
- Space over a focused select or open menu is routed as a press (`IS:258-262`, `KB:449-454`). This is native-only behaviour.

### 1.5 Keyboard focus on a canvas: PARTLY

Native representations (**read**):
- Text or content focus: `input.focused_id` (`KB:249`, `KB:470`).
- Chrome ring focus: `self.input.accessibility_focused_control_id` (`KB:768`, reading `KB:754-756`, shown as a ring by `keyboard_focus_ring_rect`, `SH/🕹️input/⌨️keyboard-and-palette/🦀️.rs:387-393`, drawn at `SH/🗨️view-overlays/🧭️navbar-footer-and-overlays/🦀️.rs:444`).
- Retained surface focus: `retained_keyboard_focus() -> Option<(String, NodeId)>` (`SH/🚶️session/🖱️pointer-input/🦀️.rs:9`), used at `KB:415`, `KB:482`, `KB:612`, `KB:638`. `chrome_build.focused_retained_surface` is cleared on ring moves (`KB:767`).
- Active window: `self.windows.active_window_id` (`KB:355`, `KB:390`).
- **Missing vs TS:** no `data-drawing-surface` attribute or a "surface has focus" flag. TS treats a drawing surface as the Tab and Escape owner (`TSG:28-31`, `TSH:111`). Native gets the same effect from `retained_keyboard_focus` per surface (inferred). No searches found `drawingSurface` or `data-drawing-surface` in native (`grep` 0 files).

### 1.6 Typed entry line (engagement input): PARTLY

Exists (**read**):
- Dispatch: `KB:337-387` `handle_engagement_key`. It returns early unless the window has a `window_engagements` entry with an `input` line that is not disabled (`KB:358-363`). Draft = `engagement_inputs` or the line's `value` (`KB:364`). Surface classification: `Control`, `Viewport`, `Window` (the line itself, empty draft), or `Typing` (`KB:365-370`).
- Command: `engagement_key_command(session_active, draft, options, surface, overrides, event)` (`KB:373`, defined at `EK:92-131`). `Select(id)` picks an option action, `Draft(text)` calls the line's `on_change` with the value (`KB:379`), `Submit(text)` calls `on_submit` with the trimmed value (`KB:380`).
- UI: `build_window_search_ui` (`CMD:40-80+`): an `UiNode::Input` with the placeholder (`CMD:52`, falls back to `windowSearch.action` / `windowSearch.actionActive`), `on_change`, `on_submit`, `on_abort`, `on_repeat_last` (`CMD:72-74`), plus the possibles toggle (`CMD:80+`).

Missing vs TS (`TSH` and `host-input-1222.md` "entry line"):
- Tab sends `gestureNext` and keeps focus on the line: missing (see 1.3).
- Shift+Tab sends `gesturePrevious` after a stepped value: missing (`entrySteps` has no twin).
- "A press on a drawing surface does not take focus from the entry line": native `input.focused_id` is respected for dispatch (`KB:470`), but there is no pointer-focus rule that refuses to move focus off the line. Inferred, not tested.

Existing tests for this area:
- `EK` tests: `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/⌨️keys/🧪️tests/🦀️.rs`, which `include_str!`s the shared JSON fixture `../../../../../../🔨️modules/⌨️engagement-keys/🧪️tests/🧫️fixtures/🔣️.json` (**read**, `🧪️tests/🦀️.rs:5`). That fixture's top-level keys are `numbers, rankingOptions, ranking, keyOptions, keys` (**read**). The TS twin is `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️engagement-keys/🟦️.ts` with its test `🧪️tests/🟦️.test.ts` (**read** existence via `find`). This is the best existing example of a language-neutral fixture shared by Rust and TS.
- `EK` mod wiring: `#[path = "🧪️tests/🦀️.rs"] mod tests;` at `EK:198-200` (**read**).
- Shell tests that touch the same keyboard path: `SH/../🧪️tests/⌨️native-keyboard-ring/🦀️.rs` (fixture `R/🧪️tests/🧫️fixtures/⌨️native-keyboard-ring/🔣️.json`, **read**), plus `🧪️tests/🎡️wgpu-wheel-and-escape-routing`, `⌨️wgpu-shell-shortcuts-palette`, `🔬️wgpu-context-menu-keyboard`, `🔬️wgpu-shell-input/⌨️retained-pane-focus-and-keyboard` (**listed**, not opened).
- In-module test: `KB:9-20` (`world_cancel_gate_tests`, includes `🔣️cancel-gate.json` next to `KB`; existence not checked).

---

## 2. Gesture bar for touch

### 2.1 Does anything exist natively? MISSING

- Searches (all over `R`, `*.rs`): `gestureBar`, `gesture_bar`, `GestureBar`, `gestureAdd`, `gestureClear`, `ui.host.gesture`, `touchAddsToSelection`, `touch_adds`, `gesture-add`: **0 hits each**. The word `additive` appears in 5 files but none is about touch selection (not inspected individually).
- Touch input does exist for world3d: `IS` references touch (`R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🖐️world-touch/🦀️.rs`, plus `IW` and `🫧️surfaces/🧬️component/🦀️.rs`). Those files feed the scene, not a bar. Whether a long-press or touch context menu exists was **not** checked file by file.
- TS gesture-bar test exists: `R/🧱️elements/🎛️gesture-bar/🧪️tests/` (directory exists; contents not opened). TS also has `R/🧱️elements/🌐️World3dHost/🧪️tests/🎛️gesture-bar` and `R/🧱️elements/📐️Canvas2dHost/🧪️tests/🎛️gesture-bar` (**listed**).

### 2.2 How native chrome buttons/toolbars are painted, hit-tested and exposed (one example to copy)

- Paint and hit in one call: `pub fn render_chrome_group(draw, atlas, icons, input, theme, rect, items: &[ChromeGroupItem], register_hits: bool)` (`CHROME:824`). It draws the background (`CHROME:836-841` in `draw.push_solid`), icon (`CHROME:847`), and registers each item's hit rect with `input.register_hit(HitTarget { rect, event: None, control_id: Some(item.control_id), kind, ... })` (`CHROME:858-861`, **read**).
- Item struct: `ChromeGroupItem { control_id, icon_id, label, active, disabled, kind }` (constructed at `CHROME:662-668` in `paint_window_utilities_step`, **read**).
- **Caveat (read):** the label text draw in `render_chrome_group` is inside `#[cfg(any(test, feature = "testkit"))]` (`CHROME:~838-845`). So in a production build this helper does not paint item labels. The production label path was not traced; treat this as a gap to check before copying.
- Accessibility: `chrome_accessibility_nodes(&mut self, hits)` (`SH/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs:~188-240`). It builds `AccessibilityProjectionNode { key, role, label, description, pressed, selected, focusable, ... }` from every hit with a `control_id`, using `with_chrome_control_names` (`SH/🕹️input/🎨️theme-file-import-and-accessibility/🦀️.rs:299`) for the name table and `humanize_control_id` as fallback (`SH/🕹️input/🧾️panel-records/🦀️.rs:11`), and `aria-keyshortcuts` from `chrome.shortcut_table()` (**read**).
- Smallest existing example for a new bar: `paint_window_utilities_step` (`CHROME:652`) plus `render_chrome_group` (`CHROME:824`) plus the names registered through `with_chrome_control_names`. Tests in the same style: `SH/../🧪️tests/🔬️wgpu-shell-chrome-parity/🎯️focus-row-control/🦀️.rs` (**listed**).

### 2.3 EN/DE labels: where the native table lives

- Native chrome copy: `pub fn shell_chrome_string(key: &'static str, is_de: bool) -> &'static str` (`R/🎯️targets/🧊️wgpu/📖️shell-vocab/🦀️.rs:61`). Its doc (`:55-60`) says it resolves chrome copy from this table "instead of i18next". Window search keys are in `R/🎯️targets/🧊️wgpu/📖️shell-vocab/🔎️window-sync-and-search-vocab/🦀️.rs:8-9` (`("windowSearch.action", false) => "Action"`, `true => "Aktion"`) (**read**).
- Per-feature label functions: e.g. `label(key, german, beginner)` in `SH/../⏪️time-travel/🗣️labels/🦀️.rs:3`, and task-manager `label(self, is_de)` (`SH/📂️doc-open/🧵️task-manager-runtime/🦀️.rs:24`) (**read**).
- Locale selection: `let is_de = self.prefs.locale_id == "de";` (`CHROME` and `WA`, e.g. `CMD:40-45` pattern) (**read**).
- TS side: `ui.host.*` lives in `R/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` (**read**): `contentHostsDe` starts at `:4`, `gestureBar` at `:31`, `gestureAdd` at `:32`, `gestureClear` at `:33`; `contentHostsEn` starts at `:272`, with the same keys at `:299-301`. Each entry is `{ label: { normal, beginner } }`. `UiLabelValue` is typed at `R/🧱️elements/📚️I18n/🟦️.tsx:548`.
- Native has no `ui.host.*` keys (`grep -rn 'ui\.host\.' R --include=*.rs`: 2 hits, both in comments). So the three gesture labels have no native home. The smallest home is a new entry in `window-sync-and-search-vocab` or a `gesture-bar` vocab file next to it, with EN first and DE second, matching the table's `(key, is_de)` shape.

### 2.4 Smallest set of files for a native gesture bar

1. Pure decision and command list: new module beside the keyboard, e.g. `SH/🖐️pointer/⌨️keyboard-and-palette/🎛️gesture-bar/🦀️.rs`, mirroring `gestureCommandsOfActionsV1` (`TSB:9-15`). Wire it with a `#[path]` line like `KB` lines `7-14` in `SH/🖐️pointer/⌨️keyboard-and-palette/🦀️.rs`.
2. Touch state: `note_touch` already exists (`IS:220`, `self.shell.dock.shell_hooks.note_touch(false)`). A `last_pointer_was_touch` flag next to it.
3. Paint: call `render_chrome_group` from `CHROME` with the bar items, positioned on the half the finger is not on (`TSB:86-87` logic).
4. A11y: give the bar items control ids and names through `with_chrome_control_names` so `chrome_accessibility_nodes` publishes them.
5. Labels: EN/DE entries in `shell-vocab`.
6. Blocker: the scene needs `gesture` and `cycle` flags (see the host-input note above). Without them the bar has nothing to show.

---

## 3. Status and options line

### 3.1 Engagements status rows: EXISTS, PARTLY

- `WA: build_window_actions_ui(window_id) -> Option<UiNode>` (`WA:263-300` region, **read**): when `session_active`, the row with `id == "engagement-step"` becomes an emphasized `UiTextNode` (`WA:284-286`). Other status rows become non-emphasized text (`WA:291-293`). Option toggles follow (`WA:294+`).
- The text node type `UiTextNode { presence, value, emphasize, data_attributes, menu }` has **no liveness field** (struct literal at `WA:285-287`, **read**). So the step text is not announced politely by construction (inferred from the struct).
- Missing vs TS: TS draws the status line as "Tool (Key) · next step · keys" (guidance `Changes`, from `E/🎛️chrome/🪜️prompts`). Native carries the guest's own `status` rows only. No key hint strings in native: `grep -rl 'keys_of|key_hint|keyHint|step_hint'` over the Shell tree: 0 files; `grep -rl 'Esc:'`: 0.

### 3.2 Utility step strip: MISSING

- Guidance (`guidance-1222.md`, Open: "The wgpu renderer has no step strip, live regions or rail unfolding") is confirmed by search: `grep -rl 'step_strip|StepStrip|utility_step|tool_step'` over `SH`: 0 matches (other than unrelated `prompt` words). `paint_window_utilities_step` paints the rail rows only (`CHROME:652-...`).

### 3.3 Polite live announcements: PARTLY (others yes, step no)

- Exists for other bands and status: `liveness_name(...)` used by the transient notice (`SH/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs:104`, and `SH/🗨️view-overlays/🎨️theme-file-import-and-accessibility/🦀️.rs:36`), time-travel band (`SH/🗨️view-overlays/⏪️time-travel/🦀️.rs:183`), local-folders band (`SH/🗨️view-overlays/📎️local-folders/🦀️.rs:72`) (**read**).
- Missing for the tool step: the `engagement-step` text has no live node (3.1). `liveness_name` count in the Shell tree: 2 files (`grep -rl 'live: ui_contract::liveness_name'`, **searched**). Adding a polite status node is the same pattern as `SH/🗨️view-overlays/⏪️time-travel/🦀️.rs:183`.

### 3.4 Rail unfolding on arming a tool: MISSING

- Native rail state: `utility_bar_folded: HashMap<String, bool>` (`SH/🔲️windows/🧬️component/🦀️.rs:55`), default folded (`SH/🔲️windows/🧱️chrome-paint-and-navbar/🦀️.rs:194-196`: `unwrap_or(true)`, with a comment that React starts folded, **read**).
- Writers (**read**): `SH/⚓️dock/🧱️chrome-paint-and-navbar/🦀️.rs:139-140` (the chip toggle), and a remove in `SH/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs:65`. Also a seed in `SH/🐙️state/🧩️session-and-topology/🦀️.rs:293`.
- Arming a tool: `SET_ACTIVE_TOOL` branch in `SH/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:281-290` writes only `write_active_tool` and `session.view_state.active_tool_id`. It does not touch `utility_bar_folded`. **Missing** (the TS rule: "arming a tool with options unfolds the Utilities rail, not on mobile", `guidance-1222.md` Changes).
- Searches: `grep -rn 'utility_bar_folded'` over `R`: writers listed above; none in the `SET_ACTIVE_TOOL` path.

### 3.5 Smallest set of files for 3.1 to 3.4

1. `WA` (`build_window_actions_ui`): add a step strip node under the top chips when the Actions pane is folded, and a polite live status node for `engagement-step`.
2. `SH/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` (`SET_ACTIVE_TOOL` branch, `:281-290`): unfold the utility rail for the window when a tool with options is armed, not on mobile.
3. `CMD`: key hints per stage (Tab, Space, Backspace, Esc), in the placeholder or the status row, from one table, EN and DE in `shell-vocab`.
4. Framework `ui_contract`: a `live` field on the text node, or a separate polite status node (the framework type lives outside `R`; not traced).

---

## 4. Tests: how existing Rust tests are wired

- The wgpu target package is `semio-renderer-wgpu` (`R/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/Cargo.toml:3`, **read**). Another package named `semio-wgpu-native` is at `:178`. The Shell crate that compiles `SH` and `R/🧱️elements/🐚️Shell/🧪️tests` was **not** traced to a Cargo package. A grep for `semio-renderer-wgpu-shell` package names found several (`shell-history`, `shell-windows`, `shell-async`, `shell-docs`), but not one that obviously maps to `🐚️Shell`.
- Shell test style: `R/🧱️elements/🐚️Shell/🧪️tests/<folder>/🦀️.rs` with `use super::*;` and a fixture read via `include_str!("../../../../🧪️tests/🧫️fixtures/…")` (`native-keyboard-ring`, **read**). The wiring that pulls each test folder in was not traced beyond that.
- Module wiring inside the source: `#[path = "…/🦀️.rs"] mod …;` in the parent (`SH/🖐️pointer/⌨️keyboard-and-palette/🦀️.rs:7,10,14`, **read**), and `#[cfg(test)] mod tests` (`KB:9`).

---

## 5. Smallest change set (ranked)

1. Copy the TS fixture to `R/🧪️tests/🧫️fixtures/⌨️gesture-keys/🔣️.json` (shorter, shared path) and add one Rust test in `R/🧱️elements/🐚️Shell/🧪️tests/⌨️gesture-keys/🦀️.rs` (same style as `native-keyboard-ring`). Start with the pure `resolve_gesture_key` port in `SH/🖐️pointer/⌨️keyboard-and-palette/⌨️gesture-keys/🦀️.rs` (new), mirroring `TSG:64-83`, and test it against all 31 rows.
2. Add the gesture probe: a per-window `canvas_gesture_running(window_id)` and `canvas_cycle(window_id)` in `R/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/` (near `canvas_space_held`), fed by the `engagement_gesture` and `engagement_cycle` fields that the host-input patch never adds.
3. Route in `KB`: Backspace and Delete while running (swallow, or `gestureBack`) before the `idle` ladder at `KB:522`. Escape: dispatch `canvasEscape` when running, instead of only cancelling (`KB:425-429`).
4. Space tap: in `IS:257-269`, remember a pending tap on press and fire the bound gesture action on release unless the pointer moved (mirrors `TSH:145-148`).
5. Entry line: Tab and Shift+Tab in `EK`/`KB:337-387`, with a per-window step counter (mirrors `createEntryStepsV1`, `TSG:100-107`).
6. Gesture bar, status strip, live node, rail unfold: section 2.4 and 3.5.

## 6. Not verified

- No build, no test run, no runtime check. Every "missing" is backed by the search named in its section, but not by execution.
- The `KeyAction` enum definition was not read.
- The Shell test crate and its Cargo package were not traced.
- Whether the production label path for `render_chrome_group` exists elsewhere was not traced.
- The `inferred` Delete-during-gesture behaviour (1.2) needs a replay to confirm.

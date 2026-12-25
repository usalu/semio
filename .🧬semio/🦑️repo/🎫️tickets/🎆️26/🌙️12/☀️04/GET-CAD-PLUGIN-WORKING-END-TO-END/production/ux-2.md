# 🔍️ Open UX findings, second pass (2026-12-24)

No Rust was compiled or run, and no TypeScript was type-checked. **Run:** the three.js view oracle (passes), the three `contextOptions` rows against the TypeScript `engagementContextOption` (pass), Python scans of shortcuts, tool keys and prompts, and a JSON parse of all CAD fixtures and specs. Everything else is **read**.

`I` = `ANY/✏️editor/⚙️engine/🕹️interaction`, `E` = `ANY/✏️editor`, `V` = `ANY/👁️viewer`, `S` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `UI` = `🧰️framework/🔨️modules/🖱️ui`.

## Findings

| Finding | Change | Files |
|---|---|---|
| F9 ghost | A pick, select or confirm step that draws nothing now outlines what it already holds, else everything its `accept` list can take (at most 256 segments). This is one engine rule, not per-spec JSON | `I/👻️ghost` (new), `I/🖼️display`, `I/🔎️index` |
| F11 tool keys | No digit keys left: `ex sx pn sc mi sp jn xp fi ch`. Also fixed two real duplicates the audit missed: angle `ag`→`an`, draft `dr`→`df` | 12 specs in `📚️examples` |
| F13 right-click | A plain right click (no drag, no modifier) over the viewport of a running tool takes the option the spec binds to the right button, else the step-back option, else aborts. A right drag still pans. Idle keeps the context menu. Generic for every app with engagements | `UI/…/🤝️window-engagement/⌨️keys`, `UI/🔨️modules/⌨️engagement-keys` (+ shared fixture), `S/🍱️view-chrome/🖱️pointer-input`, `S/🕹️input/🔖️identity-and-types`, `shell-view-chrome` import, `UI/🧱️elements/{🪟️Window,🔍️WindowSearch}` |
| F20 viewer colours, windows | Authored or inherited colour, else typology colour; layer visibility applies; Building, Energy and Structure windows in the editor's quad layout; the properties panel covers all panes. **The editor also ignored authored colours** (it always passed the typology colour); fixed | `V/**`, `E/🎭️modes/✏️edit` |
| F21 presence | A named ring on each object a peer selected, a named cross on the one they point at (editor and viewer). Uses the framework's `PresenceInteraction`; neither renderer drew it | `🚪️io/…/🌍️world-scene`, `E/🧰️kit`, `E/🎭️modes/✏️edit`, `V` |
| F23 preferences | Grid step (0.1, 0.25, 0.5, 1, 5 m) per window, persisted local: command `setGridStep`, palette and window options, four schema twins and fixtures. Snap kinds were already there | config, window config schema, view command, manifest, command table, fixtures |
| F25 prompts | 202 prompt pairs rewritten in EN and DE: the goal and "or type X", no key lists. Shift hints kept, "Alt: no snap" dropped. A law caps length and forbids key lists | about 80 specs; two pinned assertions updated |
| F26 docstring | Not a bug: 26.18 px × 0.01 rad/px is 15°. No change | — |
| Found on the way | A paste whose geometry did not travel left a dangling brep reference. It is now refused | `E/🧰️kit/📋️clipboard` |

## Shortcuts (task 2)

Conflicts found in the old set (read from the matcher and known OS and layout chords):
- Ctrl+Alt is AltGr on German Windows and Linux, so `mod+alt+2/3/7/9/0` typed characters.
- `[` and `]` with Alt never match off macOS (the wgpu matcher rejects them).
- `mod+alt+t` is the Linux terminal; `mod+alt+l` is downloads or screen lock; `mod+alt+u` is view source.

New set:

| Commands | Keys |
|---|---|
| Views 1–7; zoom all, zoom selection | `mod+alt+shift+1…7`; `mod+alt+shift+0`, `+9` |
| Shaded, edges, x-ray, wireframe | `mod+alt+s`, `g`, `x`, `mod+alt+shift+v` |
| Pick filter | `mod+alt+shift+p` |
| Section toggle, flip, forward, back | `mod+alt+y`, `mod+alt+shift+y`, `x`, `z` |
| Lock, unlock, unlock all | `mod+alt+z`, `mod+alt+shift+g`, `a` |
| Unchanged | isolate/end, hide/others, show all, construction plane, delete, `shift+` tool letters |

Law: `declared_shortcuts_collide_with_nothing` checks the declared bindings against `🧪️tests/🧫️fixtures/⌨️shortcut-conflicts`, the shell's `shell.json`, AltGr and each other. The reserved lists are written from knowledge, not measured on the systems.

## Tests (task 3)

- New `E/🧪️tests/🔬️unit/📋️visibility-and-clipboard` (in the `commands-engagement` suite): one-step undo of hide and lock over two objects, cut skips locked objects, paste into another document, paste without geometry refused, isolation leaves the document unchanged.
- **Gap:** undo is driven through `patchSelection`, which shares the leaves of hide and lock. Cut, hide-selected and lock-selected are not dispatched with a live selection, and cut's one-step undo is not tested.
- The three.js view oracle now runs in `verify cad-document-contract`.
- Other new laws: ghost, grid step, prompt brevity, viewer windows, colour and peer marks, right-click option (Rust and TS share the fixture).

## Not done

- **F22 focus order:** nothing changed. Read: the wgpu keyboard ring is chrome controls, then dock windows in layout order. No accessibility tree was inspected in a running app.
- **F23 units:** not done. Units must convert typed values, readouts, annotations and panels together; a display-only setting would mislead typed input.
- **F21:** peer marks use one neutral tone (no per-peer colour), and there is no free-moving peer cursor; that needs a new presence field.
- **F20:** the typology crate still sits under `✏️editor/⚙️engine`, and the viewer now depends on it. It should move to a neutral folder.
- **F9:** states that only offer modes (`choose_mode`) show no ghost.

## Untested, check first

1. Compile: interaction, kit, config, commands, modes, editor, viewer (new `typology` dependency, so `Cargo.lock` changes), `play`, `ui-declaration`, `shell-input`, `shell-view-chrome`.
2. Existing engine tests that expect an exact preview item list in a pick step may now see ghost segments.
3. Right-click in both renderers; `Window.tsx` and `WindowSearch.tsx` are not type-checked. React finds the viewport by `[data-camera-json]`.
4. Whether a presence change alone re-renders the world scene.

## Third pass: findings from driving the live editor

Nothing compiled. The `contextOptions` and `keys` fixture rows pass on the TypeScript twin (44 key rows, 0 failures).

| Finding | Change | Files |
|---|---|---|
| Height step of the box does not finish | A click now also confirms any step that takes no point and no operand and whose confirm leads to the commit (box height, option dialogs, fabric and layout steps). Prompts say "click or press Enter". Enter already worked | `I/🦀️.rs` (`click_confirms`, `press`), about 20 specs |
| "0 selected" while a tool runs | The count shows only without a tool | `E/🎭️modes/✏️edit` |
| cmd+Z while a tool runs | `mod+z` steps the tool back. Where the tool has no step to take back it still undoes the document. All apps with engagements; `mod+shift+z` stays redo | `UI` engagement keys, Rust, TS and fixture |
| 3D view blanks during tools (from `a6d026a51b2c2ca5f`) | A world window body is always the same column, so the surface never changes parents. The live preview shows no progress bar (the tool panel already says "Computing … %"), so the canvas no longer resizes on previews | `E/⏳️operation-progress`, `render_direct` fixture, progress law |

Last steps that a click still does not finish, on purpose: steps that pick operands (booleans, split, trim, join, explode, pick wires, length, area, volume: a click picks), and repeating point input (polyline-like curves: a click adds a point, Enter ends).

Not done:
- **Actions panel order:** not changed. The rail lists only `ActionDefinition`s (`resolveWindowPaneActionsV1`). Every drawing tool, transform and view command of CAD is a `CommandDefinition`, so none of them appears there; what is left is add, camera, sun and export. The fix belongs in the framework: let the rail include an app's palette commands, grouped by category.
- **Document undo replays "Loading document: n of m":** not diagnosed. The text is the kernel history load progress (`load.progress`), so the reload is in the framework's history path, not in CAD code. Passed to the speed agent `a96589f17c6c7ec91`.
- The progress bar of other operations still sits above the surface and resizes the canvas; it is not an overlay and has no 300 ms delay.

## Fourth pass: the grouped Actions panel (replaces "Actions panel order: not changed")

Nothing compiled. The edited TypeScript files pass a syntax-only transpile (no type check). `F` = `🧰️framework`.

**Mechanism.** An app opts in with `AppScopes::window_catalogue` (builder `.window_catalogue()`). It publishes, per window, a new engagement control `WindowEngagementControl::Catalogue { groups }`; each row has label, icon, chord, `pressed`, `disabledReason` and the action. Both hosts render that tree instead of the declared action roster; rows are dispatched to their own window. Apps that do not opt in are unchanged.

| Part | Files |
|---|---|
| Types (Rust, TS, projection strings, manifest JSON schema) | `F/…/🤝️window-engagement`, `🛂️manifest/…/🧭️app-scopes`, `🤖️generated/🪪️manifest`, `🧬️schema/📽️projection` |
| React | `🛠️ShellHelpers/🪟️window-panes` (`WindowCataloguePane`), `🟠️mode-windows`, `🛣️route-and-chrome` |
| wgpu | `🪝️window-actions` (`window_catalogue_tree`), `⚓️dock`, `shell-window-actions` import |
| CAD | `E/🎭️modes/✏️edit/🗂️catalogue` (new), the edit mode, the app manifest |

**CAD groups:** Draw, Edit, Transform, Measure, View, More. Tools are those of the window's model definition and the ones it presents; the running tool is marked. Rows that need a selection show "Select an object first".

**Tools of `tools.md`, checked by reading the mapping:** all new ones land in a fitting group (offset, shell, draft and surface trim under Edit; arrays under Transform; the rest under Draw) with an icon of the set. Tools without a picture of their own use a family icon.

**Also:** the wgpu neutral mesh fill now matches React (`oklab_mix(text, panel, 0.55)`), with its law updated (asked by `a6d026a51b2c2ca5f`).

**Limits**
- The catalogue comes from the guest, so the panel at :6020 changes only after the next guest build.
- Extensions cannot add drawing tools today: the engine's tool catalogue is compiled in (read).
- The filter is the tree's own search field; React shows it above a row-count threshold. Whether the wgpu tree has one was not checked.
- The catalogue (about 100 rows per window) is republished with every engagement refresh, pointer moves included. Measure this; if it costs, split it from the per-move payload.
- The viewer keeps its old panel.
- New laws (not run): every tool listed once with a valid icon, group order, running mark, disabled reason, chords bound by the app.

## Fifth pass: the catalogue no longer travels per frame (replaces the mechanism of the fourth pass)

Nothing compiled. TypeScript passes a syntax-only transpile.

- **Rows travel once per change** as the window measure group `CATALOGUE_MEASURE_ID` (`"catalogue"`): one child group per category, one toggle per row. No new row types. Measures are read again on a change (language, view options, a document edit), never on a pointer move, and both shells keep the last list. Both leave the group out of the measures overlay.
- **Per frame** only `WindowEngagementControl::CatalogueState { running, disabled, reason }` travels: the running tool id and, without a selection, about ten row ids with one reason.
- **Search field:** React already shows it from 12 rows (`TREE_SEARCH_MIN_ROWS`). wgpu had none; the catalogue pane now shows one above 12 rows and filters by label (action `setCatalogueQuery`). Other wgpu trees still have no search field.
- **Law:** `a_hundred_pointer_moves_publish_no_catalogue_row_again` (not run). Existing tests that list a window's measure ids will now also see `catalogue`.
- The `Catalogue` engagement variant and the `WindowCatalogue*` types from the fourth pass are removed.

## Sixth pass: guest build 4 (nothing compiled or run unless marked "run")

### Tool names
- 21 asset labels rewritten as words in EN and DE (`native` and `reuse`), e.g. Control Point Curve / Kontrollpunktkurve, Extrude Curve, Network Surface, Sweep (1 Rail), Scale in 3D / 3D-Skalierung; `📚️examples/⚙️machine/🔣️.json` updated to match. Run: all 94 assets parse, none has camelCase, `Crv`, `Srf` or `_` in a label. German checked by reading the list, not by a second reader.
- Compact names stay findable: the typed line already matches the id's last segment (read), and the Actions search now also matches the row id (`keywords` on `TreeDataItem` in React, `id` in the wgpu filter). Short forms that are in no id (`interpcrv`) are not aliases.
- Draw is sorted by kind (`cad_tool_kind_rank`: curves, surfaces, solids, building parts), with a Rust test.

### Fast clicks
- Cause check (read): `outdated_pointer` cannot drop the cone's radius click. Centre and radius steps have no drag axis, so both send revision 0 and match; and `click` runs `pointer.move` before `pointer.down`, so a click without a prior move sets its own radius. **The ignored radius click is therefore not explained by the guest revision check; the host side (dispatch before the previous step's transient is back) remains open with `a6d026a51b2c2ca5f`.**
- Around the height step a stale click was dropped (`a6d026` reproduced three cone clicks in 450 ms: all reach the worker, the tool ends at the height step, the third was computed from the previous step's preview). Now no click is dropped: `point_on_ray` (engine) and `current_pointer` (engagement commands) re-resolve a stale click against the step's axis, else the working plane, from the host's `rayOrigin`/`rayDirection` (read by `command-from-action`, new command fields on down and up); the wgpu host sends no ray, so there the runtime pane camera casts it through the sent point. Stale moves are still skipped.
- Test `three_clicks_without_a_move_between_them_all_count` (with and without ray), not run.

### Camera (asked by `a6d026`)
- `world_fit_revision` (editor) and `fit_revision` (viewer) hash only the document id (editor: and the pane), so creating, deleting, hiding or an undo no longer reframes; law adapted. Example documents have distinct ids (`cad`, `hexagonal-…`, `house`; read). The host waits with its fit until there is content (read), so an empty new document is framed once on its first object. An import into the open document no longer reframes.

### Constraints
- `OfferedValue::text` omits a lone lower bound of 0; vocabulary test updated. "guidance ≥ 0.80 m" in foundation labels is a real constraint and stays.

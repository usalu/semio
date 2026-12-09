# XLSX editor and viewer UI inventory (read-only audit)

I could not write the file at `.🧬semio/.../ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/xlsx-ui-inventory.md`, so the full report is below for the caller to save.

## Path legend

Every path below is absolute once expanded:

- `XLSX` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx`
- `BASE` = `XLSX/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`
- `STRICT` = `XLSX/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict`
- `TRANS` = `XLSX/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional`
- `CONTRACT` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract`
- `HUB` = `/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio/🗃️apps/📊️xlsx`
- `WP` = `BASE/📌️worksheet-pin`
- `GRID` = `BASE/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`
- `EDROOT` = `BASE/✏️editor/🦀️.rs` (717 lines)

Rules applied: **Tool** = app-wide interactive tool (multi-window). **Utility** = window-specific interactive tool. **Command** = app-wide effect (document mutation or multi-window). **Action** = window-specific effect. **Window option** = setting on exactly one window.

## Summary

- The xlsx plugin has 6 apps (base, strict and transitional, each as editor and viewer) and is all declared in code. Strict and transitional mostly re-export base definitions, and the hub only registers the six apps (`HUB/🦀️.rs:8-17`).
- Window kinds: `framework.window.table` (grid), `framework.window.tree` (worksheet navigator), and `s.stdio.window.snapshot-details` (editor only).
- Window-level actions on the grid are all document mutations, so they match **Command**, not Action. This is the main misclassification.
- Only one true Window option exists: the displayed-worksheet pin. It is stored in WindowConfig and surfaced as a per-window select measure.
- No Tool or Utility is declared in the user-facing sense. The app-wide interactive surfaces are the worksheet navigator and the artifact tree, and both are unclassified in the taxonomy.
- The 717-line `EDROOT` is the manifest: it wires modes, windows, panel, layout, commands, clipboard, and the grid's action and engagement hooks (`EDROOT:687-703`).
- `stable_addressed_table_window_kind` is defined at `CONTRACT/🪟️window-kit/🦀️.rs:372-392`, re-exported at `CONTRACT/🦀️.rs:25`, and consumed only by `GRID:25`.

## 1. Window kinds

| # | Window kind id | Label (en/de), icon | Body key | Declared at | Body renders | Purpose count |
|---|---|---|---|---|---|---|
| W1 | `framework.window.table` | Worksheet / Arbeitsblatt, `table-2` | same as id (`WP/🪟️windows.rs:12-13`) | `GRID:24-41` (editor, base; strict `STRICT/✏️editor/.../🪟️main/🦀️.rs:11-13` and trans delegate); viewer `BASE/👁️viewer/.../🪟️main/🦀️.rs:22-24` | One worksheet as an indexed cell grid (`GRID:75-140`, read-only in viewer `VIEWER_MAIN:42-69`), plus pin select measure and array input line (engagement) | 1 (one sheet grid), with mixed header controls |
| W2 | `framework.window.tree` | Worksheets / Arbeitsblätter, `list-tree` | same as id | `WP/🪟️windows.rs:18-20`; rendered `WP/🪟️windows.rs:30-40` | Tree of worksheet rows, `default_open(false)`, granularity `worksheet` (`WP/🪟️windows.rs:33-38`) | 1 (pick a sheet) |
| W3 | `s.stdio.window.snapshot-details` | Details / Details, `list-tree` | `s.stdio.window.snapshot-details` (`CONTRACT/✏️editing/🪟️details/🦀️.rs:36-37`) | `CONTRACT/✏️editing/🪟️details/🌲️detail-tree-and-window/🦀️.rs:363-370`; layout 373-381 | Document-wide XML tree editor (enum, toggle, text draft on blur, key rename, add, move up/down, remove) plus a "Source" section with Apply/Discard (`CONTRACT/.../🏷️labels-and-controls/🦀️.rs:49-116`) | **2**: structured tree editor and raw-source editor |

Layouts (`WP/🪟️windows.rs:22-28`):

- Editor default: navigator 0.20 | grid 0.55 | details 0.25 (`EDROOT:697`, identical in strict and trans).
- Viewer: navigator 0.20 | grid 0.80 (`BASE/👁️viewer/🦀️.rs:171`).

Modes:

- `edit` (label Edit/Bearbeiten, icon pencil, default in editor): `tools: []`, `commands: []`, `layout_id: None` (`BASE/✏️editor/🎭️modes/✏️edit/🦀️.rs:14-16`).
- `view` (label View/Ansicht, icon eye): same shape (`BASE/👁️viewer/🎭️modes/👁️view/🦀️.rs:14-16`).
- Strict and trans mode files follow the same pattern (`STRICT/✏️editor/🎭️modes/✏️edit/🦀️.rs:14-15`, trans equivalent).

## 2. Window actions (ActionDefinition on WindowKindDefinition.actions)

| # | Action id | Window | Declared at | Args | Palette | Effect | Current class | Rule verdict |
|---|---|---|---|---|---|---|---|---|
| A1 | `set-cell` | W1 editor | SDK `TableWindowKit::editable_window_kind()` (not in repo), args replaced by `CONTRACT/🪟️window-kit/🦀️.rs:372-392` (sheetName, row, column, revision, value, locale hidden); cloned at `GRID:25` | sheetName, row, column, revision, value, locale | SDK default (unverified) | Document mutation `SetCell` / `InsertCell` / `RemoveCell` (`EDROOT:252-256`, `EDROOT:552-593`) | Action | **Mismatch: should be Command.** Changes the document every grid of that sheet shows. Keyboard `keys` come from SDK; stripped only for the array variant (`GRID:29`). |
| A2 | `set-array-formula` | W1 editor | `GRID:26-30` (clone of set-cell with required `range`) | + range | Inherits set-cell (unverified) | Document mutation `SetArrayFormula`/`UpdateArrayFormula` (`EDROOT:252-254, 564-574`) | Action | **Mismatch: should be Command.** Same reasoning as A1. |
| A3 | `create-array-formula` | W1 editor | `GRID:32-39` (`bounded_catalog`, `in_palette(false)`, `interactive_job Migrated`) | sheetName, value | Hidden | Document mutation `CreateArrayFormula` (`EDROOT:238-248, 543-549`) | Action | **Mismatch: should be Command** (app-level). Its `windowId` arg (`GRID:151`) is never read by `EDROOT:236-258`, so it is dead. |
| A4 | `set-worksheet-pin` | W1 editor and viewer | `WP/🎛️control.rs:27-34` (`in_palette(false)`) | value (`sheet:<rel>` or `navigator`) | Hidden | Writes `WindowConfigMutation` for the addressed grid only (`WP/🎚️config.rs:246-253`) | Action | **Ambiguous.** Your Actions example lists "which sheet this window shows", but the storage is a per-window WindowConfig. Matches "Window option". See M4. |
| A5 | `add-row`, `remove-row`, `add-column`, `remove-column`, `set-header` | would be W1 | constants at `CONTRACT/🪟️window-kit/🦀️.rs:161-165`; the structural renderer `render_structural_table` (`window-kit:300-`) is called only by csv and tsv, never by xlsx | — | — | Structural document mutations with no xlsx meaning | Unknown | **Unverified whether declared.** If declared by the SDK on xlsx, they are dead and wrong (xlsx rows/columns are not nodes). Remove or confirm absent. |
| A6 | Interaction-generated actions | W1, W2 | `WP/🪟️windows.rs:61-65` pushes `interaction_action_definitions(definition)` into app actions | SDK-generated | — | Selection verbs for `worksheets` domain | Unknown | Names not visible in repo. |
| A7 | Navigator tree defaults | W2 | `TreeWindowKit::window_kind()` (SDK), `WP/🪟️windows.rs:19` | — | — | — | Unknown | Not verifiable. |
| A8 | Details tree defaults | W3 | `TreeWindowKit::window_kind()` (SDK), `CONTRACT/.../detail-tree-and-window/🦀️.rs:364` | — | — | — | Unknown | Not verifiable. |
| A9 | Viewer grid defaults | W1 viewer | `TableWindowKit::window_kind()` (read-only variant, SDK), `BASE/👁️viewer/.../🪟️main/🦀️.rs:23` | — | — | Expected no set-cell (read-only variant, cells built with `read_only`, `VIEWER_MAIN:64`) | Unknown | Not verifiable; the viewer's `Command` type is only the pin (`BASE/👁️viewer/🦀️.rs:100`). |

## 3. App commands (CommandDefinition, category "document", ActionKind::Mutation)

| # | Command id | Declared at | Args | Effect | Current class | Rule verdict |
|---|---|---|---|---|---|---|
| C1 | `add-worksheet` | `BASE/✏️editor/🎮️commands/workbook.rs:27` (built in `workbook.rs:23-41`) | name | InsertSheet (`workbook.rs:77-81`) | Command | Match |
| C2 | `rename-worksheet` | `workbook.rs:28-30` | name, newName | RenameSheet | Command | Match |
| C3 | `move-worksheet` | `workbook.rs:31-36` | name, position | MoveSheet | Command | Match |
| C4 | `remove-worksheet` | `workbook.rs:37` | name | RemoveSheet, refuses the last sheet (`workbook.rs:96-102`) | Command | Match (destructive; no confirm step in the code) |
| C5 | `set-value`, `insert-value`, `remove-value`, `move-value`, `rename-key`, `replace-source` | `CONTRACT/✏️editing/📨️action-bridge/🦀️.rs:111-125`, wired by `snapshot_edit_commands_with` (`:133-139`) and `EDROOT:699` | path, pathChunks, value, valueEncoding, from, fromChunks | Raw-XML document edits from the Details window | Command | Match. Palette visibility is the SDK default (unverified). |
| C6 | Clipboard verbs: copy, cut, paste, placement | `EDROOT:386-400`, `CLIPBOARD/🦀️.rs:31-54` | — | Document or fragment operations, driven by the `cells` selection | Kernel hook | Command-like, app-wide. Keyboard bindings are kernel-level (not visible here). |

## 4. Tools and utilities

| Kind | Items | Declared at | Classification |
|---|---|---|---|
| Bounded native edit tools | `set-cell`, `set-array-formula`, `create-array-formula`, `add-worksheet`, `rename-worksheet`, `move-worksheet`, `remove-worksheet` | `EDROOT:670-682` (tools list line 672) | Engine plumbing for A1–A3 and C1–C4, not user-facing tools |
| Retained tool | `set-worksheet-pin` (WindowConfig publication lane) | `WP/🎛️control.rs:102-148` (lane at 147), editor `EDROOT:345-358` (tools line 356), viewer macro `WP/🎛️control.rs:200-235` | Plumbing for A4 |
| Snapshot-edit tools | set-value and siblings | contract `CONTRACT/✏️editing/` (not enumerated here) | Plumbing for C5 |
| Mode-level tools and commands | none (`tools: []`, `commands: []`) | `BASE/.../edit/🦀️.rs:15` | — |
| **Tool (app-wide interactive)** | none declared as a `ToolDefinition`; the navigator pick and artifact-tree pick are interactions, not tools | — | Gap: these behave as Tools (see M5, M6) |
| **Utility (per-window interactive)** | none (`requested_utility: None`, `GRID:155`; no `UtilityDefinition` in repo) | — | — |

## 5. Window options and measures (WindowConfig, WindowMeasure)

| # | Item | Declared at | Scope | Current class | Rule verdict |
|---|---|---|---|---|---|
| O1 | `WorksheetPinOwner` (`WINDOW_KIND_ID` = `framework.window.table`, schema `stdio.xlsx.worksheet-pin`, max 2048 bytes), state `WorksheetPin { relationship_id: Option<String> }` | `WP/🎚️config.rs:173-180`, state `WP/🦀️.rs:35-37`; registered at `EDROOT:442-444`, viewer `BASE/👁️viewer/🦀️.rs:129-131`, strict and trans equivalents | Exactly one grid window (`addressed` rejects other kinds and the missing window, `config.rs:246-253`) | Window option (WindowConfig) | **Match** |
| O2 | Measure `xlsx-displayed-worksheet` (select, label Worksheet/Arbeitsblatt), items "Follow Navigator"/"Navigator folgen", one per sheet (`sheet:<rel>`), plus "Worksheet unavailable" fallback; on_change → `set-worksheet-pin` | `WP/🎛️control.rs:36-60` (select at line 58) | One grid window | WindowMeasure | **Match** as the UI for O1 |
| O3 | "Follow Navigator" fallback | `WP/🦀️.rs:40-51` (`resolve`: pin, then navigator selection, then first sheet) | Shared with navigator | Behavior, not an item | Couples O1 to the app-wide navigator (see M5) |

## 6. Engagements (input lines)

| # | Item | Declared at | Details | Scope | Current class | Rule verdict |
|---|---|---|---|---|---|---|
| E1 | Array input line, id `xlsx-array/{window}/{sheetId}` | `GRID:142-147` (engagements), `GRID:149-157` (array_engagement), wired `EDROOT:434-436`; strict `STRICT/✏️editor/🦀️.rs:234-235` and trans `TRANS/✏️editor/🦀️.rs:232-233` with their own controller ids | Placeholder EN "Create array formula (e.g. B2:B4 =A2:A4*2)" / DE "Matrixformel erstellen (z. B. B2:B4 =A2:A4*2)" (`GRID:150`). `on_submit` = `create-array-formula` with sheetName and windowId. `session_active: false`, no status, no controls. | Attached to one grid window, but submits a document-wide mutation | Engagement (not in taxonomy) | Keep as the window's input UI; the command it submits should be app-level (M3) |
| E2 | Recompute scope on sheet navigation | `GRID:160-164` (`worksheet_interaction_scope`); refreshes grid and navigator bodies and engagements | — | — | — |

Tests confirm the intent: `GRID` unit test line 50 asserts `create-array-formula` is not a cell binding, and lines 80-86 assert it targets the displayed window and sheet.

## 7. Panels (PanelTabDefinition)

| # | Panel | Declared at | Body | Scope | Current class | Rule verdict |
|---|---|---|---|---|---|---|
| P1 | Activity, label Activity/Aktivität, group Workbench | `BASE/✏️editor/📶️activity/🦀️.rs:10-18` (label line 13, body key line 7); render 34-37 (SDK operation progress with cancel); progress scope 21-31; declared `EDROOT:696`, strict and trans equivalents | Operations of the whole workbook, with cancel | App-wide | Panel (not in taxonomy) | Treat as an app-wide status panel. Cancel controls act on Commands. |
| P2 | Artifact tree tab, framework id, label Artifact/Dokument, group Workbench | `CONTRACT/✏️editing/🌳️artifact-tree/🦀️.rs:15-24`; interaction `artifact-tree` (UiTree, Pick, Multiple/Single, Range) at `:26-42`; `artifact_tree_with` `:44-46`; editor only (base, strict, trans) | Whole-document entity tree | App-wide navigation | Panel plus Tool-like interaction | Tool-like, app-wide (M6) |

## 8. Interaction domains (selection state)

| Domain | Declared at | Settings | Bound to | Scope | Current class | Rule verdict |
|---|---|---|---|---|---|---|
| `worksheets` (sheet granularity) | `WP/🪟️windows.rs:44-57` (install at 43-66); `WP/🦀️.rs:45` | Single, Pick, Replace, broadcast false | Navigator and every grid | Shared: the navigator choice drives all unpinned grids | Interaction | Tool, app-wide (M5) |
| `cells` (cell granularity) | `CLIPBOARD/🦀️.rs:20, 36-54` | Multiple and Single; Replace, Additive, Subtractive, Invertive; **broadcast true** (line 48) | Grid only (`:51-53`) | Broadcast, so cell selection is shared across windows | Interaction | Window pick, but broadcast makes it app-wide (M7) |
| `artifact-tree` | `CONTRACT/.../🌳️artifact-tree/🦀️.rs:26-42` | Multiple and Single; broadcast true | Artifact tab | App-wide | Interaction | Tool, app-wide |

## 9. Palette, keyboard, inspector

- **Palette, visible by default (SDK default, unverified for each):** C1–C5, plus set-cell and set-array-formula (inherit).
- **Palette hidden:** `create-array-formula` (`GRID:37`), `set-worksheet-pin` (`WP/control.rs:30`).
- **Keyboard shortcuts:** none declared in the repo. set-cell carries an SDK `keys` value that is stripped for set-array-formula (`GRID:29`), so the shortcut's value is unknown here. Clipboard shortcuts are kernel-level.
- **Inspector entries:** none declared.

## 10. User-visible text and fault notices

- Fault notices: `EDROOT:282-284` delegates to `BASE/✏️editor/🧭️edit-rules/🦀️.rs:74-90`. Array messages at `edit-rules:67-69`; shared-string, cell, sheet, workbook, and key "unmovable" messages at `edit-rules:79-85`; worksheet faults at `workbook.rs:14-18`.
- Array input validation text: `EDROOT:532-540` ("Enter a valid array range such as B2:B4.", "Enter a formula beginning with =."), `EDROOT:243` ("Enter a range followed by a formula."), `EDROOT:547` (vacant-cells message).
- Grid axis and sheets labels: `EDROOT:88-96` (Row, Column, Sheets; unknown-body fallback). Viewer labels at `BASE/👁️viewer/🦀️.rs:39-47`.
- Details labels: `CONTRACT/✏️editing/🪟️details/🏷️labels-and-controls/🦀️.rs:49-116` (Apply/Anwenden, Discard/Verwerfen, conflict notice, Add text, Move up, Move down, Remove, and so on).
- Activity label: `BASE/✏️editor/📶️activity/🦀️.rs:13`.

## 11. Hub and contract

- Hub `HUB/🦀️.rs:8-17`: `StdioXlsxApps` with six variants (`XlsxEditor`, `XlsxViewer`, `XlsxStrictEditor`, `XlsxStrictViewer`, `XlsxTransitionalEditor`, `XlsxTransitionalViewer`). No UI declarations. Registrations at `HUB/🪪️registration/🦀️.rs:4-81`.
- `stable_addressed_table_window_kind`: definition `CONTRACT/🪟️window-kit/🦀️.rs:372-392`, starts from SDK `TableWindowKit::editable_window_kind()`, overwrites set-cell args only. Consumed by `GRID:25` only (grep).
- Viewer delta: no set-cell, no engagements, no panels, no details, no activity, no artifact tree, no clipboard. Only the pin action, the pin measure, the navigator, and the read-only grid. The viewer's Command type is `ViewerPinCommand` only (`BASE/👁️viewer/🦀️.rs:100`).

## 12. Misclassifications and proposed reclassification

1. **`set-cell` (A1) is a window Action but mutates the document.** Propose: make it an app-wide **Command**. The grid keeps the cell as the activation point (its cell binding), and the revision argument already makes it document-scoped. Keep the SDK keyboard shortcut as a Command shortcut.
2. **`set-array-formula` (A2)**: same as M1. Propose app-wide Command; the palette visibility should be decided explicitly rather than inherited.
3. **`create-array-formula` (A3)** is a document mutation declared as a grid action. Propose app-wide Command, still palette-hidden. Keep the array input line (E1) as the grid's engagement and point its `on_submit` at the Command. Remove the dead `windowId` arg (`GRID:151`).
4. **`set-worksheet-pin` (A4)** conflicts with your rules. Your Actions list cites "which sheet this window shows", but your Window options rule says "settings affecting exactly one window", and the code stores it as WindowConfig. Propose **Window option**: keep O1 (WindowConfig) and O2 (measure) as the UI, and drop the separate action from the user-facing model. Needs your decision on which rule wins.
5. **Worksheet navigator selection (`worksheets` domain).** The navigator is a window whose pick drives every unpinned grid. Propose classifying its selection as an app-wide **Tool**, hosted in the navigator window, and noting that O1 depends on it.
6. **Artifact tree (P2 and `artifact-tree` domain).** App-wide navigation with no window action. Propose app-wide **Tool** (Panel-hosted). The taxonomy has no slot for it today.
7. **`cells` domain is `broadcast: true`** (`CLIPBOARD/🦀️.rs:48`). Cell selection is then shared across grid windows of the same sheet, which is not window-specific. Propose either `broadcast: false` (window-specific pick) or explicitly classifying the cell selection as app-wide.
8. **Details window (W3) has two purposes**: the structured tree editor and the raw Source editor with Apply and Discard. It is also document-wide, not window-specific. Propose either splitting Source into its own window, or classifying Details as an app-level Inspector. Its per-node edits (C5) are correctly Commands.
9. **Activity panel (P1).** Not in the taxonomy. Propose "app-wide status Panel"; cancel controls are Command-level.
10. **Structural actions (A5)**, if the SDK declares them on the xlsx grid. They are dead on xlsx and would be document-structural Commands with no xlsx meaning. Propose removing them from the xlsx grid definition (`GRID:24-41`), after confirming whether they are present.
11. **Grid window body mixes three elements**: the table, the pin measure (O2), and the array input line (E1). These belong to one sheet grid and are acceptable under "one purpose". Flagging only because the input line submits a Command.
12. **Palette exposure of raw XML commands (C5).** Correct as Commands, but if they are palette-visible, they expose XML path editing to users. Propose hiding them from the palette (SDK default, unverified).

## 13. Unverified (external SDK, not in this repo)

- `TableWindowKit::editable_window_kind()` and `window_kind()`: exact action set, set-cell keyboard shortcut, and palette default (A1, A5, A9).
- `TreeWindowKit::window_kind()` defaults (A7, A8).
- `interaction_action_definitions` output names (A6).
- `CommandDefinition::bounded_catalog` palette default (C5).
- `operation_progress_controls` rendering (P1).

Locating the `semio_plugin` SDK source would settle these items.
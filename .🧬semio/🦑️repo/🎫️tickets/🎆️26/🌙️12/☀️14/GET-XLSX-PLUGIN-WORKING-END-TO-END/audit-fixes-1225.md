# 🧯️ Fixes for the command audit of 2026-12-24/25

Edited identically in `xlsx-rebased`, `xlsx-next` and the stage `xlsx-work/features-large`; live sources unchanged. Edit scripts (inputs): `~/.l/3f08/xlsx-work/audit-fix-1225/`.

## Per defect

| # | Finding | Change | Law |
|---|---|---|---|
| 1 | Grid lags behind commands | Typed-entry cases (undo/redo showing the typed value) are covered by the earlier `supersede` fix. **Not fixed:** rows without typed entries (Sort A to Z, Delete Rows by shortcut, formats) show a UI publication that arrives only with the next input. No stale state was found in the grid renderer; the cause lies in the turn-driving path another agent owns. Re-run the `repaint` probe after that fix | - |
| 2 | Rejected entry, then Save gives no file | Save asks whether to leave the refused cells out. The harness dismisses native dialogs, so this is the most likely cause (not reproduced). Declining now shows "save cancelled" instead of nothing. The 61 s "not confirmed" saves are the guest loop (other agent) | - |
| 3 | Open File kept the old workbook | Not reproduced, cause unproven. A declined question about typed entries now shows "open cancelled" | - |
| 4 | Rename/Resize Table silent | Rename asks "New table name"; bad or used names and "not inside a table" are said; rename and resize report what they did; an unchanged range says so | `a_table_is_renamed_and_resized_or_the_person_is_told_why_not` |
| 5 | Escape closes no panel | Escape in the grid or with focus on the page closes the last panel above the grid; after Escape in a panel the cell gets the focus back | `panel-focus.test.tsx` |
| 6 | Collapsed groups unreachable | Show Group Detail takes the group at, inside or next to the selection; level buttons (rows and columns) above the grid | `reach`, `levels` in `🧰️tools.json` |
| 7 | Filter This Column opens nothing | **Not fixed.** Second try worked; same late publication as 1 | - |
| 8 | Name box selection, commands refuse | A command restates a selection the document has not confirmed, also after focus moved to the command panel | `📬️entries/stamps.test.ts` |
| 9 | False "worksheet changed" on Remove Duplicates | It was the late fault of Rename Table with an empty name (planner answered `stale`); gone with 4 | rename law |
| 10 | No context menu | From the code, the menu was missing while the guest had not answered (and in a cell being edited, by design). It now opens at once with a loading row. Added Insert, Delete, Clear contents, Clear formats, Sort, Filter, Comment, Note, Link, Format cells | none for the menu rows |
| 11 | Paste asks x, y, z | The paste position argument is hidden | none |
| 12 | Cmd/Ctrl+P, command search | View menu lists the command search (Alt+Q); the shortcut overview already holds `ui.search.toggle` | none |

## Second audit round (`04-audit-r2-annotate.log`)

| Finding | Cause and change | Law |
|---|---|---|
| "This app does not declare that action" around Find Next, Circle Invalid Data, Go To Special, Trace Dependents, Close Rules | The refused action is `setActivePanelTab`, not the command. Only the command search's panel entries send it in a shell that hosts no programs, and the input funnel accepted it only in a hosting shell, so those entries were offered and always refused. The funnel now applies a program's own tab in every shell. Why the audit's Enter or click reached a panel entry is not proven | `panel-tabs.test.ts` |
| Open Link on a link inside the workbook says only web and mail addresses can be followed | Other writers store such a link as a target that is only a fragment (`#Sheet2!A1`); it now jumps. A cell without a link says so instead of giving the web-address message. The logged cell may be of the second kind | `a_link_into_the_workbook_is_a_place_however_it_is_stored` |

**Not done:** the law over the complete offer list of the three editors and three viewers. Only the panel-entry offer and the palette placement and form laws of the base editor are covered.

## Gaps

- No third-party oracle for the level buttons: the worksheets are dumped (`levels-*`) but `🧰️tools-oracle.py` does not read them yet.
- No browser run.

## Results

See the end of this file.

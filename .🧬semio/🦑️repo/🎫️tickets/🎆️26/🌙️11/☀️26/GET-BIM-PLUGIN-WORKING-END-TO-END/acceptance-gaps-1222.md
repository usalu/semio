# Acceptance gaps: hand checks (2026-12-22)

New editor behaviour with no automated test of the behaviour that is also not exercised by the five scenarios (house-viewer, house, office, demo-edited, model-from-scratch). Ordered by how often an author needs it.

Found by searching the test and fixture folders, not by running anything. A command that only appears in the command list of `E/🧪️tests` counts as untested. Rust tests that exist but have never run count as tests.

Start: the editor with `?example=house`. Plan window unless stated. Click the drawing once first, so keys go to the canvas.

| # | Feature | Steps (window, keys) | Expected |
|---|---|---|---|
| 1 | Hide, isolate, show all (editor commands) | Plan: click a wall, `H`. Click another wall, `J`. Then `Shift+J`. Repeat with the "show everything again" toggle instead of `Shift+J`. | `H` hides the wall with its doors and windows, in this window only (3D still shows it). `J` leaves only the wall. `Shift+J` and the toggle bring all back; the toggle shows only while something is hidden. |
| 2 | Copy, cut, paste through keys and menu (placements are tested, the wiring is not) | Plan: click a wall with a window, `Mod+C`, `Mod+V`, move, click twice, `Escape`. Then `Mod+X`, `Mod+Z`. Then the context menu "Paste". | A ghost follows the pointer; each click places a wall with its window; `Escape` ends. Cut removes, one undo restores. Menu paste places in place. |
| 3 | Duplicate and paste in place keys | Click a wall: `Mod+D`. Copy it, `Mod+Shift+V`. In a text field of Properties press `Mod+D` too. | One copy per press, one undo step each. Nothing happens to the model while a text field has focus. |
| 4 | Select all on storey, select similar | Plan: `Mod+A`. `Escape`, click a wall, `Shift+A`. | All elements of the shown storey (no hidden ones); then all walls of the same type. The Properties count matches. |
| 5 | Storey up and down | Plan: `PageUp`, `PageDown`. | The window shows the storey above, then returns; other windows keep theirs; the status line names the storey's content. |
| 6 | Space on a selection | Click a door, press and release `Space` four times. | Hand and side step through four orientations and return; one undo step per press. |
| 7 | Space while placing | `D`, hover a wall, `Space` a few times, click. `W`, click a start point, `Space`, click an end. | The door ghost changes hand and side; the wall ghost changes its location line; the placed element matches the ghost. |
| 8 | Typed distance of a door or window | `D`, hover a wall (two distances to the wall ends show), type `0.5` in the entry field, `Enter`. Repeat with `Tab` before typing. Then select the door, type `1`, `Enter`. | The opening stands 0.5 m from the focused end; `Tab` switches to the other end; the selected door moves to 1 m. |
| 9 | Open a view from the outliner | Outliner, Views: the row action "Open view" on a section, then on a sheet or plan view. Also with that window closed. | The matching window opens or is raised and shows the view. |
| 10 | Handles of beams and curtain walls | `B`, draw a beam; `U`, draw a curtain wall. `V`, select each, drag an end handle. `Mod+Z`. | The end follows the pointer and snaps; one undo step per drag. |
| 11 | Handles of stairs and ramps | Select the stair: drag its foot handle, then its direction handle. `Shift+T`, draw a ramp, select it, drag a point. | The stair moves its foot, then turns; the ramp is reshaped; one undo step each. |
| 12 | Section and elevation markers | Plan: `Shift+E`, two clicks. Double-click the new marker line. | The plan shows the marker with its name; the double click shows that view in the section window (opening it if needed). |
| 13 | Snap toggles in the ribbon | Plan: `W`, open the snap group, switch off "Endpoint" / "Endpunkt", hover a wall end; switch it on again. Reload and look at the toggles. | No snap mark of that kind while off; the toggle state survives the reload; 3D shows the same state. |
| 14 | "Open with" dialog (its logic is tested, the dialog is not rendered in a test) | Open or drop an `.ifc` file (for example one exported from the house). Use only the keyboard: `Tab`, arrows, `Enter`, once `Escape`. | The dialog offers the BIM editor and the IFC editor; focus stays inside; `Escape` cancels. BIM opens the model with the import note in the issues. |
| 15 | Argument pickers (the list logic is tested, the field is not) | Command palette: "Match" or "Attach walls", open the element argument, type part of a name. | A list of names with search from nine rows, the current selection preselected, never a raw id field. |

Not listed because a test exists: grips of walls, slabs, roofs, MEP and column tops; move and copy drags; marquee; chain Backspace; typed points and angles; arrays and offsets; trim, extend, corner, match, wall joins; flip from the menu; schedule cell editing; BCF import; hidden elements under selection; status line, tool options, step strip; touch, gesture bar, pan, zoom and fit.

Not built, so nothing to check: grouping, underlays, detail views.

# Patches for the v20 guest, in order

Base: `~/.sbc/s-v19c`. Apply each with `patch -p1` in this order. "Dry run" means it applies cleanly in this order on a clone of the base (checked 2026-12-26 for every row below). Patches 70, 71, 72, 73 and 75 are added by their owners.

| # | Patch | What it does | Proven | By which law |
|---|---|---|---|---|
| 1 | `80-cold-fold-grants-its-piece` | the cold history fold grants its piece (ae1a632581bc29ee8) | see its owner | its own laws (`supersede-replay/spent-turn-grant`) |
| 2 | `81-full-copy-import` | a child-group step that stands still is named; a piece above its share gets a turn of its own, one above a whole turn fails at once | grant rule natively; 100 and 500 objects import natively; **1,000 are refused, reason unknown** | `piece_grant` law in `semio-plugin-mounted-owner` passed 1/1; `cad_editor_json_import a_full_copy` **failed at 1,000** |
| 3 | `81a-full-copy-import-fault-import` | missing `Fault` import of 81 | compiles | the build |
| 4 | `81b-full-copy-law-tells-why` | law only: prints each size and, on refusal, what the editor told | not run | `cad_editor_json_import a_full_copy` |
| 5 | `81c-large-edits-law-portion` | law only: import portions small enough for one command | not run | `cad_editor_import_progress move_property` |
| 5b | `81d-large-edits-law-names-fewer` | law only: an edit command carries at most 8 KB, so it names 100 of the 520 objects (81c alone fails on this) | dry run only | `cad_editor_import_progress move_property` (not run) |
| 6 | `82-standing-grant-axes` | standing grant axes (its owner) | see its owner | see its owner |
| 7 | `84-gumball-on-selection` | the gumball shows on movable selected objects; a view setting "Gumball" replaces the Dislocate utility | dry run and parse only | unit suite `view-model`, `rendered-scene-and-manifest` (not compiled) |
| 8 | `55-silent-commands` | menu, palette and search commands ask for their values, act on the selected or only entry, or say why nothing changed; plumbing leaves the menu | dry run and parse only | `cad_editor_import_progress silent_commands` (not compiled) |
| 9 | `52-names-notices` | counted default names; two "new plane" rows; plane tools named "Construction Plane from Three Points / from Face"; older and newer file told apart; delete rows as buttons | dry run and parse only | `document-copy`, `json-import` picker law (not compiled) |
| 10 | `85-selection-without-ids` | the gumball names no ids: drag, rotate and arrow nudge act on the selection, and the editor derives the movable objects (locked stay with a notice, hidden are left out), so a selection of any size passes | dry run and parse only | `view-model` gumball laws, `large-edits` 1,000 selected with 3 locked (not compiled) |
| 11 | `86-command-too-large-notice` | a command above its tool's size is refused with a declared notice stating both numbers (en, de), instead of the framework's bare text | dry run and parse only | `large-edits` too-large law (not compiled); the notice in the browser is open |

For the small v19.1 on `~/.sbc/s-v19c` alone: `85v19-selection-without-ids` (85 and 86 together, with their laws).

### Page-side senders of id lists to the CAD guest (`~/.sbc/w`, under `…/🧱️elements/`)

| Sender | What was done |
|---|---|
| `🌐️World3dHost/🧮️gumball-math/🟦️.ts:49` (`world3dGumballSelectionArgsV1`: drag, `World3dHost/🟦️.tsx:310` nudge, `👇️hover-and-placement/🔶️active-utility/🟦️.ts:76`) and `:181`, `:224` (built from it) | the guest publishes `gumballSelectionIds: []`, so they send no ids; page unchanged |
| `📐️Canvas2dHost/🧭️gumball/🟦️.tsx:211-213` | not used by CAD (no 2D canvas window) |
| `🌐️World3dHost/🔗️instance-selection/🟦️.ts:554` | carries the selection itself, not a command's targets |

Panel rows, menus, shortcuts and the context menu of CAD send no id lists: the editor already derives their targets from the selection.

Still limited by the 8,192 bytes of a command: a script or agent that names many objects. 86 answers it with a notice that states both numbers.

Not in the list: `53-open-mesh-law` is already in v19c.

Page (`next-page`, against `~/.sbc/w`): `84-gumball-drag-threshold` (4 px before a drag moves; `drag-start.test.ts` passed 1/1); `52b-version-stopgap-out` removes the page's older/newer mapping of 56b and goes in **with** the v20 guest, not before (`import-reason.test.ts` 14/14 without it); `52-search-names` (tool names with spaces in the search list; 7/7 in a copy of `w`).

## 55: silent entries of the 247, taken in and left out

Taken in: Translate, Rotate, Scale, Set Projection, Rename Node, Edit Annotation, Rename/Delete Construction Plane, Delete Annotation (menu and context), Rename/Colour/Material/Move/Delete Layer, Hidden/Locked of a layer, the three sun values (all ask or use the selection); Show All, Unlock Selected, Unlock All (notice); End Isolation, Shaded and Shaded with Edges when already shown, Pick everything when already picked (notice); Patch Object, Patch Selection, Drag Annotation, Set Camera, Set Projection Parameter (out of menu, palette and search).

Left out:

- Paste with an empty clipboard: the clipboard is the framework's, an empty paste never reaches the editor.
- Section along X/Y/Z, on/off, flip, forward/back, No section: not shown to be silent (the check script cannot see the section).
- Add Node without asking a name: it acts and shows; 52 gives it a counted name.
- Create > Start Tool…: not silent, it opens its form.

Open before these laws count: 84, 55 and 52 have never been compiled. That the "nothing was changed" notice is really shown needs the browser check.

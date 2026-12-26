# 🧩️ Rows 1, 6, 12, 13, 14, 15 and 27 as patches beside `ccy` (25 December 2026)

None is applied to `ccy`. None is compiled or run in Rust. Each applies alone to `ccy` as it stands at 22:56 (dry run, no rejects).

## Order

| Step | Patch | Needs | Report |
| --- | --- | --- | --- |
| 1 | `rows-12-ccy-1225.patch` | nothing | `row-12-ccy-1225.md` |
| 2 | `rows-13-ccy-1225.patch` | nothing | `row-13-ccy-1225.md` |
| 3 | `rows-13b-ccy-1225.patch` (File > New offers the templates) | row 13 | `row-13b-ccy-1225.md` |
| 4 | `rows-14-after-13-ccy-1225.patch`; plain `rows-14-ccy-1225.patch` if row 13 is left out | nothing | `row-14-ccy-1225.md` |
| 5 | `rows-15-ccy-1225.patch` | nothing | `row-15-ccy-1225.md` |
| 6 | `rows-27-after-others-ccy-1225.patch` after all of 1 to 5; plain `rows-27-ccy-1225.patch` on `ccy` alone | nothing | `row-27-ccy-1225.md` |
| 7 | `rows-6-ccy-1225.patch` | nothing | `row-6-ccy-1225.md` |
| 8 | `rows-1-ccy-1225.patch` | nothing | `row-1-ccy-1225.md` |

The row 27 variant was made and checked only for the full sequence. With some earlier rows left out, try the plain patch first; if it rejects, the hunks are in the context menu of `play-app` and in the `completeness` test.

## What already existed

- 12: the north arrow. 13: `newFromTemplate`. 14: `loadTypes` with dependencies. 15: PNG and JPEG of views. 27: OBJ, ASCII STL, COBie with 8 sheets.

## Rows 15 and 27

- 15 adds: sheets as PNG and JPEG with `dpi`, context menu rows; removes the 3D window's picture offer, which exported a 2D view. No 3D picture exists.
- 27 adds: OBJ with `.mtl` and one group per element (a ZIP), binary STL (its test file is hex text, so the patch can carry it), COBie with all sheets except the optional Instruction, built in steps and cancellable, a refusal above 32 MiB, a context menu and key chords.

## Rows 6 and 1, and the COBie names

- 6 existed mostly (units, tool options, readouts, section box, converted CSV/XLSX). Added: the language's decimal sign on drawing labels and a unit in every measured CSV/XLSX heading. Import/export notes and stored diagnostic texts still say metres; default-unit sheet schedules have no unit in the heading.
- 1 existed mostly (distances on walls, columns, components, openings; typing; one undo step). Added: distances along a wall to crossing walls and grid lines, gaps between openings, hidden elements left out, pin and impossible-value notices. Distances go to wall axes, not faces; under 100 ms is reasoned, not measured; 3D shows no labels.
- COBie (`row-27b-ccy-1225.md`): sheet and column names agree with BS 1192-4:2014 read from a third-party copy. Open: the US (NIBS) template was not reached; `AssemblyType` is 7th in our header-only Assembly sheet and 4th in BS 1192-4; `ApprovalBy` and five `Category-*` PickLists columns are unconfirmed. No patch.

## Fresh read by agents that wrote none of them (`read-rows-12-14-1225.md`, `read-rows-15-27-6-1225.md`, "Fresh read" in `row-1-ccy-1225.md`)

Corrected: a COBie issue author without a Contact row (27); an unused binding and a load notice that now says where to tick (14). Row 1 now measures clear distances to faces by default, switchable to axes (`mod+alt+f`, Tools menu, plan toolbar). The variants are rebuilt by `rebuild-rows-variants-1225.sh`.

Left as found: File > New and Alt+N in BIM always ask for a template (13b); the Library panel cannot be opened by a command, the framework has no such effect (14); in face mode 0 cannot be typed, so a dimension cannot set a wall flush (1); components are measured from their placement point (1).

## Open

- COBie column names are checked against IfcOpenShell and xBIM, not the official template; the COBie oracle has not read a workbook written by the Rust code; no third-party XLSX reader is installed (`zipfile` and XML).
- Image oracle: the Pillow check ran on the fixture; the comparison of our PNG and JPEG output is in Rust tests that have not run.
- A headless export with neither a language nor a view still gets English; a 16 MP PNG over a photo underlay could exceed 32 MiB, and `exportSheets` has no message for that.
- `exportModel` as PNG from the command palette in the 3D window still draws the first 2D view.

## Checked on the full sequence (throwaway copy)

All eight in order: no rejects; 359 BIM crates within limits; locks clean in all four workspaces; changed Rust files parse.

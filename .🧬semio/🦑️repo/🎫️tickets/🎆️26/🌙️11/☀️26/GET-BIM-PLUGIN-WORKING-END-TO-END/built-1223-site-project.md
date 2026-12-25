# 🏔️ Editor side of site, foundations, project units, georeference, roofs and winders (2026-12-23)

Private copy `~/.frz/features1223`. Nothing was compiled; no Rust test ran. Only `python3 -I` oracle for the display cases ran.
`A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`.

## Built
| item | what |
| --- | --- |
| Project units | `E/🧩️entities/📏️display`: properties panel shows and `setField` reads lengths, areas, volumes (when units differ from default) and angles (always) through `units::format`/`parse`, EN/DE; unchanged text keeps the stored value |
| Project information | rows number, client, address, status, issue date, 9 unit rows; fixed the `SetProjectInfo` literal that lacked the new fields |
| Foundations | entity kinds foundation and foundation type (properties, outliner, create, delete, library), tool `foundation` (wall strip, column pad, point pad, dragged line; Alt+T; type option) |
| Terrain, pad | entity kinds; `add_points`/`remove_points` rows (`edit-terrain-points`), tools `terrain-point` (height option) and `building-pad` (polygon or rectangle, site coordinates) |
| Scope box, view range | scope box kind and tool; view rows top, bottom, scope box, section box |
| Revision cloud | kind and plan tool (needs a sheet revision) |
| Georeference | 11 site rows; IFC export (IFC4 `IfcProjectedCRS`+`IfcMapConversion`, 2x3 `ePSet_*` on the site) and import of both; true north was already exported/imported |
| Roofs, winders | roof options shape (9) and pitch; stair option and field `winders` |

Labels in English and German, fault notices for the new refusals. Fixtures with Rust tests: `E/🧩️entities/📏️display/🧪️tests` (with `🔮️oracle.py`), `E/🧩️entities/🏔️site/🧪️tests`, `E/🧵️gestures/🏔️site/🧪️tests`. New rows in the refresh-scope fixture and the command list test.

## Left
- Placed scope boxes and revision clouds are not drawn (no inference produces `RevisionCloud`/scope linework; spec §3.13 `detailing`). Put it outside `plan-linework`. Clouds cannot be drawn on sheets with the tool (create from the outliner).
- No on-screen move or vertex grips for foundations, pads, scope boxes, clouds, terrain points; no move/rotate/mirror/copy check for them.
- No element context-menu entries beyond the generic rename/delete; no key for the terrain, pad, scope box and cloud tools.
- IFC still missing: `Semio_ProjectInfo`/`Semio_ProjectUnits`/`IfcPostalAddress`/`IfcActor`, terrain and pad (`IfcGeographicElement`), winder stair types and `Semio_Roof`, footing coverage not checked. No IFC georeference test.
- Units: not applied to schedules, dimensions of the plan readouts, gesture typed input, tool options or `length`-less custom texts (boundary, support, camera, section box stay metres).
- Point grids (`add_points`) have no CSV import.
- No tests for the roof preset, winder option, foundation and outline gestures.
- `dispatch-context` is at 3755/4000 lines, `panels/coordination` 3634/4000.

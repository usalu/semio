# What the hole-bridge bug made wrong (2026-12-23)

Read-only audit of `~/.frz/bim`. Nothing was compiled. Numbers come from the Python port, extended in a scratch copy with the section code and the front-face coverage. Places marked "read" were only read in the source.

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `I` = `S/🧬️schema/💡️inferences`, `X` = `S/🚪️io/📤️export`.

## Result

1. **The numbers people read were right.** Quantities, schedules, CSV, IFC quantities, rooms, finishes and plans take walls, slabs and ceilings from outline arithmetic.
2. **The pictures were wrong.** 3D, glTF, elevations and sections use the mesh.
3. **One number can be wrong: energy.** A floor or ceiling part with two or more holes is triangulated and its triangles are added up. The committed house has one such part, and it came out right.
4. **No committed fixture holds a wrong number.**
5. **The live tree still has the bug.** `🧰️framework/🔨️modules/📐️geometry/🔺️triangulation/🦀️.rs` line 244 in `~/Documents/semio` has the old test. Only `~/.frz/bim` has the fix (lines 85 and 109 to 115).

## Size and sign of the error

**The covered area is never too small.** The bridged ring always has the right signed area. When the clipping gets stuck, a rest of negative area is dropped, so the sum of the triangles is too large by that rest. 0 of 18,000 random cases were too small. It also means: if the area is right, the triangulation is right.

| Wall | Mesh volume | Right | Excess | Gross volume |
| --- | --- | --- | --- | --- |
| `w-g-north` | 13.2124 | 9.1945 | +43.7 % | 10.36 |
| `w-u-south` | 9.8938 | 8.5581 | +15.6 % | 9.99 |
| `w-u-north` | 12.0546 | 8.20845 | +46.9 % | 9.99 |
| all 30 walls | 178.47 | 169.27 | +5.4 % | |

Two of the three exceed their own gross volume, so a check "net at most gross" would catch them. `w-u-south` stays below it, and a total of +5 % looks plausible.

Per layer (m3, wrong / right):

| Wall | plaster 15 mm | brick 175 mm | insulation 160 mm | plaster 20 mm |
| --- | --- | --- | --- | --- |
| `w-g-north` | 0.5170 / 0.3578 | 6.1483 / 4.2679 | 5.8084 / 4.0522 | 0.7386 / 0.5166 |
| `w-u-south` | 0.3841 / 0.3326 | 4.5871 / 3.9698 | 4.3654 / 3.7742 | 0.5572 / 0.4815 |
| `w-u-north` | 0.4707 / 0.3184 | 5.6040 / 3.8044 | 5.3046 / 3.6230 | 0.6752 / 0.4626 |

In general (3,000 random cases per row, excess over the right net area among the wrong ones):

| Case | Wrong | Median | 5 % to 95 % |
| --- | --- | --- | --- |
| plate, 2 holes | 47 % | +35 % | 16 to 58 % |
| plate, 3 holes | 72 % | +42 % | 18 to 70 % |
| plate, 4 holes | 83 % | +48 % | 19 to 78 % |
| wall, 2 windows, mixed heights | 33 % | +47 % | 28 to 65 % |
| wall, 3 windows, mixed heights | 57 % | +51 % | 17 to 73 % |
| wall, 4 windows, mixed heights | 75 % | +56 % | 19 to 83 % |

One element is thus off by a lot, never by a little. A total over many elements can hide it.

## Outputs

Only three places in BIM hand holes to the triangulation: wall, slab and ceiling solids (`I/🧊️element-solids`: `🧱️walls` 191, `⬜️slabs` 39, `🔲️ceilings` 43), the energy parts (`I/🌡️energy-envelope` 644) and the section caps (`I/🖼️view-linework/🏛️vertical` 39). Roofs, columns, beams, stairs, ramps, railings, sweeps, curtain walls, window fillers, families and MEP pass none, so their mesh volumes were right.

| Output | Source of the number | Affected | Error | Place |
| --- | --- | --- | --- | --- |
| Wall quantities, per layer too | layout and opening rectangles | no | | `I/🧮️quantities` 316 to 347 |
| Slab, ceiling quantities | outline less holes | no | | `I/🧮️quantities` 406 to 463 |
| Roof, stair, railing, curtain wall, opening, component, net beam volume | mesh, but without holes | no | | `I/🧮️quantities` 382, 471, 482, 521, 541, 548, 595, 669 |
| Schedules, totals | quantity rows | no | | `I/📋️schedules/🗂️rows` 350 to 391; `I/🧮️quantities` 746 to 766 |
| CSV | schedule table | no | | `X/📊️csv` 48 |
| Costs | quantity rows; no caller outside its own folder found | no | | `I/💰️costs` 231 |
| Finishes | room perimeter, height, region areas | no | | `I/🎨️finishes` 95 to 160 |
| Rooms, zones | regions, no triangles | no | | `I/🏠️spaces` 289; `I/🏘️zones` 75 |
| Wall layout, joins | one ring without holes | no | | `I/🧱️wall-layout/🔗️joins` 305 |
| Energy: wall and window surfaces | rectangles | no | | `I/🌡️energy-envelope` 600 to 634 |
| **Energy: floor and ceiling parts with 2+ holes** | sum of the triangles | **yes** | area and heat loss of the part too large, sizes as for plates; none in the committed house | `I/🌡️energy-envelope` 641 to 685, summed at 800 to 836 |
| **Energy export, gbXML areas** | the same surfaces | **yes, same case** | overlapping surfaces, too much floor or ceiling area; space area and volume stay right | `X/🔋️energy/🏗️build` 359; `X/🌿️gbxml` 555 |
| Property panel: volume, area, mass | quantity rows | no | | `S/✏️editor/🧩️entities/🧮️field-tables` 302 to 307 |
| Property panel: envelope area, glazing ratio | energy envelope | only with the energy case | as above | same file, 311 to 314 |
| Property formulas | family parameters only; they cannot read a volume or area | no | | `I/🧬️families/🧮️parameters`; `I/🏷️effective-properties` |
| Rule checks | stairs, doors, ramps, rooms, zones | no | | `I/⚖️rule-results` 125 to 128 |
| Diagnostics: overlapping elements | footprints | no | | `I/⚠️diagnostics/💥️clashes` |
| **Clash sets** | mesh | **yes** | false hard clash for anything that passes through a falsely filled opening; the inside test counts ray hits and can flip | `I/🧨️clash-sets` 98, 226; `📐️geometry/💥️collision` 441, 540 |
| Structural model | layout, authored outline, loads | no | | `I/🦴️analytical-members` 37 to 44 |
| Plan drawings | footprints and frames | no | | `I/🗺️plan-linework/🧱️walls` 50 |
| **Section** | plane through the mesh, open lines dropped | **yes** | see below | `I/🖼️view-linework/🪓️cut` 53 to 56 |
| **Elevation** | mesh as cover | **yes** | see below | `I/🖼️view-linework/👁️hidden-lines` 67, 506 |
| **Sheets, SVG and PDF** | those drawings | **sections and elevations yes, plans no** | see below | `I/📄️sheet-layout` |
| **3D display** | mesh | **yes** | window openings closed, faces doubled (flicker possible) | `S/🖌️render/🧊️world` 64 to 73 |
| **Picking in 3D** | the drawn mesh | **yes** (read) | a click on such a window should hit the wall in front of it | `S/🖌️render/🧊️world` 227 |
| **glTF** | mesh | **yes** | as 3D; volume measured in the file too large | `X/🧊️gltf/🌳️scene` 69 |
| IFC body of walls | extrusion plus opening elements; attached walls a brep without holes | no | | `X/🏗️ifc/🏰️walls` 47 to 157 |
| IFC body of level slabs and ceilings | extruded outline | no | | `X/🏗️ifc/⬜️horizontal` 59; `🔲️ceilings` 38 |
| **IFC body of sloped slabs and ceilings with 2+ holes** | mesh | **yes** | body too large, shell not closed; normals of the single faces stay right | `⬜️horizontal` 57; `🔲️ceilings` 36 |
| IFC `Qto_*` | quantity rows | no | | `🏰️walls` 171; `⬜️horizontal` 78 |
| IFC material layers | types | no | | `🏰️walls` 167 |
| IFC import | takes no volume from a mesh; foreign components become the box of their body | no | | `S/🚪️io/📥️import/🏗️ifc/🪑️components` 3 |
| **Text form of the solids** (`volume` per element) | mesh | **yes** | the wall table above | `S/🚪️io/📝️text/💡️inferences/🧊️element-solids` 14 |

### The house in pictures (port)

- **Elevations:** the front faces of the three walls cover all 9 of their windows completely. North loses 7 windows and south 2. The outlines of the openings lie on the face and should stay; frames and panes behind it vanish.
- **Section B** (x = 5 m) cuts all three walls:

| Wall | Drawn cut height | Right | What one sees |
| --- | --- | --- | --- |
| `w-g-north` | 2.80 m | 2.80 m | right |
| `w-u-south` | 0 | 2.70 m | the cut is missing |
| `w-u-north` | 2.70 m | 1.35 m | solid wall where a window is |

- **Any cross-section:** wrong along 19 % (`w-g-north`), 100 % (`w-u-south`) and 34 % (`w-u-north`) of the wall length. The port follows the order of the Rust source; which lines close can depend on it.
- **Section A** runs parallel to these walls and does not cut them. They stand behind the plane, so what lies behind their windows is hidden.
- **Clash sets of the house:** not computed. I expect no change. They test columns, beams, slabs and stairs, and none of these passes through a window. The false faces are also parallel to the test ray (+x).

## Wrong values in fixtures, oracles and tests

**None found.** Checked:

| Check | Result |
| --- | --- |
| 3,282 snapshots, 17,443 faces, 37 different faces with 2+ holes | 12 are wrong: the 3 walls times 4 layers |
| Files with these walls | `S/🖼️assets/🏡️house/📸️snapshot.json`; under `S/🧪️tests/🧫️fixtures`: `🌿️gbxml/🏠️house/📸️snapshot/🔣️.json`, `🏗️ifc/🔥️energy/📸️snapshot/🔣️.json`. All three are inputs |
| Search for 13.21, 9.893, 12.05 | two hits for 13.21, in the `ramps.ifc` files, unrelated |
| `🏢️ifc4/🏡️example-house/🔬️measure/🔣️.json` lines 192, 202, 203 | 9.1945, 8.20845, 8.5581: **right**, measured by IfcOpenShell |
| `🏢️ifc4/🏡️example-house/🏡️example-house.ifc` and `🏗️ifc/🔥️energy/energy-4.ifc`, `NetVolume` | right |
| `🌿️gbxml/🏠️house/gbxml.xml`, attic floor (38 triangles, 3 holes) | right: 3.5695 + 70.4261 = 73.9956 m2, no overlap (Shapely) |

Not checked: 2 synthetic SQLite snapshots the port cannot read, and the energy parts of models other than the 4 gbXML files.

**Why no test noticed:**

| Test | Why it stayed green |
| --- | --- |
| Quantity against mesh, tolerance 1e-4 (`I/🧮️quantities/🧪️tests/🔬️unit` 238 to 252) | the right check, but it runs only on the `🏗️building` fixture, which has no failing wall |
| House example (`S/📚️examples/🏡️house/🧪️tests/🧩️example` 112) | tests `w-g-south` and the slab, from outlines; looks at no wall mesh |
| House, stage by stage and incremental | compares our result with our result |
| House sheets (same file, 289) | asks only that a viewport is not empty |
| IfcOpenShell and gbXML oracles | independent and right, but the wall mesh is not in those files |
| glTF oracle (three.js) | uses another house (`🏗️ifc/🏠️house`) without such a wall |
| Section and elevation tests | one room without two unequal windows in a wall |
| Framework fixtures | no case with two unequal holes |

Cheapest guard: run the quantity-against-mesh check on house, demo and office, with ceilings included.

## Outputs that disagree with each other

With the bug (today in the live tree):

1. **Schedule against solid:** `w-g-north` 9.19 m3 in the schedule and property panel, 13.21 in the text form of the solids and in glTF.
2. **IFC against glTF:** the same wall, right in one file and wrong in the other.
3. **Plan against elevation and section:** the plan shows the windows, the others do not.
4. **IFC against itself:** a sloped slab or ceiling with 2+ holes has a right `NetVolume` or `NetArea` and a too large body.
5. **Energy against rooms:** the ceiling parts of a space can add up to more than its floor area.
6. **Two clash lists:** diagnostics use footprints, clash sets use meshes.

With the fix 1 to 5 agree in all cases the port covers. Number 6 stays, because the two lists follow different rules.

## Other triangulations with holes

No plugin except BIM uses the triangulation of `📐️geometry` with holes. Inside the framework only `📐️geometry/🕸️mesh` does (lines 269, 461, 551). These have their own code. The percentages are from quick ports on 600 random cases each, not from the Rust.

| Place | Method | Likely effect |
| --- | --- | --- |
| `🧊️3d/🥽️mesh/📄️document/🔺️polygon-triangulation` 83 (`from_face_loops`) | nearest pair of corners | **looks broken already with one hole:** wrong in 100 % of the cases, the opening is partly filled. Its test counts triangles only. Found callers: tests. Verify first |
| `📕️norm`, `🪟️visual-windows/🧊️viewport3d/🧮️mesh` 73 | nearest visible corner, first copy | same kind of mistake, 1 to 2 % of the cases; 3D picture of a section |
| `📕️norm/🎬️structural-scene/🧮️tessellation/🔺️triangulate` 89 | as ours, picks the right copy | no failure found |
| `📐️brep/💡️queries/🧩tessellation/📐️planar-preview/🌉️bridges` | tests corner and crossings | looks sound (read) |
| `📐️brep/💡️queries/🧩tessellation`, `🏗️fem/⚙️engine/🕸️mesh`, `📕️norm/🧮️mechanics/🔲️section/🕸️mesh` | other methods, no hole bridge seen | not this bug (read) |

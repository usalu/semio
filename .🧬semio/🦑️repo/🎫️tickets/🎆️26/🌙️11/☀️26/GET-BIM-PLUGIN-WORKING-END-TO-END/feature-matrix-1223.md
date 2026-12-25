# 📊️ BIM feature matrix (2026-12-23)

Compared with what an author expects from Revit, ArchiCAD or Vectorworks. Source audit by four read-only agents; per-capability tables with file evidence:

| Area | Report |
| --- | --- |
| Modelling and editing | [audit-1223-model.md](audit-1223-model.md) |
| Views, drawings, sheets, schedules | [audit-1223-docs.md](audit-1223-docs.md) |
| Types, project, collaboration, UX, languages | [audit-1223-project.md](audit-1223-project.md) |
| Import and export | [audit-1223-io.md](audit-1223-io.md) |

Nothing here was compiled or executed. Status is from reading source; "missing" from searches. `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Present and wired
Walls, curtain walls, openings, doors, windows, slabs, roofs (flat, shed, gable, hip, mansard), ceilings, straight stairs, ramps, railings, beams, columns, components, MEP routes, grids, storeys, rooms, zones, groups; move, copy, rotate, mirror, align, trim, extend, split, offset, arrays, match, box select, select similar, hide, isolate, snapping, numeric input, undo, shortcuts, context menu; plan, section, elevation, 3D and detail view kinds; linear dimensions, tags, text; schedules with sort, filter, group, totals; sheets and revision table; phases, design options, clashes, rules, issues; IFC, gbXML, BCF, glTF, SVG, PDF, DXF (plans), CSV; English and German labels (1,535 rows, none empty).

## Gaps, ranked by how often an author needs them
State: M missing, P partial, U exists but not reachable in the interface, F in the frozen tree only. Owner `bim-live` = carried by the live-tree session, not built here.

### Every day
| # | Item | State | Note | Owner |
| --- | --- | --- | --- | --- |
| 1 | DXF, PDF, image underlays with calibration | F | `~/.frz/bim-1223e` `🚪️io/📥️import/🖇️underlay` | bim-live |
| 2 | Pin and unpin elements (guards move, edit, delete) | M | only a storey delete guard in `🌊️cascade` | here |
| 3 | Duplicate type; type editor | M / P | | here |
| 4 | Material colour editable; hatch patterns | U / M | `Material.color` stored, no field | here |
| 5 | Angular, radial, diameter, slope dimensions; spot elevation and coordinate | M | `Dimension` is linear only | here |
| 6 | 2D detailing: detail lines, filled regions, insulation, break line, detail components, drafting view | M | | here |
| 7 | Detail callout tool with pointer crop and sheet reference | P | detail view reachable through the command palette only | here |
| 8 | View templates; per-element and filter-based visibility and graphic overrides | M | category hiding only | here |
| 9 | Line weights and line styles; object styles | M | | here |
| 10 | Tag all untagged; keynotes | M | | here |
| 11 | Fillet (corner radius) | M | `corner` makes sharp corners | here |
| 12 | Temporary dimensions of the selection, editable | P | live readouts while drawing only | here |
| 13 | Mixed values shown on multi-selection | ? | `set-field` takes many ids; panel behaviour not confirmed | verify |

### Every project
| # | Item | State | Note | Owner |
| --- | --- | --- | --- | --- |
| 14 | Stair L-turn, U-turn, winders, landings | U | schema has the flights, no gesture | here |
| 15 | Foundations: strip, pad, footing | M | | here |
| 16 | Terrain and building pad | M | | here |
| 17 | Wall profile edit (sketched outline) | M | | here |
| 18 | More roof shapes (barrel, butterfly, gambrel, footprint with per-edge slope) | P | | here |
| 19 | Section box, scope boxes, top and bottom view range | M / P | | here |
| 20 | Revision clouds | M | | here |
| 21 | Colour-fill legends, area plans, symbol legends | M | | here |
| 22 | Schedule formulas (calculated columns) | M | | here |
| 23 | Sun position, sun path, shadows | M | | here |
| 24 | Project units; project information fields | M / P | | here |
| 25 | IFC georeferencing (`IfcMapConversion`, `IfcProjectedCRS`, true north), both ways | M | | here |
| 26 | IFC surface colours on export; quantities on import | M / P | import already reads colours | here |
| 27 | IFC import that merges under undo; linked models | M | import replaces the document | here |
| 28 | DXF export of sheets; DXF model import | P / M | | here |
| 29 | New project from template; help and onboarding | M | | here |
| 30 | Change history panel; conflict notices | M / P | framework concern, check first | framework |

### Now and then
| # | Item | State |
| --- | --- | --- |
| 31 | Stacked walls | M |
| 32 | Model lines, masses | M |
| 33 | MEP fittings (elbow, tee, transition) | M |
| 34 | PNG and JPEG export of views | M |
| 35 | Load families or types from another file | M |
| 36 | Visual styles, walkthrough camera | P / M |
| 37 | Custom keyboard shortcuts | M |
| 38 | 47 English-only fault texts, north arrow | P |
| 39 | COBie, OBJ, STL export; gbXML, glTF, CSV import; point clouds | M |

## Order of work
New modules that touch few shared files come first, so that they do not collide with the live-tree repair. Registry rows (mutations, utilities, terminology) are added only after `bim-live` confirms which files it will overwrite.

## Progress on 2026-12-23 (nothing below has compiled or run its Rust tests)
| Item | What exists | Still needed |
| --- | --- | --- |
| 3 duplicate type, 4 colour | written in the editor, read-checked | compile, tests; hatch crate not wired |
| 10 tag all | written | compile, tests; keynotes (schema) |
| 11 fillet, 14 stair turns | written, options bar included | compile, tests; curved members, right-hand U turn |
| 22 schedule formulas | own crate | field on the schedule (schema), wiring |
| 23 sun and shadows | own crate | wiring, 3D shadows; NREL reference values from memory |
| 26 IFC colours and quantities | two crates | call-site rows in `registry-rows-1223.md` |
| 28 DXF of sheets | own crate | wiring; DXF model import |
| 2, 5–9, 15, 16, 19, 20, 24, 25 | reviewed schema design, `schema-design-1223.md` | batch 0 crate splits, then batches 1–8 |

Not started: 7 callout tool, 12 temporary dimensions, 13 mixed-value check, 17, 18, 21, 27, 29, 30–39 (1 underlays is carried by `bim-live`).

## Shortcuts

Source tree: `~/.frz/features1223-r1` (not compiled). Test: `✏️editor/🧪️tests/⌨️completeness`. No binding combines Alt and Shift.

- There is no two-step (`Alt+M`, then a key) form in the editor or the shell: `Alt+M` mirrors. All 26 letters are taken bare, with Shift and with Alt, so the ten former Alt+Shift keys use Shift+digit and Ctrl/Cmd+Shift+H. Shift+2 stays free: it types the `@` of a typed offset.
- Pin, detail line, filled region, angular dimension and tag keep their one-modifier chords, the shortest free ones.
- Open, shell side: `keyboardEventMatchesChord` maps a composed symbol back to its letter only with Cmd+Alt, so plain Option+letter shortcuts should not fire on macOS (read from code, not run).

| Keys | English | Deutsch |
|---|---|---|
| `Ctrl/Cmd+Z` | Undo | Rückgängig |
| `Ctrl/Cmd+Shift+Z` | Redo | Wiederholen |
| `Delete`, `Backspace` | Delete Selection | Auswahl löschen |
| `Shift+F` | Flip Walls | Wände wenden |
| `Ctrl/Cmd+Shift+V` | Paste in Place | An gleicher Stelle einfügen |
| `Ctrl/Cmd+D` | Duplicate | Duplizieren |
| `Ctrl/Cmd+G` | Group | Gruppieren |
| `Ctrl/Cmd+Shift+G` | Ungroup | Gruppierung aufheben |
| `Ctrl/Cmd+A` | Select All on Storey | Alles im Geschoss auswählen |
| `Shift+A` | Select All of This Type | Alle dieses Typs auswählen |
| `Alt+G` | Tag All Untagged | Alle ohne Kennzeichnung kennzeichnen |
| `H` | Hide Elements | Bauteile ausblenden |
| `J` | Isolate Elements | Bauteile isolieren |
| `Shift+J` | Show All Elements | Alle Bauteile anzeigen |
| `PageUp` | View Storey Above | Geschoss darüber anzeigen |
| `PageDown` | View Storey Below | Geschoss darunter anzeigen |
| `Shift+R` | Attach to Roof | An Dach anbinden |
| `Shift+O` | Join Walls | Wände verbinden |
| `Alt+O` | Unjoin Walls | Wandverbindung lösen |
| `Alt+Up` | Move to Storey Above | Ins Geschoss darüber verschieben |
| `Alt+Down` | Move to Storey Below | Ins Geschoss darunter verschieben |
| `Shift+H` | Apply Conditions | Bedingungen übertragen |
| `Alt+H` | Clear Conditions | Bedingungen entfernen |
| `Alt+X` | Pin or Unpin | Fixieren oder lösen |
| `Ctrl/Cmd+Shift+H` | Hide in This View | In dieser Ansicht ausblenden |
| `Shift+0` | Halftone in This View | In dieser Ansicht gerastert darstellen |
| `Alt+I` | Import Underlay | Unterlage importieren |
| `Escape` | Cancel Drawing | Zeichnen abbrechen |
| `Enter` | Finish Drawing | Zeichnen beenden |
| `Alt+R` | Turn Tool Forward | Werkzeug vorwärts drehen |
| `Shift+1` | Turn Tool Back | Werkzeug rückwärts drehen |
| `Ctrl/Cmd+Alt+R` | Quarter Turn | Vierteldrehung |
| `Alt+M`, `Space` | Mirror Tool | Werkzeug spiegeln |
| `Tab` | Next Family or Section | Nächste Familie oder Querschnittsart |
| `Shift+3` | Previous Family or Section | Vorherige Familie oder Querschnittsart |
| `Alt+PageUp` | Raise Elevation | Höhenlage erhöhen |
| `Alt+PageDown` | Lower Elevation | Höhenlage verringern |
| `Alt+T` | Next System | Nächstes System |
| `Alt+S` | Structural support | Auflager |
| `Alt+P` | Point load | Einzellast |
| `Alt+L` | Line load | Linienlast |
| `Alt+A` | Area load | Flächenlast |
| `V` | Select | Auswählen |
| `E` | Move | Verschieben |
| `Q` | Rotate | Drehen |
| `W` | Wall | Wand |
| `A` | Arc wall | Bogenwand |
| `U` | Curtain wall | Vorhangfassade |
| `C` | Column | Stütze |
| `B` | Beam | Träger |
| `Alt+B` | Arc beam | Bogenträger |
| `Alt+C` | Column tilt | Stützenneigung |
| `Shift+U` | Curtain grid line | Fassadenrasterlinie |
| `Alt+U` | Curtain panel | Fassadenfüllung |
| `S` | Slab | Decke |
| `Shift+S` | Slab from walls | Decke aus Wänden |
| `I` | Ceiling | Unterdecke |
| `Shift+I` | Ceiling from space | Unterdecke aus Raum |
| `R` | Roof | Dach |
| `N` | Window | Fenster |
| `D` | Door | Tür |
| `O` | Opening | Öffnung |
| `T` | Stair | Treppe |
| `L` | Railing | Geländer |
| `Shift+T` | Ramp | Rampe |
| `Shift+C` | Component | Komponente |
| `Shift+M` | MEP route | TGA-Leitung |
| `P` | Space | Raum |
| `G` | Grid line | Rasterlinie |
| `M` | Measure | Messen |
| `Shift+W` | Split wall | Wand teilen |
| `Shift+B` | Wall sweep | Wandprofil |
| `K` | Copy | Kopieren |
| `Shift+K` | Mirror | Spiegeln |
| `Y` | Array | Reihe |
| `Shift+Y` | Radial array | Kreisreihe |
| `F` | Offset wall | Wand versetzen |
| `X` | Trim wall | Wand kürzen |
| `Shift+X` | Extend wall | Wand verlängern |
| `Z` | Align | Ausrichten |
| `Shift+Z` | Split beam or slab | Träger oder Decke teilen |
| `Shift+Q` | Trim or extend two walls to a corner | Zwei Wände zur Ecke stutzen oder verlängern |
| `Alt+F` | Fillet two walls or beams | Zwei Wände oder Träger ausrunden |
| `Shift+P` | Match type and properties | Typ und Eigenschaften übertragen |
| `Ctrl/Cmd+V` | Paste | Einfügen |
| `Shift+D` | Dimension | Bemaßen |
| `Shift+G` | Tag | Kennzeichnen |
| `Shift+N` | Text | Text |
| `Shift+L` | Leader | Hinweislinie |
| `Alt+D` | Angular dimension | Winkelmaß |
| `Alt+J` | Radial dimension | Radiusmaß |
| `Alt+N` | Diameter dimension | Durchmessermaß |
| `Alt+Q` | Spot elevation | Höhenkote |
| `Shift+5` | Spot coordinate | Koordinatenpunkt |
| `Shift+6` | Spot slope | Gefällepfeil |
| `Alt+W` | Detail line | Detaillinie |
| `Alt+Y` | Filled region | Gefüllter Bereich |
| `Shift+7` | Insulation | Dämmung |
| `Shift+8` | Detail component | Detailbauteil |
| `Shift+9` | Break line | Bruchlinie |
| `Alt+Z` | Callout | Ausschnittverweis |
| `Shift+E` | Draw section | Schnitt zeichnen |
| `Alt+E` | Draw elevation | Ansicht zeichnen |
| `Shift+4` | Foundation | Fundament |
| `Alt+K` | Calibrate underlay | Unterlage kalibrieren |
| `Alt+V` | Move underlay | Unterlage verschieben |
| `Shift+V` | Place View | Ansicht platzieren |

## Changes to shared framework crates made by these features (checked 2026-12-23)

Looked at: the feature rows in `registry-rows-1223.md`, every `*.patch` of the feature work, `built-1223-*.md`, `git diff` of the expression module, and `~/.frz/features1223-r1` (it holds only the BIM plugin).

| Crate family | Change by these features |
| --- | --- |
| replication | none |
| store | none |
| spr | none |
| plugin (`semio-plugin*`) | none |
| expression (`🧰️framework/🔨️modules/🧮️expression`) | **yes, already live**: `+` joins two texts, any other kind with text stays `operand-kind` (`📏️kinds/🦀️.rs`, `🧮️evaluation/🦀️.rs`, two fixture files, the Python conformance oracle) |

Not feature changes, although their rows share `registry-rows-1223.md`: `identity-table-1223.patch` (replication) and `split-durable-group-1223.patch` (store) belong to the history-capacity work, are not applied and are not needed to compile these features. `converge-1223e-0-prerequisites.patch` (stdio drawing parsers, geometry triangulation) belongs to the 1223e chain, not to these features, and must be applied with the copy. The BIM copy emits no `sunDirection`; the shell side of that prop is the browser session's.

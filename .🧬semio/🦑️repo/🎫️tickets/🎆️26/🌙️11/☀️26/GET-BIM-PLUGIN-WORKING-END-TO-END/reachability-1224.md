# 🚪️ Reachability of tools and commands (2026-12-24)

Source: `~/.frz/ccx`, read statically. **Nothing was compiled or run.** "Menu" is the ribbon / rail category (commands: footer category), "palette" the command palette; every row has a label and a description in both languages and an args-bridge arm.

## Fixed

- 11 arm commands named labels and descriptions that did not exist (`cmd_arm_dimension_angle`, `_radius`, `_diameter`, `_spot_elevation`, `_spot_coordinate`, `_spot_slope`, `_detail_line`, `_detail_region`, `_insulation`, `_break_line`, `_callout`): a compile error in the editor crate. 22 rows added to `✏️editor/🗣️terminology/🎮️command-and-argument-labels/🦀️.rs`.
- New test `every_command_and_utility_has_a_menu_and_a_palette_entry_in_both_languages` in `✏️editor/🧪️tests/⌨️completeness/🦀️.rs` (label, description, menu, palette, bridge arm for every command; label, ribbon group and arm command for every utility).

## Features without a command of their own

| Feature | Reached by |
|---|---|
| Keynotes | `createEntity` kind keynote, properties rows |
| Drafting view, section, detail view | `createView` kind, or the draw tools |
| View templates | `viewTemplate` (palette asks for operation as text) |
| Graphic overrides | `hideInView`, `halftoneInView`, `setGraphic` (text args) |
| Line styles, filters | `drawingStyle`, `viewFilter` (text args) |
| Stair options, roof shapes, project info and units, georeference | `setField` and properties rows |
| Section / scope box, view range | scope box tool, `setView` / `setField` |
| Sun study | 3D window measures, `setView` `sun_*` |
| Duplicate type | `duplicateSelection` (Ctrl/Cmd+D), properties row, library menu |
| Tag all | `tagUntagged` (also context menu) |

## Left unchecked

- No Rust compile or test run; the two edited files only pass `rustfmt` parsing.
- The source-closure size limit of the crate that holds the labels was not re-measured (about 3.5 KB added).
- The palette argument forms were not tried: the test only checks that each command has a bridge arm, not that the form values decode.
- The generic commands above are reachable, but from the palette they take raw text for operation and field names instead of choices.
- `setCamera` is in the palette although it only syncs a camera.
- Feature rows above come from the built reports and source names, not from running the UI.

## Commands

| Command | Menu | Palette | English | Deutsch |
|---|---|---|---|---|
| `createEntity` | document | yes | Create Entity | Bauteil anlegen |
| `createView` | create | yes | Create View | Ansicht anlegen |
| `deleteSelection` | document | yes | Delete Selection | Auswahl löschen |
| `renameEntity` | document | yes | Rename Entity | Bauteil umbenennen |
| `setField` | document | yes | Set Field | Parameter festlegen |
| `setView` | view | yes | Set View | Ansicht festlegen |
| `setToolOption` | tools | yes | Set Tool Option | Werkzeugoption festlegen |
| `editFamily` | document | yes | Edit Family | Familie bearbeiten |
| `editSchedule` | document | yes | Edit Schedule | Bauteilliste bearbeiten |
| `exportScheduleCsv` | export | yes | Export Schedule as CSV | Bauteilliste als CSV exportieren |
| `analyseModel` | document | yes | Analyse Model | Modell analysieren |
| `exportModel` | transfer | yes | Export Model | Modell exportieren |
| `exportSheets` | transfer | yes | Export Sheets | Blätter exportieren |
| `armDrawSection` | create | yes | Draw Section Tool | Schnitt-zeichnen-Werkzeug |
| `armDrawElevation` | create | yes | Draw Elevation Tool | Ansicht-zeichnen-Werkzeug |
| `armViewport` | create | yes | Arm Place View | Ansicht platzieren aktivieren |
| `setCamera` | view | yes | Set Camera | Kamera festlegen |
| `canvasPointerDown` | tools | no (pointer input) | Canvas Pointer Down | Leinwand-Zeiger gedrückt |
| `canvasPointerMove` | tools | no (pointer input) | Canvas Pointer Move | Leinwand-Zeiger bewegt |
| `canvasPointerUp` | tools | no (pointer input) | Canvas Pointer Up | Leinwand-Zeiger losgelassen |
| `canvasDoubleClick` | tools | no (pointer input) | Canvas Double Click | Leinwand-Doppelklick |
| `canvasCommitDraft` | tools | no (pointer input) | Finish Drawing | Zeichnen beenden |
| `canvasEscape` | tools | no (pointer input) | Cancel Drawing | Zeichnen abbrechen |
| `worldPointerDown` | tools | no (pointer input) | World Pointer Down | Welt-Zeiger gedrückt |
| `worldPointerMove` | tools | no (pointer input) | World Pointer Move | Welt-Zeiger bewegt |
| `toggleSnap` | tools | yes | Toggle Snap | Fang umschalten |
| `worldPointerUp` | tools | no (pointer input) | World Pointer Up | Welt-Zeiger losgelassen |
| `armSelect` | tools | yes | Select Tool | Auswahlwerkzeug |
| `armWall` | create | yes | Wall Tool | Wandwerkzeug |
| `armWallArc` | create | yes | Arc Wall Tool | Bogenwand-Werkzeug |
| `armCurtainWall` | create | yes | Curtain Wall Tool | Vorhangfassaden-Werkzeug |
| `armColumn` | create | yes | Column Tool | Stützenwerkzeug |
| `armBeam` | create | yes | Beam Tool | Trägerwerkzeug |
| `armBeamArc` | create | yes | Arc Beam Tool | Bogenträgerwerkzeug |
| `armColumnTilt` | transform | yes | Column Tilt Tool | Stützenneigungswerkzeug |
| `armSupport` | create | yes | Place support | Auflager platzieren |
| `armLoadPoint` | create | yes | Place point load | Einzellast platzieren |
| `armLoadLine` | create | yes | Place line load | Linienlast platzieren |
| `armLoadArea` | create | yes | Place area load | Flächenlast platzieren |
| `armCurtainGrid` | create | yes | Curtain Grid Tool | Fassadenrasterwerkzeug |
| `armCurtainCell` | create | yes | Curtain Panel Tool | Fassadenfüllungswerkzeug |
| `armSlab` | create | yes | Slab Tool | Deckenwerkzeug |
| `armRoof` | create | yes | Roof Tool | Dachwerkzeug |
| `armWindow` | create | yes | Window Tool | Fensterwerkzeug |
| `armDoor` | create | yes | Door Tool | Türwerkzeug |
| `armOpening` | create | yes | Opening Tool | Öffnungswerkzeug |
| `armStair` | create | yes | Stair Tool | Treppenwerkzeug |
| `armRailing` | create | yes | Railing Tool | Geländerwerkzeug |
| `armRamp` | create | yes | Ramp Tool | Rampenwerkzeug |
| `armComponent` | create | yes | Component Tool | Komponentenwerkzeug |
| `armRoute` | create | yes | MEP Route Tool | TGA-Leitungswerkzeug |
| `placeComponent` | tools | yes | Place Family | Familie platzieren |
| `openFamily` | view | yes | Open Family | Familie öffnen |
| `searchFamilies` | view | yes | Search Families | Familien suchen |
| `setOverride` | document | yes | Set Parameter Override | Parameter-Abweichung festlegen |
| `gestureTurn` | tools | yes | Turn Tool Forward | Werkzeug vorwärts drehen |
| `gestureTurnBack` | tools | yes | Turn Tool Back | Werkzeug rückwärts drehen |
| `gestureQuarter` | tools | yes | Quarter Turn | Vierteldrehung |
| `gestureMirror` | tools | yes | Mirror Tool | Werkzeug spiegeln |
| `gestureNext` | tools | yes | Next Family or Section | Nächste Familie oder Querschnittsart |
| `gesturePrevious` | tools | yes | Previous Family or Section | Vorherige Familie oder Querschnittsart |
| `gestureRaise` | tools | yes | Raise Elevation | Höhenlage erhöhen |
| `gestureLower` | tools | yes | Lower Elevation | Höhenlage verringern |
| `gestureBack` | tools | yes | Step Back | Schritt zurück |
| `gestureSystem` | tools | yes | Next System | Nächstes System |
| `armSpace` | create | yes | Space Tool | Raumwerkzeug |
| `armGrid` | create | yes | Grid Tool | Rasterwerkzeug |
| `armMeasure` | tools | yes | Measure Tool | Messwerkzeug |
| `armMove` | transform | yes | Move Tool | Verschieben-Werkzeug |
| `armRotate` | transform | yes | Rotate Tool | Drehen-Werkzeug |
| `armSlabWalls` | create | yes | Slab From Walls Tool | Decke-aus-Wänden-Werkzeug |
| `armFoundation` | create | yes | Foundation Tool | Fundament-Werkzeug |
| `armTerrainPoint` | create | yes | Terrain Point Tool | Geländepunkt-Werkzeug |
| `armBuildingPad` | create | yes | Building Pad Tool | Baugrubensohlen-Werkzeug |
| `armScopeBox` | create | yes | Scope Box Tool | Bezugsbox-Werkzeug |
| `armRevisionCloud` | create | yes | Revision Cloud Tool | Revisionswolken-Werkzeug |
| `armCeiling` | create | yes | Ceiling Tool | Unterdeckenwerkzeug |
| `armCeilingSpace` | create | yes | Ceiling From Space Tool | Unterdecke-aus-Raum-Werkzeug |
| `armSplitWall` | transform | yes | Split Wall Tool | Wand-teilen-Werkzeug |
| `armCopy` | transform | yes | Copy Tool | Kopierwerkzeug |
| `armMirror` | transform | yes | Mirror Tool | Spiegelwerkzeug |
| `armArray` | transform | yes | Array Tool | Reihenwerkzeug |
| `armArrayRadial` | transform | yes | Radial Array Tool | Kreisreihen-Werkzeug |
| `armOffset` | transform | yes | Offset Tool | Versatzwerkzeug |
| `armTrim` | transform | yes | Trim Tool | Kürzen-Werkzeug |
| `armExtend` | transform | yes | Extend Tool | Verlängern-Werkzeug |
| `armAlign` | transform | yes | Align Tool | Ausrichten-Werkzeug |
| `armSplit` | transform | yes | Split Beam Or Slab Tool | Träger-oder-Decke-teilen-Werkzeug |
| `armDimension` | create | yes | Dimension Tool | Bemaßungswerkzeug |
| `armDimensionAngle` | create | yes | Angular Dimension Tool | Winkelmaß-Werkzeug |
| `armDimensionRadius` | create | yes | Radial Dimension Tool | Radiusmaß-Werkzeug |
| `armDimensionDiameter` | create | yes | Diameter Dimension Tool | Durchmessermaß-Werkzeug |
| `armSpotElevation` | create | yes | Spot Elevation Tool | Höhenkoten-Werkzeug |
| `armSpotCoordinate` | create | yes | Spot Coordinate Tool | Koordinatenpunkt-Werkzeug |
| `armSpotSlope` | create | yes | Spot Slope Tool | Neigungsangaben-Werkzeug |
| `armDetailLine` | create | yes | Detail Line Tool | Detaillinien-Werkzeug |
| `armDetailRegion` | create | yes | Filled Region Tool | Füllbereich-Werkzeug |
| `armInsulation` | create | yes | Insulation Tool | Dämmungs-Werkzeug |
| `armBreakLine` | create | yes | Break Line Tool | Bruchlinien-Werkzeug |
| `armDetailComponent` | create | yes | Detail Component Tool | Detailbauteil-Werkzeug |
| `armCallout` | create | yes | Callout Tool | Ausschnittverweis-Werkzeug |
| `armTag` | create | yes | Tag Tool | Kennzeichnungswerkzeug |
| `armTextNote` | create | yes | Text Tool | Textwerkzeug |
| `armLeader` | create | yes | Leader Tool | Hinweislinienwerkzeug |
| `armSweep` | create | yes | Wall Sweep Tool | Wandprofil-Werkzeug |
| `armCalibrateUnderlay` | transform | yes | Calibrate Underlay | Unterlage kalibrieren |
| `armMoveUnderlay` | transform | yes | Move Underlay | Unterlage verschieben |
| `importUnderlay` | create | yes | Import Underlay | Unterlage importieren |
| `replaceUnderlay` | create | yes | Replace Underlay File | Datei der Unterlage ersetzen |
| `setUnderlayOpacity` | view | yes | Set Underlay Opacity | Deckkraft der Unterlage setzen |
| `toggleUnderlayVisible` | view | yes | Show or Hide Underlay | Unterlage ein- oder ausblenden |
| `toggleUnderlayLocked` | view | yes | Lock or Unlock Underlay | Unterlage sperren oder entsperren |
| `raiseUnderlay` | view | yes | Raise Underlay | Unterlage nach oben |
| `lowerUnderlay` | view | yes | Lower Underlay | Unterlage nach unten |
| `toggleUnderlayLayer` | view | yes | Show or Hide Drawing Layer | Zeichnungsebene ein- oder ausblenden |
| `flipWalls` | document | yes | Flip Walls | Wände wenden |
| `armCorner` | transform | yes | Trim To Corner Tool | Zur-Ecke-Stutzen-Werkzeug |
| `armFillet` | transform | yes | Fillet Tool | Ausrunden-Werkzeug |
| `armMatch` | tools | yes | Match Properties Tool | Eigenschaften-übertragen-Werkzeug |
| `armPaste` | transform | yes | Paste Tool | Einfügewerkzeug |
| `pasteInPlace` | document | yes | Paste in Place | An gleicher Stelle einfügen |
| `duplicateSelection` | document | yes | Duplicate | Duplizieren |
| `selectPlaced` | selection | yes | Select All on Storey | Alles im Geschoss auswählen |
| `selectSimilar` | selection | yes | Select All of This Type | Alle dieses Typs auswählen |
| `copyToStoreys` | document | yes | Copy to Storeys | In Geschosse kopieren |
| `tagUntagged` | document | yes | Tag All Untagged | Alle ohne Kennzeichnung kennzeichnen |
| `groupSelection` | document | yes | Group | Gruppieren |
| `ungroupSelection` | document | yes | Ungroup | Gruppierung aufheben |
| `removeFromGroup` | document | yes | Remove from Group | Aus Gruppe entfernen |
| `enterGroup` | selection | yes | Edit Group | Gruppe bearbeiten |
| `leaveGroup` | selection | yes | Close Group | Gruppe schließen |
| `flipOpenings` | document | yes | Flip Doors and Windows | Türen und Fenster spiegeln |
| `isolateElements` | view | yes | Isolate Elements | Bauteile isolieren |
| `hideElements` | view | yes | Hide Elements | Bauteile ausblenden |
| `showAllElements` | view | yes | Show All Elements | Alle Bauteile anzeigen |
| `setGraphic` | view | yes | Set Graphics in View | Darstellung in Ansicht festlegen |
| `hideInView` | view | yes | Hide in This View | In dieser Ansicht ausblenden |
| `halftoneInView` | view | yes | Halftone in This View | In dieser Ansicht gerastert darstellen |
| `viewTemplate` | view | yes | View Template | Ansichtsvorlage |
| `viewFilter` | document | yes | View Filter | Ansichtsfilter |
| `drawingStyle` | document | yes | Drawing Styles | Zeichnungsstile |
| `pinElements` | document | yes | Pin Elements | Bauteile fixieren |
| `unpinElements` | document | yes | Unpin Elements | Fixierung lösen |
| `togglePin` | document | yes | Pin or Unpin | Fixieren oder lösen |
| `viewStoreyUp` | view | yes | View Storey Above | Geschoss darüber anzeigen |
| `viewStoreyDown` | view | yes | View Storey Below | Geschoss darunter anzeigen |
| `joinWalls` | document | yes | Join Walls | Wände verbinden |
| `unjoinWalls` | document | yes | Unjoin Walls | Wandverbindung lösen |
| `attachWallBases` | document | yes | Attach Base To Slab | Unterkante an Decke anbinden |
| `detachWalls` | document | yes | Detach Walls | Wände lösen |
| `attachWalls` | document | yes | Attach to Roof | An Dach anbinden |
| `storeyUp` | document | yes | Move to Storey Above | Ins Geschoss darüber verschieben |
| `storeyDown` | document | yes | Move to Storey Below | Ins Geschoss darunter verschieben |
| `splitWall` | document | yes | Split Wall | Wand teilen |
| `setProperty` | document | yes | Set Property | Eigenschaft setzen |
| `removeProperty` | document | yes | Remove Property | Eigenschaft entfernen |
| `importIssues` | transfer | yes | Import Issues | Hinweise importieren |
| `importModel` | transfer | yes | Import Model | Modell importieren |
| `setClassification` | document | yes | Set Classification | Klassifizierung setzen |
| `removeClassification` | document | yes | Remove Classification | Klassifizierung entfernen |
| `applyTemplate` | document | yes | Apply Template | Vorlage anwenden |
| `editTemplate` | document | yes | Edit Template | Vorlage bearbeiten |
| `editClassification` | document | yes | Edit Classification System | Klassifikationssystem bearbeiten |
| `searchClassification` | view | yes | Search Classification | Klassifikation durchsuchen |
| `placeElements` | document | yes | Place Elements | Elemente platzieren |
| `placeGridColumns` | create | yes | Place Columns on Grid | Stützen auf Raster setzen |
| `selectFindings` | selection | yes | Select Findings | Befunde auswählen |
| `viewClash` | view | yes | View Clash | Kollision ansehen |
| `raiseIssue` | document | yes | Raise Issue | Hinweis erstellen |
| `captureViewpoint` | view | yes | Capture Viewpoint | Blickpunkt übernehmen |
| `restoreViewpoint` | view | yes | Restore Viewpoint | Blickpunkt wiederherstellen |
| `engagementInput` | tools | no (pointer input) | Typed Entry | Eingabe |
| `engagementSubmit` | tools | no (pointer input) | Enter Typed Value | Eingabe übernehmen |
| `applyConditions` | document | yes | Apply Conditions | Bedingungen übertragen |
| `clearConditions` | document | yes | Clear Conditions | Bedingungen entfernen |

## Tools (73)

| Tool | Ribbon group | Palette (command) | English | Deutsch |
|---|---|---|---|---|
| `support` | analysis | `armSupport` | Structural support | Auflager |
| `load-point` | analysis | `armLoadPoint` | Point load | Einzellast |
| `load-line` | analysis | `armLoadLine` | Line load | Linienlast |
| `load-area` | analysis | `armLoadArea` | Area load | Flächenlast |
| `select` | select | `armSelect` | Select | Auswählen |
| `move` | select | `armMove` | Move | Verschieben |
| `rotate` | select | `armRotate` | Rotate | Drehen |
| `wall` | structure | `armWall` | Wall | Wand |
| `wall-arc` | structure | `armWallArc` | Arc wall | Bogenwand |
| `curtain-wall` | structure | `armCurtainWall` | Curtain wall | Vorhangfassade |
| `column` | structure | `armColumn` | Column | Stütze |
| `beam` | structure | `armBeam` | Beam | Träger |
| `beam-arc` | structure | `armBeamArc` | Arc beam | Bogenträger |
| `column-tilt` | structure | `armColumnTilt` | Column tilt | Stützenneigung |
| `curtain-grid` | structure | `armCurtainGrid` | Curtain grid line | Fassadenrasterlinie |
| `curtain-cell` | structure | `armCurtainCell` | Curtain panel | Fassadenfüllung |
| `slab` | structure | `armSlab` | Slab | Decke |
| `slab-walls` | structure | `armSlabWalls` | Slab from walls | Decke aus Wänden |
| `ceiling` | structure | `armCeiling` | Ceiling | Unterdecke |
| `ceiling-space` | structure | `armCeilingSpace` | Ceiling from space | Unterdecke aus Raum |
| `roof` | structure | `armRoof` | Roof | Dach |
| `window` | openings | `armWindow` | Window | Fenster |
| `door` | openings | `armDoor` | Door | Tür |
| `opening` | openings | `armOpening` | Opening | Öffnung |
| `stair` | circulation | `armStair` | Stair | Treppe |
| `railing` | circulation | `armRailing` | Railing | Geländer |
| `ramp` | circulation | `armRamp` | Ramp | Rampe |
| `component` | components | `armComponent` | Component | Komponente |
| `route` | components | `armRoute` | MEP route | TGA-Leitung |
| `space` | spaces | `armSpace` | Space | Raum |
| `grid` | spaces | `armGrid` | Grid line | Rasterlinie |
| `measure` | spaces | `armMeasure` | Measure | Messen |
| `split-wall` | structure | `armSplitWall` | Split wall | Wand teilen |
| `sweep` | structure | `armSweep` | Wall sweep | Wandprofil |
| `copy` | modify | `armCopy` | Copy | Kopieren |
| `mirror` | modify | `armMirror` | Mirror | Spiegeln |
| `array` | modify | `armArray` | Array | Reihe |
| `array-radial` | modify | `armArrayRadial` | Radial array | Kreisreihe |
| `offset` | modify | `armOffset` | Offset wall | Wand versetzen |
| `trim` | modify | `armTrim` | Trim wall | Wand kürzen |
| `extend` | modify | `armExtend` | Extend wall | Wand verlängern |
| `align` | modify | `armAlign` | Align | Ausrichten |
| `split` | modify | `armSplit` | Split beam or slab | Träger oder Decke teilen |
| `corner` | modify | `armCorner` | Trim or extend two walls to a corner | Zwei Wände zur Ecke stutzen oder verlängern |
| `fillet` | modify | `armFillet` | Fillet two walls or beams | Zwei Wände oder Träger ausrunden |
| `match` | modify | `armMatch` | Match type and properties | Typ und Eigenschaften übertragen |
| `paste` | modify | `armPaste` | Paste | Einfügen |
| `dimension` | annotate | `armDimension` | Dimension | Bemaßen |
| `tag` | annotate | `armTag` | Tag | Kennzeichnen |
| `text-note` | annotate | `armTextNote` | Text | Text |
| `leader` | annotate | `armLeader` | Leader | Hinweislinie |
| `dimension-angle` | annotate | `armDimensionAngle` | Angular dimension | Winkelmaß |
| `dimension-radius` | annotate | `armDimensionRadius` | Radial dimension | Radiusmaß |
| `dimension-diameter` | annotate | `armDimensionDiameter` | Diameter dimension | Durchmessermaß |
| `spot-elevation` | annotate | `armSpotElevation` | Spot elevation | Höhenkote |
| `spot-coordinate` | annotate | `armSpotCoordinate` | Spot coordinate | Koordinatenpunkt |
| `spot-slope` | annotate | `armSpotSlope` | Spot slope | Gefällepfeil |
| `detail-line` | annotate | `armDetailLine` | Detail line | Detaillinie |
| `detail-region` | annotate | `armDetailRegion` | Filled region | Gefüllter Bereich |
| `insulation` | annotate | `armInsulation` | Insulation | Dämmung |
| `detail-component` | annotate | `armDetailComponent` | Detail component | Detailbauteil |
| `break-line` | annotate | `armBreakLine` | Break line | Bruchlinie |
| `callout` | annotate | `armCallout` | Callout | Ausschnittverweis |
| `draw-section` | annotate | `armDrawSection` | Draw section | Schnitt zeichnen |
| `draw-elevation` | annotate | `armDrawElevation` | Draw elevation | Ansicht zeichnen |
| `foundation` | structure | `armFoundation` | Foundation | Fundament |
| `terrain-point` | structure | `armTerrainPoint` | Terrain point | Geländepunkt |
| `building-pad` | structure | `armBuildingPad` | Building pad | Baugrubensohle |
| `scope-box` | annotate | `armScopeBox` | Scope box | Bezugsbox |
| `revision-cloud` | annotate | `armRevisionCloud` | Revision cloud | Revisionswolke |
| `calibrate-underlay` | underlay | `armCalibrateUnderlay` | Calibrate underlay | Unterlage kalibrieren |
| `move-underlay` | underlay | `armMoveUnderlay` | Move underlay | Unterlage verschieben |
| `viewport` | sheet | `armViewport` | Place View | Ansicht platzieren |

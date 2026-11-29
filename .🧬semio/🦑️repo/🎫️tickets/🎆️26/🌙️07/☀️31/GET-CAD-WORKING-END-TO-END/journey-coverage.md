# Journey Coverage: CAD Feature Inventory vs cad-journey.ts (draft)

Read-only audit. No source edits, no builds, no test runs.

## Sources and abbreviations

- Inventory: `🗺️feature-inventory.md` (195 rows, read in full).
- Journey: `cad-journey.ts` (draft, 7 checks). Kit: `journey-kit.ts` (helpers).
- `S` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `E` = `S/✏️editor`, `MAN` = `E/🧭️app-manifest/🦀️.rs`, `TERM` = `E/🗣️terminology/🦀️.rs`
- `W` = `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌍️world3d/🦀️.rs`
- `M` = `S/📚️examples/🖼️assets/🏗️modelDefinitions` (interaction JSON, `*/🕹️interactions/*.json`)
- Localized names are quoted as `en / de` with `file:line` (line of the source literal).

## Journey steps (what cad-journey.ts actually asserts)

| step | asserts | feature ids touched |
|---|---|---|
| 1 boot | beacon `ready`, no `pageerror` and no `BAD` console fault (program load, descriptor invalid, Plugin Recovery) | artifact.cad.definition, artifact.cad.declaration, app.manifest (boot only) |
| 2 four windows | tabpanels "Shape", "Building", "Energy", "Structure Classic" (en) or "Form", "Gebäude", "Energie", "Tragwerk Klassisch" (de) exist once; some canvas screenshot > 20000 bytes | mode.edit (covered); window.shape, window.building, window.energy, window.structure-classic (presence and non-blank only); style.palette (non-blank only) |
| 3 tree | a `tree` exists and has at least one `treeitem` | panel.artifact (non-empty only) |
| 4 select | first treeitem gets `aria-selected="true"` | panel.artifact; cmd.set-node-selection (UI state only, dispatch not traced) |
| 5 hover | three `mouse.move` calls over the first canvas, no fault | pick.hover-isolation (no fault only); cmd.world-pointer-down/move (move only) |
| 6 language | body text contains the first window name (en "Shape", de "Form") | engine.app-labels (one label, weak: "Form" is a short substring) |
| 7 text sample | records 1500 chars of body text, asserts nothing | none |

## Discrepancies in the draft journey

1. The file header promises: add object, gumball drag persists, delete and duplicate, undo and redo, one construct interaction to commit, open example, Open File import and cancel, export, language switch. None of these steps exists in the body. Only steps 1-7 run.
2. `labels.en/de.objects`, `duplicate`, `delete` are defined but never read. They are dead data left over from the promised steps.
3. `journey-kit.ts` exports helpers the journey does not call: `attachFolder` (sync folder, framework scope, not in the inventory at all) and `recordNotices`/`noticesSeen` (for `data-notice-code` import notices, the only way to prove a transient refusal). `session`, `step`, `eventually`, `runJourneys` are used.
4. "Open File" is not a label in source. The import gesture is `Import CAD File` / `CAD-Datei importieren` (MAN:79), and raw geometry is `Load Raw Request` / `Rohdaten laden` (MAN:105).
5. Step 6 checks only one window title per language. It does not show that the whole UI is in German.
6. Journey step 2 relies on the root URL opening the edit mode. This is inferred from the four window names matching `mode.edit`, not asserted.

## Summary

- User-facing ids in the inventory: see the tables below (each id has one status).
- Covered (asserted at its observable result): 1 (mode.edit).
- Partial (step runs it, weaker property asserted): window.shape, window.building, window.energy, window.structure-classic, style.palette, panel.artifact, cmd.set-node-selection, pick.hover-isolation, cmd.world-pointer-down/move, engine.app-labels, app.manifest (boot only).
- Not covered: every other user-facing id, including all 60 interactions, all import and export formats, all examples, viewer role, panels except the artifact tree, and all REPL keys.

## Coverage by inventory id

Class: UF = user-facing via a gesture; UFi = user-facing only through another gesture (the gesture is named in the "Gesture" column); INT = not user-facing.

### A. Core engine

| id | class | journey | status | note |
|---|---|---|---|---|
| engine.construction.box-from-points | UFi | none | Not covered | place*From2PointsAndHeight (see H, ext.aec-building) |
| engine.construction.linear-prism | UFi | none | Not covered | placeWall path |
| engine.construction.prism-from-curve | UFi | none | Not covered | FromCurveAndHeight, structure walls |
| engine.construction.validation | INT | n/a | n/a | refusal rules, fixture orphaned |
| engine.construction.fixture | INT | n/a | n/a | data only |
| engine.kernel.barrel | INT | n/a | n/a | |
| engine.kernel.registry-extra | INT | n/a | n/a | |
| engine.brep.* | INT | n/a | n/a | kernel wrappers under interactions |
| engine.registry.import-profile | UFi | none | Not covered | STEP import layer mapping |
| engine.registry.step-layer-typology | UFi | none | Not covered | STEP import, "" when no profile |
| engine.registry.import-profile.options | INT | n/a | n/a | |
| engine.package.exports | INT | n/a | n/a | |
| engine.interpreter (Rust) | UFi | none | Not covered | drives every interaction gesture |

### B. Bridge, commands root, artifact, packaging, tests

| id | class | journey | status | note |
|---|---|---|---|---|
| bridge.list-mutations.script, bridge.list-mutations.binary, bridge.coordinate-table, bridge.surface-refusal, bridge.usage-refusal, bridge.dedupe | INT | n/a | n/a | build tooling |
| commands.root | INT | n/a | n/a | |
| artifact.cad.definition | INT | step 1 (boot only) | n/a | boot faults only |
| artifact.cad.declaration | INT | step 1 (boot only) | n/a | boot faults only |
| artifact.cad.languages | INT | n/a | n/a | |
| artifact.cad.schema-descriptor | INT | n/a | n/a | |
| artifact.cad.host.new-store, artifact.cad.host.close | INT | n/a | n/a | |
| pkg.cargo-workspace, pkg.rust.project-targets | INT | n/a | n/a | |
| artifact.tests.activation, artifact.tests.verify-runner | INT | n/a | n/a | |

### C. Extensions

| id | class | journey | status | note |
|---|---|---|---|---|
| ext.aec-building.commands | UF | none | Not covered | 9 placeX bindings, see H |
| ext.aec-building.import-profile | UFi | none | Not covered | STEP import |
| ext.aec-building.create-building-storey | INT | n/a | n/a | host mutation, no gesture found in plugin |
| ext.aec-building.structure-summary | INT | n/a | n/a | inference |
| ext.aec-building-structure.commands | UF | none | Not covered | 12 structure bindings |
| ext.aec-building-structure.import-profile | UFi | none | Not covered | STEP import |
| ext.aec-building-energy.commands | UF | none | Not covered | energy constructX interactions |
| ext.aec-building-energy.import-profile | UFi | none | Not covered | STEP import |
| ext.aec-building-energy.property-and-stat | UFi | none | Not covered | visible in REPL Stats pane (repl.panes) |
| ext.spatial-shape | UFi | none | Not covered | model definition for the spatial shape interactions |

### D. Editor commands (gesture is the command's trigger, name from MAN unless stated)

| id | class | journey | status | gesture / note |
|---|---|---|---|---|
| cmd.add-node | UF | none | Not covered | palette / REPL "Add Node" (MAN:73) |
| cmd.rename-node | UF | none | Not covered | "Rename Node" (MAN:74) |
| cmd.set-node-selection | UF | step 4 | Partial | tree click; dispatch path not traced in source |
| cmd.patch-cad-play-reference | UF | none | Not covered | "Patch Reference" (MAN:80) |
| cmd.set-reference-hidden | UF | none | Not covered | eye row action in Artifact panel (see F) |
| cmd.set-reference-locked | UF | none | Not covered | lock row action in Artifact panel (see F) |
| cmd.reference-selection | UF | none | Not covered | click a reference row |
| cmd.reference-hover | UF | none | Not covered | hover a reference row |
| cmd.add-object | UF | none | Not covered | catalogue row (see F) or palette "Add Object" (MAN:68) |
| cmd.patch-object | UF | none | Not covered | "Patch Object" (MAN:69); inspector object rows are read-only (inspection:96-104), so the UI path is unclear |
| cmd.patch-selection | UF | none | Not covered | "Patch Selection" (MAN:70); same caveat |
| cmd.delete-object | UF | none | Not covered | Delete or Backspace, see G and MAN:71 |
| cmd.duplicate-object | UF | none | Not covered | "Duplicate Object" (MAN:72) |
| cmd.engagement-submit | UF | none | Not covered | Enter in action field (MAN:83) |
| cmd.engagement-input | UF | none | Not covered | typing in action field (MAN:91) |
| cmd.engagement-possible-select | UF | none | Not covered | suggestion pick (MAN:92) |
| cmd.engagement-repeat-last | UF | none | Not covered | (MAN:93) |
| cmd.engagement-abort | UF | none | Not covered | Escape (MAN:94) |
| cmd.world-pointer-down / cmd.world-pointer-move | UF | step 5 (move only) | Partial | pointer down not exercised |
| cmd.dislocate-option | UF | none | Not covered | Move/Rotate toggles (see E) |
| cmd.toggle-sun | UF | none | Not covered | sun group (see E) |
| cmd.sun-azimuth / cmd.sun-elevation / cmd.sun-intensity | UF | none | Not covered | sun sliders (see E) |
| cmd.import-cad-file | UF | none | Not covered | "Import CAD File" (MAN:79) |
| cmd.save-selected | UF | none | Not covered | "Save Selected" (MAN:102) |
| cmd.save-in-play | UF | none | Not covered | "Save In Play" (MAN:103) |
| cmd.save-current | UF | none | Not covered | "Save Current" (MAN:104) with Format select (MAN:106) |
| cmd.load-raw-request | UF | none | Not covered | "Load Raw Request" (MAN:105) |
| cmd.contributions | INT | n/a | n/a | "Set Contributions" is not in palette (MAN:53), host only |
| cmd.camera | UF | none | Not covered | "Set Camera" (MAN:84), orbit/pan gesture |
| cmd.projection | UF | none | Not covered | "Set Projection" (MAN:85), projection tree (see E) |
| cmd.projection-param | UF | none | Not covered | "Set Projection Parameter" (MAN:86) |
| cmd.set-active-example | UF | none | Not covered | "Set Active Example" (MAN:87), see G |
| cmd.translate-selection / cmd.rotate-selection / cmd.scale-selection | UF | none | Not covered | gumball, see E |
| cmd.apply-transformation | UF | none | Not covered | "Apply Transformation" (MAN:78); refused by design (notice, see K) |
| cmd.set (window config) | UFi | none | Not covered | persisted per-window prefs, no own gesture found |
| cmd.add-object (retained lane) | INT | n/a | n/a | internal duplicate of cmd.add-object |
| cmd.set (app config) | UFi | none | Not covered | persisted sun, camera, Dislocate; label not located |
| cmd.set-presence | UFi | none | Not covered | see presence.live |

### E. Modes, windows, options, tools

| id | class | journey | status | note |
|---|---|---|---|---|
| mode.edit | UF | step 2 | Covered | quad layout, four window titles asserted in en and de; mode label "Edit" / "Bearbeiten" (`E/🎭️modes/✏️edit/🦀️.rs:70`) not asserted |
| window.shape | UF | step 2 | Partial | tabpanel present, canvas non-blank; no content asserted |
| window.building | UF | step 2 | Partial | same |
| window.energy | UF | step 2 | Partial | same |
| window.structure-classic | UF | step 2 | Partial | same |
| window.transient | UF | none | Not covered | engagement step shown in window, see B |
| window.config | UFi | none | Not covered | persisted prefs, no own gesture found |
| option.sun | UF | none | Not covered | window chrome group, see E-sun below |
| option.projection | UF | none | Not covered | window chrome tree, see E-projection below |
| option.dislocate | UF | none | Not covered | Dislocate utility, see E-dislocate below |
| tool.transform (gumball) | UF | none | Not covered | see E-gumball below |
| app.manifest | UFi | step 1, step 2 (indirect) | Partial | app assembles and four windows render |
| app.catalog-modules | UFi | none | Not covered | catalogue rows, see F |

Option and tool gestures and names:

- **option.sun / cmd.toggle-sun / cmd.sun-*** : open the world-3d window chrome, group "Sun" / "Sonne" (`W:27`). Toggle "Enabled" / "Aktiviert" (`W:30`, id `cad-measure-sun-enabled`). Sliders "Azimuth" / "Azimut" (`W:33`), "Elevation" / "Höhe" (`W:46`), "Intensity" / "Intensität" (`W:59`). Observable: toggling emits `toggleSun` and the toggle's pressed state flips; slider value change emits `setSunAzimuth` / `setSunElevation` / `setSunIntensity`. Assert the toggle's `aria-pressed` before and after.
- **option.projection / cmd.projection / cmd.projection-param**: group "Projection" (`W:347`), "Parallel" (`W:317`), "Perspective" (`W:346`), "Orthographic" (`W:274`). These four are English literals with no German branch. Observable: a select change emits `setProjection` with `field`, a slider emits `setProjectionParam`. In German the group names stay English, which is a localization gap (see Localization).
- **option.dislocate**: activate the Dislocate utility, "Dislocate" / "Versetzen" (`MAN:12`). Toggles "Move" / "Verschieben" (`E/🎭️modes/✏️edit/☑️options/🕹️dislocate/🦀️.rs:31`) and "Rotate" / "Drehen" (same file `:39`), both via `is_de` ternary, not via the label set. Observable: toggle `cad-dislocate-move` or `cad-dislocate-rotate` pressed state flips; action `setDislocateOption` with `option` move or rotate.
- **tool.transform (gumball)**: select an object, drag a handle. Commands "Translate Selection" / "Auswahl verschieben" (`MAN:75`), "Rotate Selection" / "Auswahl drehen" (`MAN:76`), "Scale Selection" / "Auswahl skalieren" (`MAN:77`). Observable: inspector "Position" / "Position" (`TERM:36`) row value changes; after "Undo" / "Rückgängig" (`🧰️framework/🛍️products/...` history actions, `history-and-host-event-actions/🦀️.rs:12`, shortcut mod+z) the old value returns. Gumball group labels are hard-coded English per the inventory, not verified here.

### F. Panels

| id | class | journey | status | gesture, names (en / de), observable |
|---|---|---|---|---|
| panel.catalogue | UF | none | Not covered | Tab "Catalogue" / "Katalog" (`E/📌️panels/🛍️catalogue/🦀️.rs:24`). Click a row. Observable: a new treeitem under the pane, count +1, object name from typology label. |
| panel.inspection | UF | none | Not covered | Tab "Inspection" / "Inspektion" (`E/📌️panels/🔍️inspection/🦀️.rs:37`). Select one object. Rows: "Label" / "Bezeichnung" (`TERM:32`), "Typology" / "Typologie" (`TERM:33`), "Position" / "Position" (`TERM:36`), "Rotation" / "Drehung" (`TERM:38`), "Scale" / "Skalierung" (`TERM:37`), "Hidden" / "Ausgeblendet" (`TERM:34`), "Locked" / "Gesperrt" (`TERM:35`). Observable: the row labels exist with values from the selected object. |
| panel.artifact | UF | step 3, step 4 | Partial | Tab "Artifact" / "Artefakt" (`E/📌️panels/🗿️artifact/🦀️.rs:38`). Asserted: tree non-empty and selection. Not asserted: object counts, references section. |
| panel.artifact.references | UF | none | Not covered | Expand section "References" / "Referenzen" (`TERM:21`, used at `E/📌️panels/🗿️artifact/🦀️.rs:159`). Observable: rows per reference, or "(none)" / "(keine)" (`TERM:44`, used at `:163`) when empty. Row actions Hide / Ausblenden (`TERM:26`) or Show / Anzeigen (`TERM:27`), Lock / Sperren (`TERM:28`) or Unlock / Entsperren (`TERM:29`) (`:93`, `:95`). |

### G. REPL, picking, interaction runtime

| id | class | journey | status | gesture, names (en / de), observable |
|---|---|---|---|---|
| repl.command-palette | UF | none | Not covered | type in the action field. Placeholder "Action" (`🧰️framework/.../🔎️window-search/🟦️.ts:5`), "Action or value" when a session is bound (`:6`). The aria-label is hard-coded English in both languages (`E/⚙️engine/📺️renderer/🎛️repl/🟦️.tsx:207-208`). Observable: suggestions list with aria "Suggestions", Enter dispatches the command. |
| repl.engagement-keys | UF | none | Not covered | Escape aborts, Enter submits, Tab focuses numeric field, Delete or Backspace delete selection (`E/⚙️engine/📺️renderer/🎛️repl/🤝️engagement-keys/🟦️.ts:161`). Observable: after Escape, `#cad-step` reads "Step: Idle" / "Schritt: Bereit" (`TERM:50-51`, text built at `E/🎭️modes/✏️edit/🦀️.rs:582`). |
| repl.session-lifecycle | UF | none | Not covered | start an interaction with its key, then Escape. Same observable as above. No test exists (inventory). |
| repl.selection-pointer | UF | none | Not covered | click an object in the viewport; drag a rectangle. Observable: status "1 selected" / "1 ausgewählt" (`TERM:49`, `edit/🦀️.rs:581`). |
| repl.view-state | UF | none | Not covered | chrome toggles. Observable: toggle pressed state. |
| repl.panes | UF | none | Not covered | REPL panes: "Attributes" / "Attribute" (`E/⚙️engine/📺️renderer/🗣️labels/🟦️.ts:13` and `:32`), "Stats" / "Stats", "Model" / "Model", "Properties" / "Properties" (same bundle, en `:13`, de `:32`). Observable: the pane headings render. |
| repl.numeric-entry | UF | none | Not covered | during an interaction, type a number in the field or use the stepper (`lengthEntry`, e.g. box key `b`, JSON in M). Field names hard-coded English per inventory ("Height", "Distance", "Angle", "Radius", "Value"). Observable: committed object dimension equals the typed value. |
| repl.gumball | UF | none | Not covered | same as tool.transform (see E). |
| pick.hover-isolation | UF | step 5 | Partial | hover, click. Asserted: no fault only. |
| pick.engine (Rust) | UFi | step 5 (indirect) | Partial | observed only through pick.hover-isolation |
| style.palette | UFi | step 2 (non-blank) | Partial | palette colours not asserted |
| engine.action-registry | UFi | none | Not covered | 22 TS action ids, e.g. create box, anchors, transforms. Observable: commit outcome text (see H). |
| engine.interaction-runtime | UFi | none | Not covered | state machine, observable via step text (see H) |
| engine.interaction-catalog | UF | none | Not covered | which interactions the palette offers. Observable: palette suggestion list contains "Box" / "Quader" (see H). |
| engine.stately | INT | n/a | n/a | machine spec |
| engine.typology | UFi | none | Not covered | catalogue rows and object names |
| engine.app-labels | UF | step 6 | Partial | one label per language asserted |
| engine.wasm | INT | n/a | n/a | file is comments only |
| presence.live | UF | none | Not covered | needs two browser contexts. Observable: second context shows the first user's presence entry. |
| media.export-job | UF | none | Not covered | import or export custody. Fixture only. Observable: notice `cad.media.input-capacity` (see K) on oversize input. |
| store.preparation | INT | n/a | n/a | bounded admission |
| media.port-check | UFi | none | Not covered | non-listed media port, observable as notice `cad.media.input-shape` (see K) |

### H. Interaction definitions (per model definition)

Interaction key = the single key that starts the interaction, from its JSON `key` field. Each gesture: focus a window, press the key, click ground points (`spatialGroundPick`), enter numbers with the stepper, confirm. Observable for every row: on commit, `#cad-step` reads "Step: {N} object(s) committed" (`TERM:57`, `E/🎭️modes/✏️edit/🦀️.rs:530`; de "Objekt(e) übernommen", `TERM:57`) and the artifact tree gains one item. Unsupported commit families read "Step: Unsupported: {action}" / "Nicht unterstützt" (`TERM:58`, `edit/🦀️.rs:531`).

Status for all rows: Not covered (the journey never presses an interaction key). Source of the table: the 60 interaction JSON files under M, read in this audit.

| interaction id | model folder (M/) | key | en label | de label |
|---|---|---|---|---|
| building.building.placeCeiling | 🏢️aec.building | c | Place Ceiling | Decke platzieren |
| building.building.placeColumn | 🏢️aec.building | u | Place Column | Stütze platzieren |
| building.building.placeRoof | 🏢️aec.building | r | Place Roof | Dach platzieren |
| building.building.placeRailing | 🏢️aec.building | g | Place Railing | Geländer platzieren |
| building.building.placeDoor | 🏢️aec.building | d | Place Door | Tür platzieren |
| building.building.placeWall | 🏢️aec.building | w | Place Wall | Wand platzieren |
| building.building.placeSlab | 🏢️aec.building | s | Place Slab | Platte platzieren |
| building.building.placeStair | 🏢️aec.building | t | Place Stair | Treppe platzieren |
| building.building.placeWindow | 🏢️aec.building | i | Place Window | Fenster platzieren |
| building.building.placeFoundation | 🏢️aec.building | f | Place Foundation | Fundament platzieren |
| building.building.placeBeam | 🏢️aec.building | m | Place Beam | Träger platzieren |
| structure.structure.constructReinforcedConcreteColumn | 🌉️aec.building | r | Construct Reinforced Concrete Column | Stahlbetonstütze konstruieren |
| structure.structure.constructReinforcedConcreteInternalWall | 🌉️aec.building | r | Construct Reinforced Concrete Internal Wall | Stahlbeton-Innenwand konstruieren |
| structure.structure.constructReinforcedConcreteExternalWall | 🌉️aec.building | r | Construct Reinforced Concrete External Wall | Stahlbeton-Außenwand konstruieren |
| structure.structure.constructOneWayReinforcedConcreteSlab | 🌉️aec.building | o | Construct One Way Reinforced Concrete Slab | Einachsig gespannte Stahlbetonplatte konstruieren |
| structure.linefem.constructLineElement | 📏️aec.building | l | Construct Line Element | Linienelement konstruieren |
| structure.surfacefem.constructSurfaceElement | 🗺️aec.building | s | Construct Surface Element | Flächenelement konstruieren |
| structure.solidfem.constructSolidElement | 🧊️aec.building | s | Construct Solid Element | Volumenelement konstruieren |
| energy.energy.constructRoof | 🔥️aec.building.energy | r | Construct Roof | Dach konstruieren |
| energy.energy.constructHull | 🔥️aec.building.energy | h | Construct Hull | Hülle konstruieren |
| energy.energy.constructExternalWall | 🔥️aec.building.energy | e | Construct External Wall | Außenwand konstruieren |
| energy.energy.constructBasePlate | 🔥️aec.building.energy | b | Construct Base Plate | Bodenplatte konstruieren |
| energy.energy.constructWindows | 🔥️aec.building.energy | w | Construct Windows | Fenster konstruieren |
| primitive.box | 📐️spatial.shape | b | Box | Quader |
| solid.sphere | 📐️spatial.shape | h | Sphere | Kugel |
| solid.cylinder | 📐️spatial.shape | y | Cylinder | Zylinder |
| curve.line | 📐️spatial.shape | l | Line | Linie |
| curve.circle | 📐️spatial.shape | c | Circle | Kreis |
| curve.construct | 📐️spatial.shape | c | Construct Curve | Kurve konstruieren |
| curve.arc | 📐️spatial.shape | r | Arc | Bogen |
| curve.polyline | 📐️spatial.shape | p | Polyline | Polylinie |
| curve.interpolateCurve | 📐️spatial.shape | i | InterpCrv | Interpolierte Kurve |
| curve.controlPointCurve | 📐️spatial.shape | u | ControlPointCurve | Kontrollpunktkurve |
| surface.plane | 📐️spatial.shape | 2 | Plane | Ebene |
| surface.sweep1 | 📐️spatial.shape | w | Sweep1 | Sweep (1 Schiene) |
| surface.sweep2 | 📐️spatial.shape | q | Sweep2 | Sweep (2 Schienen) |
| surface.loft | 📐️spatial.shape | f | Loft | Loft |
| surface.networkSrf | 📐️spatial.shape | k | NetworkSrf | Netzfläche |
| surface.construct | 📐️spatial.shape | s | Construct Surface | Fläche konstruieren |
| surface.extrudeCrv | 📐️spatial.shape | 0 | ExtrudeCrv | Kurve extrudieren |
| solid.booleanIntersection | 📐️spatial.shape | j | BooleanIntersection | Boolesche Schnittmenge |
| solid.booleanUnion | 📐️spatial.shape | v | BooleanUnion | Boolesche Vereinigung |
| solid.booleanDifference | 📐️spatial.shape | g | BooleanDifference | Boolesche Differenz |
| edit.split | 📐️spatial.shape | 5 | Split | Teilen |
| edit.trim | 📐️spatial.shape | t | Trim | Stutzen |
| edit.fillet | 📐️spatial.shape | 8 | Fillet | Verrundung |
| edit.chamfer | 📐️spatial.shape | 9 | Chamfer | Fase |
| edit.join | 📐️spatial.shape | 6 | Join | Verbinden |
| edit.explode | 📐️spatial.shape | 7 | Explode | Zerlegen |
| transform.move | 📐️spatial.shape | m | Move | Verschieben |
| transform.copy | 📐️spatial.shape | x | Copy | Kopieren |
| transform.rotate | 📐️spatial.shape | z | Rotate | Drehen |
| transform.scale1d | 📐️spatial.shape | 1 | Scale1D | Skalieren 1D |
| transform.scale3d | 📐️spatial.shape | 3 | Scale3D | Skalieren 3D |
| transform.mirror | 📐️spatial.shape | 4 | Mirror | Spiegeln |
| measure.distance | 📐️spatial.shape | d | Distance | Abstand |
| measure.area | 📐️spatial.shape | a | Area | Fläche |
| entity.createAnchor | 📐️spatial.shape | cr | CreateAnchor | Anker erstellen |
| feature.offsetSurface | 📐️spatial.shape | o | OffsetSurface | Fläche versetzen |
| feature.extrudeWire | 📐️spatial.shape | e | ExtrudeWire | Drahtkurve extrudieren |

Expected commit outcome per family (from the inventory, asserted by the Rust driver test, not re-run here): Unsupported at commit: edit.split, edit.trim, solid.boolean*, surface.sweep1/2, edit.fillet, surface.loft, edit.explode, measure.distance, edit.join, surface.networkSrf, feature.offsetSurface, feature.extrudeWire, edit.chamfer, entity.createAnchor. Stuck before commit: curve.construct, energy.energy.constructBasePlate, measure.area, surface.construct, surface.extrudeCrv. These are expected outcomes to assert against "Unsupported" or no commit, not success.

Key collisions found in the JSON (verified with a script over M):
- `r` in `🌉️aec.building` is used by three constructors (ReinforcedConcreteColumn, InternalWall, ExternalWall). A single key press is ambiguous; the journey must not assume a winner.
- `c` in `📐️spatial.shape` is used by `curve.circle` and `curve.construct`. Same issue.

### I. Viewer role

| id | class | journey | status | gesture, names, observable |
|---|---|---|---|---|
| viewer.manifest | UF | none | Not covered | how a viewer is opened is not found in the plugin (inventory open item). Observable: mode "View" / "Ansicht" (`S/👁️viewer/🎭️modes/👁️view/🦀️.rs:17`), window "Shape" / "Form" (`S/👁️viewer/🪟️windows/📐️shape/🦀️.rs:39`), no tools or commands. |
| viewer.view-mode | UF | none | Not covered | same as viewer.manifest |
| viewer.shape-window | UF | none | Not covered | observable: canvas non-blank; fallback box mesh (inventory); no commands |
| viewer.command-handle | INT | n/a | n/a | no-op by design |
| viewer.genesis-restore | INT | n/a | n/a | restore path |

### J. IO formats and import/export

| id | class | journey | status | gesture, names (en / de), observable |
|---|---|---|---|---|
| DSL text document (format `cad`) | UF | none | Not covered | "Import CAD File" accepts `.dsl`, `.spatial.dsl` (inventory cmd.import-cad-file). Export as spatial JSON via "Save Selected" / "Auswahl speichern" (`MAN:102`) or "Save In Play" / "Im Play speichern" (`MAN:103`). Observable: the tree after reimport has the same object count. |
| text mutation op log | INT | n/a | n/a | |
| binary pack snapshot | INT | n/a | n/a | not in any user format selector |
| binary mutation op log | INT | n/a | n/a | |
| sqlite snapshot | INT | n/a | n/a | persistence backend |
| JSON (rfc8259) | UFi | none | Not covered | spatial JSON through "Save Selected" / "Auswahl speichern" (`MAN:102`) |
| STEP export | UF | none | Not covered | "Save Current" / "Aktuelles speichern" (`MAN:104`), Format option "STEP" (`MAN:107`) |
| OBJ export | UF | none | Not covered | same, "OBJ" (`MAN:108`) |
| STL export | UF | none | Not covered | same, "STL" (`MAN:109`) |
| host media bridge | INT | n/a | n/a | |
| STEP, OBJ, STL, GLB import | UF | none | Not covered | "Import CAD File" / "CAD-Datei importieren" (`MAN:79`). Observable: object count +1 for a valid file. |
| DWG import | UF | none | Not covered | not reachable by extension (inventory), but the fault notice says DWG is a supported format (`S/📣️fault-notices/🦀️.rs:9`). Inconsistency; expected result to verify. |
| geometry import and play model | UFi | none | Not covered | "Load Raw Request" / "Rohdaten laden" (`MAN:105`). Observable: model loaded in the four windows. |
| document analyzer | INT | n/a | n/a | sniff always Medium |
| IFC, PNG | UF | none | Not covered | declared only, not implemented: no gesture; expected result is a refusal notice `cad.import.unknown-format` |
| glTF encoder | INT | n/a | n/a | test only |

### K. Schema, mutations, derived

| id | class | journey | status | note |
|---|---|---|---|---|
| schema.inference-root, schema.inference-bounds, schema.construct-query, schema.scene-compute, schema.references, schema.references.frontiers, schema.geometry, schema.snapshot, schema.diff | INT | n/a | n/a | internal; visible only through the windows and panels |
| schema.derive-transformation | UF | none | Not covered | via "Apply Transformation" / "Transformation anwenden" (`MAN:78`). Refused by design. Observable: notice `cad.apply.transformation-unavailable` with text at `fault-notices/🦀️.rs:14`. |
| CadMutation kinds (21 variants, `S/🧬️schema/🧬️mutations/🦀️.rs:104-161`) | INT | n/a | n/a | each reached through a UF command in D, E or G; create-brep and delete-brep have no oracle vector |

Notice codes that a user can see (use `data-notice-code`, recorded by `recordNotices`): `cad.import.oversize` (`fault-notices/🦀️.rs:8`), `cad.import.unknown-format` (`:9`), `cad.import.unreadable` (`:10`), `cad.import.object-refused` (`:11`), `cad.media.input-shape` (`:12`), `cad.media.input-capacity` (`:13`), `cad.apply.transformation-unavailable` (`:14`), `cad.object.pane-uncomposed` (`:15`), `cad.action.flag-value-required` (`:16`), `cad.export.empty-pane` (`:17`). Each has an en and a de text on the same line.

### L. Examples and tests

| id | class | journey | status | gesture, names, observable |
|---|---|---|---|---|
| example.demo | UF | none | Not covered | "Demo" / "Demo" (`S/📚️examples/🎬️demo/🦀️.rs:17`). Not listed in the "Set Active Example" picker in the manifest, whose only option is the forest example (`MAN:111-113`). The inventory says the picker loads the demo; the source does not show it. Verify which list is live. |
| example.demo-session | UF | none | Not covered | "Demo Session" / "Demo-Sitzung" (`S/✏️editor/📚️examples/🎬️demo-session/🦀️.rs:8`). Not in the picker either. |
| example.play | UFi | none | Not covered | forest scene and geometry model, via example forest option |
| example.concrete-forest-reference | UF | none | Not covered | scene reference image; observable: reference row appears in References section |
| example.model-definitions | INT | n/a | n/a | data |
| example.machine | INT | n/a | n/a | data |
| test.mutate-cad-1 | INT | n/a | n/a | test |
| oracle.cad-python-independent | INT | n/a | n/a | test |

Example picker gesture: "Set Active Example" / "Aktives Beispiel festlegen" (`MAN:87`), select "Example" / "Beispiel" (`MAN:111`), option "Hexagonal Cut Concrete Forest Left" / "Sechseckig geschnittener Betonwald links" (`MAN:112`). Observable: the whole tree is replaced and the four windows show the forest scene.

### M. Model definitions (folder rows of section G of the inventory)

Gesture and observable as in H. The folders map to the interaction table above: `🌉️aec.building`, `🏢️aec.building`, `📏️aec.building`, `🗺️aec.building`, `🧊️aec.building`, `🔥️aec.building.energy`, `📐️spatial.shape`. `🏛️aec.building.structure`, `🧱️aec.building.concrete` have no interactions. All rows Not covered.

## Uncovered user-facing features: gesture, name, observable (condensed)

Every row above with status Not covered and class UF or UFi has its gesture and name in the tables. The cross-cutting observables used:

- Step text: `#cad-step` shows "Step: Idle" / "Schritt: Bereit" before an interaction (`TERM:50-51`), "Step: {N} object(s) committed" / "Schritt: {N} Objekt(e) übernommen" after a commit (`TERM:57`).
- Status: `#cad-status` shows "{N} selected" / "{N} ausgewählt" (`TERM:49`).
- Tree: count of `treeitem` (before and after), `aria-selected`.
- Notice: `data-notice-code` with its text (see K).
- Toggle: `aria-pressed` before and after.

## Localization gaps found while sourcing names

- Projection group labels "Projection", "Parallel", "Perspective", "Orthographic" are English literals with no German branch (`W:274`, `W:317`, `W:346`, `W:347`). The Axonometric, Oblique, Plan, Top, etc. choices are literals too.
- Dislocate toggles use an `is_de` ternary, not the label set (`E/🎭️modes/✏️edit/☑️options/🕹️dislocate/🦀️.rs:31,39`).
- REPL command-palette aria-label is the English constant "Action" / "Suggestions" in both languages (`E/⚙️engine/📺️renderer/🎛️repl/🟦️.tsx:207-208,222`, constant at `🔎️window-search/🟦️.ts:4-8`).
- Journey step 6 for German checks only "Form", a short substring that can match other German text. A stronger check is the exact pane tab label.
- Inventory section "Hard-coded English in UI code" (21 TS literals, 34 Rust literals) was not re-verified here; the inventory is the source for those.

## Open items (unverified)

- No test or build was run. Expected results are taken from the inventory and source; they are not observed.
- How a viewer role is opened (viewer.manifest) is not found in the plugin.
- The gumball group labels and the cmd.set (app config) label were not located.
- The dispatch path of a tree click (cmd.set-node-selection) was not traced.
- DWG: notice text says supported, inventory says not routed. Decide before asserting.
- Inventory's "Editor file index says 251 entries" and interaction count 60 vs 62 driver test remain unreconciled (inventory item).

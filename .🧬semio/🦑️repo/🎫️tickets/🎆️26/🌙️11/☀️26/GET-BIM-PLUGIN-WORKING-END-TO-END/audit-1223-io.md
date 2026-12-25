# 📥📤 BIM plugin IO audit (read-only, 1223)

Scope: import and export of the BIM model, as an architect expects from Revit, ArchiCAD or Vectorworks.
Read-only. No source edited, no builds run, no git-modifying commands.

- A = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (live tree, relative paths below are relative to A).
- Frozen tree `~/.frz/bim-1223e` read only, same A path. It is a full repo snapshot with 315 io files; live has 327.
- Status legend: WIRED = in code and reachable from the UI or host command; UNREACHABLE = in code but no UI or host path; PARTIAL = in code with a lossy or one-way limit; MISSING = no code in live.

## 1. Capability table

| capability | status | evidence (relative to A) and what is lacking |
|---|---|---|
| UI: export model, 13 formats | WIRED | `✏️editor/🎮️commands/📤️export-model/🦀️.rs:33` FORMATS (ifc2x3, ifc4, ifc4x3, gbxml, energy, glb, svg, dxf, dwg, csv, xlsx, bcf, json); toggles `✏️editor/🎛️chrome/🦀️.rs:224`; host-only lane `✏️editor/🦀️.rs:89`. |
| UI: import model | WIRED | toggle `✏️editor/🎛️chrome/🦀️.rs:227`; command `✏️editor/🎮️commands/📥️import-model/🦀️.rs:18` (ACCEPT `.ifc,.json`). Lacks: replaces the whole document through `load_effect`, outside undo history (`🦀️.rs:37-40`). No merge, no link. |
| UI: export sheets (SVG, PDF) | WIRED | `✏️editor/🎮️commands/📄️export-sheets/🦀️.rs:30` FORMATS svg, pdf; per-sheet toggles and PDF group `✏️editor/🎛️chrome/🦀️.rs:296-300`. |
| UI: export schedule CSV | WIRED | `✏️editor/🎮️commands/📊️export-schedule-csv/🦀️.rs`; toggle `✏️editor/🎛️chrome/🦀️.rs:282`. |
| UI: import BCF | WIRED | `✏️editor/🎮️commands/📥️import-issues/🦀️.rs:20` (ACCEPT `.bcf,.bcfzip`); coordination panel `✏️editor/📌️panels/🤝️coordination/🦀️.rs:271-272`. |
| IFC 2x3 export | WIRED | `🚪️io/📤️export/🏗️ifc/🧱️codec/🏭️stdio-2x3/`, `🚪️io/📤️export/🧵️serializers/🗿️artifacts/🏗️ifc/🔖️2x3/`. Lacks colours, georeference, non-single property values (see table 3). |
| IFC 4 export | WIRED | `🚪️io/📤️export/🏗️ifc/📚️ifc4/🦀️.rs`, serializer `…/🏗️ifc/🔖️4/`. Same lacks as 2x3. |
| IFC 4x3 export | PARTIAL | `🚪️io/📤️export/🏗️ifc/🦀️.rs:134-135` writes `Schema::Ifc4x3`. Import routes every non-2X3 header to the IFC4 reader (`🚪️io/📥️import/🦀️.rs:10-18`), so the 4x3 round trip is unverified. |
| IFC 2x3 import | WIRED | `🚪️io/📥️import/🦀️.rs:16`, calls `import_ifc2x3` in crate `semio_s_artifact_bim_model_ifc_2` (package `🚪️io/📥️import/🏗️ifc/📦️packages/🦀️rust`). Reads 4,000+ lines of entity logic in `🚪️io/📥️import/🏗️ifc/`. |
| IFC 4 import | WIRED | same; `import_ifc4`. |
| IFC classification (system, reference, association) | WIRED (both ways) | export `🚪️io/📤️export/🏗️ifc/🧬️data/🦀️.rs:304`; import `🚪️io/📥️import/🏗️ifc/🧬️data/🦀️.rs:362`. |
| IFC property sets (`IfcPropertySet`, single values) | WIRED (both ways) | export `🚪️io/📤️export/🏗️ifc/🧬️data/🦀️.rs:14` (`Pset_` 94 refs); import `…/🧬️data/`. PARTIAL: only `IfcPropertySingleValue`; `IfcPropertyBoundedValue`, `…EnumeratedValue`, `…ListValue`, `…ReferenceValue` are 0 hits in both directions. |
| IFC quantities | PARTIAL | export writes `IfcElementQuantity` (14 refs, `IfcQuantityLength/Area/Volume/Count`). Import reads one named length only: `🚪️io/📥️import/🏗️ifc/🏛️spatial/🦀️.rs:75-77`. Authored quantities from the source file are otherwise discarded; the model derives its own. |
| IFC georeferencing (`IfcMapConversion`, `IfcProjectedCRS`, `RefLatitude`, true north) | MISSING | 0 hits in live and frozen trees (export, import, both). Export writes only the `IfcSite` placement (`🚪️io/📤️export/🏗️ifc/🏛️spatial/🦀️.rs:1`). |
| IFC materials and colours | PARTIAL | export writes `IfcMaterial`, `IfcMaterialLayerSet` (5 and 12 refs). Export writes 0 `IfcColourRgb` and 0 `IfcSurfaceStyle`; import reads 3 of each (`🚪️io/📥️import/🏗️ifc/🧬️data/🦀️.rs:83`). Colour is lost on export. |
| IFC structural analysis (supports, loads, load cases) | PARTIAL (export only) | `🚪️io/📤️export/🏗️ifc/🦴️structure/🦀️.rs:1` writes IFC4 structural analysis with boundary conditions and load cases (11 refs). Import: 0. |
| IFC space boundaries | MISSING (both, from foreign IFC) | export 0 `IfcRelSpaceBoundary`. Import has a stream list entry (`🚪️io/📥️import/🏗️ifc/🌊️stream/🦀️.rs:22`) and reads only Semio's own JSON `Boundary` authoring record (`🏗️elements/🦀️.rs:178`). |
| IFC footings | PARTIAL (import only) | import 2 refs (`IFCFOOTING`), export 0. No footing kind in the snapshot. |
| IFC ramp flights | PARTIAL (export only) | export 7 `IfcRampFlight`, import 0. |
| IFC worksets, design options, phases | MISSING | 0 IFC entity hits (`IfcWorkPlan`, `IfcPhase`, `IfcWorkCalendar`, `IfcSpaceType`). Snapshot holds them (`🧬️schema/📸️snapshot/🦀️.rs`, `worksets`, `design_options`), IFC drops them. |
| gbXML export | WIRED | `🎮️commands/📤️export-model/🦀️.rs:113`; writer `🚪️io/📤️export/🌿️gbxml/`. gbXML import: MISSING. |
| energy model export | WIRED | `🎮️commands/📤️export-model/🦀️.rs:131-134`; writer `🚪️io/📤️export/🔋️energy/`. Import: MISSING. |
| DXF export (plans) | PARTIAL | `🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs:39` writes `plan_drawing` only, lossy warning. Sheets and sections not offered (`📋️manifest/🦀️.rs:86` exportSheets offers pdf, svg only). |
| DWG export (plans, AC1024) | PARTIAL | `🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dwg/🔖️ac1024/✳️any/🦀️.rs:35` calls `dwg_to_bytes`, a real R2004-container binary writer in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/…/🚪️io/📤️export/🦀️.rs:316`. Plans only, lossy. |
| DXF import (plans, underlays) | MISSING (live) | no DXF reader under `🚪️io/📥️import/` in live. The frozen tree has `🚪️io/📥️import/🖇️underlay/` (DXF, PDF, PNG, JPEG reader, `🦀️.rs:1-5`). |
| PDF underlays on sheets | MISSING (live) | frozen has `🚪️io/📤️export/🖇️underlays/🦀️.rs` (underlays printed into PDF and SVG). Live has neither export nor import of underlays. The live editor only has a snap kind `Underlay` (`✏️editor/🧵️gestures/🧲️snap/🦀️.rs:36`), which is unrelated. |
| PDF export, sheet set | WIRED | `🎮️commands/📄️export-sheets/🦀️.rs:30`; writer `🚪️io/📤️export/📄️sheets/📖️pdf/` (PDF 1.7, one page per sheet, `🌀️arcs/`). |
| SVG export (sheet, paper size) | WIRED | `🚪️io/📤️export/📄️sheets/🎨️svg/`; SVG 1.1 serializer `🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/`. |
| SVG export (views) | WIRED | `exportModel` `svg` arm, `🎮️commands/📤️export-model/🦀️.rs:119`. |
| glTF / GLB export | WIRED | `exportModel` `glb` arm `🦀️.rs:115-118`; writer `🚪️io/📤️export/🧊️gltf/`. Import: MISSING. |
| OBJ export | MISSING | no writer in live or frozen (`obj` hits are the word "object"). |
| STL export | MISSING | 0 hits in live and frozen. |
| CSV schedules | WIRED | `🚪️io/📤️export/📊️csv/` (RFC 4180); command `exportScheduleCsv`. Import: MISSING. |
| XLSX export | WIRED | `exportModel` `xlsx` arm `🦀️.rs:123`; writer `🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/`. Import: MISSING. |
| BCF 2.1 export | WIRED | `exportModel` `bcf` arm `🦀️.rs:414-420`; serializer `🚪️io/📤️export/🧵️serializers/🗿️artifacts/💬️bcf/🔖️2.1/`. |
| BCF 2.1 import | WIRED | `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/💬️bcf/🔖️2.1/`; command `importIssues`. Skips known issues and drops component GUIDs that name no element. |
| JSON model export and import | WIRED | `exportModel` `json`; `importModel` accepts `.json`. |
| PNG or JPEG export of views | MISSING | no raster writer in live. Frozen reads PNG and JPEG only, as underlays. |
| Point clouds (E57, LAS, PTS) | MISSING | 0 hits for point cloud, E57, PTX. The "LAS" matches are false positives. |
| Linked models (reference to another model, IFC link) | MISSING | 0 hits. `IfcProjectLibrary` is used only for property templates. |
| COBie export | MISSING | 0 hits in live and frozen. |

## 2. Top 10 gaps (by how often an architect needs them)

1. **DXF and PDF underlay import (tracing plans) is missing in live.** Frozen tree has it at `🚪️io/📥️import/🖇️underlay/`. Architects use it on day one.
2. **IFC import replaces the whole document.** `importModel` calls `load_effect` outside undo (`🎮️commands/📥️import-model/🦀️.rs:37-40`). No merge, no linked model, and linked models are MISSING altogether.
3. **DXF and DWG export is plans only, and sheets are not offered.** `export_dxf` and `export_dwg` take `plan_drawing` only (`🖋️dxf/…/🦀️.rs:39`, `📐️dwg/…/🦀️.rs:35`). No section, elevation, or sheet export to CAD.
4. **IFC georeferencing is missing both ways** (`IfcMapConversion`, `IfcProjectedCRS`, true north). Site coordinates do not survive a round trip.
5. **IFC quantities are exported but not imported.** Only one named length is read back (`🏛️spatial/🦀️.rs:75-77`). Quantity takeoffs from Revit or ArchiCAD do not come back.
6. **IFC colours and surface styles are imported but never exported.** Export writes 0 `IfcColourRgb`. Colour is lost on export.
7. **No PNG or JPEG export of views.** Only SVG, PDF, and DWG/DXF plans.
8. **No COBie export** for facility handover.
9. **No point-cloud import or overlay**, and no linked models.
10. **No OBJ or STL export; no import of gbXML, glTF, XLSX, or CSV.** Import is IFC, JSON, and BCF only.

## 3. Element kind × IFC export and import

Counts are case-insensitive grep hits of the IFC entity names in `🚪️io/📤️export/🏗️ifc` (export) and `🚪️io/📥️import/🏗️ifc` (import). "BOTH" means both sides reference the entity. Hits do not prove a full round trip; that is not tested here.

| element kind (snapshot collection) | IFC export | IFC import |
|---|---|---|
| site (`sites`) | BOTH, IfcSite 9 | IfcSite 4 |
| building (`buildings`) | BOTH, IfcBuilding 49 | 18 |
| storey (`storeys`) | BOTH, IfcBuildingStorey 21 | 9 |
| grid (`grids`) | BOTH, IfcGrid 15 | 4 |
| wall (`walls`) | BOTH, IfcWall/StandardCase | BOTH, 7 + 3 |
| curtain wall (`curtain_walls`, panel overrides) | BOTH, 13 | 11 |
| column (`columns`) | BOTH, 6 | 6 |
| beam (`beams`) | BOTH, 6 | 6 |
| slab (`slabs`) | BOTH, 5 | 6 |
| roof (`roofs`) | BOTH, 4 | 10 |
| opening (`openings`) | BOTH, IfcOpeningElement 16 | 6 |
| door (`openings`) | BOTH, 4 | 4 |
| window (`openings`) | BOTH, 4 | 3 |
| stair (`stairs`) | BOTH, IfcStair 4, flights 9 | 8, flights 5 |
| railing (`railings`) | BOTH, 5 | 9 |
| ramp (`ramps`) | BOTH, IfcRamp 4, flights 7 | 8, flights 0 (export-only flights) |
| ceiling (`ceilings`, IfcCovering) | BOTH, 26 | 15 |
| space (`spaces`) | BOTH, 16 | 10 |
| zone (`zones`) | BOTH, 12 | 3 |
| component / family instance (`components`) | BOTH, IfcFurnishingElement 8, IfcBuildingElementProxy 17 | 5, 4 |
| MEP (`mep_elements`) | BOTH, IfcFlowSegment 12, terminals 4 | 3, 1 |
| wall sweep (`wall_sweeps`) | export via `🧷️wall-sweeps` (extruded area solid) | import via `🧷️wall-sweeps` |
| annotations (dimension, tag, text note, leader) | BOTH, IfcAnnotation 18 | 4 |
| groups (`groups`) | BOTH, IfcGroup 9 | 11 |
| materials and layer sets (`materials`) | BOTH, IfcMaterial 5, layer sets 12 | 3, 5 |
| type objects (wall, slab, roof, column, beam, window, door, curtain, ceiling) | BOTH, typed by RelDefinesByType | BOTH, few refs |
| property sets (`properties`) | BOTH, IfcPropertySet 14 | 8 (single values only) |
| classifications (`classifications`, `classification_systems`) | BOTH | BOTH |
| structural supports, loads, load cases (`supports`, `loads`, `load_cases`) | EXPORT ONLY, IfcStructural 11 | NEITHER, 0 |
| space boundaries | NEITHER, 0 | NEITHER from foreign IFC (JSON authoring record only) |
| footing (no snapshot kind) | NEITHER, 0 | IMPORT ONLY, 2 |
| worksets, design options, phases (`worksets`, `design_options`) | NEITHER | NEITHER |

## 4. Notes on limits

- Frozen tree was read only. No file under `~/.frz/bim-1223e` was written.
- Not checked: test coverage of the IFC round trip, and whether IFC 4x3 import reads correctly.
- The counts are grep hits, not executed round trips. Test evidence and a real round trip run would settle the PARTIAL rows.

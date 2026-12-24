# 📋️ Feature audit: live Rust CAD editor against a Rhino / FreeCAD / SketchUp class modeller

Method: static reading only. Nothing was compiled, run, or opened in the app (brief rule: the coordinator compiles). Every status below is "read" (I opened the file or grepped it), not "run". Tests named here exist in the tree; I did not execute them.

Abbreviations (relative to the repo root `/Users/ueli/Documents/semio`):
- `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`
- `ANY` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `E` = `ANY/✏️editor/⚙️engine/🕹️interaction` (Rust commit and engine code)
- `SA` = `ANY/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions` (tool assets, spatial.shape)
- `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`
- `EXT` = `✏️s/🔌️plugins/📐️cad/🧩️extensions`

Status: **present** (wired from a user entry to a kernel or commit call), **partial** (some of it is wired, the rest is missing), **absent**.

## 0. What the two source reports say versus the live tree (checked by grep)

| Source | Landed in live tree? | Evidence |
|---|---|---|
| interaction-core-rust: exact measures, typed lengths, openings, mitre, round part, pointer revision, `pointerAxis`, `sum`, `freeIntervals`, curve fillet/chamfer rule | Yes, mostly | `E/📐️quantities`, `E/⌨️typed`, `E/🧲️scene` (openings), `pointer_axis` and `outdated_pointer` in engine, `mitre` in 7 files, `⚙️engine/🕹️interaction/🏠️hosts` |
| interaction-core-rust: `bsplinePoints` / `interpolatedPoints` | **No** | zero hits for `spline_points`; `free_intervals` zero hits in engine (spec crate not checked) |
| interaction-core-rust: two-crate split | Yes | `E/🏁️commits/🦀️.rs` exists as a crate root |
| cad-next patch 01, solid-edge fillet/chamfer | **No** | no `🔎️picked-edges` in `BREP/🛠️operations/🎨️blend`, no `BREP/⚙️engine/🎨️solid-edges`, no `edit.fillet` path in the editor for solids |
| cad-next patch 02, press-drag-release | **No** | no `world-pointer-up` / `worldPointerUp` in `ANY/✏️editor`; no `release` key in `CAD/🎬️interaction-spec` |
| cad-next patch 03, live result preview | **No** | no `preview-result` / `previewResult` in `ANY/✏️editor` |
| cad-next patch 04, no pick candidates | **No** | `pick_target_preview_items` still in 2 files under `ANY/✏️editor/🎭️modes/✏️edit` |
| cad-next patches 05/06, carve-outs | 05 partly (commits crate present); 06 not evident | `config-store-preparation` and `artifact-store-preparation` folders still in `ANY/✏️editor` |

Consequence: the 2D fillet and chamfer rules are live; solid-edge fillet/chamfer, the drag gesture and the live preview are not.

## 1. Feature matrix

### 1.1 Primitives

| Feature | Status | Path (entry to kernel) | Note |
|---|---|---|---|
| Box | present | `SA/📦️box.json` (`primitive.createBoxFromCorners`, `solid.createBox`) → `E/🏁️commits/🦀️.rs` `commit_primitive_box` → `ANY/✏️editor/🗂️catalog/🧊️shape-solids/🦀️.rs` | Refuses zero sides (`zero-size`); no minimum size. |
| Cylinder | present | `SA/🥫️cylinder.json` → `E/🏁️commits/🦀️.rs` `commit_command_finish` ("cylinder") | Height zero refused. |
| Sphere | present | `SA/🌐️sphere.json` → `commit_command_finish` ("sphere") | |
| Plane (rectangle surface) | present | `SA/✈️plane.json` → "plane" result kind | Gives a surface, not a face-based solid. |
| Cone, torus, pyramid, wedge, tube/pipe | absent | none | Kernel has `🧱️primitives/🧊️analytic-solids` in `BREP/🛠️operations`, not wired. |
| Architectural elements (wall, slab, door, window, column, beam, stair, railing, roof, ceiling, foundation) | present | `EXT/🏢️aec-building` tools (11 files under `CAD/🏅️standards/.../📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions`) → `ANY/✏️editor/🗂️catalog/🏢️building/🦀️.rs` | See 1.9. |

### 1.2 2D curves and drafting

| Feature | Status | Path | Note |
|---|---|---|---|
| Line | present | `SA` `🖊️line.json` → `curve.line` in `E/🏁️commits/🦀️.rs` | Length and angle fields. Shortcut via `⌨️line`. |
| Polyline | present | `SA/📈️polyline.json` → `curve.polyline` | |
| Arc (three-point / start-angle-sweep) | present | `🌙️arc.json` → `commit_command_finish` "arc" | |
| Circle | present | `⭕️circle.json` → "circle" | Radius or diameter. |
| Control-point curve, interpolated curve | present | `🎛️controlPointCurve.json`, `🌊️interpolateCurve.json` → `E/🏁️commits/🦀️.rs` `curve.controlPoint` / `curve.interpolate` → `E/〰️curves` | The preview draws the control polygon, not the curve (interaction-core report). Curve sampling functions not landed. |
| Construct curve (combine) | present | `〰️constructCurve.json` → `curve.construct` | |
| Rectangle (2D curve) | absent | none | "plane" makes a surface; no closed 2D rectangle curve. |
| Ellipse, polygon, regular polygon | absent | none | |
| 2D offset of a curve | absent | none | Only faces are offset (1.3). |
| Corner fillet / chamfer of two curves | present | `🍥️fillet.json`, `🪓️chamfer.json` → `command.finish` resultKind "fillet"/"chamfer" → `E/〰️curves` `corner_wire` | Size rules shared (`corner-too-large`, `corner-unreached`). |
| Trim, split (curves) | present | `✏️trim.json`, `✂️split.json` → `E/🏁️commits/🦀️.rs` "split"/"trim" → `curves::trim_wires` / `split_wires` | |
| Join, explode (curves) | present | `🔗️join.json`, `💥️explode.json` → "join" / "explode" → `curves::join_wires`, `explode_wires` | Live result preview absent (patch 03). |
| Text, hatch, leader, drafting dimension | absent | none | Only transient annotations (1.11). |

### 1.3 Surfaces

| Feature | Status | Path | Note |
|---|---|---|---|
| Extrude curve to surface | present | `🚀️extrudeCrv.json` → "extrusion" → `E/🌀️surfaces` `extrude_curves` | Signed distance (interaction-core). |
| Sweep 1 rail, Sweep 2 rails | present | `🌀️sweep1.json`, `🌪️sweep2.json` → `surface.sweep1` / `sweep2` → `E/🌀️surfaces` | Refusal reasons named in `E/🚫️refusal`. |
| Loft | present | `🎢️loft.json` → `surface.loft` → `surfaces::loft` | |
| Network surface | present | `🕸️networkSrf.json` → `surface.network` | TypeScript twin refuses on purpose. |
| Offset surface (faces) | present | `🧭️offsetSurface.json` → `feature.offsetFaces` → `surfaces::offset_surfaces` → `kernel.offset_face` | |
| Revolve | absent | `BREP/⚙️engine/⏱️operation-jobs` `revolve_sync` (kernel), `BREP/🛠️operations/➡️sweep/🌀️revolve` | No commit or asset in `E` or `SA`. |
| Trim surface, surface boolean, untrim | absent | none | |
| Surface area | present | `🟨️area.json` → `measure.faceArea` → `E/📐️quantities` | |

### 1.4 Solids and booleans

| Feature | Status | Path | Note |
|---|---|---|---|
| Union, intersection, difference | present | `➕️booleanUnion.json`, `✖️booleanIntersection.json`, `➖️booleanDifference.json` → `E/🔀️solids` `boolean` → `BREP/🛠️operations/🔀️boolean` | Live result preview absent (patch 03). |
| Split by plane, trim by plane | present | `✂️split.json`, `✏️trim.json` → `E/🔀️solids` `cut_targets`, `cutting_planes` | |
| Extrude wire to solid | present | `🧱️extrudeWire.json` → `feature.extrudeWireToSolid` → `surfaces::extrude_wire_to_solid` | |
| Explode solids | present | `💥️explode.json` → `E/🔀️solids::explode_solids` | |
| Volume | present | `🧴️volume.json` → `measure.solidVolume` → `E/📐️quantities` `exact_measures` (kernel volume) | |
| Shell (hollow solid) | absent | kernel `BREP/⚙️engine/⏱️operation-jobs` `shell_sync`, `BREP/🛠️operations/↔️offset` `shell_solid` | Not wired in editor. |
| Mesh/faceted solids from import | present | `🚪️io` import (`importCadFile`, `loadRawRequest`) | Triangle formats arrive as faceted solids; no exact edit. |

### 1.5 Fillet, chamfer, shell, offset

| Feature | Status | Path | Note |
|---|---|---|---|
| Fillet/chamfer of solid edges | absent (live) | kernel only: `BREP/🛠️operations/🎨️blend` (corner radii, tangent chains, face surgery); `BREP/⚙️engine/⏱️operation-jobs` `chamfer_edges_sync`. Editor: none. | cad-next patch 01 not landed. |
| Fillet/chamfer of curve corners | present | 1.2 | |
| Offset faces (surface offset) | present | 1.3 | |
| Offset solid | absent | kernel `offset_solid_sync` (`BREP/⚙️engine/⏱️operation-jobs`), `BREP/🛠️operations/↔️offset` | Not wired. |
| Draft (angle faces) | absent | kernel `draft_sync` (`BREP/⚙️engine/⏱️operation-jobs`) | Not wired. |

### 1.6 Transforms

| Feature | Status | Path | Note |
|---|---|---|---|
| Move | present | `🚚️move.json` → `transform.move` (`E/🏁️commits/🦀️.rs`) → `E/🔄️transforms` | Gumball Move/Rotate handles: `CAD/.../✏️editor/🎭️modes/✏️edit/☑️options/🕹️dislocate`. Context menu: `ANY/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:426`. |
| Rotate | present | `🔃️rotate.json` → `transform.rotate` → `transforms::rotate_selection` | |
| Scale (uniform, per axis) | present | `🪗️scale3d.json`, `↕️scale1d.json` → `transform.scale3d` / `scale1d` → `transforms::scale_selection` | Scale1d replaces the solid when the axis is not a box axis (interaction-core table row 145). |
| Mirror (keep original optional) | present | `🪞️mirror.json` → `transform.mirror` → `transforms::mirror` | `keepOriginal`. |
| Copy | present | `📋️copy.json` → `transform.copy` → `transforms::copy` | Single copy, or `count` copies with `spacing`. |
| Linear array | present | same as Copy with `count` and `spacing` (`transforms::copy`, `MAXIMUM_COPIES`) | Ties Copy to array; no array edit after creation (no parametric array). |
| Circular (polar) array, grid array | absent | kernel `circular_pattern_sync`, `grid_pattern_sync`, `linear_pattern_sync` (`BREP/⚙️engine/⏱️operation-jobs`) | Not wired. |
| Sub-object move (vertices, edges, faces) | present | `CadToolEntry::MovePrimitives` in `ANY/✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs` | |
| Apply transformation (bake staged) | partial | `applyTransformation` in `ANY/✏️editor/🎮️commands/🔄️transform` | Command manifest says "refused until its derivation rules exist". |

### 1.7 Picking and sub-object selection

| Feature | Status | Path | Note |
|---|---|---|---|
| Pick object under pointer, hover highlight | present | `ANY/✏️editor/⚙️engine/🧲️picking/🦀️.rs`, `🎨️target-style` | |
| Sub-object pick: vertex, edge, face, wire, shell, solid, anchor | present | select helpers in `ANY/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🎬️actions/` (`🔺️selectVertices`, `📎️selectEdges`, `🔲️selectFaces`, `🪢️selectWires`, `🐚️selectShells`, `🪨️selectSolids`, `🧷️selectAnchors`) | |
| Marquee / box select | present (not run) | `ANY/✏️editor/⚙️engine/🧲️picking/🦀️.rs` (marquee path) | React host also draws it (not audited). |
| Select all, deselect all, invert selection | present | `☑️selectAll.json`, `🚫️deselectAll.json`, `🔄️invert.json` in `🎬️actions` | |
| Pick filter (only faces, only edges) | partial | pick generality in `ANY/✏️editor/⚙️engine/🧲️picking/🏷️pick-vocabulary` | Sub-object classes exist; no user-facing filter toggle found. |
| Selection history / pick undo | present | `↩️undoPick.json` (tool-level undo of last pick) | Undo of the document: 1.14. |

### 1.8 Snapping and construction planes

| Feature | Status | Path | Note |
|---|---|---|---|
| Endpoint, midpoint, centre, edge, grid snap | present | `E/🔎️index/🦀️.rs:40-44` (`SnapKind`) | Grid step 1 m (interaction-core). |
| Intersection, perpendicular, tangent, nearest, on-curve snaps | absent | none | |
| Snap toggles / object snap settings UI | absent | none found in `ANY/✏️editor/🎭️modes/✏️edit/☑️options` (sun, projection, dislocate only) | |
| Ortho / angle constraint | partial | `set.angle` fields in `SA/📏️line` etc.; `constrainMoveCursor.json` in `🎬️actions` | Shift-to-right-angle (cad-next patch 02) not landed. |
| Construction planes / workplanes / UCS | absent | none (only `assignDirectionFromPoint` for extrusion) | |
| Anchors (points as entities) | present | `⚓️createAnchor.json` → `entity.createAnchor` → `E/🏁️commits` `measures::create_anchor` | |

### 1.9 Numeric entry

| Feature | Status | Path | Note |
|---|---|---|---|
| Typed length, bare number to first offered row | present | `E/⌨️typed` (`lengthEntry`, `offered_values`), `engagement-input` command in `ANY/✏️editor/🎮️commands/🤝️engagement` | Typed point runs `pointer.move` then the row's commit with snap detached. |
| Typed angle, radius, height, count (`set.<field> n`) | present | `E/⌨️typed`; `set.angle`, `set.radius`, `set.height`, `set.count` in the assets | |
| Absolute coordinates x, y, z | partial | `set.*` fields exist per row; no general coordinate row found | |
| Status readout of values | present | `cad-readout-*`, `cad-value-*` status rows (`E/⌨️typed`) | Readout tones show as text prefixes, not colour. |

### 1.10 Measuring

| Feature | Status | Path | Note |
|---|---|---|---|
| Distance (two points, vertices) | present | `📏️length.json` → `measure.distance`, `measure.vertexDistance` → `E/📏️measures` | Transient readout; does not persist. |
| Curve length | present | `E/📐️quantities` (`exact_measures`) | Shown on selection records. |
| Area (face, closed wire, plane) | present | `🟨️area.json` → `measure.faceArea` | Mesh-only and non-planar sheets have no area. |
| Volume | present | `🧴️volume.json` → `measure.solidVolume` | Kernel volume. |
| Angle measurement tool | absent | angle display item exists only inside drawing tools (`E/🖼️display`) | No standalone angle tool. |
| Persistent measurements | absent | none | |

### 1.11 Dimensions and annotations

| Feature | Status | Path | Note |
|---|---|---|---|
| Transient dimension, angle, label, snap marker | present | `ANY/✏️editor/🎭️modes/✏️edit/🦀️.rs:411-452` (annotation layer), `E/🖼️display/🦀️.rs` | Shown while a tool is open, not saved. |
| Persistent linear / aligned / angular dimension | absent | none | No dimension object in the document model. |
| Text notes, leaders, tags | absent | none | |
| Hatch, dimension styles | absent | none | |

### 1.12 Layers, groups, hide, lock, isolate

| Feature | Status | Path | Note |
|---|---|---|---|
| Groups (model-tree nodes) | partial | `addNode`, `renameNode` in `ANY/✏️editor/🎮️commands/🕸️node` | A node can be created and renamed; moving objects into a node was not found. |
| Layers (named, visibility/lock per layer) | absent | none (the word "layer" appears only in DWG import, `🚪️io`) | |
| Hide / show object | present | `patchObject` / `patchSelection` with field `visible` or `hidden` → `ANY/✏️editor/🧰️kit/🦀️.rs:755-756` (`patch_objects_leaves`) | |
| Lock / unlock object | present | field `locked` (`🧰️kit/🦀️.rs:757`) | Also `setReferenceLocked` for references. |
| Hide or lock references | present | `setReferenceHidden`, `setReferenceLocked` (`ANY/✏️editor/🎮️commands/🖼️reference/🦀️.rs`) | |
| Isolate, hide others, show all | absent | none | |

### 1.13 Materials and colours

| Feature | Status | Path | Note |
|---|---|---|---|
| Per-object material or colour | absent | none | Colour is the viewport palette (`🧲️picking/🎨️target-style`), not per object. |
| Property sets (metadata) | present | `cad.attributes` pset (`ANY/✏️editor/🧰️kit/🦀️.rs:883`) | Metadata only; no material semantics. |
| Colour carried from import | absent | DWG import loses per-layer colour (`🚪️io/🦀️.rs:625-633`) | |

### 1.14 Copy, paste, duplicate

| Feature | Status | Path | Note |
|---|---|---|---|
| Duplicate in place | present | `duplicateObject` (`ANY/✏️editor/🎮️commands/🧱️object/🦀️.rs`) and context menu (`🪟️editor-and-interaction-scope/🦀️.rs:426`) | Copy-paste keeps `cad.attributes` (interaction-core). |
| Clipboard copy and paste (also across windows or documents) | absent | `clipboard` has zero hits in `CAD` | |
| Delete | present | `deleteObject` (context menu, destructive) | |

### 1.15 Undo and redo

| Feature | Status | Path | Note |
|---|---|---|---|
| Document undo and redo | present (framework, tested) | `CAD/…/✏️editor/🧪️tests/🔬️unit/⏪️history-and-convergence/🦀️.rs` (undo and redo round trip); `🪟️…/🧱️hosted-openings` (one undo per cut) | Framework history (`semio` history_undo / history_redo). Keyboard binding not verified. |
| Undo last pick (tool) | present | `↩️undoPick.json` | |
| One undo per commit | present (tested by reading) | `hosted-openings` test | Not run. |

### 1.16 Views, cameras, display modes, section

| Feature | Status | Path | Note |
|---|---|---|---|
| Perspective and orthographic | present | `setProjection` (`ANY/✏️editor/🎮️commands/🎥️camera`), `☑️options/🎥️projection/🦀️.rs` | |
| Oblique / projection parameters | partial | `setProjectionParam` | Parameter list is not a full set of named projection kinds. |
| Camera set | present | `setCamera` | |
| Standard view presets (Top, Front, Right, Iso), zoom extents | absent (CAD side) | none; snapshot default `orthographic_view: "top"` only | Viewport navigation is host-side and was not audited. |
| Display modes (shaded, wireframe, x-ray) | absent (user side) | `SpatialSceneVisibility` flags exist in `🧲️picking` (`show_factory_wireframe`, `show_committed_faces`) | No user command. |
| Section (clipping plane view) | absent | kernel `section_sync`, `planar_section` (`BREP/💡️queries/✂️planar-section`) | Not wired. |
| Sun and daylight | present | `toggleSun`, `setSunAzimuth`, `setSunElevation`, `setSunIntensity`; `☑️options/🌞️sun` | |
| Dislocate (move and rotate gumball) | present | `☑️options/🕹️dislocate`, `setDislocateOption` | |

### 1.17 Properties panel and history

| Feature | Status | Path | Note |
|---|---|---|---|
| Properties (inspection) panel | present | `ANY/✏️editor/📌️panels/🔍️inspection/🦀️.rs` (field groups for object, primitive, reference, node) | Editing is through `patchObject` / `patchSelection`. |
| Document tree (objects, references, nodes) | present | `ANY/✏️editor/📌️panels/🗿️artifact/🦀️.rs` | |
| Edit operation parameters after creation (parametric history) | absent | none | Create and reshape only. |
| History panel / undo timeline | absent | no panel (zero hits for "history panel", "journal") | |

### 1.18 References, underlays, import, export

| Feature | Status | Path | Note |
|---|---|---|---|
| Reference overlays (imported file as a reference) | present | `patchCadPlayReference` (target, placement, parameter), `ANY/✏️editor/🎮️commands/🖼️reference` | |
| Import: STEP, glTF, GLB, OBJ, STL, PLY, DXF, DWG, spatial | present | `ANY/🚪️io/🧾️formats/🔣️.json` (`import: true`), `importCadFile`, `loadRawRequest` | DWG: triangulated faces only (`🚪️io/🦀️.rs:625`). |
| Export: STEP (exact), glTF, GLB, OBJ, STL, PLY (tessellated) | present | `ANY/🚪️io/🧾️formats/🔣️.json`, `ANY/🚪️io/📤️export/🧵️serializers` (`🖊️dwg`, `🖋️dxf`, `🧱️ply`), `saveCurrent`, `saveSelected` | STEP export tested by reading (`hosted-openings`). |
| Image or PDF underlay | absent | zero hits for "underlay" and "pdf" | |
| Linked-reference edit, update | partial | reference overlays only | |

### 1.19 Extensions

| Extension | Status | Path | Note |
|---|---|---|---|
| `spatial.shape` (shape modelling) | present | `EXT/📐️spatial-shape/🧩️component/🔣️.json`; 38 tools in `SA` (16 in shape-edits, 7 curves, 9 surfaces, 6 solids) | Gaps as in 1.2 to 1.8. |
| `aec.building` (architecture) | present | `EXT/🏢️aec-building/🧩️component/🔣️.json`; 11 tools (`🏢️aec.building/🕹️interactions`) | Openings cut hosts (`construct.hosted`). Levels and storeys: absent. Curtain wall: absent. |
| `aec.building.structure` (concrete, classic, FEM) | partial | `EXT/🏛️aec-building-structure`; concrete tools in `🧱️aec.building.concrete/🕹️interactions` (2) and `🏛️aec.building.structure` (4 reinforcement tools); FEM element tools (3) in `📏️/🧊️/🗺️aec.building` | Structural analysis solver: absent. Structure model definition has no interactions of its own. |
| `aec.building.energy` | partial | `EXT/🔥️aec-building-energy`; 5 tools (roof, hull, external wall, base plate, windows) in `🔥️aec.building.energy/🕹️interactions` | Energy statistics defined (`📊️statDefinitions`); no thermal calculation verified. |

### 1.20 Cross-cutting

| Feature | Status | Path | Note |
|---|---|---|---|
| Progress and cancel for long operations | present | `ANY/✏️editor/⏳️operation-progress` | |
| Live result preview of boolean, fillet, split | absent live (patch 03) | — | |
| Press, drag, release drawing | absent live (patch 02) | — | Click-by-click only. |
| EN and DE labels | present | assets carry `native` en and de labels | |
| Refusal reasons | present | `E/🚫️refusal` (English and German) | |

## 2. Ranked gaps (the 25 a user would miss most)

Ranked by how often a Rhino, FreeCAD or SketchUp user reaches for the feature in a normal session. Size: S (under about a day), M (a few days), L (a week or more). Files are in the locations above.

1. **Persistent linear and angular dimensions, text notes.** Dimension objects in the document model, a dimension tool, and a display path. Files: `CAD/🎬️interaction-spec` (new display/tool kinds), `E/🖼️display/🦀️.rs`, `E/🏁️commits/🦀️.rs`, `ANY/🧬️schema` (snapshot), `ANY/✏️editor/🎭️modes/✏️edit/🦀️.rs`. Size: L.
2. **Solid edge fillet and chamfer, live.** Land cad-next patch 01; the kernel blend exists. Files: `BREP/🛠️operations/🎨️blend/🔎️picked-edges` (new), `BREP/⚙️engine/🎨️solid-edges` (new), `E/〰️curves`, `E/🏁️commits/🦀️.rs`, `SA/🍥️fillet.json`, `SA/🪓️chamfer.json`. Size: M (patch exists; needs compile).
3. **Shell (hollow solid) tool.** Wire kernel `shell_sync`. Files: `E/🏁️commits/🦀️.rs`, `SA` (new `🐚️shell.json`), `ANY/✏️editor/🗂️catalog/🧊️shape-solids/🦀️.rs`, `BREP/⚙️engine/⏱️operation-jobs`. Size: M.
4. **Construction planes (workplanes).** Named planes, origin and axes, used by every tool. Files: `CAD/🎬️interaction-spec`, `E/🔎️index/🦀️.rs`, `E/🖼️display/🦀️.rs`, `ANY/🧬️schema/📐️geometry`, `ANY/✏️editor/🎭️modes/✏️edit`, `ANY/🧬️schema/🧬️mutations`. Size: L.
5. **Intersection, perpendicular, tangent, nearest snaps, plus snap toggles.** Files: `E/🔎️index/🦀️.rs` (`SnapKind`), `E/🧲️scene/🦀️.rs`, `ANY/✏️editor/🎭️modes/✏️edit/☑️options` (new snap option), `ANY/✏️editor/⚙️engine/🧲️picking`. Size: M.
6. **Live drawing: press-drag-release and Shift ortho (cad-next patch 02).** Files: `CAD/🎬️interaction-spec/🦀️.rs`, `E/🕹️interaction` (`Pointer`, `press`, `release`), `ANY/✏️editor/🎮️commands/🤝️engagement`, 15 tool assets in `SA`. Size: M (patch exists).
7. **Live result preview (cad-next patch 03).** Files: `BREP/⚙️engine/⏱️operation-jobs`, `BREP/🔀️boolean/⏱️jobs`, `E/🔮️result` (new), `ANY/✏️editor/🎮️commands` (new `preview-result`), `ANY/🚪️io/🗺️spatial`. Size: M (patch exists).
8. **Layers.** Named layers with visibility, lock and colour, objects assigned to a layer. Files: `ANY/🧬️schema/📸️snapshot`, `ANY/✏️editor/🎮️commands/🕸️node`, `ANY/✏️editor/🧰️kit/🦀️.rs`, `ANY/✏️editor/📌️panels/🗿️artifact/🦀️.rs`, `ANY/✏️editor/📌️panels/🔍️inspection/🦀️.rs`. Size: L.
9. **Isolate and hide-others / show-all.** Files: `ANY/✏️editor/🎮️commands/🧱️object/🦀️.rs` (new commands), `ANY/✏️editor/🧰️kit/🦀️.rs` (`patch_objects_leaves`), `ANY/✏️editor/🧭️app-manifest/🦀️.rs`. Size: S.
10. **Materials and per-object colour.** Files: `ANY/🧬️schema/📸️snapshot` (`cad.attributes` or a new colour field), `ANY/✏️editor/🧰️kit/🦀️.rs` (`CAD_ATTRIBUTE_PSET`), `ANY/✏️editor/⚙️engine/🧲️picking/🎨️target-style`, `ANY/✏️editor/📌️panels/🔍️inspection/🦀️.rs`. Size: M.
11. **Clipboard copy, cut, paste (in place and across windows).** Files: `ANY/✏️editor/🎮️commands/🧱️object/🦀️.rs`, `ANY/✏️editor/🧰️kit/🦀️.rs` (`duplicate_object_entries`), `ANY/✏️editor/🧭️app-manifest/🦀️.rs`, a clipboard command in `ANY/✏️editor/🧵️retained-command-tools`. Size: M.
12. **Section plane view.** Wire kernel `section_sync` and `planar_section` for display. Files: `BREP/💡️queries/✂️planar-section`, `ANY/✏️editor/🎮️commands/🎥️camera`, `ANY/✏️editor/🎭️modes/✏️edit/☑️options` (new), `ANY/👁️viewer`, `ANY/🚪️io/🗺️spatial` (display). Size: L.
13. **Display modes: shaded, wireframe, x-ray.** Files: `ANY/✏️editor/⚙️engine/🧲️picking/🏷️pick-vocabulary`, `ANY/✏️editor/🎮️commands/🎥️camera` (new `setDisplayMode`), `ANY/✏️editor/🎭️modes/✏️edit/☑️options` (new), `ANY/🧬️schema/📸️snapshot`. Size: M.
14. **Standard views and zoom extents.** Files: `ANY/✏️editor/🎮️commands/🎥️camera/🦀️.rs`, `ANY/🧬️schema/📸️snapshot`, `ANY/✏️editor/🎭️modes/✏️edit/☑️options/🎥️projection/🦀️.rs`. Size: S.
15. **Revolve.** Wire kernel `revolve_sync`. Files: `E/🏁️commits/🦀️.rs` (new arm `surface.revolve`/`solid.revolve`), `E/🌀️surfaces`, `SA` (new `🔁️revolve.json`), `ANY/✏️editor/🗂️catalog/🗺️shape-surfaces/🦀️.rs`, `BREP/⚙️engine/⏱️operation-jobs`. Size: M.
16. **Polar and grid arrays.** Wire kernel `circular_pattern_sync`, `grid_pattern_sync`. Files: `E/🔄️transforms/🦀️.rs`, `SA` (new array assets), `ANY/✏️editor/🗂️catalog/✂️shape-edits/🦀️.rs`, `BREP/⚙️engine/⏱️operation-jobs`. Size: M.
17. **Solid offset.** Wire kernel `offset_solid_sync`. Files: `E/🌀️surfaces/🦀️.rs` (or new `E/🧊️offset`), `SA` (new), `ANY/✏️editor/🗂️catalog/🧊️shape-solids/🦀️.rs`, `BREP/🛠️operations/↔️offset`. Size: M.
18. **Draft.** Wire kernel `draft_sync`. Files: `E/🏁️commits/🦀️.rs`, `SA` (new `🪜️draft.json`), `ANY/✏️editor/🗂️catalog/✂️shape-edits/🦀️.rs`, `BREP/⚙️engine/⏱️operation-jobs`. Size: M.
19. **History panel (visible undo timeline).** Files: `ANY/✏️editor/📌️panels` (new `🕰️history/🦀️.rs`), `ANY/✏️editor/🧭️app-manifest/🦀️.rs`, the framework history API. Size: M.
20. **Cone, torus, pyramid, wedge and tube primitives.** Files: `E/🏁️commits/🦀️.rs` (`commit_command_finish`), `BREP/🛠️operations/🧱️primitives/🧊️analytic-solids` (kernel, check first), `SA` (new), `ANY/✏️editor/🗂️catalog/🧊️shape-solids/🦀️.rs`. Size: M.
21. **Surface trim and boolean.** Files: `BREP/🛠️operations/🔀️boolean`, `E/🏁️commits/🦀️.rs`, `SA` (`✏️trim.json` extension for surfaces). Size: L.
22. **Persistent measurements and an angle tool.** Files: `E/📏️measures/🦀️.rs`, `E/🏁️commits/🦀️.rs` (new `measure.angle`), `SA` (new `📐️angle.json`), `ANY/✏️editor/🎭️modes/✏️edit/🦀️.rs` (annotation), `ANY/🧬️schema/📸️snapshot`. Size: M.
23. **2D rectangle, ellipse, polygon curves and 2D curve offset.** Files: `E/〰️curves/🦀️.rs`, `E/🏁️commits/🦀️.rs` (new `curve.rectangle`, `curve.ellipse`, `curve.offset`), `SA` (new), `ANY/✏️editor/🗂️catalog/〰️shape-curves/🦀️.rs`. Size: M.
24. **Layer-aware groups: move objects into a group node, and group selection.** Files: `ANY/✏️editor/🎮️commands/🕸️node/🦀️.rs`, `ANY/✏️editor/🧰️kit/🦀️.rs` (`patch_objects_leaves` with a `node` field), `ANY/✏️editor/📌️panels/🗿️artifact/🦀️.rs`. Size: S (verify first).
25. **Pick filters (faces only, edges only, solids only).** Files: `ANY/✏️editor/⚙️engine/🧲️picking/🏷️pick-vocabulary/🦀️.rs`, `ANY/✏️editor/🎭️modes/✏️edit/☑️options` (new), `E/🔎️index/🦀️.rs`. Size: S.

Also missing, not in the top 25: image and PDF underlays (M), AEC levels and storeys (L), curtain wall (L), structural analysis solver (L), energy calculation (L), 2D `bsplinePoints` sampling (S, approved, not landed).

## 3. Untested and assumed

- Nothing compiled or run. All statuses are from reading and grep, not from a test run or the app.
- The TypeScript engine (`⚙️engine`) was not audited; it is second priority in the brief.
- React host (`World3dHost`, marquee bridges, viewport navigation, orbit, zoom) was not audited; statuses for navigation are host-side and marked as such.
- Keyboard bindings for undo and redo, and the framework history UI, were not traced to a key.
- "Groups" (1.12) and "pick filters" (1.7) are partial by reading only; a run might show them more or less complete.
- Tool palette ordering and the shortcut keys are from the interaction assets (`SA`); I did not trace which palette group each tool appears in on screen.

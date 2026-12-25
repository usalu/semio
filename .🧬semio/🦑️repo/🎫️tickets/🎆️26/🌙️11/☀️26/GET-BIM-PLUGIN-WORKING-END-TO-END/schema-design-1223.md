# 🧬️ BIM schema design 1223: every missing schema in one change

Design only: no source was edited, nothing compiled. Items are matrix numbers (2, 4, 5, 6, 7, 8, 9, 10, 14, 15, 16, 18, 19, 20, 24, 25). Keynotes (10), roof shapes (18) and winders (14) do need schema and are included.

Paths: `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `S` = `A/🧬️schema`, `I` = `S/💡️inferences`, `E` = `A/✏️editor`, `IFC↑` = `A/🚪️io/📤️export/🏗️ifc`, `IFC↓` = `A/🚪️io/📥️import/🏗️ifc`.
Fixtures: `schema-fixtures-1223/*.json` (17), written by `python3 -I schema-fixtures-1223.py`; expected values are standard-library computations (no third-party oracle used).

## 0. Rules for all items

| Topic | Rule |
| --- | --- |
| Units | Model lengths m, angles rad (CCW from +x), elevations m; "paper" values mm; colours `Rgb` 0..1. Stored values stay SI whatever the project units. |
| Records | Derives and docstrings as in `🧱️entities`; `Option` fields `#[value(default, skip_serializing_if)]`; `Vec` `#[value(default)]`; data enums externally tagged (`{"Wall":{...}}`), unit enums as strings. |
| Collections | New `ModelSnapshot` fields are `RetainedOrderedMap<String, T>`, `default, skip_serializing_if = empty`; also in `Default`. |
| Ids | One id space. Extend `taken` (all new maps except those keyed by a foreign id: `pins`, `object_styles`, `keynote_assignments`, `element_overrides`, `category_overrides`, `filter_overrides`), `exists` (foundations, terrains, building_pads only: annotations such as dimensions and tags are not in `exists`, so details, spots, clouds and scope boxes are not either), `holds_data` (foundation_types). `element_overrides` is keyed `view.element`, `category_overrides` `owner.category`, `filter_overrides` `owner.filter` (owner = view or view template; one id space, so unambiguous), as `component_overrides` is keyed `component.name`. |
| Frozen tree (`~/.frz/bim-1223e`) | Takes `underlay_chunks/files/underlays`, `Underlay*`, `create/set/delete-underlay*`, crate `mut-any-193`, proto 25012..25014. Nothing below reuses them. `UnderlayStyle.pattern` sign convention is reused for line styles. |
| Mutations | Semantic leaves only, one folder + crate each (`🔣️.json`, `🧬️schema`, `🦠️mutation`, `🔺️diff`, `↩️inverse`, `📦️packages`). `create-X {id, x}` ↔ `delete-X {id}` (inverse restores through `🔙️cascade-restore`). `set-X {id, …every field Option}`; a clearable field is `Option<Assigned<Option<T>>>` (JSON `null` clears); inverse = `set-X` with base values of exactly the changed fields; equal values ⇒ `NoOp`. |
| Refusals | `TargetMissing` (unknown id/reference), `DuplicateId`, `Invariant` (rule broken), `TargetReferenced` (delete of a record still named), `NoOp`. No new outcome codes. |
| Texts | Every mutation `label()` and editor fault has EN and DE. |

## 1. New crates

Package = `semio-s-artifact-bim-model-<name>`; each at `<folder>/📦️packages/🦀️rust`. Nothing goes into `E/🧩️entities`. Workspace member lines go to `registry-rows-1223.md`.

| Name | Folder | Holds | Depends on (besides framework) |
| --- | --- | --- | --- |
| `drawing-values` | `S/📸️snapshot/🖊️drawing-values` | value types of 2, 5–9, 18–20, 24, 25 | `geometry-values`, `properties-values`, `issues-values` |
| `site-values` | `S/📸️snapshot/🏔️site-values` | `FoundationSupport` | `geometry-values` |
| `drawing-records` | `S/📸️snapshot/🧱️entities/🖊️drawing` | `Pin, Spot, DetailItem, ViewTemplate, ViewFilter, CategoryOverride, FilterOverride, ElementOverride, LineStyle, ObjectStyle, ScopeBox, RevisionCloud, Keynote` | values |
| `site-records` | `S/📸️snapshot/🧱️entities/🏔️site` | `FoundationType, Foundation, Terrain, BuildingPad` | values |
| `drawing-patches` / `site-patches` | `S/🔺️diff/🩹️patches/🖊️drawing`, `…/🏔️site` | `<Record>Patch` | records, `authored` |
| `drawing-rules` / `site-rules` | `S/🧬️mutations/🧰️drawing-rules`, `…/🧰️site-rules` | `<x>_fault` validators | snapshot, `hatch` |
| (no crate) | `S/🧬️mutations/📌️pin-guard` | `pin_fault`, a module of the existing `diff` crate, beside `🌊️cascade` | — |
| `graphics` | `I/🖌️graphics` | effective view settings and element graphics | snapshot, `hatch` |
| `detailing` | `I/🖊️detailing` | detail-item and cloud linework, callout markers | snapshot, `hatch` |
| `spots` | `I/🎯️spots` | spot values | snapshot, `terrain`, `georeference` |
| `foundations` | `I/⚓️foundations` | placement, solid, quantities | snapshot, `wall-layout` |
| `terrain` | `I/⛰️terrain` | TIN, contours, cut and fill | snapshot |
| `georeference` | `I/🌐️georeference` | local ↔ map coordinates | values |
| `units` | `I/📏️units` | unit formatting | values |
| `roof-forms` | `I/⛺️roof-forms` | planes/meshes of the four new shapes | values |
| `winders` | `I/🐚️winders` | fan treads | values |

`values/🦀️.rs` adds `pub use` of `drawing-values` and `site-values`. Crate count: 17 non-mutation crates above and 46 mutation crates, 63 in all. New mutation crates are `mut-any-194`…`239` in the order of the mutation tables (check the number is free when creating; 193 is frozen).

## 2. Changed types

| Type | New / changed fields | Mutation that writes it |
| --- | --- | --- |
| `Project` | `number, client, address, status: String`, `issue_date: String` ("" or `YYYY-MM-DD`), `units: ProjectUnits`, `pen_widths: Vec<f64>` mm (empty = ISO 128 table) | `set-project-info` (+7 fields; `units`, `pen_widths` replaced whole) |
| `Site` | `georeference: Option<Georeference>` | `set-site` (+ assigned `georeference`) |
| `Material` | `cut_hatch, surface_hatch: Option<String>` (hatch library id) | `set-material` (+2 assigned) |
| `Dimension` | `kind: DimensionKind` | `create-dimension` only (kind is immutable) |
| `View` | adds `template: Option<String>`, `top, bottom: Option<f64>`, `section_box: Option<SectionBox>`, `scope_box: Option<String>`, `callout: Option<CalloutMark>`; removes `hidden: Vec<ViewCategory>` (now `GraphicOverride.hidden` of a category row, §3.6) | `set-view` (+6, −1; `create-view` carries the record) |
| `Viewport` | `detail_number: Option<String>` | `set-viewport` |
| `Stair` | `winders: u32` | `set-stair` |

### Existing enums that change

| Enum | Added | Files with a match or list needing an arm (tests excluded) |
| --- | --- | --- |
| `ViewKind` | `Drafting` (`is_plan/is_vertical/is_camera` all false; `view_is_drawn` true) | `E/🎭️modes/✏️edit/🪟️windows/{📐️section,📐️section/🎯️pick,🗺️plan}`, `E/🎮️commands/{🏗️create-entity,👁️view-actions,🔭️create-view}`, `E/📌️panels/🌳️outliner/🖼️views`, `E/🧩️entities/{📄️sheets,🖼️views}`, `E/🧵️gestures/{🔭️views,🦀️.rs}`, `A/🚪️io/{📄️natural-file,📝️text/💡️inferences/🖼️view-linework,📤️export/🎨️svg/🎚️style,📤️export/🎨️svg/📐️sheet,📤️export/🏗️ifc/🪧️annotations}`, `I/🕸️model-graph/{🧭️plan,🧮️compute}`, `I/🖼️view-linework/{🏛️vertical,🔖️markers,🗺️plans,🦀️.rs}`, `S/📸️snapshot/{📄️sheets,🖼️views}`, `S/🧬️mutations/🖍️annotating` |
| `ViewCategory` | `Foundations, Terrain, Details, Ceilings, Ramps, Components, Mep` (appended in this order) | `E/🧩️entities/🖼️views`, `E/🎭️modes/✏️edit/🪟️windows/{📐️section/🎯️pick,🗺️plan/🔖️markers}`, `I/🖼️view-linework/{🔎️filters,🔖️markers}` (`category_of_kind`: `CeilingEdge/CeilingHole`, `Ramp*`, `Component*`, `Mep*`, `Foundation*`, `TerrainContour/PadOutline`, `Detail*`; `category_of_family`: `Ceiling, Ramp, Component, Mep, Foundation, Terrain/Pad`; `category_of_element`: `ceilings, ramps, components, mep_elements` and the new maps), `E/🗣️terminology` (EN and DE) |
| `RoofShape` | `Barrel, Butterfly, Gambrel, PerEdge` (§3.14) | `E/🧩️entities/{➕️create-rows,🔤️field-codecs}`, `E/🧵️gestures/🧩️area`, `IFC↑/⬜️horizontal`, `IFC↓/⬜️horizontal`, `I/🧊️element-solids/🏠️roofs`, `S/🧬️mutations/{🧙️modify/🗺️map,🧵️elements,🧿️horizontal-rules}` |
| `DimensionUnit` | `FootInch` | `E/🧩️entities/🪧️notations`, `I/🪧️annotation-layout` |
| `TagCategory` | `Keynote` | `E/🎮️commands/🔖️tag-untagged`, `E/🧩️entities/🪧️notations`, `E/🧵️gestures/{📏️annotate,🔤️text}`, `I/🪧️annotation-layout/🔤️texts` |
| `FamilyCategory` | `Detail` | `E/🎭️modes/✏️edit/🪟️windows/🧬️family/{✏️edit,🏷️vocabulary}`, `E/🧩️entities/{🧬️families,🪑️components}`, `A/📚️examples/🧰️checks`, `IFC↑/🪑️components`, `IFC↓/🪑️components`, `A/🚪️io/🔀️hubs/{📤️export,📥️import}`, `I/{🧬️families,🧬️families/🩺️findings,🧮️quantities,🪑️components}`, `S/🧬️mutations/{🔌️component-rules,🪆️set-family/🔺️diff}` (`create-component` refuses `Detail`) |
| `ScheduleCategory` | `Foundation, Keynote` | `E/🎭️modes/✏️edit/🪟️windows/{📄️sheet,🧮️schedule,🧮️schedule/✏️edit,🧮️schedule/🏷️vocabulary}`, `E/🧩️entities/📋️schedules`, `I/📋️schedules/🗂️rows`, `S/📸️snapshot/{📋️schedule-kit,🔩️schedule-kit-values}` |
| `ElementClass` | `Foundation` | `E/🧩️entities/🤝️coordination`, `A/🚪️io/🔀️hubs/{📤️export,📥️import}`, `S/📸️snapshot/{⚙️coordination-values,🤝️coordination}` |
| `TemplateTarget` | `Foundation, FoundationType` | `E/🧩️entities/🏷️psets`, `IFC↑/📚️ifc4`, `IFC↓/🧬️data`, `I/🏷️effective-properties` |
| `SolidFamily` | `Foundation, Terrain, Pad` | `I/🧊️element-solids/*`, `I/🕸️model-graph/{🧭️plan,🧮️compute,🎯️dirty}`, `I/🖼️view-linework/🔎️filters`, `A/🖌️render/🧊️world`, `A/🚪️io/📤️export/🧊️gltf/{🌳️scene,🎨️materials}`, `A/🚪️io/📝️text/💡️inferences/🧊️element-solids` |
| `PlanKind` | `FoundationCut, FoundationOutline, TerrainContour, PadOutline, DetailLine, DetailRegion, DetailHatch, CalloutBoundary, RevisionCloud, SpotMark` | `I/🗺️plan-linework` (and `📏️notation`, `📍️annotations`), `I/🖼️view-linework/{🔎️filters,🔖️markers,🏛️vertical}`, `A/🚪️io/📤️export/🎨️svg/{🎚️style,📏️projection,🖍️drawing}`, `…/📤️export/📄️sheets/📖️pdf`, `A/🚪️io/📝️text/💡️inferences/🖼️view-linework`, `A/🖌️render/🗺️plan`, `E/🧵️gestures/🔤️text`, `E/🎭️modes/✏️edit/🪟️windows/📐️section/🎯️pick` |
| `Placement` (`🧵️elements`) | `Foundation{support}`, `BuildingPad{boundary}`, `ScopeBox{origin, rotation}` | `S/🧬️mutations/{🧵️elements,📍️placement,🧙️modify/🗺️map}`; also extend `placement, storey_of, restorey, phase_of, rephase, rename, groupable`, `class_of`, `category_of_element` for foundations and pads |

Struct literals that fail to compile until the new fields are added: `Project` (`📸️snapshot/🦀️.rs`, patches), `View` (`create-view`, `📚️examples/🧰️checks`, `I/🖼️view-linework`, `📸️snapshot/🖼️views`, documentation patches), `Viewport` (`E/🧩️entities/📄️sheets`, `E/🧵️gestures/🖼️viewports`, patches), `Stair` (`➕️create-rows`, `🧵️gestures/📍️point`, `IFC↓/🪜️circulation`, `🧙️modify/🗺️map`, `🧵️elements`, patches), `Site` (`IFC↑/🪧️annotations`, `🔋️energy/🏗️build`, `IFC↓/🏛️spatial`, `🔀️hubs/📥️import`, patches), `Material` (`🔋️energy/🧱️library`, `IFC↓/🧬️data`, patches), `Dimension` (patches).

## 3. Items

Binary tags start at 26000, in table order.

### 3.1 Pin and unpin (item 2) — `02-pins.json`

| Entity | Field | Type |
| --- | --- | --- |
| `Pin` in `pins`, keyed by element id | `reason` | `String` ("" = none) |

| Mutation | Payload | Inverse | Refusals |
| --- | --- | --- | --- |
| 📌️ `pin-elements` | `ids: Vec<String>, reason: String` | `unpin-elements` of the newly pinned; `pin-elements` per former reason for the others | missing id; empty ids; `NoOp` |
| 🔓️ `unpin-elements` | `ids` | `pin-elements` grouped by former reason | none pinned = `NoOp` |

`pin_fault(base, &ModelDiff) -> Option<id>` (module of crate `diff`; a separate crate would be a cycle, because `cascade` lives in `diff`; `cascade`'s private `pinned` helper is about top constraints and is renamed `top_constrained`): true when the diff deletes a pinned element, or patches one of these fields of it: `storey, axis, position, rotation, tilt, path, boundary, holes, footprint, start, end, direction, offset, base_offset, top, top_offset, end_top_offset, slope, support, flip_hand, flip_facing, mirrored, host`. Name, type, phase, properties, joins and materials stay editable. It is called as the last step of `📍️placement::placed` (move, rotate, mirror, align), `🌊️cascade::outcome` (all deletes) and the diffs of `set-wall-axis, flip-wall, trim-extend-wall, split-wall, split-beam, split-slab, set-wall-top, set-wall-base-offset, set-wall-base-slab, set-slab-boundary, set-slab, set-ceiling-boundary, set-ceiling, set-roof-footprint, set-roof-shape, set-beam-axis, set-beam, set-column, set-column-tilt, set-grid-line, move-opening, set-opening, set-component, set-mep-element, set-stair, set-railing, set-ramp, set-space, set-element-storey, set-curtain-wall, set-foundation, set-building-pad, set-scope-box, 🧙️modify`. Refusal: `Invariant`, path `[id]`, fault `bim.pin.pinned` ("… is pinned; unpin it first." / "… ist fixiert; zuerst lösen."). A cascade that would take a pinned dependant is refused too, so pins never dangle. IFC: none. Frozen underlay `locked` is separate.

### 3.2 Hatches and material colour (item 4) — `04-hatches.json`

`Material.cut_hatch / surface_hatch` = id from crate `semio-s-artifact-bim-model-hatch` (`hatch::find`, else `TargetMissing`). Colour already exists (`Material.color`, editor field only). `graphics::hatch_of(material)`: authored cut id, else by category Concrete→`concrete`, Masonry→`brick`, Wood→`timber`, Metal→`steel`, Insulation→`insulation-batt`, others none; surface = authored only. Wire the hatch crate as in `built-1223-hatch.md`. IFC: `IfcMaterialDefinitionRepresentation` with `IfcStyledItem`/`IfcFillAreaStyle` named by pattern id (export and import by name).

### 3.3 Dimensions and spots (item 5) — `05-dimensions-spots.json`

`DimensionKind` = `Linear | Angular | Radial | Diameter` (`drawing-values`).

| Kind | `anchors` | `angle` (rad) | `offset` (m) | `lock` | Printed |
| --- | --- | --- | --- | --- | --- |
| Linear | ≥2 (unchanged) | measuring direction | signed line distance | m | `3.20` |
| Angular | exactly 2 linear references (`WallFace`, `WallAxis`, straight; `Grid`) not parallel | picks the sector: the one of four whose bisector is nearest | arc radius > 0 | rad | `90.00°` (style precision) |
| Radial | exactly 1 curve: `WallFace/WallAxis` of an arc wall, `ColumnCentre` of a `Circle` profile | leader direction from the centre | text beyond the curve ≥ 0 | m | `R 2.50` |
| Diameter | as Radial | as Radial | as Radial | m | `Ø 5.00` |

Arc from bulge `b`, chord `c`: `R = c(1+b²)/(4|b|)`; positive bulge = CCW, centre left of the chord.

| Entity `Spot` (`spots`) | Type |
| --- | --- |
| `on` | `AnnotationHost` |
| `kind` | `SpotKind = Elevation \| Coordinate \| Slope` |
| `position` | `Point2`, drawing coordinates of the host |
| `element` | `Option<String>`: floor/roof/stair/ramp/terrain/pad whose top surface is read; absent = storey elevation (elevation) or none (coordinate) |
| `offset` | `Point2`, label from position, m |
| `slope_format` | `SlopeFormat = Percent \| Ratio \| Degrees` (used by Slope) |
| `style`, `name` | `String` |

Mutations: `🎯️create-spot`, `🏹️set-spot` (all fields but `on`, `kind`), `💨️delete-spot`. Invariants: host and style exist; finite; `Slope` needs an element that is a slab, roof, ramp, terrain or pad. Deleting the host or element deletes the spot (cascade). `delete-annotation-style` also refuses while a spot uses the style.
Inference: `annotation-layout` gains the three kinds (text, arc, leader); `spots` gives value, text (rise/run: `10.00 %`, `1 : 10.00`, `5.71°`), downhill arrow; coordinate uses `georeference`, else site coordinates. IFC: `IfcAnnotation` with `ObjectType` `AngularDimension|RadialDimension|DiameterDimension|SpotElevation|SpotCoordinate|SpotSlope` and pset `Semio_Annotation` (kind, anchors, values), as `IFC↑/🪧️annotations` does.

### 3.4 Detailing and drafting view (item 6) — `06-details-drafting.json`

Drafting view = `View` with `kind: Drafting`: has a building, name, scale, detail, template; no storey, plane, camera, cut height, `detail_of` or phase; the required `depth` is ignored. Drawing coordinates = full-size metres.

| Entity `DetailItem` (`details`) | Type |
| --- | --- |
| `on` | `AnnotationHost` (any drawn view, or storey) |
| `shape` | `DetailShape` (below) |
| `line_style` | `Option<String>` |
| `order` | `i32`, draw order, ties by id |

| `DetailShape` | Fields | Linework |
| --- | --- | --- |
| `Line` | `path: Vec<Vertex>` (≥2, bulges), `closed: bool` | polyline |
| `Region` | `boundary: Vec<Vertex>` (≥3 CCW), `holes: Vec<Vec<Vertex>>`, `pattern: Option<String>` (hatch id), `colour: Option<Rgb>` (opaque fill = masking) | fill, hatch, outline; net area |
| `Insulation` | `start, end: Point2`, `width: f64 > 0` | zigzag: `n = max(1, round(L/(width/2)))`, vertices `i·L/n` alternately ∓width/2 |
| `Break` | `start, end: Point2`, `size: f64 > 0` | along unit `d`, normal `p`, midpoint `m`: start, `m−d·s/4`, `m−d·s/8+p·s/2`, `m+d·s/8−p·s/2`, `m+d·s/4`, end |
| `Component` | `family: String` (category `Detail`), `position: Point2`, `rotation: f64`, `mirrored: bool`, `parameters: Vec<DetailParameter{name, value: String expression}>` | top projection of the evaluated solids |
| `Callout` | `min, max: Point2`, `view: String` | reference callout (§3.5) |

Mutations: `✏️create-detail`, `🖍️set-detail` (`shape` replaced whole, `line_style` assigned, `order`), `🧽️delete-detail`. Refusals: host/style/family/view missing, degenerate geometry. Cascade with host view or storey and with a callout's target view. A family is not cascaded: `delete-family` refuses (`TargetReferenced`, as it already does for placed components; extend `family_rules::component_user`). Hidden by category `Details`. Inference: `detailing::linework(view) -> PlanLinework` merged by `view-linework`. IFC: `IfcAnnotation` `ObjectType="Detail"` with `IfcGeometricCurveSet`/`IfcAnnotationFillArea`, round-trip pset `Semio_Detail`. DXF/PDF/SVG follow the linework.

### 3.5 Callouts (item 7) — `07-callouts.json`

| Type | Fields |
| --- | --- |
| `CalloutMark` (on a view with `detail_of`) | `head: Point2` (bubble offset from the crop's max corner, m), `corner_radius: f64 ≥ 0` |
| `Viewport.detail_number` | `Option<String>`, non-blank, unique per sheet |
| `DetailShape::Callout` | reference to any drawn view (typically Drafting) |

No new mutation (`set-view`, `set-viewport`, `create-detail`). `callout` without `detail_of` is `Invariant`. Inference (`detailing::markers(view)`): for every child view and reference callout: boundary, head, `number` = `detail_number`, else 1-based ordinal of the viewport among the sheet's viewports whose view has a callout (by id), else `–`; `sheet` = sheet number else `–` (first viewport by sheet number). IFC: annotation `ObjectType="Callout"`.

### 3.6 View templates, filters, overrides (item 8) — `08-view-templates.json`

| Type | Fields |
| --- | --- |
| `GraphicOverride` (value, ≥1 field set) | `hidden, halftone: Option<bool>`; `line_weight: Option<u8>` 1..9; `line_style: Option<String>`; `colour: Option<Rgb>`; `pattern: Option<String>` |
| `CategoryOverride` (`category_overrides`, key `owner.category`) | `owner` (view or view template), `category: ViewCategory`, `graphic` |
| `FilterOverride` (`filter_overrides`, key `owner.filter`) | `owner`, `filter: String`, `graphic`, `order: Option<f64>` (finite; absent sorts as 0) |
| `ViewTemplate` (`view_templates`) | `name` (unique); `scale: Option<u32>`, `detail: Option<DetailLevel>`, `phase: Option<Phase>`, `top, cut_height, bottom: Option<f64>`. Absent = the view controls it |
| `ViewFilter` (`view_filters`) | `name`, `categories: Vec<ElementClass>` (≥1), `rules: Vec<ScheduleFilter>` (all must hold) |
| `ElementOverride` (`element_overrides`, key `view.element`) | `view`, `element`, `graphic` |

| Mutation | Payload | Inverse |
| --- | --- | --- |
| `🧩️create-view-template` / `🎨️set-view-template` / `🗑️delete-view-template` | standard | delete also removes its override rows; inverse restores the record, the rows and the `template` of views it cleared |
| `🔎️create-view-filter` / `🔬️set-view-filter` / `🧹️delete-view-filter` | standard | delete removes its `filter_overrides` rows; inverse restores them |
| `👁️set-element-override` | `view, element, …fields` | same key, former values of exactly the changed fields |
| `🙈️set-view-category-override` | `view, category, …fields` | same |
| `🫥️set-view-filter-override` | `view, filter, …fields, order` | same |
| `🥽️set-template-category-override` | `template, category, …fields` | same |
| `🩻️set-template-filter-override` | `template, filter, …fields, order` | same |

`…fields` = the six of `GraphicOverride`, each assigned on its own as §0 says: `Option<Assigned<Option<T>>>`, absent = untouched, `null` = clear. `order` follows the same rule.

Per-field writes (no list and no row is ever written whole):

| Rule | Behaviour |
| --- | --- |
| Row life | The first set field creates the row; clearing the last graphic field removes it (`order` alone keeps no row). The inverse of that removal restores the fields and `order` |
| `NoOp` | No field changes, or the row is absent and no graphic field is set |
| Refusals | Owner of the wrong kind or unknown, unknown filter, element or line style ⇒ `TargetMissing`; `line_weight` outside 1..9 or a non-finite `order` ⇒ `Invariant` |
| Concurrency | Different fields of one row both survive, in either order; the same field: the later event wins; a set after a removal recreates the row with the fields it names; a set after the owner or filter was deleted is refused |
| Diff | Per field: `Created`, `Patched` (changed fields only, `null` = cleared), `Removed` |
| Filter order | Rows apply by `(order, filter id)` ascending, later wins. `order` is a sort key, not a position: it need not be unique and nothing renumbers, so equal values give the same result on every replica |
| Editor | Append = largest order + 1 (first row 1); move or insert = midpoint of the two neighbours, one mutation. Only when no number lies strictly between them does the editor rewrite the orders of the following rows, one mutation per row |
| Hidden categories | The category toggle sets or clears `hidden` of the category row; `View.hidden`, `ViewTemplate.hidden` and `set-view.hidden` do not exist |

Inference (`graphics`): `effective_view(view)` replaces each template-controlled scalar setting. `effective_graphic(view, element)` merges field by field, a later set value wins (booleans too, so `hidden: false` shows again what an earlier layer hid), in order: object style → view category row → template category row → view filter rows → template filter rows (each group by `(order, filter id)`) → element override. The snapshot crate owns the category lookup (`category_hidden(view id, category)`), used by `view_admits` in place of `View::hides`. `view-linework` consumes it. IFC: none (documentation only).

### 3.7 Line weights and styles (item 9) — `09-line-styles.json`

| Type | Fields |
| --- | --- |
| `LineStyle` (`line_styles`) | `name` (unique), `weight: u8` 1..9, `pattern: Vec<f64>` paper mm (+dash, −gap, 0 dot, empty solid), `colour: Option<Rgb>` |
| `ObjectStyle` (`object_styles`, key = `ViewCategory` name) | `projection_weight, cut_weight: u8`, `line_style: Option<String>`, `colour: Option<Rgb>` |
| `Project.pen_widths` | 0 or 9 ascending mm; default `[0.13,0.18,0.25,0.35,0.5,0.7,1.0,1.4,2.0]` |

Mutations: `〰️create-line-style`, `✒️set-line-style`, `🚫️delete-line-style` (`TargetReferenced` while an object style, category, filter or element override or detail names it), `🖋️set-object-style {category, style: Option}` (null = built-in default; inverse = former). `ViewCategory` is every category of §2, so ceilings, ramps, components and MEP are styled like any other. Built-in defaults (pen numbers, `projection / cut`); they weigh `Projection` and `Cut` primitives only, `Hidden` and `Annotation` keep their pens:

| Category | Default | mm (default table) |
| --- | --- | --- |
| `Ceilings`, `Components`, `Mep` | 2 / 4 | 0.18 / 0.35 |
| every other category, `Ramps` included | 3 / 5 | 0.25 / 0.5 (today's SVG widths) |

Inference: `graphics` yields pen mm, colour and dash in model metres (`mm·scale/1000`); SVG, PDF, DXF (lineweight, linetype), canvas use it. IFC: `IfcPresentationLayerWithStyle` with `IfcCurveStyle` (export only).

### 3.8 Keynotes (item 10) — `10-keynotes.json`

`Keynote` (`keynotes`): `code` (unique, non-blank), `text`, `parent: Option<String>` (no cycle). `keynote_assignments: map<target id, ElementMembership{target: keynote id}>`; target = anything `holds_data` or a material.
Mutations: `🔑️create-keynote`, `🗝️set-keynote`, `⛔️delete-keynote` (refused with children; removes assignments, inverse restores), `🏷️set-element-keynote {id, keynote: Option}`. Assignments also leave with their target: element cascade, `cascade::data_diff` (every `delete-*-type`) and `delete-material`; `cascade-restore` brings them back. Resolution: element → its type → first structural layer's material. Used by `TagCategory::Keynote` (prints code; `empty-tag` finding when none) and `ScheduleCategory::Keynote` (rows: code, text, count of tagged-or-assigned elements; fields `Number`, `Name`, `Count`). IFC: `IfcClassificationReference` under an `IfcClassification` named `Keynotes`.

### 3.9 Stair winders (item 14) — `14-winders.json`

`Stair.winders: u32`, 0..=8, 0 = landing. Non-zero only for `LTurn` (fan 90°) and `UTurn` (fan 180°, needs `gap` < width), else `Invariant`. Winder treads count inside `risers − 1`; `stair-runs` reports `winder_treads`, `winder_angle = fan/winders`, going at the walking line (width/2) and finding when below `min_tread`. `winders` crate builds the fan about the inner corner for solids and plan. IFC: `QUARTER_WINDING_STAIR`, `HALF_WINDING_STAIR` (`IfcStair.PredefinedType`), count in pset `Semio_Stair`.

### 3.10 Foundations (item 15) — `15-foundations.json`

| Type | Fields |
| --- | --- |
| `FoundationType` (`foundation_types`) | `name`, `width, depth, length` (m > 0; `length` used by point supports), `material` |
| `FoundationSupport` | `Wall{wall, offset: f64 (lateral, m)}` \| `Line{axis: Axis}` \| `Point{position: Point2, rotation}` \| `Column{column}` |
| `Foundation` (`foundations`) | `storey`, `foundation_type`, `support`, `top_offset: f64`, `phase`, `name` |

Mutations: `🧱️create-foundation-type` / `⚒️set-foundation-type` / `🪨️delete-foundation-type` (referenced = refused); `⚓️create-foundation` / `🔩️set-foundation` / `🪓️delete-foundation`. Wall/column supports must be on the same storey; deleting host deletes the foundation (cascade). `set-element-storey` moves them with their host (as mounted components move with a wall); `split-wall` copies a wall foundation to the new half (id `{id}-{new}`, as wall sweeps) together with element overrides and the keynote assignment.
Inference: kind Wall→Strip (wall footing), Line→Strip (footing beam), Point/Column→Pad. Top = wall or column base (resp. storey elevation) + `top_offset`; prism of `width × depth` downward along the line, or `length × width × depth`. Quantities: length, area, volume, mass; `ScheduleCategory::Foundation`. IFC: `IfcFooting` (`STRIP_FOOTING`, `FOOTING_BEAM`, `PAD_FOOTING`) + `IfcFootingType` (IFC4 only; IFC2x3 has none, the type name goes into `ObjectType` and `Semio_Foundation`), extruded solid, pset `Semio_Foundation` (support); import without pset → `Line`/`Point` from the placement.

### 3.11 Terrain and building pad (item 16) — `16-terrain.json`

| Type | Fields |
| --- | --- |
| `Terrain` (`terrains`) | `site`, `name`, `points: Vec<Point3>` (3..=20000, x/y site m, z m above datum, unique x/y), `boundary: Vec<Point2>` (empty = convex hull), `material`, `contour_interval: f64 > 0` |
| `BuildingPad` (`building_pads`) | `terrain`, `name`, `boundary: Vec<Vertex>`, `elevation` (top, m), `thickness > 0`, `batter: f64 ≥ 0` (run per rise; 0 vertical), `material` |

Mutations: `⛰️create-terrain` / `🏔️set-terrain` (`points` replaced whole) / `🌋️delete-terrain` (cascades pads); `🟫️create-building-pad` / `🛠️set-building-pad` / `🚜️delete-building-pad`. Deleting a site cascades.
Surveys are large and shared, so single points have their own leaf: `📍️edit-terrain-points {id, upsert: Vec<Point3>, remove: Vec<Point2>}` (keyed by x/y; inverse upserts the former points and removes the new ones; concurrent edits of different points both survive). `set-terrain.points` stays for re-import.
Inference (`terrain`): Delaunay TIN (ties by point order), clip, contour polylines at multiples of the interval, plan and surface area, per pad cut and fill volumes (`∫max(±(z_terrain − elevation), 0)` over the pad plus batter wedges); progressive (chunked, cancellable). Oracle: scipy when installed, else planar fixtures. IFC4: `IfcGeographicElement(.TERRAIN.)` with `IfcTriangulatedFaceSet`; pad `IfcSlab(.USERDEFINED., ObjectType="BuildingPad")`; IFC2x3: `IfcShellBasedSurfaceModel` on the `IfcSite` representation (no `IfcTriangulatedFaceSet` in 2x3) and `IfcSlab(.USERDEFINED.)`; import of both.

### 3.12 Section box, scope boxes, view range (item 19) — `19-scope-view-range.json`

| Type | Fields |
| --- | --- |
| `ScopeBox` (`scope_boxes`) | `building`, `name` (unique per building), `origin: Point2` (the box's local minimum corner, not its centre), `rotation`, `width, depth > 0`, `bottom < top` (building elevations, m) |
| `View.scope_box` | `Option<String>`; overrides `crop` (plan: axis-aligned bounds; section/elevation: its u/z projection; camera: section box) |
| `View.section_box` | `Option<SectionBox>` (existing value type), orthographic/perspective only; ephemeral `window config` box stays local |
| `View.top, bottom` | plan kinds only, m above storey elevation: `bottom ≤ cut_height ≤ top`, `depth ≥ cut_height − bottom` (`cut_height`, `depth` are the existing `View` fields); defaults `top = cut_height`, `bottom = 0` |

Mutations: `📦️create-scope-box` / `🗳️set-scope-box` / `🧰️delete-scope-box` (clears referencing views; inverse restores). Drawing: cut at `cut_height`; between cut and top = overhead (dashed); cut..bottom projected; below bottom to `cut_height − depth` beyond style. IFC: none.

### 3.13 Revision clouds (item 20) — `20-revision-clouds.json`

`CloudHost = View{view} | Sheet{sheet}`. `RevisionCloud` (`revision_clouds`): `on: CloudHost`, `revision: String` (`SheetRevision` id), `boundary: Vec<Point2>` (≥3; view coordinates m, or sheet paper mm), `arc: f64` paper mm 2..=50, `name`.
Mutations: `☁️create-revision-cloud` / `🌩️set-revision-cloud` / `🌤️delete-revision-cloud`. Sheet host requires the revision of that sheet. Cascade with host and revision. Inference (`detailing`): each edge split into `ceil(paper_len/arc)` semicircle-like arcs (bulge 0.5, outward); revision mark printed in a triangle at the first vertex; `diagnostics` warns when a view cloud's view is not on the revision's sheet. IFC: none. PDF/SVG/DXF follow.

### 3.14 Roof shapes (item 18) — `18-roof-shapes.json`

| Variant | Fields | Constraint / geometry |
| --- | --- | --- |
| `Barrel` | `rise > 0`, `ridge_direction` | circular segment over half-span `h`: `R = (h² + rise²)/(2·rise)`, `rise ≤ h` |
| `Butterfly` | `pitch` (0, π/2), `ridge_direction` | valley at mid-span, eaves at `h·tan p` |
| `Gambrel` | `lower_pitch > upper_pitch`, `break_run ∈ (0, h)`, `ridge_direction` | ridge `break_run·tan lo + (h − break_run)·tan up` |
| `PerEdge` | `edges: Vec<RoofEdge{slope: Option<f64>}>`, one per footprint edge; none = gable edge; ≥1 sloped | lower envelope of the edge planes (straight skeleton); arcs tessellated, one slope per authored edge |

`set-roof-shape`/`set-roof-footprint` (footprint change keeps `edges` length or is refused). Rotation and mirror turn `ridge_direction`; a mirror that reverses the footprint winding permutes `edges` with it, so each slope stays on its edge. IFC: `BARREL_ROOF, BUTTERFLY_ROOF, GAMBREL_ROOF, FREEFORM`, parameters in pset `Semio_Roof`.

### 3.15 Project units and information (item 24) — `24-units-project.json`

| `ProjectUnits` | Type, default |
| --- | --- |
| `length` | `LengthUnit = Metre* \| Centimetre \| Millimetre \| FootInch` |
| `area` | `AreaUnit = SquareMetre* \| SquareFoot` |
| `volume` | `VolumeUnit = CubicMetre* \| Litre \| CubicFoot` |
| `angle` | `AngleUnit = Degree* \| Radian` |
| `slope` | `SlopeFormat = Percent* \| Ratio \| Degrees` |
| `length_precision, area_precision, volume_precision, angle_precision` | `u32`, 2, each ≤ 6 (FootInch: denominator `2^precision`) |

`units::format(value, quantity, &ProjectUnits, language)` (decimal comma for `de`) drives panels, schedules, live readouts, spots; typed input parses the same units. `AnnotationStyle.unit/precision` still rule dimensions. IFC export keeps SI (`IfcUnitAssignment` unchanged); psets `Semio_ProjectUnits`, `Semio_ProjectInfo` on `IfcProject` for round trip; `number`→pset `Semio_ProjectInfo` only (`Name`/`LongName` already carry names in common exchanges), `status`→`Phase`, `address`→`IfcBuilding.BuildingAddress` (`IfcPostalAddress`), `client`→`IfcActor` role `CLIENT`. Invariant: `issue_date` format, precisions, pen table.

### 3.16 Georeferencing and true north (item 25) — `25-georeference.json`

`Georeference`: `crs` (e.g. `EPSG:2056`, non-blank), `description, geodetic_datum, vertical_datum, map_projection, map_zone: String`, `eastings, northings, height: f64` (map units), `rotation` (rad CCW, map east to site +x), `scale > 0` (map units per m, 1). `Site.true_north` stays (rad CCW from +y).
Inference: `E = eastings + scale(x cos r − y sin r)`, `N = northings + scale(x sin r + y cos r)`, `H = height + z·scale`; `x, y` = site coordinates (building origin and rotation applied). North arrow from `true_north`.
IFC both ways: IFC4 `IfcProjectedCRS` + `IfcMapConversion` (source = model context; `XAxisAbscissa = cos r`, `XAxisOrdinate = sin r`); IFC2x3 psets `ePSet_ProjectedCRS`, `ePSet_MapConversion` on `IfcSite`; `TrueNorth = (−sin tn, cos tn)` (writer already does; import `atan2(−x, y)`).

## 4. Mirrors (each file changes once)

| File | Entries |
| --- | --- |
| `S/{🦀️.rs,🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql}` | all new enums, values, records; new fields of §2; `$defs` / message / type per name; `<T>Row` GraphQL types with `id` |
| `S/📸️snapshot/{same five}` | 18 maps below; TS `parse<T>` guards; JSON `additionalProperties: {$ref}` with `x-semio-state: artifact`; GraphQL `[<T>Row!]!` |
| `S/🔺️diff/{same five}` + `🩹️patches` | `collections!` rows and `<T>Patch`; new patch fields for `Project, Site, Material, View, Viewport, Stair` |
| `A/🚪️io/{💾️binary,📝️text}/{📸️snapshot,🔺️diff,🧬️mutations}` protocols and grammars, `✏️s/🔌️plugins/🏙️bim/🏭️bridge/🦀️.rs`, `A/🧪️tests/🏙️mutate-model-1-any` `KINDS` | entries for every new collection, patch and variant |
| `S/🧬️mutations/{🦀️.rs,🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql,🔙️cascade-restore}` | 46 new variants and `leaves`; new payload fields of §2 |
| `A/🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🟦️.ts,🦀️.rs,📏️cells,🗄️schema}` | a `bim_<snake_singular>` table per map (float triple `x, x_bits, x_class` convention), child tables for every `Vec` (`…_vertex`, `…_point`, `…_override`, `…_rule`, `…_parameter`, `…_pen_width`), data enums as `kind` + nullable columns with CHECK; new columns and CHECK lists for changed types and enums |
| `📸️snapshot/🧱️entities` header | says generated by `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️08/BIM-PLUGIN/r3-f1-gen-model.ts`; hand-write the mirrors, do not rerun it |

Snapshot fields and proto numbers: `pins` 26000, `line_styles` 26001, `object_styles` 26002, `view_templates` 26003, `view_filters` 26004, `element_overrides` 26005, `details` 26006, `spots` 26007, `scope_boxes` 26008, `revision_clouds` 26009, `keynotes` 26010, `keynote_assignments` 26011, `foundation_types` 26012, `foundations` 26013, `terrains` 26014, `building_pads` 26015, `category_overrides` 26016, `filter_overrides` 26017. New fields inside existing messages take the next free numbers (`Project` 6..12). Views: `View` drops `hidden = 10` and adds `template, top, bottom, section_box, scope_box, callout` = 15..20; `ViewPatch` drops `hidden = 10` and adds them as 14..19; `SetView` drops `hidden = 9` and adds them as 13..18 (greenfield: no `reserved`); `ViewCategoryList` goes with its last user. `ViewCategory` values: `FOUNDATIONS` 13, `TERRAIN` 14, `DETAILS` 15, `CEILINGS` 16, `RAMPS` 17, `COMPONENTS` 18, `MEP` 19. New messages: `GraphicOverride {hidden 1, halftone 2, line_weight 3, line_style 4, colour 5, pattern 6}` (all `optional`), `CategoryOverride {owner 1, category 2, graphic 3}`, `FilterOverride {owner 1, filter 2, graphic 3, optional double order 4}`, `ElementOverride {view 1, element 2, graphic 3}`; patches `CategoryOverridePatch`, `ElementOverridePatch` {the six, 1..6} and `FilterOverridePatch` {the six, `order` 7}; payloads `Set{View,Template}CategoryOverride` and `SetElementOverride` {owner 1, category or element 2, the six 3..8}, `Set{View,Template}FilterOverride` {owner 1, filter 2, the six 3..8, `order` 9}, each field encoded as `set-view.cut_height` is (assigned: absent, null or value).

Mutation count: pins 2, spot 3, detail 3, template 3, filter 3, element override 1, view category override 1, view filter override 1, template category override 1, template filter override 1, line style 3, object style 1, scope box 3, cloud 3, keynote 4, foundation type 3, foundation 3, terrain 4, pad 3 = 46 (`mut-any-194`…`239`, in the order of §3 as listed: pins, spot, detail, template, filter, element, category and filter-row overrides, line and object style, scope, cloud, keynote, foundation, terrain, pad).

## 5. Cascade and order of work

| Deleting | Also removes (inverse restores all) |
| --- | --- |
| storey | its foundations, storey-hosted details and spots |
| building | its scope boxes (and views, as today) |
| material | keynote assignment; refused while a foundation type, terrain or pad names it (extend `delete-material::user`) |
| any type | keynote assignment (`cascade::data_diff`) |
| view | element, category and filter overrides, details, spots, view clouds, callouts targeting it |
| view template | its category and filter overrides; clears `View.template` |
| view filter | its filter overrides |
| sheet / revision | its clouds |
| element | pins (only unpinned can go), element overrides, keynote assignment, spots on it, foundations on a host wall/column |
| site / terrain | terrains, pads |

Order of work: see Review.

## Review

### Changed in the text above

1. `pin_fault` as crate `pins` depended on `diff` while `diff`'s `cascade` had to call it: a dependency cycle. Now a module of `diff`.
2. `View` has `cut_height` and `depth`, not `cut` (the fixtures already say `cut_height` in payloads). Scope box `origin` defined as the minimum corner (what fixture 19 computes). Drafting views ignore `depth`.
3. Missing references on delete: materials named by foundation types, terrains, pads; annotation styles named by spots; scope boxes of a deleted building; keynote assignments of deleted types and materials; foundations under `split-wall` and `set-element-storey`; `PerEdge` slopes under mirror. Detail `Component` no longer cascades with its family (existing rule is refuse).
4. `exists` no longer takes annotations.
5. Terrain: added `edit-terrain-points`. No other merge is worth it: a generic record create/set/delete would be CRUD, and the create/set/delete triples follow the existing leaves. `pin`/`unpin` stay a pair like `set-`/`remove-component-override`.
6. IFC: no `IfcFootingType` and no `IfcTriangulatedFaceSet` in IFC2x3; project number only in the pset.
7. New inference folders no longer repeat a sibling's emoji.
8. Mirrors: added binary/text protocols and grammars, bridge, `cascade-restore`, mutation kind mirror.

### Amendment (approved, two changes)

9. Overrides are rows in two keyed maps with four per-row mutations; nothing writes a list whole. `set-view.hidden` replaced the whole `hidden` list (checked in `🧬️mutations/🔭️set-view`: `hidden: Option<Vec<ViewCategory>>`, patched as one value), so `View.hidden` and `ViewTemplate.hidden` are folded into the category row instead of getting a second per-row flag.
10. `ViewCategory` gained `Ceilings, Ramps, Components, Mep` with default pens.
11. Override mutations assign each `GraphicOverride` field on its own; a template takes precedence field by field; booleans are later-wins, no longer OR.

Checked once more, these parts only: 18 maps and proto 26000–26017 without gaps; 42 + 4 = 46 mutations (`mut-any-194`…`239`), 17 + 46 = 63 crates; `View`, `ViewPatch`, `SetView` and `ViewCategory` numbers against the current `.proto` files; fixtures 08 (tie at equal order: `fb` wins, weight 5; after `fb` moves to 0.5: `fa` wins, weight 4; template colour beats view rows; view halftone survives the template row), `08-override-concurrency` (both orders give one final row; undoing one edit keeps the other) and 09 (pens 2/4 = 0.18/0.35, 3/5 = 0.25/0.5, MEP 2/7 = 0.18/1.0) regenerated with `python3 -I`; 06, 07 and 19 lost `"hidden": []`. Nothing was compiled.

### Size limits (measured 2026-12-23 with `readRustSourceClosureV1`; 262,144 B, 32 files, 4000 lines)

| Crate | Bytes | Files | Lines | Verdict |
| --- | --- | --- | --- | --- |
| snapshot | 159,507 | 16 | 2,308 | fits 18 maps and their SQLite rows (estimate +30 KB, +600 lines); measure after batch 2 |
| diff (cascade, roofs inside) | 87,310 | 11 | 1,525 | fits |
| mutation registry (`mut-any-190`, in `S/🧪️tests/🔬️unit`) | 78,957 | 6 | 995 | fits 46 variants |
| entity records | 40,673 | 1 | 663 | unused by the design (new record crates) |
| editor entities | 259,973 | 24 | 3,422 | **2,171 B free: split first** |
| inferences umbrella (`model-graph`) | 256,033 | 11 | 3,922 | **6,111 B and 78 lines free: split first** |
| coordination panel (includes commands, gestures) | 231,425 | 26 | 3,953 | **47 lines free: split first** |
| `plan-linework` (with `view-linework`) | 197,363 | 26 | 3,562 | about 400 lines and 6 files free; new linework stays in `detailing` |
| `move-storey` / editor / dispatch-context | ≤242,063 | ≤19 | ≤3,670 | watch |
| `gbxml` | 205,295 | 16 | 4,088 | already over the line limit as measured; not touched by this design, report it |

The frozen underlays patch adds `E/🧩️entities/🖇️underlays` to the full entities crate and takes `mut-any-193` and proto 25003–25019. New numbers 26000+ and `mut-any-194+` do not collide.

### Open risks (not changed)

- `ViewCategory` has no wall sweeps: they stay outside category overrides (view filters reach them through `ElementClass`).
- `Georeference.rotation` (grid north) and `Site.true_north` are independent; they differ by grid convergence, so no consistency rule.

### Implementation batches

Each batch compiles alone. `A`, `S`, `I`, `E` as above. Batches 3a–3c add enum variants together with every exhaustive match (table in §2), with arms that are complete for an empty model.

| Batch | Content | Existing files touched |
| --- | --- | --- |
| 0 | Land the frozen 1223e patches, then split the three full crates, behaviour unchanged: `🧮️field-tables` out of entities (45 KB), `📡️session` or `🧮️compute` out of the inferences umbrella (40–62 KB), a command or gesture group out of coordination | `E/🧩️entities/🦀️.rs` + packages, `I/📦️packages/🦀️rust`, `I/🕸️model-graph/*`, `E/📌️panels/🤝️coordination/📦️packages/🦀️rust` (+ `🪞️mirror`), workspace `Cargo.toml` / `registry-rows-1223.md` |
| 1 | New value and record crates, unused | `S/📸️snapshot/💠️values/🦀️.rs`, workspace members |
| 2 | Snapshot maps (with `set-view-category-override`, so hiding never disappears when `View.hidden` goes: its consumers are `📸️snapshot/{🧱️entities,🖼️views}`, `I/🖼️view-linework/{🔎️filters,🔖️markers}`, the section pick and plan markers, `E/🧩️entities/🖼️views`), new record fields, patches, diff rows, all mirrors and codecs, every struct literal of §2 | `S/{,📸️snapshot/,🔺️diff/}{🦀️.rs,🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql}`, `S/🔺️diff/🩹️patches/*`, `A/🚪️io/🪶️sqlite/📸️snapshot/*`, `A/🚪️io/{💾️binary,📝️text}/{📸️snapshot,🔺️diff}`, existing payloads `set-project-info, set-site, set-material, set-view, set-viewport, set-stair`, and the literal sites listed under §2 |
| 3a | `ViewKind::Drafting`, `ViewCategory` +7, `PlanKind` +10 | the `ViewKind`, `ViewCategory`, `PlanKind` rows of §2 |
| 3b | `RoofShape` +4 with `roof-forms`, `DimensionUnit`, `TagCategory`, `FamilyCategory`, `Placement` | those rows of §2 |
| 3c | `ScheduleCategory`, `ElementClass`, `TemplateTarget`, `SolidFamily` | those rows of §2 |
| 4 | Rules crates, pin guard, cascade, restore, reference checks | `S/🧬️mutations/{🌊️cascade,🔙️cascade-restore,📍️placement,🧵️elements,🔌️component-rules,🧙️modify}`, `delete-{storey,building,view,sheet,sheet-revision,site,material,annotation-style,family,*-type}`, `split-wall`, `set-element-storey`, the pinned-field diffs of §3.1 |
| 5a–5f | Mutation leaves with registry and mirrors: pins; view graphics (template, filter, element and row overrides, styles, scope box); annotation (spot, detail, cloud); keynotes; foundations; terrain | `S/🧬️mutations/{🦀️.rs,🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql}`, `A/🚪️io/{💾️binary,📝️text}/🧬️mutations`, registry `Cargo.toml`, bridge, `KINDS` mirror |
| 6 | Inference crates, one at a time: hatch use and graphics, units, georeference, winders, foundations, terrain, spots, detailing | `I/{🗺️plan-linework,🖼️view-linework,🪧️annotation-layout,📋️schedules,🧮️quantities,🧊️element-solids,🕸️model-graph,⚠️diagnostics}` |
| 7 | IFC export and import per item | `IFC↑/*`, `IFC↓/*`, `A/🚪️io/🔀️hubs/*`, `A/🚪️io/📤️export/{🎨️svg,📄️sheets,🧊️gltf}` |
| 8 | Editor per item (EN and DE texts) | `E/{🎭️modes,🎮️commands,📌️panels,🧵️gestures,🗣️terminology}`, new crates instead of `E/🧩️entities` where possible |

Fixture numbers checked with `python3 -I`: 05 (angle, radius), 09 (pens, pattern), 14 (risers, winder angle), 15 (volumes), 16 (cut 0.8, contours), 18 (ridge, radius, eave heights), 19 (crop bounds), 25 (map coordinates): all agree. No fixture for `edit-terrain-points` or the added delete references yet; write them with batch 4/5.

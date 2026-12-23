# Elevations and detail views: audit and design

Read from the code on 2026-12-22. Nothing was run; "works" below means the code path is complete.

`S` = the BIM `any` subset, `E` = `S/✏️editor`.

## 1. What exists

The audit claim is wrong for elevations and half right for detail views.

| Capability | State |
|---|---|
| `ViewKind::Elevation` with `plane`, `depth`, `crop`, `scale`, `detail`, `hidden`, `phase` | exists |
| Projection with hidden-line removal (dashed only at detail `Fine`), depth limit, level datums | exists (`🖼️view-linework/🏛️vertical`, `👁️hidden-lines`) |
| North, east, south, west | `createView` kind `elevations` makes all four from the building extents |
| Interior elevation | no command. A **section** with its plane inside the room and a short depth does it; an elevation does not cut the side walls |
| Window | the section window shows sections and elevations; its `view` measure lists them |
| Sheet | `createEntity` kind `sheet`, then the `viewport` tool of the sheet window; a viewport has its own scale and crop |
| Print | sheet window toggles: this sheet as SVG, all sheets as one PDF (`exportSheets`); both clip each viewport to its window |
| Plan detail | a plan view with `crop` and a larger `scale`; plan window and sheet draw it |
| Section detail | a section view with `crop` and a larger `scale` |

## 2. How a user does it today

1. Command palette, "Create view", kind "elevations". Nothing puts it on a toolbar or in the outliner. (Palette reachability is read from the manifest, not tried.)
2. Open a section window. The default layout is plan, 3D, section, schedule. Pick the view in the `view` measure. Creating from a section window binds the first new view to it.
3. Create a sheet (palette, "Create entity", kind sheet). Open a sheet window (not in the default layout), arm "viewport" (shift+v), click. It places the selected view, else the next one not on the sheet.
4. Sheet window toolbar: export SVG or PDF. "Printing" is printing that file.

## 3. Gaps

1. Clicking a view in the outliner only selects it. Nothing opens it.
2. No section, elevation or detail marker in any plan, on screen or in print.
3. `createView` offers "elevation" (south only) but no east, north, west or interior choice. The planes are fixed at creation and do not follow the building.
4. No annotations on vertical views: dimension, tag, note and leader belong to a storey.
5. Annotation sizes are metres of model (`text_height` 0.25 by default): right at 1:100, five times too large at 1:20.
6. A cropped plan view does not cut its linework: `crop_plan` keeps every primitive that touches the rectangle. Export clips to the viewport window; the sheet window masks only a viewport crop, so overhanging lines show there.
7. A detail is an unrelated copy of a view: nothing marks its frame on the parent, and it does not follow the parent's plane.
8. A plan view is offered as a detail only through `createEntity` kind view (whole storey); the crop is typed as `x, y → x, y`.

## 4. Design

Elevations stay as they are: projections through the section pipeline. No new kind.

### 4.1 Data model (authored)

1. `View.detail_of: Option<String>`. Set, the view is a detail: it takes `kind`, `storey`, `plane` and `cut_height` from that view at inference time and owns `name`, `depth`, `crop` (required), `scale`, `detail`, `hidden`, `phase`. No new `ViewKind`, no copied geometry. The parent must exist, must not itself be a detail, and deleting a parent with details is refused.
2. Annotations: replace `storey` on `Dimension`, `Tag`, `TextNote`, `Leader` by `on: Storey(id) | View(id)`. `Storey` is today's behaviour and shows in every plan of the storey. `View` shows in that view only, in its drawing coordinates (building metres, or `u, z`). Anchors that name an element need a projected point in a vertical view; free points work at once.
3. `AnnotationStyle` sizes (`text_height`, `mark_size`, `gap`, `overshoot`) become paper millimetres; inference multiplies by the view scale. `Dimension.offset` and `Tag.offset` stay in metres.
4. `ViewCategory::Markers`, so a view can hide the markers.

No stored marker entity: a marker is derived from the views.

Mutations: `create-view` and `set-view` carry `detail_of`; the four annotation creates carry `on`. Schema files of each (JSON, GraphQL, proto, TS, Rust) change together; fixtures are edited by hand.

### 4.2 Inference

1. `PlanKind::ViewMarker` in `view-linework`. A plan view draws, for the other views of its building: each section and elevation as its line with an arrow to the looking direction and the view name; each detail of this view as its crop rectangle and name. `element` = the marked view id, so selection and highlight work unchanged. A section or elevation view draws the frames of its details the same way.
2. `dependency()` of a plan view adds kind, plane, crop, storey and name of the views it marks.
3. A detail resolves its parent first, then runs the same plan or vertical function, then **cuts** to the crop.
4. `crop_plan` cuts regions and segments at the rectangle (`clip_ring`, `clip_segment` exist); arcs are tessellated at the cut only. This closes gap 6.
5. Later, not in the first step: the marker shows viewport number and sheet number ("3 / A-201") from the sheets.

### 4.3 Editor

1. `openView { id }`: writes the view id into the config of a plan window (plan kinds) or section window (vertical) and selects the view. Where it is triggered from: a row action on outliner view rows, double-click on a marker (`canvas-double-click`), and Enter on a selected view. Open point: a command writes the config of the window that dispatched it; whether it can address another window or open a missing one has to be checked in the host before building. Fallback: a notice "open a section window".
2. Ribbon group "views" in the plan window: three tools. **Section** (two clicks give the plane, the pointer side gives the direction), **Elevation** (same; inside a room it creates a section with depth to the facing wall, outside an elevation), **Detail** (drag a rectangle; creates `detail_of` the shown view at 1:20). Buttons "four elevations" keeps `createView elevations`.
3. Outliner: the `Views` node gets an add row per group and the `open` action per view; details nest under their parent.
4. Dragging a selected marker's ends or a detail frame's corners writes `set-view` plane or crop.

### 4.4 Tests

Language-neutral JSON fixtures: marker geometry per plane direction; a detail equals the parent linework cut to the rectangle (third party: shapely `clip_by_rect` for areas and lengths); paper-size annotation at 1:100 and 1:20; `openView` config writes; the sheet PDF of a detail.

## 5. Order and owners

| Step | Needs schema | Owner area |
|---|---|---|
| a. Cut plan crops (gap 6) | no, changes inference output and its pinned tests | inference |
| b. `openView`, outliner action | new command only | tools, chrome |
| c. Markers | `PlanKind` in the linework schema | inference, scene-cache (plan window) |
| d. Section, elevation tools | no | gestures, tools |
| e. `detail_of`, detail tool | yes | model, gestures |
| f. Paper-size annotations | yes (meaning of fields) | model, inference |
| g. Annotations on views | yes | model, gestures, section window |

Nothing was built. (b) and (d) are schema-free and could start now with their owners.

## Built without schema changes (2026-12-22, not compiled)

- Markers: `W/🗺️plan/🔖️markers` derives them from the vertical views into the plan's static layer (screen only, not printed), with `marker_at`, `opened_at` and `open_effect`.
- Open view: `markers::open_effect` returns `OpenWindow` carrying the `setView` (host-surfaces proposal; React handling is theirs). The outliner row still dispatches `setView` to an already open window.
- Drawing tools: `E/🧵️gestures/🔭️views` (`ViewLine`).
- Sheet window: cropped viewports are cut with `render::plan::clipped` instead of white masks.
- Owners added: outliner row action, `build_tool`, open-after-create, utilities, labels and double click.
- The trigger contract has no double click on tree rows; the row action replaces it.

## Gesture keys

- `Preview::running` and `tab_cycles` (gestures) drive `meta:gesture` on the canvas overlay lane and `engagementGesture` / `engagementCycle` in the 3D selection JSON.

# Implementation design for the schema parts

Not applied. One batch with grouping and underlays, after the first full compile. It replaces section 4.1 and 4.2 where they differ. `M` = `S/🧬️schema/🧬️mutations`, `I` = `S/🧬️schema/💡️inferences`.

## A. Records

```rust
pub struct View {            // one new field after `name`
    #[value(default, skip_serializing_if = "Option::is_none")] pub detail_of: Option<String>,
}
pub enum AnnotationHost {    // geometry-values, DslEnum like AnnotationAnchor
    Storey { storey: String },
    View { view: String },
}
pub struct Dimension { #[dsl(statements, block)] pub on: AnnotationHost, .. }  // same for Tag, TextNote, Leader; `storey` removed
pub struct AnnotationStyle { text_height, mark_size, gap, overshoot: paper millimetres }
pub enum ViewCategory { .., Grids, Markers }   // appended: binary ordinals stay
pub enum PlanKind { .., ViewMarker }           // appended
```

JSON is externally tagged: `"on": {"Storey": {"storey": "st-ground"}}`, `"on": {"View": {"view": "v-south"}}`.

`impl AnnotationHost { fn storey(&self) -> Option<&str>; fn view(&self) -> Option<&str> }` keeps the call sites short.

No sheet record changes and no stored marker.

## B. Rules and mutations

Detail views:
- A view with `detail_of` has `kind` equal to the parent's, `crop` present, and `storey`, `plane`, `camera`, `cut_height` absent. It owns `name`, `depth`, `crop`, `scale`, `detail`, `hidden`, `phase`.
- The parent exists, is in the same building, is not a camera view and is not itself a detail.
- `create-view` carries `view.detailOf`; new refusals `view-parent-missing`, `view-parent-invalid`, `view-detail-crop-missing`, `view-detail-field`.
- `set-view` does not get `detailOf`. On a detail it refuses `storey`, `plane`, `camera`, `cutHeight` (`view-detail-field`) and clearing `crop`. A parent cannot change to a camera kind (there is no `kind` in `set-view`).
- `delete-view` refuses a view with details (`view-has-details`). Its view-hosted annotations leave in the same diff; the inverse restores them through the cascade restore.
- `delete-storey` cascades as today to its views; details of those views and their annotations leave with them.

Annotations:
- `create-dimension`, `create-tag`, `create-text-note`, `create-leader` carry `on` in the record. Refusals: `storey-missing` as today, `view-missing`, `view-invalid` (camera view).
- On a view host, element anchors are refused with `anchor-not-projectable` in the first step; point anchors work. Plan-kind view hosts accept element anchors (same coordinates as the storey).
- A view-hosted `tag` is allowed on plan kinds only in the first step.
- `set-*` mutations keep their fields; `on` is not patched (a move is delete plus create).

Styles:
- `create-annotation-style`, `set-annotation-style`: same fields, millimetres. Limits: `textHeight` 0.5 to 50, `markSize` 0 to 50, `gap` and `overshoot` 0 to 50.
- New style: 2.5, 1.5, 1, 2. These equal today's 0.25, 0.15, 0.1, 0.2 m at 1:100, so linework pinned at 1:100 does not change.

## C. Inference

1. `annotation-layout`: `annotations_of(snapshot, host, scale, inputs)`. `StyleMarks` sizes are converted once, `metres = mm * scale / 1000`, in `marks_of(snapshot, style, scale)`; layout code stays in metres. `dimension.offset`, `tag.offset`, `leader.offset`, note positions stay metres.
2. Scale: a view passes `view.scale`; a sheet viewport passes `viewport.scale`; a plan window with no authored view and storey exports pass 100. `model-graph` keys the annotation node by `(host, scale)` and its `dependency` adds the scale.
3. Drawing of a view = storey or vertical linework + storey annotations (plan kinds) + its own annotations.
4. Detail: resolve the parent (`resolved(view) -> View` with the parent's kind, storey, plane, cut height), run the same function with the detail's own `depth`, `scale`, `detail`, `hidden`, `phase`, then cut to `crop` (`clip_ring`, `clip_segment`).
5. Markers move from `W/🗺️plan/🔖️markers` into `view-linework`: `markers_of(snapshot, view)` yields `PlanKind::ViewMarker` polylines and texts with `element` = the marked view id. Plan kinds mark the sections and elevations of their building and their own details; vertical views mark their details. `hidden` containing `Markers` drops them. The editor module keeps only hit testing and `open_effect`, reading the inferred lines.
6. Sheets print markers because they print view linework. Label: the view name; if the marked view stands on a sheet, "`<n>` / `<sheet number>`", `n` = rank of the viewport on its sheet by `(position.y, position.x, id)`. With several viewports of one view the lowest `(sheet number, n)` wins. `dependency` of a marking view adds the marked views and those viewports and sheet numbers.

## D. Files

| Area | Files |
|---|---|
| Records | `📸️snapshot/{🧱️entities,💠️values,📐️geometry-values}/🦀️.rs`, `📸️snapshot/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}`, `🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}`, the schema files of `📸️snapshot/🖼️views` |
| Validity | `📸️snapshot/✅️validity`, `📸️snapshot/⚓️anchors` |
| Diff | `🔺️diff/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts,🦀️.rs}`, `🔺️diff/🩹️patches/📝️documentation` (the four annotation patches keep their fields) |
| Mutations | `M/{📽️create-view,🔭️set-view,📺️delete-view,🚮️delete-storey,↔️create-dimension,🔖️create-tag,🗒️create-text-note,↗️create-leader,🎨️create-annotation-style,🖊️set-annotation-style}` (`🦠️mutation`, `🔺️diff`, `↩️inverse`, `🔣️.json`, `🧬️schema`), `M/{🖍️annotating,🔙️cascade-restore,🧵️elements,📜️annotation-and-sheets}`, `M/{🔣️.json,🔗️.graphql,🛰️.proto,🟦️.ts}` |
| Inference | `I/{🪧️annotation-layout,🗺️plan-linework,🖼️view-linework,📄️sheet-layout,🕸️model-graph,⚠️diagnostics}`, `I/{🔣️.json,🔗️.graphql,🟦️.ts}` |
| IO | `🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🦀️.rs,🟦️.ts,📏️cells,🗄️schema}`, `🚪️io/📤️export/🏗️ifc/{🪧️annotations,🧾️context}` (export storey-hosted only), `🚪️io/📤️export/{🎨️svg,📄️sheets}`, `🚪️io/📥️import/🏗️ifc/📖️reader`, `🚪️io/{📝️text,💾️binary}` |
| Editor | `✏️editor/🧵️gestures/{📏️annotate,🔭️views}`, `✏️editor/🎮️commands/{🔭️create-view,🏗️create-entity}`, `✏️editor/🧩️entities/{🖼️views,🪧️notations}`, the section window (draws view annotations), `🗣️terminology` (refusals, Markers, "Detail of", EN/DE), `🔀️args-bridge` |
| Render | `🖌️render/🗺️plan` (`PlanKind::ViewMarker` paint) |
| Examples | `📚️examples/🧰️checks`, `🖼️assets/{🏡️house,🏢️office,🎬️demo}` |

SQLite: column `detail_of` on views; the four annotation tables replace `storey` by `host_kind` and `host_id`.

## E. Tests

- Mutation fixtures: one case folder per new refusal, plus `➕️adds-a-detail`, `✅️hosts-on-a-view`, `🧹️removes-view-annotations`.
- Inference fixtures: text box at 1:100 and 1:20 from one style; detail linework equals parent linework cut to the rectangle (third party: shapely `clip_by_rect`); marker labels with and without a viewport.
- Unchanged pins at 1:100 prove the unit change.

## F. Order

1. Records, schema files, validity. 2. Fixtures and assets. 3. Mutations. 4. Inference. 5. IO. 6. Editor. Steps 1 to 5 land together: the tree does not compile between them.

## 6. Fixtures and examples to edit by hand

Found by walking every JSON and `.semio` file under `S` on 2026-12-22. Re-run the same selection before the edit: owners are adding files.

### 6.1 Annotation records (`storey` becomes `on`): 164 JSON files

- `🖼️assets/🏡️house/📸️snapshot.json`
- `🖼️assets/🏢️office/📸️snapshot.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧩️complete/🔣️.json`
- `🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json`
- `🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/📸️snapshot/🔣️.json`
- `🧪️tests/🧫️fixtures/💡️inferences/🪧️annotation-layout/🏠️room/📸️snapshot/🔣️.json`
- `🧬️schema/🔣️.json`
- `🧬️schema/🔺️diff/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/↔️create-dimension/<case>/<part>/🔣️.json` (21 files)
  - parts 🦠️mutation: `⛔️id-taken-by-another-kind`, `❌️storey-missing`, `📛️lock-not-positive`, `🙅️one-anchor`, `🚷️anchor-missing`, `🛑️style-missing`
  - parts ➡️after, 🔺️diff, 🦠️mutation: `✅️dimensions-a-wall`, `✨️thickness-between-faces`, `➕️chains-an-opening-centre`, `👍️locks-a-free-span`
  - parts ➡️after, ⬅️before, 🦠️mutation: `🚫️duplicate`
- `🧪️tests/🧫️fixtures/🧬️mutations/↗️create-leader/<case>/<part>/🔣️.json` (14 files)
  - parts 🦠️mutation: `⛔️id-taken-by-another-kind`, `❌️storey-missing`, `🙅️blank`, `🚷️style-missing`, `🛑️anchor-missing`
  - parts ➡️after, 🔺️diff, 🦠️mutation: `✅️points-at-a-wall-face`, `➕️points-at-a-free-point`
  - parts ➡️after, ⬅️before, 🦠️mutation: `🚫️duplicate`
- `🧪️tests/🧫️fixtures/🧬️mutations/↪️delete-leader/<case>/<part>/🔣️.json` (3 files)
  - parts ⬅️before: `✅️removes`
  - parts ➡️after, ⬅️before: `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/⤴️set-leader/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️rewrites`, `✨️restates-an-unchanged-field`, `❌️anchor-missing`, `➕️re-anchors`, `🚫️unchanged`, `🚷️missing`, `🛑️blank`
- `🧪️tests/🧫️fixtures/🧬️mutations/🎫️delete-tag/<case>/<part>/🔣️.json` (3 files)
  - parts ⬅️before: `✅️removes`
  - parts ➡️after, ⬅️before: `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🏴️set-tag/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️reads-the-type`, `✨️restates-an-unchanged-field`, `❌️element-missing`, `➕️retargets-and-moves`, `🚫️unchanged`, `🚷️missing`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📃️delete-text-note/<case>/<part>/🔣️.json` (3 files)
  - parts ⬅️before: `✅️removes`
  - parts ➡️after, ⬅️before: `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📌️set-dimension/<case>/<part>/🔣️.json` (24 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️moves-the-dimension-line`, `✨️locks-the-value`, `❌️style-missing`, `➕️re-anchors`, `👍️removes-the-lock`, `📛️missing`, `🙅️lock-not-positive`, `🚫️unchanged`, `🚷️one-anchor`, `🛑️anchor-missing`, `🧲️restates-an-unchanged-field`
- `🧪️tests/🧫️fixtures/🧬️mutations/📎️delete-dimension/<case>/<part>/🔣️.json` (3 files)
  - parts ⬅️before: `✅️removes`
  - parts ➡️after, ⬅️before: `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📝️set-text-note/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️rewrites`, `✨️restates-an-unchanged-field`, `❌️blank`, `➕️moves-and-turns`, `🚫️unchanged`, `🚷️missing`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🔖️create-tag/<case>/<part>/🔣️.json` (13 files)
  - parts 🦠️mutation: `⛔️id-taken-by-another-kind`, `❌️storey-missing`, `🚷️style-missing`, `🛑️element-missing`
  - parts ➡️after, 🔺️diff, 🦠️mutation: `✅️tags-a-wall`, `➕️tags-a-window-size`
  - parts ➡️after, ⬅️before, 🦠️mutation: `🚫️duplicate`
- `🧪️tests/🧫️fixtures/🧬️mutations/🗒️create-text-note/<case>/<part>/🔣️.json` (13 files)
  - parts 🦠️mutation: `⛔️id-taken-by-another-kind`, `❌️storey-missing`, `🚷️blank`, `🛑️style-missing`
  - parts ➡️after, 🔺️diff, 🦠️mutation: `✅️adds`, `➕️adds-rotated`
  - parts ➡️after, ⬅️before, 🦠️mutation: `🚫️duplicate`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧺️delete-annotation-style/<case>/<part>/🔣️.json` (10 files)
  - parts ➡️after, ⬅️before: `⛔️used-by-tags`, `✅️removes`, `❌️used-by-text-notes`, `🚫️used-by-dimensions`, `🛑️used-by-leaders`

### 6.2 Annotation style sizes (metres become paper millimetres): 219 JSON files

`textHeight`, `markSize`, `gap`, `overshoot` times 10. `🧬️schema/**` hits are schema files (field descriptions), not values.

- `🖼️assets/🏡️house/📸️snapshot.json`
- `🖼️assets/🏢️office/📸️snapshot.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧩️complete/🔣️.json`
- `🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json`
- `🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/📸️snapshot/🔣️.json`
- `🧪️tests/🧫️fixtures/💡️inferences/🪧️annotation-layout/🏠️room/📸️snapshot/🔣️.json`
- `🧬️schema/🔣️.json`
- `🧬️schema/🔺️diff/🔣️.json`
- `🧬️schema/🧬️mutations/🖊️set-annotation-style/🧬️schema/🔣️.json`
- `🧪️tests/🧫️fixtures/🧬️mutations/↔️create-dimension/<case>/<part>/🔣️.json` (22 files)
  - parts ➡️after, ⬅️before: `⛔️id-taken-by-another-kind`, `✅️dimensions-a-wall`, `✨️thickness-between-faces`, `❌️storey-missing`, `➕️chains-an-opening-centre`, `👍️locks-a-free-span`, `📛️lock-not-positive`, `🙅️one-anchor`, `🚫️duplicate`, `🚷️anchor-missing`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/↗️create-leader/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️id-taken-by-another-kind`, `✅️points-at-a-wall-face`, `❌️storey-missing`, `➕️points-at-a-free-point`, `🙅️blank`, `🚫️duplicate`, `🚷️style-missing`, `🛑️anchor-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/↪️delete-leader/<case>/<part>/🔣️.json` (4 files)
  - parts ➡️after, ⬅️before: `✅️removes`, `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/⤴️set-leader/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️rewrites`, `✨️restates-an-unchanged-field`, `❌️anchor-missing`, `➕️re-anchors`, `🚫️unchanged`, `🚷️missing`, `🛑️blank`
- `🧪️tests/🧫️fixtures/🧬️mutations/🎨️create-annotation-style/<case>/<part>/🔣️.json` (22 files)
  - parts ➡️after, ⬅️before, 🦠️mutation: `⛔️id-taken-by-another-kind`, `❌️blank-name`, `🚫️duplicate`, `🚷️too-many-decimals`, `🛑️text-height-not-positive`
  - parts ➡️after, 🔺️diff, 🦠️mutation: `✅️adds`
  - parts ➡️after, ⬅️before, 🔺️diff, 🦠️mutation: `➕️adds-a-millimetre-style`
- `🧪️tests/🧫️fixtures/🧬️mutations/🎫️delete-tag/<case>/<part>/🔣️.json` (4 files)
  - parts ➡️after, ⬅️before: `✅️removes`, `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🏴️set-tag/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️reads-the-type`, `✨️restates-an-unchanged-field`, `❌️element-missing`, `➕️retargets-and-moves`, `🚫️unchanged`, `🚷️missing`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📃️delete-text-note/<case>/<part>/🔣️.json` (4 files)
  - parts ➡️after, ⬅️before: `✅️removes`, `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📌️set-dimension/<case>/<part>/🔣️.json` (24 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️moves-the-dimension-line`, `✨️locks-the-value`, `❌️style-missing`, `➕️re-anchors`, `👍️removes-the-lock`, `📛️missing`, `🙅️lock-not-positive`, `🚫️unchanged`, `🚷️one-anchor`, `🛑️anchor-missing`, `🧲️restates-an-unchanged-field`
- `🧪️tests/🧫️fixtures/🧬️mutations/📎️delete-dimension/<case>/<part>/🔣️.json` (4 files)
  - parts ➡️after, ⬅️before: `✅️removes`, `🚫️missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/📝️set-text-note/<case>/<part>/🔣️.json` (16 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✅️rewrites`, `✨️restates-an-unchanged-field`, `❌️blank`, `➕️moves-and-turns`, `🚫️unchanged`, `🚷️missing`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🔖️create-tag/<case>/<part>/🔣️.json` (14 files)
  - parts ➡️after, ⬅️before: `⛔️id-taken-by-another-kind`, `✅️tags-a-wall`, `❌️storey-missing`, `➕️tags-a-window-size`, `🚫️duplicate`, `🚷️style-missing`, `🛑️element-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🖊️set-annotation-style/<case>/<part>/🔣️.json` (21 files)
  - parts ➡️after, ⬅️before: `⛔️names-no-field`, `✨️renames`, `➕️prints-centimetres`, `👍️restates-an-unchanged-field`, `🚫️unchanged`, `🚷️missing`, `🛑️too-many-decimals`
  - parts ➡️after, ⬅️before, 🔺️diff, 🦠️mutation: `✅️scales-the-text`
  - parts ➡️after, ⬅️before, 🦠️mutation: `❌️text-height-not-positive`
- `🧪️tests/🧫️fixtures/🧬️mutations/🗒️create-text-note/<case>/<part>/🔣️.json` (14 files)
  - parts ➡️after, ⬅️before: `⛔️id-taken-by-another-kind`, `✅️adds`, `❌️storey-missing`, `➕️adds-rotated`, `🚫️duplicate`, `🚷️blank`, `🛑️style-missing`
- `🧪️tests/🧫️fixtures/🧬️mutations/🧺️delete-annotation-style/<case>/<part>/🔣️.json` (12 files)
  - parts ➡️after, ⬅️before: `⛔️used-by-tags`, `✅️removes`, `❌️used-by-text-notes`, `🚫️used-by-dimensions`, `🚷️missing`, `🛑️used-by-leaders`

### 6.3 Text assets and DSL fixtures

- `🖼️assets/🏡️house/🗣️.dsl.semio`
- `🖼️assets/🏢️office/🗣️.dsl.semio`

### 6.4 Rust and TS that build the records literally

- `✏️editor/🧩️entities/🪧️notations/🦀️.rs`
- `✏️editor/🧵️gestures/📏️annotate/🦀️.rs`
- `🚪️io/📤️export/🎨️svg/🧪️tests/🧰️testkit/🦀️.rs`
- `🧬️schema/💡️inferences/⚠️diagnostics/💬️messages/🦀️.rs`
- `🧬️schema/💡️inferences/🗺️plan-linework/📏️notation/🦀️.rs`
- `🧬️schema/💡️inferences/🪧️annotation-layout/🦀️.rs`
- `🧬️schema/🔺️diff/🩹️patches/📝️documentation/🦀️.rs`
- `🧬️schema/🟦️.ts`

## Built (not live)

- Patches, in this order after `grouping-1222.patch`: `view-schema-1222.patch` (schema, inferences, io, assets), then `view-schema-editor-1222.patch` (editor). Neither builds without the other.
- Annotation style sizes were metres of model space whatever `unit` says; all are now millimetres on paper (times 10).
- A view printed at another scale carries one more drawing per viewport scale (`ViewLinework::rescaled`), and the bounds of a drawing include view notes and markers, so a sheet window cuts neither.
- Section windows take dimensions, text notes and leaders (free points, hosted by the view). Tags stay plan only.
- No new crate, no lock change.

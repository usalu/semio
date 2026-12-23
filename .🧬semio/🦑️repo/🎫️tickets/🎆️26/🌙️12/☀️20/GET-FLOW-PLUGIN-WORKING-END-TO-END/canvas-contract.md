# 🤝️ Canvas contract: engine label rows ↔ browser overlay

Status: **v1, stable**. Producer: DAG engine. Consumers: NodeGraph overlay, wgpu shell.

## Files (paths below `🧰️framework/`)

| What | File |
| --- | --- |
| Row frame schema | `🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🧬️schema/🏷️node-rows/🔣️.json` |
| Row frame example (fixture) | `…/🕸️dag/🗃️model/🧫️fixtures/🏷️node-rows/🔣️.json` |
| Glyph advance table (data) | `🔨️modules/🖼️canvas/🎬️scene/🏷️text/🔤️glyph-advances/🔣️.json` |
| Glyph table schema + algorithm | `🔨️modules/🖼️canvas/🧬️schema/🔤️glyph-advances/🔣️.json` |
| Glyph width cases (fixture) | `🔨️modules/🖼️canvas/🧫️fixtures/🔤️glyph-advances/🔣️.json` |
| Font to draw with | `🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf` |

## Frame

`label_overlay_paint_state_json()` keeps its name and returns `{camera, lod, width, height, glyphTable, labels, minimapWidget}`.

Row: `{key, id, role, text, x, y, w, h, px, align, tone, opacity, level, ghost, port?, side?, control?, value?, detail?}`.

- `x`, `y`: world. Screen: `sx = (x - camera.x) * zoom + width/2`, `sy = (y - camera.y) * zoom + height/2`. `sy` is the vertical centre.
- `w`, `h`, `px`: screen px. `align` says which point of the box `sx` is.
- `opacity`: level cross-fade, multiply it in. During a fade a `key` can occur twice (once per `level`).
- Only visible nodes are published.
- The old fields `layout`, `nodeW`, `nodeH`, `maxScreenW`, `maxScreenH`, `fontScreenPx`, `kind` are **gone**.

## What the browser must do

1. Draw `text` for roles `title, port, value, type, summary, error, control`. `icon, badge, action, picture` are painted by the engine: draw nothing, use the rectangle only for hit testing / tooltips / accessibility (`detail` = error message of a badge).
2. Font: load `MapLabelSans.ttf` with `FontFace`, `ctx.font = "<px>px MapLabelSans"`, `ctx.fontKerning = "none"`, `textBaseline = "middle"`. Characters outside the font fall back to a system font and are counted with `fallbackAdvance`.
3. Never shorten, wrap, scale or re-choose text. No ellipsis logic on your side.
4. A `control` row is the rectangle of the control (slider, switch, choice…); `value` is the whole value, `text` is what fits inside it (may be empty).
5. Test: for every case of the glyph fixture, your measurement with the table equals `width`; with the loaded font, `ctx.measureText` of those cases is within 1 px (a mismatch is a test failure).

## Colours

`tone`: `primary` = theme text, `secondary` = muted text (≥ 4.5:1), `error` = theme error text.

## Zoom

Zoom is clamped to 0.05..8 by the engine on every path.

## Unresolved ports and missing extensions (no new fields)

- A port with `resolved: false` publishes its `port` row with `tone: "error"` and a text ending in ` ?` (or only `?` when nothing longer fits). The engine also crosses out its handle.
- A node whose extension is not installed publishes an `error` row (`extension missing: <id>` / `Erweiterung fehlt: <id>`, shortening to the words alone) from the Normal level on, plus the error badge from Overview on. The host sets `DagNodeFacts.error = dag_extension_missing_error(locale, id)`.

## Wire drag that ends on nothing (`semio.dag.wire-drop/v1`)

A new wire (not a reconnection) released where there is no node and no port yields one typed result; the engine creates no wire and no edit row.

Rust: `DagHost::take_wire_drop()` / `DagHost::take_wire_drop_json()` (taken once; a new pointer-down or cancel discards it). Flow: `FlowHost::take_wire_drop_json() -> String` (`null` when there is none).

| JSON field | Rust field | meaning |
|---|---|---|
| `node` | `node: String` | widget id of the node the wire starts at |
| `port` | `port: String` | port id at that node |
| `direction` | `direction: DagPortDirection` | `"output"` (wanted: a node with a fitting **input**) or `"input"` (wanted: a fitting **output**) |
| `x`, `y` | `x, y: f64` | release point in world units; the new node's centre wish (run it through `graph.free_position`) |
| `screenX`, `screenY` | `screen_x, screen_y: f64` | release point in surface px, for placing the search popup |
| `valueTypes` | `value_types: Vec<String>` | declared value types of the start port; empty = any |

Example: `{"node":"add","port":"sum","direction":"output","x":240,"y":-12,"screenX":1040,"screenY":488,"valueTypes":["number"]}`

## Node control rows (`semio.flow.node-controls/v1`)

Producer: `flow::artifact_nodes::controls::rows(node, kind, params, listing, owns)` (module `🌊️flow/🔗️artifact-nodes/🎛️controls`, cases in its fixtures under `controls`). Consumer: the NodeGraph drawing; the inspection panel already renders them as tree items.

Row: `{key, label: {en, de}, action, args, active}`.

- `key` is unique within the node; `active` marks the current choice (draw a check mark).
- A click, `Enter` or `Space` dispatches `action` with `args` unchanged. Rows are in focus order.
- `kind` is the operator id of a neuron node (`artifact.read|create|update`) or `outputExport` / `outputAction`; other kinds have no rows.
- `listing` is `flow::artifact_nodes::ephemeral::listing()`; `owns` says whether `params.$applied` holds a created artifact.
- Actions: `flowArtifactChoose {widgetId, field, value}`, `flowArtifactSync {run}`, `flowArtifactRelease {widgetId}`, `flowRunOutput {widgetId}`.

## Other host calls added

| call | what |
|---|---|
| `FlowHost::set_presentation(locale, reducedMotion)` | language of names, summaries, port names and `extension missing`; without it the canvas names nothing. Re-applied after every rebuild. |
| `graph.view_shift_clearing(&viewport, obscured) -> Option<DagViewShift>` | `obscured` = floating control rects in surface px `[x0,y0,x1,y1]`; drive `camera_at(elapsed_ms)` into `set_camera`; duration 0 under reduced motion |
| `FlowHost::reorganize_selection(opts, control)` | lays out only the selected nodes |
| `graph.wire_end_hit(x, y, reach) -> Option<(edgeIndex, side)>` | which end of which wire is under a world point |

- A row with `input` (the current value) is a text field: confirming it dispatches `action` with `args` plus the typed text as `value`. Rows `mutation:<id>` choose the change of an update node or the first change of a create node; the row `cancel` shows the progress of a write and stops it.

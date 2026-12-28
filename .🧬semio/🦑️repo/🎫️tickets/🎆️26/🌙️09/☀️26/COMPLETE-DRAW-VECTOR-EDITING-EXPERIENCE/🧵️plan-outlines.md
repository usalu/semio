# 🧵️ Plan: outlines (one-sided offset, width profile, corners)

> Adapted 2026-12-23 for the crate split (files, anchors and crate paths only): `fitting` moved to `geometry-base`; the root-free modules mount there; `knife`, `width_profile`, `curvature`, `parallel`, `divide`, `face_picking` and `blob_merge` are the `geometry-tools` crate (list `geometry-tools`).

> **Read the anchors again before applying the parts that wait for batches 4 and 5.** Layers move to shared pages (`🏔️large-drawings.md`, "Document copies") after the features are mounted and before the first schema batch. That work touches scene preparation, `region-job`, the clipboard and the SQLite, SVG and PDF paths. "Phase B" is mounted before it.

Paths: `D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`, `S` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `G` = `S/🧬️schema/🧮️geometry`, `SC` = `S/🧬️schema/🎬️scene`, `CP` = `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down`.

Order: "Phase B" after `🧵️plan-regions.md` and the "Phase B" part of `🧵️plan-tools.md`; "Later: batch 4" after `🧵️plan-width-profile.md`; "Later: batch 5" after `🧵️plan-corners.md`. Nothing is mounted or compiled; TypeScript was checked by hand under Node, Rust was not run.

## What is already code
| Folder | Contract |
|---|---|
| `G/🔘️corner-rounding` | `validate_corners`, `corner_vertices`, `round_corners`, `RoundingJob::{new, start_bytes, next_bytes, sample(edges), is_sampled, advance(corners), progress, finish}`, `remap` |
| `G/↔️parallel` | `parallel`, `ParallelJob::{new, advance(edges), progress, finish}`; positive = right of travel |
| `G/🪄️width-profile` | `profile_outline(points, closed, stops, &ProfileStyle{width,cap,join,miter_limit,dash,dash_offset}, tolerance) -> Result<rings>`, sampling, pointer queries, stop edits |
| `CP/🪄️width-tool` | `flatten_contour`, `WidthPreparation::{new, advance, progress, finish}`, `width_hold`, `width_drag` |
| `E/🎮️commands/🔘️set-path-corners` | `plan_path_corners`, `handle`, argument schema |
| `E/🎮️commands/🎚️edit-width-profile` | `widest_gap`, `plan_width_edit`, `handle`, argument schema |
| `E/🎮️commands/🎛️edit-selection/🧵️region-job/↔️parallel` | `Parallel::{new, advance, progress}`, `gather` |
| `E/📌️panels/🔍️properties/🪄️width-profile` | `width_profile_rows`, `width_profile_items` |
| `CP/🪄️width-tool/✊️grab` | `WidthGrabPreparation::{new, advance, grab}` (needs batch 4 and `DrawingGrab::Width`) |
| `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🪄️width-overlay` | `width_overlay_records` (needs batch 4) |
| `G/🔘️corner-rounding` also | `adopt_corners(&[(segments, corners, matrix)], piece)` |
| `G/🪄️width-profile` also | `profile_plan`, `ProfileJob::{start_bytes, new, step}`, used by decoration |

## Phase B

The one-sided offset: open paths get an open path beside them, side `oneSide` by default, without fill. It needs no schema batch.

`parallel` is mounted by the `geometry-tools` list, in the crate `semio-s-artifact-draw-drawing-geometry-tools`.

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
#[path = "📉️simplify/🦀️.rs"]
mod simplify;
````
Replace:
````
#[path = "↔️parallel/🦀️.rs"]
mod parallel;
#[path = "📉️simplify/🦀️.rs"]
mod simplify;
````

**`E/🗣️terminology/🦀️.rs`**

Find:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
````
Replace:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
        offset_side: native_en "Result", native_de "Ergebnis", reuse_en "Result", reuse_de "Ergebnis";
        offset_one_side: native_en "One Side", native_de "Eine Seite", reuse_en "One Side", reuse_de "Eine Seite";
        offset_outline: native_en "Outline", native_de "Umriss", reuse_en "Outline", reuse_de "Umriss";
````

**`S/🧬️schema/📢️fault-notices/🦀️.rs`**

Find:
````
            ("drawing.path.select-a-path-to-edit",
````
Replace:
````
            ("drawing.path.offset-capacity", LocalizedLabel::native("This path is too complex to offset. Simplify it first.", "Dieser Pfad ist zu komplex zum Versetzen. Vereinfache ihn zuerst.")),
            ("drawing.path.select-a-path-to-edit",
````

**`E/🎮️commands/📏️offset-path/🦀️.rs`**

Find:
````
    pub join: String,
    pub ids: Vec<String>,
````
Replace:
````
    pub join: String,
    pub side: String,
    pub ids: Vec<String>,
````

**`E/🎮️commands/📏️offset-path/🧬️schema/🔣️.json`**

Find:
````
"required":["distance","join","ids"]
````
Replace:
````
"required":["distance","join","side","ids"]
````

**`E/🎮️commands/📏️offset-path/🧬️schema/🔣️.json`**

Find:
````
"join":{"enum":["miter","round","bevel"]},
````
Replace:
````
"join":{"enum":["miter","round","bevel"]},"side":{"enum":["oneSide","outline"]},
````

**`E/🎮️commands/👻️preview-path-operation/🦀️.rs`**

Find:
````
    pub join: Option<String>,
````
Replace:
````
    pub join: Option<String>,
    pub side: Option<String>,
````

**`E/🎮️commands/👻️region-preview/🦀️.rs`**

Find:
````
    pub distance: f64,
    pub join: String,
}
````
Replace:
````
    pub distance: f64,
    pub join: String,
    pub side: String,
}
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
if !closed && payload.distance < 0.0 { return Err(Fault::from("drawing.path.offset-open")); }
````
Replace:
````
if !closed && payload.side == "outline" && payload.distance < 0.0 { return Err(Fault::from("drawing.path.offset-open")); }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
let join = payload.join.clone().or_else(|| previous.map(|previous| previous.join)).unwrap_or_else(|| "miter".to_owned());
    PreviewRequest { operation: payload.operation.clone(), ids, distance, join }
````
Replace:
````
let join = payload.join.clone().or_else(|| previous.as_ref().map(|previous| previous.join.clone())).unwrap_or_else(|| "miter".to_owned());
    let side = payload.side.clone().or_else(|| previous.map(|previous| previous.side)).unwrap_or_else(|| "oneSide".to_owned());
    PreviewRequest { operation: payload.operation.clone(), ids, distance, join, side }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
OffsetPath { distance: preview.distance, join: preview.join.clone(), ids: preview.ids.clone() }
````
Replace:
````
OffsetPath { distance: preview.distance, join: preview.join.clone(), side: preview.side.clone(), ids: preview.ids.clone() }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
distance: tolerance, join: "miter".to_owned() };
````
Replace:
````
distance: tolerance, join: "miter".to_owned(), side: "oneSide".to_owned() };
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
    Simplify(simplify::Simplify),
````
Replace:
````
    Simplify(simplify::Simplify),
    Parallel(parallel::Parallel),
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                let request = request(input.snapshot, command, id)?;
````
Replace:
````
                if let DrawingCommand::OffsetPath(payload) = command {
                    if let Some(step) = parallel::gather(input.snapshot, payload, id)? { workspace.jobs.push(Step::Parallel(step)); continue; }
                }
                let request = request(input.snapshot, command, id)?;
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                for request in preview_regions(input.snapshot, &preview)? {
````
Replace:
````
                let mut pending = preview.clone();
                if preview.operation == "offset" {
                    let command = OffsetPath { distance: preview.distance, join: preview.join.clone(), side: preview.side.clone(), ids: preview.ids.clone() };
                    pending.ids.clear();
                    for id in &preview.ids {
                        match parallel::gather(input.snapshot, &command, id)? { Some(step) => workspace.jobs.push(Step::Parallel(step)), None => pending.ids.push(id.clone()) }
                    }
                }
                for request in preview_regions(input.snapshot, &pending)? {
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                    Step::Simplify(job) => {
                        cx.consume_fuel(1);
````
Replace:
````
                    Step::Parallel(job) => {
                        cx.consume_fuel(1);
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                        (job.advance(), br#"{"en":"Offsetting","de":"Wird versetzt"}"#)
                    }
                    Step::Simplify(job) => {
                        cx.consume_fuel(1);
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
            let outlines = workspace.jobs.iter().filter_map(|step| if let Step::Simplify(job) = step { Some(job.outline()) } else { None }).collect::<Vec<_>>();
            if outlines.is_empty() {
                region_preview::finish(input.operation.app_instance_id, ticket, &rings);
            } else {
                region_preview::finish_paths(input.operation.app_instance_id, ticket, outlines);
            }
````
Replace:
````
            let outlines = workspace.jobs.iter().filter_map(|step| match step { Step::Simplify(job) => Some(job.outline()), Step::Parallel(job) => Some(job.segments.clone()), _ => None }).collect::<Vec<_>>();
            region_preview::finish_mixed(input.operation.app_instance_id, ticket, &rings, outlines);
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                Step::Simplify(job) => if job.changed() { region_ids.push(id.clone()); results.push(job.segments.clone()); }
````
Replace:
````
                Step::Simplify(job) => if job.changed() { region_ids.push(id.clone()); results.push(job.segments.clone()); }
                Step::Parallel(job) => { region_ids.push(id.clone()); results.push(job.segments.clone()); }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                base.attributes.fill_rule = FillRule::Evenodd;
                selection.push(base.id.to_string_owner());
````
Replace:
````
                if contours::closedness(&segments).map_err(Fault::from)? == Some(false) { base.attributes.fill = None; } else { base.attributes.fill_rule = FillRule::Evenodd; }
                selection.push(base.id.to_string_owner());
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
let apply = ui_value_map([("distance", ui_value_number(distance)), ("join", ui_value_text(join)?)])?;
````
Replace:
````
let side = offset.map_or("oneSide", |preview| preview.side);
    if open {
        let (action, mut args) = previewing()?;
        let mut sides = ui::select(text(side)?).try_id("drawing-inspector.offset.side").map_err(|_|error())?.try_label(labels.offset_side.as_str()).map_err(|_|error())?;
        for (value, label) in [("oneSide", labels.offset_one_side), ("outline", labels.offset_outline)] {
            sides = sides.try_item(text(value)?, ui::Label(text(label.as_str())?)).map_err(|_|error())?;
        }
        items.try_push(sides.try_on_with(Trigger::Change, action, args.take().ok_or_else(error)?).map_err(|_|error())?.try_build().map_err(|_|error())?).map_err(|_|error())?;
    }
    let apply = ui_value_map([("distance", ui_value_number(distance)), ("join", ui_value_text(join)?), ("side", ui_value_text(side)?)])?;
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
"Adds a path offset outward (positive distance) or inward (negative distance) from each given or selected path or shape, in one undoable step; open paths only offset outward.",
````
Replace:
````
"Adds an offset of each given or selected path or shape in one undoable step. Closed paths grow (positive distance) or shrink (negative). Open paths get an open path beside them, right of travel (positive) or left (negative), or with side outline the grown outline.",
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
"Fügt zu jedem angegebenen oder ausgewählten Pfad in einem rückgängig machbaren Schritt einen nach außen (positiver Abstand) oder nach innen (negativer Abstand) versetzten Pfad hinzu; offene Pfade lassen sich nur nach außen versetzen.",
````
Replace:
````
"Fügt zu jedem angegebenen oder ausgewählten Pfad in einem rückgängig machbaren Schritt einen Versatz hinzu. Geschlossene Pfade wachsen (positiver Abstand) oder schrumpfen (negativer). Offene Pfade erhalten daneben einen offenen Pfad, rechts der Laufrichtung (positiv) oder links (negativ), oder mit der Seite Umriss den gewachsenen Umriss.",
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
]).default_value(&"miter").required(),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
````
Replace:
````
]).default_value(&"miter").required(),
                    semio_plugin::ActionArgDef::select("side", LocalizedLabel::native("Result", "Ergebnis"), vec![
                        semio_plugin::ActionArgOption::new("oneSide", LocalizedLabel::native("One Side", "Eine Seite")),
                        semio_plugin::ActionArgOption::new("outline", LocalizedLabel::native("Outline", "Umriss")),
                    ]).default_value(&"oneSide").required(),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
]),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
                ]))
            .action_interactive_job("previewPathOperation"
````
Replace:
````
]),
                    semio_plugin::ActionArgDef::select("side", LocalizedLabel::native("Result", "Ergebnis"), vec![
                        semio_plugin::ActionArgOption::new("oneSide", LocalizedLabel::native("One Side", "Eine Seite")),
                        semio_plugin::ActionArgOption::new("outline", LocalizedLabel::native("Outline", "Umriss")),
                    ]),
                    semio_plugin::ActionArgDef::text_list("ids", LocalizedLabel::native("Layers", "Ebenen")),
                ]))
            .action_interactive_job("previewPathOperation"
````

**`E/🌉️args-bridge/🦀️.rs`**

Find:
````
            entries.entry("join".into()).or_insert_with(|| default_text("miter"));
            if let Some(value) = entries.remove("value") {
````
Replace:
````
            entries.entry("join".into()).or_insert_with(|| default_text("miter"));
            entries.entry("side".into()).or_insert_with(|| default_text("oneSide"));
            if let Some(value) = entries.remove("value") {
````

**`E/🌉️args-bridge/🦀️.rs`**

Find:
````
                    _ if value.as_str().is_some_and(|text| ["miter", "round", "bevel"].contains(&text)) => { entries.insert("join".into(), value); }
````
Replace:
````
                    _ if value.as_str().is_some_and(|text| ["miter", "round", "bevel"].contains(&text)) => { entries.insert("join".into(), value); }
                    _ if value.as_str().is_some_and(|text| ["oneSide", "outline"].contains(&text)) => { entries.insert("side".into(), value); }
````

**`E/🎮️commands/👻️preview-path-operation/🧬️schema/🔣️.json`**

Find:
````
"join":{"enum":["miter","round","bevel",null]},
````
Replace:
````
"join":{"enum":["miter","round","bevel",null]},"side":{"enum":["oneSide","outline",null]},
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
    pub distance: f64,
    pub join: &'a str,
}
````
Replace:
````
    pub distance: f64,
    pub join: &'a str,
    pub side: &'a str,
}
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
distance:preview.distance,join:&preview.join});
````
Replace:
````
distance:preview.distance,join:&preview.join,side:&preview.side});
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
fn offset_items(preview: Option<&PathPreview<'_>>, labels: &DrawingPlayLabels)
````
Replace:
````
fn offset_items(preview: Option<&PathPreview<'_>>, open: bool, labels: &DrawingPlayLabels)
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
offset_items(preview,labels)?)?;
````
Replace:
````
offset_items(preview,selected.iter().any(|layer| semio_s_artifact_draw_drawing_geometry::contours::closedness(&semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(layer)) == Ok(Some(false))),labels)?)?;
````

**`S/🧬️schema/📢️fault-notices/🦀️.rs`**

Find:
````
("drawing.path.offset-open", LocalizedLabel::native("An open path only offsets outward. Enter a positive distance.", "Ein offener Pfad lässt sich nur nach außen versetzen. Gib einen positiven Abstand ein."))
````
Replace:
````
("drawing.path.offset-open", LocalizedLabel::native("The outline of an open path only grows. Enter a positive distance or choose One Side.", "Der Umriss eines offenen Pfads wächst nur. Gib einen positiven Abstand ein oder wähle Eine Seite."))
````

**`E/🎮️commands/👻️region-preview/🟦️.ts`**

Find:
````
distance: number; join: string };
````
Replace:
````
distance: number; join: string; side: string };
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🟦️.ts`**

Find:
````
siblings.splice(index + 1, 0, path(name, { ...layer.attributes, fillRule: "evenodd" }));
````
Replace:
````
siblings.splice(index + 1, 0, path(name, segments.some(segment => segment.kind === "close") ? { ...layer.attributes, fillRule: "evenodd" } : { ...layer.attributes, fill: null }));
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
OffsetPath { distance: 4.0, join: "round".into(), ids: vec![] }
````
Replace:
````
OffsetPath { distance: 4.0, join: "round".into(), side: "oneSide".into(), ids: vec![] }
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
distance: Some(4.0), join: None, ids: vec![] }
````
Replace:
````
distance: Some(4.0), join: None, side: None, ids: vec![] }
````

**`E/🧪️tests/🌉️args-bridge/🦀️.rs`**

Find:
````
PreviewPathOperation { operation: operation.into(), distance, join: None, ids: Vec::new() }
````
Replace:
````
PreviewPathOperation { operation: operation.into(), distance, join: None, side: None, ids: Vec::new() }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🔬️unit/🦀️.rs`**

Find:
````
join: case["join"].as_str().unwrap().into(), ids }), "offsetPath"),
````
Replace:
````
join: case["join"].as_str().unwrap().into(), side: case["side"].as_str().unwrap_or("oneSide").into(), ids }), "offsetPath"),
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🔬️unit/🦀️.rs`**

Find:
````
join: text("join"), 
````
Replace:
````
join: text("join"), side: text("side"), 
````

**`E/📌️panels/🔍️properties/🧪️tests/🎛️selection/🦀️.rs`**

Find:
````
join: preview["join"].as_str().unwrap() });
````
Replace:
````
join: preview["join"].as_str().unwrap(), side: preview["side"].as_str().unwrap_or("oneSide") });
````

**`E/📌️panels/🔍️properties/🧪️tests/🎛️selection/🦀️.rs`**

Find:
````
                _ => create_drawing_shape_layer_rect(identity, "Shape"),
            };
            if authored["stroke"] == true
````
Replace:
````
                "path" => semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity, "Path", vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [0.0, 0.0] }, semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [10.0, 0.0] }].into_iter().collect()),
                _ => create_drawing_shape_layer_rect(identity, "Shape"),
            };
            if authored["stroke"] == true
````

**`E/📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️path-operations/🔣️.json`**

Find:
````
"name": "stroked shape",
````
Replace:
````
"name": "open path",
   "layers": [{ "kind": "path" }],
   "sections": { "path-operations": [], "offset": ["offset.distance", "offset.join", "offset.side", "offset.apply"], "boolean": [] }
  },
  {
   "name": "stroked shape",
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
    "join": "round"
   },
   "as": "first"
````
Replace:
````
    "join": "round", "side": "oneSide"
   },
   "as": "first"
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
    "join": "round"
   },
   "as": "second"
````
Replace:
````
    "join": "round", "side": "oneSide"
   },
   "as": "second"
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
    "join": "round"
   }
  },
````
Replace:
````
    "join": "round", "side": "oneSide"
   }
  },
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
    "join": "round"
   },
````
Replace:
````
    "join": "round", "side": "oneSide"
   },
````

**`E/🎮️commands/👻️region-preview/🦀️.rs`**

Find:
````
/// 🏁️ Stores authored outlines, open or closed, as the result of `ticket`, within [`PREVIEW_POINT_LIMIT`] segments.
pub fn finish_paths(instance: u32, ticket: u64, outlines: Vec<Vec<PathSegment>>) -> bool {
    PREVIEWS.with_borrow_mut(|store| {
        let Some(entry) = store.entries.get_mut(&instance).filter(|entry| entry.ticket == ticket) else { return false; };
        let mut budget = PREVIEW_POINT_LIMIT;
        entry.outlines = outlines.into_iter().map(|mut outline| { outline.truncate(budget); budget -= outline.len(); outline }).filter(|outline| !outline.is_empty()).collect();
        true
    })
}
````
Replace:
````
/// 🏁️ Stores the closed contours of `rings` and the authored `paths`, open or closed, as the result of `ticket`: together
/// within [`PREVIEW_POINT_LIMIT`], of which the paths take at most half when there are rings too.
pub fn finish_mixed(instance: u32, ticket: u64, rings: &[Vec<[f64; 2]>], paths: Vec<Vec<PathSegment>>) -> bool {
    PREVIEWS.with_borrow_mut(|store| {
        let Some(entry) = store.entries.get_mut(&instance).filter(|entry| entry.ticket == ticket) else { return false; };
        let share = if rings.is_empty() { PREVIEW_POINT_LIMIT } else { PREVIEW_POINT_LIMIT / 2 };
        let mut budget = share;
        let paths: Vec<Vec<PathSegment>> = paths.into_iter().map(|mut path| { path.truncate(budget); budget -= path.len(); path }).filter(|path| !path.is_empty()).collect();
        entry.outlines = outline_segments(rings, PREVIEW_POINT_LIMIT - (share - budget));
        entry.outlines.extend(paths);
        true
    })
}
````

**`E/🎮️commands/👻️region-preview/🟦️.ts`**

Find:
````
  request(instance: number, revision: string): PreviewRequest | null {
````
Replace:
````
  finishMixed(instance: number, ticket: number, rings: readonly PreviewPoint[][], paths: readonly PreviewSegment[][]): boolean {
    const entry = this.#entries.get(instance);
    if (entry?.ticket !== ticket) return false;
    const share = rings.length ? PREVIEW_POINT_LIMIT / 2 : PREVIEW_POINT_LIMIT;
    let budget = share;
    const kept = paths.map((path) => { const part = path.slice(0, budget); budget -= part.length; return part; }).filter((path) => path.length);
    entry.outlines = [...outlineSegments(rings, PREVIEW_POINT_LIMIT - (share - budget)), ...kept];
    return true;
  }

  request(instance: number, revision: string): PreviewRequest | null {
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
"decimation":
````
Replace:
````
"mixed": {
    "rings": [[[0, 0], [10, 0], [10, 10]]],
    "paths": [[{ "kind": "move", "to": [0, 2] }, { "kind": "line", "to": [10, 2] }]],
    "closed": [true, false]
 },
 "decimation":
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🔬️unit/🟦️.ts`**

Find:
````
test("preview: oversized previews keep every n-th point", () => {
````
Replace:
````
test("preview: one closed and one open layer both show", () => {
  const previews = new RegionPreviews(), row = fixture.mixed;
  const ticket = previews.begin(1, "r1", { operation: "offset", ids: ["a", "b"], distance: 2, join: "miter", side: "oneSide" });
  expect(previews.finishMixed(1, ticket, row.rings as PreviewPoint[][], row.paths as never)).toBe(true);
  expect(previews.outlines(1, "r1", ["a", "b"]).map((outline) => outline.at(-1)!.kind === "close")).toEqual(row.closed);
});

test("preview: oversized previews keep every n-th point", () => {
````

**`E/🎮️commands/👻️region-preview/🧪️tests/🔬️unit/🦀️.rs`**

Find:
````
#[test]
fn oversized_previews_keep_every_nth_point() {
````
Replace:
````
#[test]
fn one_closed_and_one_open_layer_both_show() {
    let row = &fixture()["mixed"];
    let ids = vec!["a".to_owned(), "b".to_owned()];
    let ticket = begin(91, [1; 32], PreviewRequest { operation: "offset".into(), ids: ids.clone(), distance: 2.0, join: "miter".into(), side: "oneSide".into() });
    let paths: Vec<Vec<PathSegment>> = serde_json::from_value(row["paths"].clone()).unwrap();
    assert!(finish_mixed(91, ticket, &rings_of(&row["rings"]), paths));
    let closed: Vec<bool> = outlines(91, [1; 32], &ids).iter().map(|outline| matches!(outline.last(), Some(PathSegment::Close))).collect();
    assert_eq!(serde_json::json!(closed), row["closed"]);
}

#[test]
fn oversized_previews_keep_every_nth_point() {
````

## Later: batch 4

Variable stroke width. `StrokeStyle::decorated` gains `width_profile` in `🧵️plan-width-profile.md`.

**A profile never stops a drawing from painting.** Today a failing decoration job fails everything: `DocumentDecorationJob::advance` keeps the error, the vector job returns it, the canvas answers `JobStep::Failed` (`SC/🧵️mounted/🦀️.rs:232-236`) and the export fails. So the profile limits do not fail: `profile_plan` takes each contour (1) as flattened, else (2) thinned to 8 or 64 times the tolerance, else (3) hands it to the plain stroke kernel. The limits per contour are 4096 points, 2048 dashes and 65536 ring points. Every consumer reads the decoration job, so all follow the same rule. Fixture: `ladder` in the width-profile fixtures. An invalid dash pattern still fails, as it does without a profile (documents validate it).

**Turn grants.** Preparation and decoration spend what the host grants per turn: `cx.retained_grant()` (`SC/📋️prepare/🦀️.rs:227`; `🧰️framework/🔨️modules/🧵️job/⏱️context/📒️ledger/🦀️.rs:134`). It is not fixed in the guest. Values found: native launch `frameEvent` 256 MiB (`🧰️framework/…/🧊️wgpu/⌨️native-entrypoint/🎟️launch/🔣️.json`), MCP host driver 128 MiB (`🏛️host-driver-policy.json:2-4`), reactor registry driver 16 MiB (`🎛️registry-driver/🦀️.rs:99`), headless 1 MiB (`🧵️job/🏃️headless/🦀️.rs:16`). On the web the worker passes the numbers in from JavaScript (`🌐️browser-worker/🦀️.rs:253`); I found no fixed value. So every profile charge fits 1 MiB: a plan 64 KiB, a job start under 1 MiB, a step `PROFILE_STEP_BYTES`, and a ring of at most 65536 points.

**Work per turn.** One step is one edge of one side: at most 2114 spans and one arc of 1025 points. Planning is linear in the contour; starting a job is linear in at most 4096 points and at most 65536 dash iterations; moving points into the ring is one per turn.

**Arcs** take `ceil(sweep / (2 acos(1 - tolerance / radius)))` steps, capped at 1024. The tolerance holds up to a radius of about 17000 for a half circle and 4200 for a full dot at 0.02 (21000 for a full dot at 0.1). Arrowheads ignore the profile.

`DocumentVectorJob` runs `decorating` after text, tracing and booleans (`SC/📋️prepare/🦀️.rs:580`, `🟦️.ts:61-62`), and `DocumentDecorationJob` replaces a decorated stroke by a filled node (`SC/🎀️decoration/🦀️.rs` phases `copy`…`paint`). So a profile needs **no** edit in painted picking, raster or any writer: `StrokeStyle::decorated` above is the whole switch.

| Consumer | How it gets the rings |
|---|---|
| canvas | mounted `DocumentVectorJob` (`SC/🧵️mounted/🦀️.rs:63`), then `ScenePaintJob` |
| picking, bounds | painted regions of the filled node; the node has no stroke |
| PNG | `DocumentRasterJob` wraps `DocumentVectorJob` (`SC/📋️prepare/🦀️.rs:729`) |
| SVG, PDF, DXF, DWG | owned export `vector-prepare` (`S/🚪️io/📤️export/📦️owned/🦀️.rs:132`); TypeScript SVG writes a `ScenePlanRead` |
| create outlines | `DecorationJob` in `SC/🎨️paint/🪡️region-operations/🦀️.rs:167`, at the request's flatness |

The rings are ordinary path segments: built by the decoration job, owned by the plan node, released with the plan. No retained picking or raster rows are added, as for aligned strokes. Two places differ by design, as for aligned strokes: a drag preview of more than 512 segments shows the plain stroke (`preview_decoration`), and arrowheads keep the plain stroke width.

**Shared row**: `consumers` in `G/🪄️width-profile/🧪️tests/🧫️fixtures/🔣️.json` (path, stroke, `bounds`, `area`, `inside`, `outside`). The kernel tests assert it now. After mounting, assert: decorated node and outlines request: `area`, `inside`, `outside`; painted scene: `bounds`, hit at `inside`, miss at `outside`; PNG at scale 1 with a margin: alpha at `inside`, none at `outside`; SVG and PDF: the filled path's points have `bounds` and `area`.

Counts before batch 4's edits (after the regions and tools plans): 27 utilities in the manifest, 26 in `DRAWING_UTILITY_IDS`; after them 28 and 27. A drag is one leaf under its gesture key. Everything a drag does is also an inspector field.

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
type Point = [f64; 2];
````
Replace:
````
use semio_s_artifact_draw_drawing_geometry_tools::width_profile::{profile_plan, ProfileJob, ProfileStyle, WidthStop, MAXIMUM_PROFILE_EDGES, PROFILE_STEP_BYTES};
use semio_framework_value::RetainedCloneProgress;
type Point = [f64; 2];
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
fn push<T>(values: &mut Vec<T>,
````
Replace:
````
/// 🎟️ Books an upper bound for a kernel that allocates on its own; `false` asks for a turn with that much left.
fn charge(bytes: usize, work: &mut RetainedWorkLedger) -> Result<bool, DocumentSceneError> {
    let child = work.child_grant();
    if child.maximum_items == 0 || child.maximum_capacity_bytes < bytes || child.maximum_copy_bytes < bytes {
        work.require_child(RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, release_bytes: 0, depth: 1 }).map_err(failed)?;
        return Ok(false);
    }
    work.consume_child(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, released_bytes: 0 }).map_err(failed)?;
    Ok(true)
}

fn push<T>(values: &mut Vec<T>,
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
    outline: Option<StrokeOutlineJob>,
````
Replace:
````
    outline: Option<StrokeOutlineJob>,
    profiling: Option<ProfileJob>,
    profiled: Vec<ProfileJob>,
    plain: Vec<StrokeContour>,
    spill: Vec<Point>,
    ring: Vec<Point>,
    spill_at: usize,
    ring_ended: bool,
    profile_at: usize,
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
outline: None, outline_retirements: Vec::new(),
````
Replace:
````
outline: None, profiling: None, profiled: Vec::new(), plain: Vec::new(), spill: Vec::new(), ring: Vec::new(), spill_at: 0, ring_ended: false, profile_at: 0, outline_retirements: Vec::new(),
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
    fn cursor(&self) -> (&'static str, usize, usize, usize, usize) {
        (self.phase, self.at, self.point, self.kernel.len(), self.operands.len())
````
Replace:
````
    fn cursor(&self) -> (&'static str, usize, usize, usize, usize, [usize; 5], [bool; 2]) {
        (self.phase, self.at, self.point, self.kernel.len(), self.operands.len(), [self.profile_at, self.spill_at, self.ring.len(), self.plain.len(), self.profiled.len()], [self.ring_ended, self.profiling.is_some()])
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
                    self.phase = if open { "union" } else { "openBand" };
                    return Ok(());
                }
````
Replace:
````
                    self.phase = if open { "union" } else { "openBand" };
                    return Ok(());
                }
                if self.stroke.width_profile.is_some() && !self.profile(open, work, effect)? {
                    return Ok(());
                }
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
                let contours = std::mem::take(if open { &mut self.open } else { &mut self.closed });
````
Replace:
````
                let contours = if self.stroke.width_profile.is_some() { std::mem::take(&mut self.plain) } else { std::mem::take(if open { &mut self.open } else { &mut self.closed }) };
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
self.band = output.unwrap_or_default();
````
Replace:
````
self.band.extend(output.unwrap_or_default());
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
    fn split(&mut self,
````
Replace:
````
    /// 🪄️ One turn of the profiled contours: a plan, a job step, or one point or ring moved into `band`. Contours beyond
    /// the profile limits are collected in `plain` for the stroke kernel; `true` when those are left to outline.
    fn profile(&mut self, open: bool, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, DocumentSceneError> {
        if let Some(&point) = self.spill.get(self.spill_at) {
            if push(&mut self.ring, work, effect, || point)? {
                self.spill_at += 1;
            }
        } else if self.ring_ended {
            let ring = &mut self.ring;
            if ring.is_empty() || push(&mut self.band, work, effect, || std::mem::take(ring))? {
                self.ring_ended = false;
            }
        } else if let Some(job) = self.profiling.as_mut() {
            if charge(PROFILE_STEP_BYTES, work)? {
                self.spill.clear();
                self.spill_at = 0;
                match job.step(&mut self.spill) {
                    Some(ended) => self.ring_ended = ended,
                    None => {
                        let profiling = &mut self.profiling;
                        push(&mut self.profiled, work, effect, || profiling.take().expect("finished profile job"))?;
                    }
                }
            }
        } else if self.profile_at < if open { self.open.len() } else { self.closed.len() } {
            let Some(profile) = self.stroke.width_profile.as_ref() else { return Ok(true) };
            let stops: Vec<WidthStop> = profile.iter().copied().collect();
            let dash: Vec<f64> = self.stroke.dash.as_ref().map(|dash| dash.iter().copied().collect()).unwrap_or_default();
            let width = if !open && self.stroke.align.is_some() { self.stroke.width * 2.0 } else { self.stroke.width };
            let style = ProfileStyle { width, cap: self.stroke.cap, join: self.stroke.join, miter_limit: self.stroke.miter_limit_or_default(), dash: &dash, dash_offset: self.stroke.dash_offset.unwrap_or(0.0) };
            let m = self.transform;
            let tolerance = self.tolerance / m[0].hypot(m[1]).max(m[2].hypot(m[3])).max(1e-9);
            if !charge((MAXIMUM_PROFILE_EDGES + 2) * std::mem::size_of::<Point>(), work)? {
                return Ok(false);
            }
            let source = if open { &mut self.open } else { &mut self.closed };
            let contour = &mut source[self.profile_at];
            match profile_plan(&contour.points, contour.closed, &stops, &style, tolerance) {
                Some((points, tolerance)) => {
                    if charge(ProfileJob::start_bytes(points.len()), work)? {
                        self.profiling = Some(ProfileJob::new(points, contour.closed, stops, &style, tolerance).map_err(failed)?);
                        self.profile_at += 1;
                    }
                }
                None => {
                    let closed = contour.closed;
                    if push(&mut self.plain, work, effect, || StrokeContour { points: std::mem::take(&mut contour.points), closed })? {
                        self.profile_at += 1;
                    }
                }
            }
        } else {
            self.profile_at = 0;
            if !self.plain.is_empty() {
                return Ok(true);
            }
            self.phase = if open { "openOperand" } else if self.stroke.align.is_some() { "clip" } else { "closedOperand" };
        }
        Ok(false)
    }

    fn split(&mut self,
````

**`SC/🎀️decoration/🦀️.rs`**

Find:
````
if stroke.align.is_some() && segments.len() <= DECORATION_PREVIEW_SEGMENTS {
````
Replace:
````
if (stroke.align.is_some() || stroke.width_profile.is_some()) && segments.len() <= DECORATION_PREVIEW_SEGMENTS {
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
type Point=[number,number];
````
Replace:
````
import {profileOutline,profilePlan} from "../../🧮️geometry/🪄️width-profile/🟦️.ts";
type Point=[number,number];
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
startArrow?:StrokeArrowhead;endArrow?:StrokeArrowhead};
````
Replace:
````
startArrow?:StrokeArrowhead;endArrow?:StrokeArrowhead;widthProfile?:readonly{at:number;left:number;right:number}[]};
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
/** 🧵️ Resolves one stroke in bounded steps
````
Replace:
````
function* painted(contours:Contour[],transform:readonly number[],stroke:DecoratedStroke,width:number,tolerance:number):Generator<void,Point[][],void>{
 if(!stroke.widthProfile)return yield*outline(contours,transform,stroke,width,tolerance);
 const rings:Point[][]=[],plain:Contour[]=[],local=tolerance/Math.max(1e-9,Math.hypot(transform[0]!,transform[1]!),Math.hypot(transform[2]!,transform[3]!));
 const style={width,cap:stroke.cap,join:stroke.join,miterLimit:stroke.miterLimit??DEFAULT_MITER_LIMIT,dash:list(stroke.dash??[]),dashOffset:stroke.dashOffset??0};
 for(const contour of contours){const plan=profilePlan(contour.points,contour.closed,stroke.widthProfile,style,local);if(!plan){plain.push(contour);continue;}for(const ring of profileOutline(plan.points,contour.closed,stroke.widthProfile,style,plan.tolerance))rings.push(ring);yield;}
 if(plain.length)for(const ring of yield*outline(plain,transform,stroke,width,tolerance))rings.push(ring);
 return rings;
}
/** 🧵️ Resolves one stroke in bounded steps
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
yield*outline(closed,transform,stroke,stroke.width*2,tolerance)
````
Replace:
````
yield*painted(closed,transform,stroke,stroke.width*2,tolerance)
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
add(yield*outline(closed,transform,stroke,stroke.width,tolerance));
````
Replace:
````
add(yield*painted(closed,transform,stroke,stroke.width,tolerance));
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
add(yield*outline(open,transform,stroke,stroke.width,tolerance));
````
Replace:
````
add(yield*painted(open,transform,stroke,stroke.width,tolerance));
````

**`SC/🎀️decoration/🟦️.ts`**

Find:
````
content.stroke.align||content.stroke.startArrow||content.stroke.endArrow
````
Replace:
````
content.stroke.align||content.stroke.startArrow||content.stroke.endArrow||content.stroke.widthProfile
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
end_arrow:s.end_arrow,paint:None
````
Replace:
````
end_arrow:s.end_arrow,paint:None,width_profile:s.width_profile.as_ref().map(|_|Default::default())
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
    if let Some(source)=stroke.and_then(|s|s.paint.as_ref()){
````
Replace:
````
    if let Some(stops)=stroke.and_then(|s|s.width_profile.as_ref()){let done=1+stroke.and_then(|s|s.dash.as_ref()).map_or(0,|dash|dash.len());if let Some(stop)=stops.get(self.stroke_at-done){if stops.len()>64{return Err(preparation_invalid("Invalid scene width profile"));}let target=out_stroke.as_mut().ok_or_else(DocumentSceneError::held)?.width_profile.as_mut().ok_or_else(DocumentSceneError::held)?;if !work.slot(target,effect).map_err(DocumentSceneError::Refused)?{return Ok(false);}work.push(target,*stop).map_err(|(error,_)|preparation_invalid(error))?;self.stroke_at+=1;return Ok(true);}}
    if let Some(source)=stroke.and_then(|s|s.paint.as_ref()){
````

**`SC/🔑️keys/🦀️.rs`**

Find:
````
self.debug(&stroke.dash);
````
Replace:
````
self.debug(&stroke.dash);self.debug(&stroke.width_profile);
````

**`SC/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs`**

Find:
````
const STROKE: [&str; 11] = ["color","width","cap","join","dash","miterLimit","dashOffset","align","startArrow","endArrow","paint"];
````
Replace:
````
const STROKE: [&str; 12] = ["color","width","cap","join","dash","miterLimit","dashOffset","align","startArrow","endArrow","paint","widthProfile"];
const WIDTH_STOP: &[&str] = &["at","left","right"];
````

**`SC/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs`**

Find:
````
value.end_arrow.is_some(),value.paint.is_some()];
````
Replace:
````
value.end_arrow.is_some(),value.paint.is_some(),value.width_profile.is_some()];
````

**`SC/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs`**

Find:
````
            (10,rest) => fill(value.paint.as_ref().ok_or_else(absent)?,rest),
````
Replace:
````
            (10,rest) => fill(value.paint.as_ref().ok_or_else(absent)?,rest),
            (11,rest) => {
                let stops = value.width_profile.as_ref().ok_or_else(absent)?;
                match rest {
                    [] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(stops.len()))),
                    [index] => stops.get(*index).map(|_| SceneJsonValue::Object(WIDTH_STOP)).ok_or_else(absent),
                    [index,member] => { let stop = stops.get(*index).ok_or_else(absent)?; [stop.at,stop.left,stop.right].get(*member).copied().map(scalar).ok_or_else(absent) }
                    _ => Err(absent()),
                }
            }
````

**`SC/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs`**

Find:
````
fn stroke_members(present:&[bool;11])
````
Replace:
````
fn stroke_members(present:&[bool;12])
````

**`SC/🧵️mounted/📃scene-json-source/🎨️paint-fields/🦀️.rs`**

Find:
````
(0..128).map(
````
Replace:
````
(0..256).map(
````

**`S/🧬️schema/🖊️stroke/🟦️.ts`**

Find:
````
readonly endArrow?: StrokeArrowhead };
````
Replace:
````
readonly endArrow?: StrokeArrowhead; readonly widthProfile?: readonly { readonly at: N; readonly left: N; readonly right: N }[] };
````

**`S/🧬️schema/🖊️stroke/🟦️.ts`**

Find:
````
...(stroke.endArrow === undefined ? {} : { endArrow: stroke.endArrow }) };
````
Replace:
````
...(stroke.endArrow === undefined ? {} : { endArrow: stroke.endArrow }), ...(stroke.widthProfile === undefined ? {} : { widthProfile: stroke.widthProfile }) };
````

**`SC/📋️prepare/🎟️owned/🟦️.ts`**

Find:
````
dashOffset:stroke.dashOffset===undefined?undefined:numeric(stroke.dashOffset)})
````
Replace:
````
dashOffset:stroke.dashOffset===undefined?undefined:numeric(stroke.dashOffset),widthProfile:stroke.widthProfile===undefined?undefined:stroke.widthProfile.map(stop=>({at:numeric(stop.at),left:numeric(stop.left),right:numeric(stop.right)}))})
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .utility(UtilityDefinition { keys: Some("i".into()), ..drawing_utility("eyedropper",
````
Replace:
````
            .utility(UtilityDefinition { keys: Some("shift+w".into()), ..drawing_utility("widthProfile", LocalizedLabel::native("Width", "Breite"), "spline", "Drawing", UtilityCategory::Utilities) })
            .utility(UtilityDefinition { keys: Some("i".into()), ..drawing_utility("eyedropper",
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
"shapeSpiral".into(), "eyedropper".into(), "gradient".into(), "curvature".into(),
````
Replace:
````
"shapeSpiral".into(), "eyedropper".into(), "gradient".into(), "curvature".into(), "widthProfile".into(),
````

**`S/🧬️schema/🦀️.rs`**

Find:
````
"eyedropper", "booleanCombine"
````
Replace:
````
"widthProfile", "eyedropper", "booleanCombine"
````

**`E/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`**

Find:
````
"eyedropper", "booleanCombine"
````
Replace:
````
"widthProfile", "eyedropper", "booleanCombine"
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
"minItems": 27, "maxItems": 27,
````
Replace:
````
"minItems": 28, "maxItems": 28,
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
"transformMove", "gradient", "curvature"]},
````
Replace:
````
"transformMove", "gradient", "curvature", "widthProfile"]},
````

**`E/🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
  {"id": "trace", "allowsActionsWhileActive": true},
````
Replace:
````
  {"id": "widthProfile", "allowsActionsWhileActive": true},
  {"id": "trace", "allowsActionsWhileActive": true},
````

**`E/🪛️utilities/🎬️actions/🧪️tests/🟦️.ts`**

Find:
````
{utilities:27,interruptions:8}
````
Replace:
````
{utilities:28,interruptions:8}
````

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
    TextPath { layer_id: String, baseline: semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathBaseline },
}
````
Replace:
````
    TextPath { layer_id: String, baseline: semio_s_artifact_draw_drawing_geometry::handles::text_path::TextPathBaseline },
    Width { layer_id: String, stroke: semio_s_artifact_draw_drawing_model::StrokeStyle, contours: Vec<crate::width_tool::Contour>, hold: crate::width_tool::WidthHold, into: [f64; 6] },
}
````

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
        DrawingGrab::TextPath { layer_id, baseline } => baseline.drag(start, cursor).map(
````
Replace:
````
        DrawingGrab::Width { layer_id, stroke, contours, hold, into } => {
            let local = [into[0] * cursor[0] + into[2] * cursor[1] + into[4], into[1] * cursor[0] + into[3] * cursor[1] + into[5]];
            let authored: Vec<_> = stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
            crate::width_tool::width_drag(contours, stroke.width, hold, &authored, local, cursor != start, centered).map(|stops| {
                let mut next = stroke.clone();
                next.width_profile = (!stops.is_empty()).then(|| stops.into_iter().collect());
                semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke(layer_id.clone().into(), Some(next))
            })
        }
        DrawingGrab::TextPath { layer_id, baseline } => baseline.drag(start, cursor).map(
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    text_path_checked: bool,
    grab_prepared: bool,
````
Replace:
````
    text_path_checked: bool,
    width: Option<crate::width_tool::grab::WidthGrabPreparation>,
    grab_prepared: bool,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
Self { text_path: None, text_path_checked: false,
````
Replace:
````
Self { width: None, text_path: None, text_path_checked: false,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
if self.tool.at_rest() && matches!(pointer.utility.as_str(), "selectDirect" | "editNodes") {
````
Replace:
````
if self.tool.at_rest() && matches!(pointer.utility.as_str(), "selectDirect" | "editNodes" | "widthProfile") {
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        if query.grab_preparation.is_none() {
            if let Some(grab)=gradient_grab(
````
Replace:
````
        if self.active_utility_id=="widthProfile" {
            if let Some(preparation)=query.width.as_mut() {
                if !preparation.advance() { return Ok(false); }
                let preparation=query.width.take().expect("a finished width preparation remains retained");
                let pressed=query.drag_start.expect("a grab preparation starts at its press");
                query.grab_prepared=true;
                if let Some(grab)=preparation.grab(pressed,tolerance) { self.step(canvas_tool::Event::Grab(grab))?; }
                return Ok(true);
            }
            query.preserve_selection=true;
            query.width=crate::width_tool::grab::WidthGrabPreparation::new(document,ids,tolerance);
            if query.width.is_some() { return Ok(false); }
            query.preserve_selection=false;
            query.grab_prepared=true;
            return Ok(true);
        }
        if query.grab_preparation.is_none() {
            if let Some(grab)=gradient_grab(
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            DrawingGrab::Points { targets } => {
                let count = targets.len();
````
Replace:
````
            DrawingGrab::Width { ref layer_id, .. } => {
                if reachable_layer(next, layer_id).is_some() { return; }
                (None, true)
            }
            DrawingGrab::Points { targets } => {
                let count = targets.len();
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
matches!(pointer.utility.as_str(), "editNodes" | "gradient")
````
Replace:
````
matches!(pointer.utility.as_str(), "editNodes" | "gradient" | "widthProfile")
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
let adds_stop = matches!(ctx.grab, Some(DrawingGrab::Gradient { part: GradientPart::Line, .. }));
````
Replace:
````
let adds_stop = matches!(ctx.grab, Some(DrawingGrab::Gradient { part: GradientPart::Line, .. })) || matches!(&ctx.grab, Some(DrawingGrab::Width { stroke, hold, .. }) if hold.stops.len() > stroke.width_profile.as_ref().map_or(0, |list| list.len()));
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
then(|| ctx.grab.as_ref().and_then(|grab| drawing_grab_leaf(grab, ctx.start, ctx.cursor, ctx.constrained, ctx.centered))).flatten();
````
Replace:
````
then(|| ctx.grab.as_ref().and_then(|grab| drawing_grab_leaf(grab, ctx.start, if !ctx.active && matches!(grab, DrawingGrab::Width { .. }) { ctx.start } else { ctx.cursor }, ctx.constrained, ctx.centered))).flatten();
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
pub struct DrawingGesturePreview {
````
Replace:
````
pub struct DrawingGesturePreview {
    pub width: Option<(String, Vec<semio_s_artifact_draw_drawing_geometry_tools::width_profile::WidthStop>)>,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        let duplicate = transformation.is_some() && context.centered
````
Replace:
````
        let width = match context.grab.as_ref() {
            Some(DrawingGrab::Width { layer_id, stroke, contours, hold, into }) => {
                let at = context.cursor;
                let local = [into[0] * at[0] + into[2] * at[1] + into[4], into[1] * at[0] + into[3] * at[1] + into[5]];
                let authored: Vec<_> = stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
                Some((layer_id.clone(), crate::width_tool::width_drag(contours, stroke.width, hold, &authored, local, context.active, context.centered).unwrap_or(authored)))
            }
            _ => None,
        };
        let duplicate = transformation.is_some() && context.centered
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
text_path, peers: Vec::new(),
````
Replace:
````
text_path, width, peers: Vec::new(),
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            Some(grab @ DrawingGrab::Points { targets }) => match drawing_grab_leaf(
````
Replace:
````
            Some(DrawingGrab::Width { .. }) => (None, None),
            Some(grab @ DrawingGrab::Points { targets }) => match drawing_grab_leaf(
````

**`CP/🧲️snapping/🦀️.rs`**

Find:
````
            Some(DrawingGrab::Points { .. }) => {
                for axis in 0..2 {
````
Replace:
````
            Some(DrawingGrab::Width { .. }) => {}
            Some(DrawingGrab::Points { .. }) => {
                for axis in 0..2 {
````

**`CP/🧲️snapping/🦀️.rs`**

Find:
````
        let Some(gesture) = self.snap_gesture(grab.as_ref()) else { return world };
````
Replace:
````
        if matches!(grab, Some(DrawingGrab::Width { .. })) { return world; }
        let Some(gesture) = self.snap_gesture(grab.as_ref()) else { return world };
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
matches!(active_utility_id,"editNodes"|"selectDirect"|"gradient")
````
Replace:
````
matches!(active_utility_id,"editNodes"|"selectDirect"|"gradient"|"widthProfile")
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
query.constrained=active_utility_id!="gradient" && (
````
Replace:
````
query.constrained=!matches!(active_utility_id,"gradient"|"widthProfile") && (
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    if active_utility=="selectDirect"&&preview.text_edit.is_none()&&preview.crop.is_none() {
````
Replace:
````
    if active_utility=="widthProfile"&&preview.text_edit.is_none()&&preview.crop.is_none() {
        records.extend(width_overlay::width_overlay_records(document,preview,&scene_nodes,selection,config.viewport.zoom.max(1e-6)));
    }
    if active_utility=="selectDirect"&&preview.text_edit.is_none()&&preview.crop.is_none() {
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
"knife" | "shapeBuilder" => Some("drag"),
````
Replace:
````
"knife" | "shapeBuilder" | "widthProfile" => Some("drag"),
````

`width_profile` is mounted by the `geometry-tools` list, in the crate `semio-s-artifact-draw-drawing-geometry-tools`.

**`D/✏️editor/🪆️1-any/🎮️commands/✋️canvas-gesture/🦀️.rs`** (moved by the crate split of 2026-12-23: the canvas tool calls `width_tool`, so it mounts in the gesture crate)

Find:
````
#[path = "../🖱️canvas-pointer-down/✂️crop-tool/🦀️.rs"]
mod crop_tool;
````
Replace:
````
#[path = "../🖱️canvas-pointer-down/🪄️width-tool/🦀️.rs"]
pub mod width_tool;
#[path = "../🖱️canvas-pointer-down/✂️crop-tool/🦀️.rs"]
mod crop_tool;
````

**`CP/🪄️width-tool/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_geometry_tools::width_profile::
````
Replace:
````
#[path = "✊️grab/🦀️.rs"]
pub mod grab;

use semio_s_artifact_draw_drawing_geometry_tools::width_profile::
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
const DRAWING_OVERLAY_SELECTION_STROKE
````
Replace:
````
#[path = "🪄️width-overlay/🦀️.rs"]
mod width_overlay;

const DRAWING_OVERLAY_SELECTION_STROKE
````

**`E/🎮️commands/🪜️commands-2/🦀️.rs`**

Find:
````
#[path = "../📏️offset-path/🦀️.rs"]
pub mod offset_path;
````
Replace:
````
#[path = "../🎚️edit-width-profile/🦀️.rs"]
pub mod edit_width_profile;
#[path = "../📏️offset-path/🦀️.rs"]
pub mod offset_path;
````

**`E/🎮️commands/🦀️.rs`**

Find:
````
editor_commands_2::{
````
Replace:
````
editor_commands_2::{edit_width_profile, 
````

**`E/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_commands::{copy_style, paste_style};
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_commands::{copy_style, paste_style};
use semio_s_artifact_draw_drawing_editor_commands::edit_width_profile;
````

**`E/🦀️.rs`**

Find:
````
    }
}

// 🧷️ `app_commands!`
````
Replace:
````
        "editWidthProfile" as "edit-width-profile" => edit_width_profile::EditWidthProfile,
    }
}

// 🧷️ `app_commands!`
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .action_interactive_job("editFill", semio_plugin::InteractiveJobClassification::Migrated)
````
Replace:
````
            .action_interactive_job("editFill", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("editWidthProfile", LocalizedLabel::native("Edit Width Profile", "Breitenprofil bearbeiten"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Adds, moves, resizes or removes a width point of an unlocked stroke, or resets the profile, in one undoable step.",
                    "Fügt einen Breitenpunkt einer entsperrten Kontur hinzu, verschiebt, ändert oder entfernt ihn oder setzt das Profil zurück, in einem rückgängig machbaren Schritt.",
                ))
                .use_when(["make the stroke thinner at one end", "add a width point", "reset the stroke width"])
                .with_args([semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Layer", "Ebene")).required(), semio_plugin::ActionArgDef::text("kind", LocalizedLabel::native("Edit", "Bearbeitung")).required(), semio_plugin::ActionArgDef::number("index", LocalizedLabel::native("Width point", "Breitenpunkt")), semio_plugin::ActionArgDef::number("at", LocalizedLabel::native("Position", "Position")), semio_plugin::ActionArgDef::number("left", LocalizedLabel::native("Left width", "Breite links")), semio_plugin::ActionArgDef::number("right", LocalizedLabel::native("Right width", "Breite rechts"))]))
            .action_interactive_job("editWidthProfile", semio_plugin::InteractiveJobClassification::Migrated)
````

**`E/🌉️args-bridge/🦀️.rs`**

Find:
````
        "editPath" | "editFill" => {
````
Replace:
````
        "editWidthProfile" => {
            if let Some(field) = entries.remove("field") {
                let number = entries.remove("value").and_then(|value| value.as_str().and_then(|text| text.trim().parse::<f64>().ok()).or_else(|| value.as_f64())).filter(|number| number.is_finite()).ok_or_else(|| invalid_args(action, "expected a finite number"))?;
                let (name, number) = match field.as_str() {
                    Some("at") => ("at", number / 100.0),
                    Some("left") => ("left", number),
                    Some("right") => ("right", number),
                    _ => return Err(invalid_args(action, "expected at, left or right")),
                };
                entries.insert(name.into(), normalize_numbers(number.to_value()));
            }
        }
        "editPath" | "editFill" => {
````

**`E/🧾️bounded-commands/🦀️.rs`**

Find:
````
    "editPath",
````
Replace:
````
    "editPath",
    "editWidthProfile",
````

**`E/🧾️bounded-commands/🦀️.rs`**

Find:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
````
Replace:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editWidthProfile", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
````

**`E/🔏️proof-catalogs/🦀️.rs`**

Find:
````
"editFill", "editPath", 
````
Replace:
````
"editFill", "editPath", "editWidthProfile", 
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
        DrawingCommand::ErasePaths(
````
Replace:
````
        DrawingCommand::EditWidthProfile(semio_s_artifact_draw_drawing_editor_commands::edit_width_profile::EditWidthProfile { layer_id: "a".into(), kind: "add".into(), index: None, at: Some(0.5), left: None, right: None }),
        DrawingCommand::ErasePaths(
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
        "edit-fill",
````
Replace:
````
        "edit-fill",
        "edit-width-profile",
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
#[path="🎚️transform/🦀️.rs"]
````
Replace:
````
#[path="🪄️width-profile/🦀️.rs"]
pub mod width_profile_section;
#[path="🎚️transform/🦀️.rs"]
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
    tree.build()
}
````
Replace:
````
    if let [layer] = selected.as_slice() {
        if let Some(stroke) = layer_base(layer).attributes.stroke.as_ref() {
            let stops: Vec<_> = stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
            let id = layer_base(layer).id.to_string_owner();
            let disabled = semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, &id);
            let mut items: Vec<Option<BuiltNode>> = width_profile_section::width_profile_items(&id, &stops, disabled, labels)?.into_iter().map(Some).collect();
            let total = items.len();
            tree = tree.window_indexed_section(windows, "drawing-inspector.width-profile", Some(ui::Label(text(labels.width_profile.as_str())?)), true, total, |index| items.get_mut(index).and_then(Option::take).ok_or_else(error))?;
        }
    }
    tree.build()
}
````

**`E/🗣️terminology/🦀️.rs`**

Find:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
````
Replace:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
        width_profile: native_en "Width Profile", native_de "Breitenprofil", reuse_en "Width Profile", reuse_de "Breitenprofil";
        width_stop: native_en "Width Point", native_de "Breitenpunkt", reuse_en "Width Point", reuse_de "Breitenpunkt";
        width_position: native_en "Position (%)", native_de "Position (%)", reuse_en "Position (%)", reuse_de "Position (%)";
        width_left: native_en "Left Width", native_de "Breite links", reuse_en "Left Width", reuse_de "Breite links";
        width_right: native_en "Right Width", native_de "Breite rechts", reuse_en "Right Width", reuse_de "Breite rechts";
        width_stop_add: native_en "Add Width Point", native_de "Breitenpunkt hinzufügen", reuse_en "Add Width Point", reuse_de "Breitenpunkt hinzufügen";
        width_remove: native_en "Remove Width Point", native_de "Breitenpunkt entfernen", reuse_en "Remove Width Point", reuse_de "Breitenpunkt entfernen";
        width_reset: native_en "Reset Width", native_de "Breite zurücksetzen", reuse_en "Reset Width", reuse_de "Breite zurücksetzen";
````

**`S/🧬️schema/📢️fault-notices/🦀️.rs`**

Find:
````
            ("drawing.path.select-a-path-to-edit",
````
Replace:
````
            ("drawing.input.width-profile", LocalizedLabel::native("Enter a position from 0 to 100 percent and widths of zero or more.", "Gib eine Position von 0 bis 100 Prozent und Breiten ab null ein.")),
            ("drawing.stroke.dash-budget", LocalizedLabel::native("The dashes are too fine for this path. Make the dashes or gaps longer.", "Die Striche sind für diesen Pfad zu fein. Verlängere Striche oder Lücken.")),
            ("drawing.stroke.invalid-dash", LocalizedLabel::native("These dash lengths are not allowed. Use lengths of zero or more.", "Diese Strichlängen sind nicht zulässig. Verwende Längen ab null.")),
            ("drawing.stroke.width-profile-needs-a-stroke", LocalizedLabel::native("Give the layer a stroke before changing its width.", "Gib der Ebene eine Kontur, bevor du ihre Breite änderst.")),
            ("drawing.stroke.width-stop-missing", LocalizedLabel::native("This width point no longer exists.", "Diesen Breitenpunkt gibt es nicht mehr.")),
            ("drawing.path.select-a-path-to-edit",
````

**`G/🪄️width-profile/🦀️.rs`**

Find:
````
/// 🧱️ The most stops one profile holds.
pub const MAXIMUM_WIDTH_STOPS: usize = 64;
````
Replace:
````
pub use semio_s_artifact_draw_drawing_model::{stroke::MAXIMUM_WIDTH_STOPS, WidthStop};
````

**`G/🪄️width-profile/🦀️.rs`**

Find:
````
/// 🎚️ The width at the arc-length fraction `at`: `left` and `right` of the travel direction as factors of half the stroke width.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct WidthStop {
    pub at: f64,
    pub left: f64,
    pub right: f64,
}
````
Replace:
````
````

## Later: batch 5

Live corners; command `setPathCorners` `{ layerId, index?, radius }`, no shortcut.

`layer_to_path_segments` answers the rounded outline (§3). Raw means `path.segments`.

| Caller | Reads |
|---|---|
| `G/🦀️.rs:271` (bounds) | rounded |
| width grab, width overlay | rounded: the stroke is painted there |
| `E/…/🎛️edit-selection/🦀️.rs:78` (shapes to path) | either: shapes have no corners; the new body gets `corners: None` |
| `…/🧵️region-job/🦀️.rs:74` (Boolean, outline, offset) | rounded |
| `…/🧽️erase/🦀️.rs:81` | rounded; the result is baked, `corners: None` |
| `…/📉️simplify`, `…/🪡️paths:68` | raw, radii carried (§3) |
| canvas window node handles and point drag | raw, below |

`IDENTITY` in §3 is the parent constant `🧵️region-job/🦀️.rs:36`, which `📉️simplify` imports with `use super::*` and already uses at its line 47.

Scene preparation rounds one edge or corner per turn. Plain copies are charged like their neighbours in `SC/📋️prepare/🦀️.rs` (`scene_vector_slot` :276-278, `work.vec_push` :376, one `Ok(true)` per turn :417). `RoundingJob` cannot charge from inside, so `scene_charge` books a bound first: `start_bytes` = 512 per segment (one edge, up to 4 cubic pieces of 64 bytes, and copies); a sampling or fitting step 4096 (`4 * 64 + 1` lengths of 8 bytes, or three 65-point tables); emitting a contour adds `2 * (result + 2 edges + 8 corners + 4)` segments. Sampling is one edge per turn, fitting one corner per turn, emitting one linear pass per contour.

**`G/🦀️.rs`**

Find:
````
        DrawingLayerNode::Path(path) => path.segments.iter().cloned().collect(),
````
Replace:
````
        DrawingLayerNode::Path(path) => path_outline(path),
````

**`G/🦀️.rs`**

Find:
````
pub fn layer_to_path_segments(
````
Replace:
````
/// 🔘️ What a path paints and covers: its segments with live corners applied.
pub fn path_outline(path: &semio_s_artifact_draw_drawing_model::DrawingPathBody) -> Vec<PathSegment> {
    let segments: Vec<PathSegment> = path.segments.iter().cloned().collect();
    match &path.corners {
        Some(list) => corner_rounding::round_corners(&segments, &list.iter().copied().collect::<Vec<_>>()).segments,
        None => segments,
    }
}

pub fn layer_to_path_segments(
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
````
Replace:
````
use semio_s_artifact_draw_drawing_geometry::corner_rounding::{adopt_corners, Corner};
use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
/// 🛤️ A path layer carrying `base` and `segments`.
````
Replace:
````
const UNMOVED: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 🔘️ The authored radii of a path layer.
pub fn corners_of(layer: &DrawingLayerNode) -> Vec<Corner> {
    match layer { DrawingLayerNode::Path(path) => path.corners.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default(), _ => Vec::new() }
}

/// 🔘️ A path layer carrying `base`, `segments` and the radii.
pub fn path_layer_with(base: DrawingLayerBase, segments: Vec<PathSegment>, corners: Vec<Corner>) -> DrawingLayerNode {
    DrawingLayerNode::Path(DrawingPathBody { base, corners: (!corners.is_empty()).then(|| corners.into_iter().collect()), segments: segments.into_iter().collect() })
}

/// 🛤️ A path layer carrying `base` and `segments`.
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
    let segments = layer_to_path_segments(layer);
    if segments.is_empty()
````
Replace:
````
    let segments = match layer { DrawingLayerNode::Path(path) => path.segments.iter().cloned().collect(), _ => layer_to_path_segments(layer) };
    if segments.is_empty()
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
    let mut paths = Vec::with_capacity(targets.len());
````
Replace:
````
    let mut paths = Vec::with_capacity(targets.len());
    let mut radii = Vec::with_capacity(targets.len());
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
        paths.push(if ordinal == 0 { segments } else { transform_path_by_matrix(&segments, multiply(into, source.world)) });
````
Replace:
````
        let matrix = if ordinal == 0 { UNMOVED } else { multiply(into, source.world) };
        radii.push((segments.clone(), corners_of(source.layer), matrix));
        paths.push(if ordinal == 0 { segments } else { transform_path_by_matrix(&segments, matrix) });
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
    mutations.push(create(target.parent_id.as_deref(), target.index, path_layer(base, segments)));
````
Replace:
````
    let sources: Vec<_> = radii.iter().map(|(segments, corners, matrix)| (segments.as_slice(), corners.as_slice(), *matrix)).collect();
    let corners = adopt_corners(&sources, &segments);
    mutations.push(create(target.parent_id.as_deref(), target.index, path_layer_with(base, segments, corners)));
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
    let mut mutations = vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), kept.into())];
````
Replace:
````
    let before: Vec<PathSegment> = path.segments.iter().cloned().collect();
    let radii = corners_of(source.layer);
    let carried = |piece: &[PathSegment]| adopt_corners(&[(before.as_slice(), radii.as_slice(), UNMOVED)], piece);
    let corners = carried(&kept);
    let mut mutations = vec![semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(path.base.id.clone(), kept.into(), (!corners.is_empty()).then(|| corners.into_iter().collect()))];
````

**`E/🎮️commands/🎛️edit-selection/🪡️paths/🦀️.rs`**

Find:
````
        mutations.push(create(source.parent_id.as_deref(), source.index + 1 + ordinal, path_layer(base, segments)));
````
Replace:
````
        let corners = carried(&segments);
        mutations.push(create(source.parent_id.as_deref(), source.index + 1 + ordinal, path_layer_with(base, segments, corners)));
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/📉️simplify/🦀️.rs`**

Find:
````
use super::*;
````
Replace:
````
use super::*;
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::paths::{corners_of, path_layer_with};
use semio_s_artifact_draw_drawing_geometry::corner_rounding::adopt_corners;
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/📉️simplify/🦀️.rs`**

Find:
````
        let DrawingLayerNode::Path(_) = source.layer else { continue };
        let segments = transform_path_by_matrix(&layer_to_path_segments(source.layer), IDENTITY);
````
Replace:
````
        let DrawingLayerNode::Path(path) = source.layer else { continue };
        let segments = transform_path_by_matrix(&path.segments.iter().cloned().collect::<Vec<_>>(), IDENTITY);
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/📉️simplify/🦀️.rs`**

Find:
````
        order.insert(&source.parent_id, index, path_layer(layer_base(source.layer).clone(), segments.clone()), &mut mutations);
````
Replace:
````
        let raw: Vec<PathSegment> = match source.layer { DrawingLayerNode::Path(path) => path.segments.iter().cloned().collect(), _ => Vec::new() };
        let corners = adopt_corners(&[(raw.as_slice(), corners_of(source.layer).as_slice(), IDENTITY)], segments);
        order.insert(&source.parent_id, index, path_layer_with(layer_base(source.layer).clone(), segments.clone(), corners), &mut mutations);
````

**`E/🎮️commands/✂️delete-selection/🦀️.rs`**

Find:
````
let segments=edit_path(&path.segments,&PathEdit::DeletePoints {points:refs}).map_err(Fault::from)?;
````
Replace:
````
let edit=PathEdit::DeletePoints {points:refs};
                let segments=edit_path(&path.segments,&edit).map_err(Fault::from)?;
                let corners=semio_s_artifact_draw_drawing_geometry::corner_rounding::remap(&path.segments.iter().cloned().collect::<Vec<_>>(),&path.corners.as_ref().map(|list|list.iter().copied().collect::<Vec<_>>()).unwrap_or_default(),&edit).map_err(Fault::from)?;
````

**`E/🎮️commands/✂️delete-selection/🦀️.rs`**

Find:
````
update_path_geometry(base.id.clone(),segments.into())
````
Replace:
````
update_path_geometry(base.id.clone(),segments.into(),(!corners.is_empty()).then(||corners.into_iter().collect()))
````

**`E/🎮️commands/✏️edit-path/🦀️.rs`**

Find:
````
/// 📍️ Moves the selected points
````
Replace:
````
/// 🔘️ The radii of `path` after `edit`, `None` when none is left.
fn carried(path: &semio_s_artifact_draw_drawing_model::DrawingPathBody, edit: &PathEdit) -> Result<Option<semio_framework_value_persistent::list::PagedList<semio_s_artifact_draw_drawing_model::DrawingCorner, {usize::MAX}>>, Fault> {
    let before: Vec<PathSegment> = path.segments.iter().cloned().collect();
    let corners: Vec<_> = path.corners.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
    let next = semio_s_artifact_draw_drawing_geometry::corner_rounding::remap(&before, &corners, edit).map_err(Fault::from)?;
    Ok((!next.is_empty()).then(|| next.into_iter().collect()))
}

/// 📍️ Moves the selected points
````

**`E/🎮️commands/✏️edit-path/🦀️.rs`**

Find:
````
update_path_geometry(path.base.id.clone(), segments.into())]);
````
Replace:
````
update_path_geometry(path.base.id.clone(), segments.into(), carried(path, &payload.edit)?)]);
````

**`E/🎮️commands/✏️edit-path/🦀️.rs`**

Find:
````
let segments = edit_path(&path.segments, &PathEdit::Nodes { indices, mode }).map_err(Fault::from)?;
````
Replace:
````
let edit = PathEdit::Nodes { indices, mode };
        let segments = edit_path(&path.segments, &edit).map_err(Fault::from)?;
````

**`E/🎮️commands/✏️edit-path/🦀️.rs`**

Find:
````
update_path_geometry(path.base.id.clone(), segments.into()));
````
Replace:
````
update_path_geometry(path.base.id.clone(), segments.into(), carried(path, &edit)?));
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_geometry::shape_path_segment;
````
Replace:
````
use semio_s_artifact_draw_drawing_geometry::shape_path_segment;
use semio_s_artifact_draw_drawing_geometry::corner_rounding::RoundingJob;
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
 at:usize,stroke_at:usize,
````
Replace:
````
 rounding:Option<RoundingJob>,rounded:Vec<PathSegment>,rounding_source:Vec<PathSegment>,rounding_corners:Vec<semio_s_artifact_draw_drawing_geometry::corner_rounding::Corner>,at:usize,stroke_at:usize,
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
Ok(Self{limits,frames:[Frame::EMPTY;33],
````
Replace:
````
Ok(Self{rounding:None,rounded:Vec::new(),rounding_source:Vec::new(),rounding_corners:Vec::new(),limits,frames:[Frame::EMPTY;33],
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
self.layers+=1;self.at=0;
````
Replace:
````
self.layers+=1;self.rounding=None;self.rounded.clear();self.rounding_source.clear();self.rounding_corners.clear();self.at=0;
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
    let next=match self.layer(document)?{DrawingLayerNode::Path(p)=>p.segments.get(self.at).cloned(),
````
Replace:
````
    if let DrawingLayerNode::Path(p)=self.layer(document)?{if let Some(list)=p.corners.as_ref(){if self.rounded.is_empty()&&!p.segments.is_empty(){
     if self.rounding.is_none(){
      if let Some(next)=p.segments.get(self.rounding_source.len()){if self.rounding_source.len()>=self.limits.max_segments{return Err(preparation_invalid("Scene segment limit exceeded"));}if !scene_vector_slot(&mut self.rounding_source,work,effect)?{return Ok(false);}work.vec_push(&mut self.rounding_source,next.clone()).map_err(|(error,_)|preparation_invalid(error))?;return Ok(true);}
      if let Some(next)=list.get(self.rounding_corners.len()){if !scene_vector_slot(&mut self.rounding_corners,work,effect)?{return Ok(false);}work.vec_push(&mut self.rounding_corners,*next).map_err(|(error,_)|preparation_invalid(error))?;return Ok(true);}
     }
     if !work.can_step(){return Ok(false);}
     match self.rounding.as_mut(){
      None=>{if !scene_charge(RoundingJob::start_bytes(self.rounding_source.len()),work)?{return Ok(false);}self.rounding=Some(RoundingJob::new(&self.rounding_source,&self.rounding_corners));}
      Some(job)=>{if !scene_charge(job.next_bytes(),work)?{return Ok(false);}if !job.is_sampled(){job.sample(1);}else if job.advance(1){if let Some(job)=self.rounding.take(){self.rounded=job.finish().segments;}}}
     }
     return Ok(true);
    }}}
    let next=match self.layer(document)?{DrawingLayerNode::Path(p)=>if p.corners.is_some(){self.rounded.get(self.at).cloned()}else{p.segments.get(self.at).cloned()},
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
pub struct DocumentSceneOwners{node:Option<DocumentSceneNode>,
````
Replace:
````
pub struct DocumentSceneOwners{rounding:Option<RoundingJob>,rounded:Vec<PathSegment>,rounding_source:Vec<PathSegment>,rounding_corners:Vec<semio_s_artifact_draw_drawing_geometry::corner_rounding::Corner>,node:Option<DocumentSceneNode>,
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
DocumentSceneOwners{node:self.node,
````
Replace:
````
DocumentSceneOwners{rounding:self.rounding,rounded:self.rounded,rounding_source:self.rounding_source,rounding_corners:self.rounding_corners,node:self.node,
````

**`SC/📋️prepare/🦀️.rs`**

Find:
````
fn scene_vector_slot<T>(
````
Replace:
````
/// 🎟️ Charges an upper bound for a kernel that allocates on its own, before it runs.
fn scene_charge(bytes:usize,work:&mut semio_framework_2d_text_font::work::RetainedWorkLedger)->Result<bool,DocumentSceneError>{let child=work.child_grant();if child.maximum_items==0||child.maximum_capacity_bytes<bytes||child.maximum_copy_bytes<bytes{work.require_child(RetirementDemand{copy_bytes:bytes,capacity_bytes:bytes,release_bytes:0,depth:1}).map_err(preparation_invalid)?;return Ok(false);}work.consume_child(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:bytes,released_bytes:0}).map_err(preparation_invalid)?;Ok(true)}
fn scene_vector_slot<T>(
````

**`SC/📋️prepare/🎟️owned/🟦️.ts`**

Find:
````
if(layer.kind==="path")return layer.segments.length;
````
Replace:
````
if(layer.kind==="path")return layer.corners?rounded().length:layer.segments.length;
````

**`SC/📋️prepare/🎟️owned/🟦️.ts`**

Find:
````
if(layer.kind==="path"){const value=layer.segments[at];return value===undefined?undefined:segment(value);}
````
Replace:
````
if(layer.kind==="path"){if(layer.corners)return rounded()[at];const value=layer.segments[at];return value===undefined?undefined:segment(value);}
````

**`SC/📋️prepare/🎟️owned/🟦️.ts`**

Find:
````
this.segments=new AuthoredRows(
````
Replace:
````
let outline:ReturnType<typeof roundCorners>["segments"]|null=null;const rounded=()=>{const layer=source.layer() as Extract<ReturnType<typeof source.layer>,{kind:"path"}>;return outline??=roundCorners(layer.segments.map(segment),layer.corners!.map(corner=>({index:corner.index,radius:binary64Value(corner.radius)}))).segments;};this.segments=new AuthoredRows(
````

**`SC/🔑️keys/🦀️.rs`**

Find:
````
DrawingLayerNode::Path(path)=>{geometry.word(1);
````
Replace:
````
DrawingLayerNode::Path(path)=>{geometry.word(1);geometry.debug(&path.corners);
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    let mut scene_nodes=match plan{
````
Replace:
````
    let mut raw_moved=std::collections::BTreeMap::<String,Vec<PathSegment>>::new();
    let mut scene_nodes=match plan{
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
if let Ok(segments)=semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(node.segments.iter(),&points,node.transform,movement.delta) {node.segments=std::borrow::Cow::Owned(segments);}
````
Replace:
````
let path=match semio_s_artifact_draw_drawing_model::find_drawing_layer(document,node.id) {Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path))=>Some(path),_=>None};
            let raw:Vec<PathSegment>=match path {Some(path)=>path.segments.iter().cloned().collect(),None=>node.segments.iter().cloned().collect()};
            if let Ok(segments)=semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(raw.iter(),&points,node.transform,movement.delta) {
                let corners:Vec<_>=path.and_then(|path|path.corners.as_ref()).map(|list|list.iter().copied().collect()).unwrap_or_default();
                node.segments=std::borrow::Cow::Owned(semio_s_artifact_draw_drawing_geometry::corner_rounding::round_corners(&segments,&corners).segments);
                raw_moved.insert(node.id.to_string(),segments);
            }
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
for (index,segment) in node.segments.iter().enumerate() {
````
Replace:
````
let raw:Vec<PathSegment>=raw_moved.get(node.id).cloned().unwrap_or_else(||match semio_s_artifact_draw_drawing_model::find_drawing_layer(document,&node.id) {Some(semio_s_artifact_draw_drawing_model::DrawingLayerNode::Path(path))=>path.segments.iter().cloned().collect(),_=>Vec::new()});
            for (index,segment) in raw.iter().enumerate() {
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .action_interactive_job("editFill", semio_plugin::InteractiveJobClassification::Migrated)
````
Replace:
````
            .action_interactive_job("editFill", semio_plugin::InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::bounded_catalog("setPathCorners", LocalizedLabel::native("Set Corner Radius", "Eckenradius setzen"), "document", ActionKind::Mutation)
                .describe(LocalizedLabel::native(
                    "Rounds one corner of an unlocked path, or all its corners, with a radius in one undoable step; radius zero removes the rounding.",
                    "Rundet eine Ecke eines entsperrten Pfads oder alle seine Ecken mit einem Radius in einem rückgängig machbaren Schritt; der Radius null entfernt die Rundung.",
                ))
                .use_when(["round the corners", "set the corner radius", "remove the rounding"])
                .with_args([semio_plugin::ActionArgDef::text("layerId", LocalizedLabel::native("Path", "Pfad")).required(), semio_plugin::ActionArgDef::number("index", LocalizedLabel::native("Corner", "Ecke")), semio_plugin::ActionArgDef::number("radius", LocalizedLabel::native("Radius", "Radius")).required()]))
            .action_interactive_job("setPathCorners", semio_plugin::InteractiveJobClassification::Migrated)
````

**`E/🌉️args-bridge/🦀️.rs`**

Find:
````
        "editPath" | "editFill" => {
````
Replace:
````
        "setPathCorners" => {
            if let Some(value) = entries.remove("value") {
                let number = value.as_str().and_then(|text| text.trim().parse::<f64>().ok()).or_else(|| value.as_f64()).filter(|number| number.is_finite()).ok_or_else(|| invalid_args(action, "expected a finite radius"))?;
                entries.insert("radius".into(), normalize_numbers(number.to_value()));
            }
        }
        "editPath" | "editFill" => {
````

**`E/🧾️bounded-commands/🦀️.rs`**

Find:
````
    "editPath",
````
Replace:
````
    "editPath",
    "setPathCorners",
````

**`E/🧾️bounded-commands/🦀️.rs`**

Find:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
````
Replace:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setPathCorners", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
````

**`E/🔏️proof-catalogs/🦀️.rs`**

Find:
````
"editFill", "editPath", 
````
Replace:
````
"editFill", "editPath", "setPathCorners", 
````

**`G/🦀️.rs`**

Find:
````
#[path = "🎛️handles/🦀️.rs"]
````
Replace:
````
#[path = "🔘️corner-rounding/🦀️.rs"]
pub mod corner_rounding;
#[path = "🎛️handles/🦀️.rs"]
````

**`E/🎮️commands/🪜️commands-2/🦀️.rs`**

Find:
````
#[path = "../✏️edit-path/🦀️.rs"]
pub mod edit_path;
````
Replace:
````
#[path = "../🔘️set-path-corners/🦀️.rs"]
pub mod set_path_corners;
#[path = "../✏️edit-path/🦀️.rs"]
pub mod edit_path;
````

**`E/🎮️commands/🦀️.rs`**

Find:
````
editor_commands_2::{
````
Replace:
````
editor_commands_2::{set_path_corners, 
````

**`E/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_commands::{copy_style, paste_style};
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_commands::{copy_style, paste_style};
use semio_s_artifact_draw_drawing_editor_commands::set_path_corners;
````

**`E/🦀️.rs`**

Find:
````
    }
}

// 🧷️ `app_commands!`
````
Replace:
````
        "setPathCorners" as "set-path-corners" => set_path_corners::SetPathCorners,
    }
}

// 🧷️ `app_commands!`
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
        DrawingCommand::ErasePaths(
````
Replace:
````
        DrawingCommand::SetPathCorners(semio_s_artifact_draw_drawing_editor_commands::set_path_corners::SetPathCorners { layer_id: "a".into(), index: Some(1), radius: 2.0 }),
        DrawingCommand::ErasePaths(
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
        "edit-fill",
````
Replace:
````
        "edit-fill",
        "set-path-corners",
````

**`E/🗣️terminology/🦀️.rs`**

Find:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
````
Replace:
````
        offset_corners: native_en "Corners", native_de "Ecken", reuse_en "Corners", reuse_de "Ecken";
        corner_radius_all: native_en "Round All Corners", native_de "Alle Ecken abrunden", reuse_en "Round All Corners", reuse_de "Alle Ecken abrunden";
````

**`S/🧬️schema/📢️fault-notices/🦀️.rs`**

Find:
````
            ("drawing.path.select-a-path-to-edit",
````
Replace:
````
            ("drawing.input.radius", LocalizedLabel::native("Enter a radius of zero or more.", "Gib einen Radius ab null ein.")),
            ("drawing.path.corner-missing", LocalizedLabel::native("There is no corner here to round.", "Hier gibt es keine Ecke zum Runden.")),
            ("drawing.path.select-a-path-to-edit",
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
pub fn node_row(
````
Replace:
````
/// 🔘️ The radius field of one corner, or of all corners when `vertex` is `None`.
fn corner_row(layer_id: &(impl std::fmt::Display + ?Sized), vertex: Option<usize>, authored: f64, disabled: bool, labels: &DrawingPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let id = vertex.map_or_else(|| format!("{ROOT}.corners.all"), |index| format!("{ROOT}.corners.{index}"));
    let name = vertex.map_or_else(|| labels.corner_radius_all.as_str().to_owned(), |index| format!("{} {}", labels.corner_radius.as_str(), index + 1));
    let args = match vertex {
        Some(index) => ui_value_map([("index", ui_value_number(index as f64)), ("layerId", ui_value_text(layer_id)?)])?,
        None => ui_value_map([("layerId", ui_value_text(layer_id)?)])?,
    };
    let (action, args) = drawing_play_action("setPathCorners", Some(args))?;
    ui::input(InputKind::Number).value(text(&authored.to_string())?).min(0.0).step(1.0).commit(text("blur")?).disabled(disabled)
        .try_id(&id).map_err(|_| error())?.try_label(name.as_str()).map_err(|_| error())?
        .try_on_with(Trigger::Commit, action, args.ok_or_else(error)?).map_err(|_| error())?.try_build().map_err(|_| error())
}

pub fn node_row(
````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
            tree = tree.window_section(windows, "drawing-inspector.nodes", Some(ui::Label(text(labels.nodes.as_str())?)), true, &nodes, |(index, segment)| node_row(&path.base.id, *index, segment, joins[*index], disabled, labels))?;
````
Replace:
````
            tree = tree.window_section(windows, "drawing-inspector.nodes", Some(ui::Label(text(labels.nodes.as_str())?)), true, &nodes, |(index, segment)| node_row(&path.base.id, *index, segment, joins[*index], disabled, labels))?;
            let segments: Vec<PathSegment> = path.segments.iter().cloned().collect();
            let roundable = semio_s_artifact_draw_drawing_geometry::corner_rounding::corner_vertices(&segments);
            if !roundable.is_empty() {
                let rows: Vec<Option<usize>> = std::iter::once(None).chain(roundable.into_iter().map(Some)).collect();
                tree = tree.window_section(windows, "drawing-inspector.corners", Some(ui::Label(text(labels.corner_radius.as_str())?)), true, &rows, |vertex| {
                    let authored = vertex.and_then(|index| path.corners.as_ref().and_then(|list| list.iter().find(|corner| corner.index == index))).map_or(0.0, |corner| corner.radius);
                    corner_row(&path.base.id, *vertex, authored, disabled, labels)
                })?;
            }
````

**`G/🔘️corner-rounding/🦀️.rs`**

Find:
````
/// 🔘️ One rounded anchor, named by the ordinal of the segment ending there; the start of a contour is its move.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Corner {
    pub index: usize,
    pub radius: f64,
}
````
Replace:
````
pub use semio_s_artifact_draw_drawing_model::DrawingCorner as Corner;
````

**`G/🎛️handles/🧵️text-path/🦀️.rs`**

Find:
````
DrawingLayerNode::Path(layer) => (layer.segments.iter().cloned().collect(), &layer.base),
````
Replace:
````
DrawingLayerNode::Path(layer) => (crate::path_outline(layer), &layer.base),
````

**`E/🎮️commands/🎛️edit-selection/🔤️glyph-outline/🦀️.rs`**

Find:
````
Some(DrawingLayerNode::Path(path)) => path.segments.iter().cloned().collect(),
````
Replace:
````
Some(DrawingLayerNode::Path(path)) => semio_s_artifact_draw_drawing_geometry::path_outline(path),
````

**`SC/🧵️mounted/🚧️excess/🦀️.rs`**

Find:
````
DrawingLayerNode::Path(path) => segments += path.segments.len(),
````
Replace:
````
DrawingLayerNode::Path(path) => segments += path.segments.len() + path.corners.as_ref().map_or(0, |list| 8 * list.len()),
````

**`SC/🧵️mounted/📐artboard-work/🦀️.rs`**

Find:
````
    segment: usize, pen: [f64;2], origin: [f64;2], has_bounds: bool,
````
Replace:
````
    segment: usize, pen: [f64;2], origin: [f64;2], has_bounds: bool,
    rounding: Option<semio_s_artifact_draw_drawing_geometry::corner_rounding::RoundingJob>, outline: Vec<PathSegment>,
````

**`SC/🧵️mounted/📐artboard-work/🦀️.rs`**

Find:
````
self.segment = 0; self.pen = [0.0;2]; self.origin = [0.0;2]; self.has_bounds = false;
````
Replace:
````
self.segment = 0; self.pen = [0.0;2]; self.origin = [0.0;2]; self.has_bounds = false; self.rounding = None; self.outline = Vec::new();
````

**`SC/🧵️mounted/📐artboard-work/🦀️.rs`**

Find:
````
            Some(DrawingLayerNode::Path(path)) => {
````
Replace:
````
            Some(DrawingLayerNode::Path(path)) if path.corners.is_some() => {
                if let Some(job) = self.rounding.as_mut() {
                    if !job.is_sampled() { job.sample(1); } else if job.advance(1) {
                        if let Some(job) = self.rounding.take() { self.outline = job.finish().segments; }
                        if self.outline.is_empty() { self.next_layer(); }
                    }
                } else if self.outline.is_empty() {
                    let segments: Vec<PathSegment> = path.segments.iter().cloned().collect();
                    let corners: Vec<_> = path.corners.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
                    self.rounding = Some(semio_s_artifact_draw_drawing_geometry::corner_rounding::RoundingJob::new(&segments, &corners));
                } else if let Some(segment) = self.outline.get(self.segment).cloned() {
                    self.path_segment(&segment,drawing_transform_to_matrix(&path.base.transform));
                } else {
                    self.next_layer();
                }
            }
            Some(DrawingLayerNode::Path(path)) => {
````

**`SC/🧵️mounted/📐artboard-work/🦀️.rs`**

Find:
````
segment: 0, pen: [0.0;2], origin: [0.0;2], has_bounds: false, max_x: 0.0, max_y: 0.0 }
````
Replace:
````
segment: 0, pen: [0.0;2], origin: [0.0;2], has_bounds: false, rounding: None, outline: Vec::new(), max_x: 0.0, max_y: 0.0 }
````

## Later: for the shared-pages conversion

The new code reaches layers only through `find_drawing_layer`, `layer_base`, `layer_chain`, `layer_world_matrix`, `drawing_layer_is_locked` and `placed`; it clones neither the layer list nor the document, and neither does any code in this plan. No use of `document.layers` or `group.children` is left to list.

Places that change more than one layer in one step:

| Place | Layers |
|---|---|
| `🪡️paths` `merge` (join, combine) | deletes every source, creates one |
| `🪡️paths` `separate` (cut, release) | updates one, creates the pieces; `release` and `scissors` do so per selected layer |
| `…/📉️simplify` `publish` | every selected path |
| `✂️delete-selection` | every path with selected points |
| `✏️edit-path` `selected_nodes` | every path with selected anchors |
| `…/🧵️region-job` (outline stroke, offset incl. `↔️parallel`, eraser, Boolean flatten) | per selected layer: inserts, replaces or deletes |

Set corners and edit width profile change one layer.

## Later: not expressed as edits
| What | Why |
|---|---|
| Per-consumer assertions of the shared width row | they need the mounted modules of batch 4; the tests are not written |
| Inspector tree fixtures that compare whole trees | which ones gain the width and corner rows shows only in a test run |
| The type, schema, codec and store changes of batches 4 and 5 | they are `🧵️plan-width-profile.md` and `🧵️plan-corners.md` |

# 🧵️ Edit plan: regions (package 1)

> Adapted 2026-12-23 for the crate split (files, anchors and crate paths only): `fitting` moved to `geometry-base`; the root-free modules mount there; `knife`, `width_profile`, `curvature`, `parallel`, `divide`, `face_picking` and `blob_merge` are the `geometry-tools` crate (list `geometry-tools`).

Status: design and new unmounted modules only. Nothing was compiled or run. Paths: `E`, `S`, `G`, `CP` as in `🧵️paths-tools-design.md`.
Every "Find" text occurred exactly once when this plan was generated; re-read before applying. Apply in the order given: A (mount), B (pathfinder), D (tools), E (checks); select same is list `select-same`.

## Decisions
- Pathfinder ids are `divideShapes`, `trimShapes`, `mergeShapes`, `cropShapes` (bare `merge`/`crop` collide with layer and image words). No shortcuts.
- Tools and free keys: knife `c`, shape builder `shift+m`, blob brush `shift+b` (no hit for any of the three in the draw manifest or as a framework default). The curvature tool also claimed `c`; the knife keeps it and curvature moves.
- Knife, shape builder and blob brush follow the eraser: the gesture records a trail, commits nothing itself and queues one cancellable region command (`knifePaths`, `buildShapes`, `blobPaint`), so each gesture is one undo step.
- Knife: selected paths and shapes, or every shown and unlocked one crossed when nothing is selected. Shift makes the trail a straight line.
- The context menu groups stay unchanged (accepted).
- Divide, trim, merge and crop keep the strokes of their sources.
- Live Boolean operands: today `delete-layer` (and so `editSelection` delete) removes the layer only and leaves the Boolean's child id dangling; its render and flatten then fail with a missing-operand error. Divide, trim, merge, crop, shape builder, knife and blob therefore refuse (`drawing.boolean.operand-in-use`) when a layer they would delete or reshape is an operand.

## Rotated view
- The three tools never convert screen coordinates themselves. Their points are `DrawingPointer::world` and the paint samples, which `CP` already takes from the one shared conversion `canvas_point_to_world` (`CP/🎯️tool-context`). The session that builds rotation changes that function to the full inverse view matrix; no edit below touches zoom or offset.
- Pixel tolerances: the sample spacing and the shape-builder `spacing` come from `DrawingSession::threshold()`, which must stay divided by the view scale only. Knife epsilons are relative to document coordinates.
- Previews are overlay records in document coordinates with an identity transform, so the canvas places them through the view matrix. Do not build them from screen points.
- Blob "bounds touch" and Shift on the knife are in document axes. Shift only straightens the trail to its two ends.
- Each of `🔪️knife`, `🧩️face-picking` and `🫧️blob-merge` has a `view` fixture row (rotation 53.13°, zoom 5) asserted by both languages.

## Argument limit
The arguments travel as a JSON public invocation, priced against the tool's `max_raw_wire_bytes` = 65,536 (`⚛️reactor/🏃️runtime/🧰️ops/🛡️wire-limits/🦀️.rs:199`; body cap 262,144). A shortest round-trip double can take 24 bytes, and JavaScript writes small ones without exponent with up to 25, so `release_trail` rounds every number to 1/1000 document unit: at most 0.016 px at the largest zoom (32). A rounded number below 10¹² takes at most 17 bytes, a node `[x,y,r],` at most 3·17+5 = 56, a point `[x,y],` 2·17+4 = 38. 768 nodes are at most 43,008 bytes and 1,024 points 38,912; with the command envelope (under 512) and 64 ids of 80 bytes (5,120) both stay under 49,000. Values: 768·4 = 3,072 and 1,024·3 = 3,072, under the tool's 4,096 decoded items. The DispatchAction-to-JSON step on the host was not traced line by line.

## Worst turns
`CutJob` bounds one turn to about `KNIFE_TURN` = 20,000 elementary tests, overshot by one unit of less than 16,000 (a winding slice of 4,096 sides, a node search or a graph pass). The capacities bound the whole job: 1,024 trail points and crossings, 4,096 edges, 65,536 root searches, 4 M segment pairs, 400 M winding tests. `CutJob::new` is one linear pass. `progress()` is available, but the region step only has static preview labels.

## A. Mount the modules

`similarity` is mounted by list `select-same`, which `blob_merge` needs too.

## B. Pathfinder

**`E/🎮️commands/🎛️edit-selection/🧬️schema/🔣️.json`**

Find:
````
"invertSelection",

````
Replace:
````
"invertSelection",
        "divideShapes", "trimShapes", "mergeShapes", "cropShapes",

````

**`E/🛂️manifest/🦀️.rs`** — also extend `describe`/`use_when` of `editSelection` in both languages: divide, trim, merge or crop overlapping shapes; select everything with the same fill, stroke or type / überlappende Formen teilen, beschneiden oder zusammenführen; alles mit gleicher Füllung, Kontur oder gleichem Typ auswählen

Find:
````
                    semio_plugin::ActionArgOption::new("joinPaths", 
````
Replace:
````
                    semio_plugin::ActionArgOption::new("divideShapes", LocalizedLabel::native("Divide", "Teilen")),
                    semio_plugin::ActionArgOption::new("trimShapes", LocalizedLabel::native("Trim", "Überlappungen entfernen")),
                    semio_plugin::ActionArgOption::new("mergeShapes", LocalizedLabel::native("Merge", "Zusammenführen")),
                    semio_plugin::ActionArgOption::new("cropShapes", LocalizedLabel::native("Crop to Top Shape", "Auf oberste Form zuschneiden")),
                    semio_plugin::ActionArgOption::new("joinPaths", 
````

**`E/🗣️terminology/🦀️.rs`**

Find:
````
        invert_selection: native_en "Invert Selection", native_de "Auswahl umkehren", reuse_en "Invert Selection", reuse_de "Auswahl umkehren";

````
Replace:
````
        invert_selection: native_en "Invert Selection", native_de "Auswahl umkehren", reuse_en "Invert Selection", reuse_de "Auswahl umkehren";
        divide_shapes: native_en "Divide", native_de "Teilen", reuse_en "Divide", reuse_de "Teilen";
        trim_shapes: native_en "Trim", native_de "Überlappungen entfernen", reuse_en "Trim", reuse_de "Überlappungen entfernen";
        merge_shapes: native_en "Merge", native_de "Zusammenführen", reuse_en "Merge", reuse_de "Zusammenführen";
        crop_shapes: native_en "Crop to Top Shape", native_de "Auf oberste Form zuschneiden", reuse_en "Crop to Top Shape", reuse_de "Auf oberste Form zuschneiden";

````

**`E/🖱️context-menu/🦀️.rs`**

Find:
````
        "invertSelection" => labels.invert_selection.as_str(),

````
Replace:
````
        "invertSelection" => labels.invert_selection.as_str(),
        "divideShapes" => labels.divide_shapes.as_str(),
        "trimShapes" => labels.trim_shapes.as_str(),
        "mergeShapes" => labels.merge_shapes.as_str(),
        "cropShapes" => labels.crop_shapes.as_str(),

````

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
    actions.retain(|(operation,_)|eligibility.allows(operation));
````
Replace:
````
    actions.extend([("divideShapes",labels.divide_shapes),("trimShapes",labels.trim_shapes),("mergeShapes",labels.merge_shapes),("cropShapes",labels.crop_shapes)]);
    actions.retain(|(operation,_)|eligibility.allows(operation));
````

**`E/📌️panels/🔍️properties/🎬️actions/🦀️.rs`**

Find:
````
        if self.count==0||!self.complete{return false;}

````
Replace:
````
        if self.count==0||!self.complete{return false;}

````

**`E/📌️panels/🔍️properties/🎬️actions/🦀️.rs`**

Find:
````
            "flattenBoolean"=>self.booleans&&self.arrangeable,

````
Replace:
````
            "flattenBoolean"=>self.booleans&&self.arrangeable,
            "divideShapes"|"trimShapes"|"mergeShapes"|"cropShapes"=>self.geometric&&self.arrangeable&&self.same_parent&&self.count>=2,

````

**`E/📌️panels/🔍️properties/🎬️actions/🟦️.ts`**

Find:
````
 if(selection.count===0||!selection.complete)return false;

````
Replace:
````
 if(selection.count===0||!selection.complete)return false;

````

**`E/📌️panels/🔍️properties/🎬️actions/🟦️.ts`**

Find:
````
  case "flattenBoolean":return selection.booleans===true&&selection.arrangeable;

````
Replace:
````
  case "flattenBoolean":return selection.booleans===true&&selection.arrangeable;
  case "divideShapes":case "trimShapes":case "mergeShapes":case "cropShapes":return selection.geometric===true&&selection.arrangeable&&selection.sameParent&&selection.count>=2;

````

**`E/📌️panels/🔍️properties/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
        "flattenBoolean",

````
Replace:
````
        "flattenBoolean",
        "divideShapes", "trimShapes", "mergeShapes", "cropShapes",

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
#[path = "📉️simplify/🦀️.rs"]
mod simplify;

````
Replace:
````
#[path = "📉️simplify/🦀️.rs"]
mod simplify;
#[path = "✂️pathfinder/🦀️.rs"]
mod pathfinder;
#[path = "🔪️knife/🦀️.rs"]
mod knife;
#[path = "🫧️blob/🦀️.rs"]
mod blob;
#[path = "🧭️place/🦀️.rs"]
pub mod place;
#[path = "🧮️edit-limits/🦀️.rs"]
pub mod edit_limits;
use place::{groups, Draft, Planned, PLACED_LAYER_CAPACITY};

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
use crate::glyph_outline;

````
Replace:
````
use crate::glyph_outline;
use semio_s_artifact_draw_drawing_editor_commands::{blob_paint::BlobPaint, build_shapes::BuildShapes, knife_paths::KnifePaths};

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
    Simplify(simplify::Simplify),

````
Replace:
````
    Simplify(simplify::Simplify),
    Pathfinder(pathfinder::Pathfinder),
    Knife(knife::Knife),

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
if matches!(command, DrawingCommand::EditSelection(_) | DrawingCommand::FitArtboardToDrawing(_) | DrawingCommand::SetArtboardSize(_)) {
````
Replace:
````
if pathfinder::mode(command).is_none() && matches!(command, DrawingCommand::EditSelection(_) | DrawingCommand::FitArtboardToDrawing(_) | DrawingCommand::SetArtboardSize(_)) {
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
            self.ids = selected_drawing_layers(input.snapshot, &selected).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect();

````
Replace:
````
            let gathered = match command {
                DrawingCommand::KnifePaths(command) => Some(knife::gather(input.snapshot, command, &selected)?),
                DrawingCommand::BlobPaint(command) => Some(blob::gather(input.snapshot, command, &selected)?),
                _ => match pathfinder::mode(command) {
                    Some(mode) => Some(vec![(String::new(), Step::Pathfinder(pathfinder::gather(input.snapshot, command, mode, &selected, input.operation.app_instance_id, input.operation.canonical_base_revision)?))]),
                    None => None,
                },
            };
            if let Some(gathered) = gathered {
                if gathered.is_empty() {
                    self.complete = true;
                    return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
                }
                (self.ids, workspace.jobs) = gathered.into_iter().unzip();
                self.sources = match command {
                    DrawingCommand::BlobPaint(command) => blob::sources(input.snapshot, command, &selected),
                    DrawingCommand::KnifePaths(_) => self.ids.clone(),
                    _ => match workspace.jobs.first() { Some(Step::Pathfinder(job)) => job.sources().to_vec(), _ => Vec::new() },
                };
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "path-region-gather", preview: br#"{"en":"Reading paths","de":"Pfade werden gelesen"}"# });
            }
            self.ids = selected_drawing_layers(input.snapshot, &selected).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect();

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                Step::Glyphs(job) => (advance_glyphs(job, cx)?, br#"{"en":"Creating outlines","de":"Umrisse werden erzeugt"}"#),

````
Replace:
````
                Step::Pathfinder(job) => (job.advance(cx)?, br#"{"en":"Combining shapes","de":"Formen werden verrechnet"}"#),
                Step::Knife(job) => (job.advance(cx)?, br#"{"en":"Cutting","de":"Wird geschnitten"}"#),
                Step::Glyphs(job) => (advance_glyphs(job, cx)?, br#"{"en":"Creating outlines","de":"Umrisse werden erzeugt"}"#),

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
        let (mut texts, mut selected, mut region_ids, mut results) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());

````
Replace:
````
        if pathfinder::mode(command).is_some() || matches!(command, DrawingCommand::KnifePaths(_) | DrawingCommand::BlobPaint(_)) {
            let mut session = DrawingSession::new(crate::DRAWING_DEFAULT_UTILITY, &input.operation.authoring_seed);
            session.identity_cancel = Some(cx.cancel_token());
            let planned = session.with_identity_control(|control| match command {
                DrawingCommand::KnifePaths(_) => knife::publish(input.snapshot, &workspace.jobs, &input.operation, control),
                DrawingCommand::BlobPaint(command) => {
                    let fitted = match workspace.jobs.first() { Some(Step::Region(region)) => assemble_rings(&region.spans, &region.curves), _ => Vec::new() };
                    blob::publish(input.snapshot, command, &selected_ids(&command.ids, input), &self.sources, fitted, &input.operation, control)
                }
                _ => match workspace.jobs.first() { Some(Step::Pathfinder(job)) => job.publish(input.snapshot, &input.operation, control), _ => Ok(Planned::new(Vec::new())) },
            })?;
            cx.consume_fuel(session.identity_checkpoints.min(cx.fuel_remaining()));
            self.complete = true;
            if planned.drafts.is_empty() && planned.deleted.is_empty() { return Ok(ArtifactCommandWorkStep::Complete(Emit::default())); }
            if planned.drafts.len() > PLACED_LAYER_CAPACITY { return Err(Fault::from("drawing.selection.result-too-large").into()); }
            let (mutations, selection) = planned.place(input.snapshot)?;
            if shared_drawing(input) {
                let mut lengths = Vec::with_capacity(mutations.len());
                for mutation in &mutations { lengths.push(protocol::OpBinary::encode_op(mutation).map_err(|error| Fault::from(error.to_string()))?.len()); }
                if !edit_limits::fits(lengths) { return Err(Fault::from("drawing.edit.too-large").into()); }
            }
            let mut emit = Emit::mutations(mutations);
            emit.effects.push(interaction_select_effect(&selection, "replace"));
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        let (mut texts, mut selected, mut region_ids, mut results) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
                Step::Split(split) => if split.touched { region_ids.push(id.clone()); results.push(split.segments.clone()); }

````
Replace:
````
                Step::Pathfinder(_) | Step::Knife(_) => {}
                Step::Split(split) => if split.touched { region_ids.push(id.clone()); results.push(split.segments.clone()); }

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
        DrawingCommand::FlattenBoolean(payload) => Some(&payload.ids),

````
Replace:
````
        DrawingCommand::FlattenBoolean(payload) => Some(&payload.ids),
        DrawingCommand::KnifePaths(payload) => Some(&payload.ids),
        DrawingCommand::BuildShapes(payload) => Some(&payload.ids),
        DrawingCommand::BlobPaint(payload) => Some(&payload.ids),
        DrawingCommand::PrepareFaces(payload) => Some(&payload.ids),

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`** — the retained job asks `work_demands` for a wide enough turn (`🧵️retained-command-job`, ahead of `work.step`)

Find:
````
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
````
Replace:
````
        let body = _maximum_copy_bytes;
        let retiring = self.workspace.as_ref().and_then(|owner| owner.original()).and_then(|workspace| workspace.jobs.get(workspace.at)).and_then(|step| match step { Step::Pathfinder(job) => job.retiring(), Step::Knife(job) => job.retiring(), _ => None });
        match retiring { Some(owner) => owner.next_demand(body), None => Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }) }
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
/// 🧾️ Publishes every finished region of one command as one edit and the layers to select afterwards.

````
Replace:
````
/// ♻️ Retires a finished kernel job in bounded turns, like the workspace close; `true` once nothing is left.
fn retire(owner: &mut Option<ControlledRetirement<RegionJob>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let Some(retiring) = owner.as_mut() else { return Ok(true) };
    let body = cx.retained_grant().maximum_copy_bytes;
    let demand = retiring.next_demand(body)?;
    cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| retiring.step(body, effect)))?;
    if retiring.terminal_is_empty() { *owner = None; }
    Ok(false)
}

/// ▶️ Advances one kernel unit of `job`.
fn advance_kernel(job: &mut RegionJob, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let (mut cpu, mut semantic) = (0, 0);
    advance_original_scene(cx, false, |work, effect| {
        let result = job.advance(work, effect);
        SceneUnit::new(result, job.last_turn_work(), job.last_turn_semantic_work(), |done| *done)
    }).settle(&mut cpu, &mut semantic).map_err(|error| Fault::from(semio_framework_job::OriginalDomainFailure::domain_message(&error)))?;
    Ok(())
}

/// 🔐️ Refuses to delete or reshape a layer a live Boolean layer still uses as an operand.
fn refuse_operands<'a>(document: &DrawingSnapshot, ids: impl IntoIterator<Item = &'a String>) -> Result<(), Fault> {
    let held = flatten_drawing_layers(&document.layers).into_iter().filter_map(|layer| match layer { DrawingLayerNode::Boolean(boolean) => Some(boolean.children.iter().map(|child| child.to_string_owner())), _ => None }).flatten().collect::<BTreeSet<_>>();
    if ids.into_iter().any(|id| held.contains(id)) { return Err(Fault::from("drawing.boolean.operand-in-use")); }
    Ok(())
}

/// 🧾️ Publishes every finished region of one command as one edit and the layers to select afterwards.

````

**New file `E/🎮️commands/🎛️edit-selection/🧵️region-job/✂️pathfinder/🦀️.rs`**

````rust
//! ✂️ Divide, trim, merge, crop, the shape builder and its face preparation over one resumable plan, one kernel unit per turn.
use super::*;
use semio_s_artifact_draw_drawing_editor_tool::face_cache::{self, FaceSet};
use semio_s_artifact_draw_drawing_geometry_tools::divide::{Face, Mode, Operation, Plan, FACE_CAPACITY};
use semio_s_artifact_draw_drawing_geometry_tools::face_picking::{self, FaceAction, Rings};

pub(super) fn mode(command: &DrawingCommand) -> Option<Mode> {
    match command {
        DrawingCommand::EditSelection(payload) => match payload.operation.as_str() {
            "divideShapes" => Some(Mode::Divide),
            "trimShapes" => Some(Mode::Trim),
            "mergeShapes" => Some(Mode::Merge),
            "cropShapes" => Some(Mode::Crop),
            _ => None,
        },
        DrawingCommand::BuildShapes(_) | DrawingCommand::PrepareFaces(_) => Some(Mode::Divide),
        _ => None,
    }
}

/// 🧱️ One result region: `kept` rewrites source `source`, otherwise it is a new layer styled by it.
#[derive(semio_framework_value::RetireOwned)]
struct Output {
    rings: Rings,
    source: usize,
    kept: bool,
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Pathfinder {
    mode: Mode,
    sources: Vec<String>,
    inputs: Vec<(Vec<PathSegment>, [f64; 6], FillRule)>,
    keys: Vec<Option<String>>,
    drag: Option<(Vec<[f64; 2]>, f64, bool)>,
    prepare: Option<(u32, u64)>,
    normalised: Vec<Rings>,
    plan: Option<Plan>,
    found: Option<Vec<Face>>,
    kernel: Option<RegionJob>,
    retiring: Option<ControlledRetirement<RegionJob>>,
    uniting: Vec<Rings>,
    cuts: Vec<usize>,
    owner: Option<usize>,
    outputs: Vec<Output>,
    decided: bool,
    spans: Vec<RingSpan>,
    curves: Vec<Vec<PathSegment>>,
    fitted: Vec<Vec<PathSegment>>,
}

fn polyline(rings: &Rings) -> RegionOperand {
    let segments = rings.iter().flat_map(|ring| ring.iter().enumerate().map(|(at, &to)| if at == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).chain([PathSegment::Close])).collect();
    RegionOperand::Path { segments, transform: IDENTITY, fill_rule: FillRule::Evenodd }
}

fn resolve(operation: BooleanOperation, operands: Vec<RegionOperand>) -> RegionRequest {
    RegionRequest::Resolve { nodes: vec![RegionNode { operation, operands }], flatness: FLATTEN_TOLERANCE }
}

pub(super) fn gather(document: &DrawingSnapshot, command: &DrawingCommand, mode: Mode, selected: &[String], instance: u32, revision: [u8; 32]) -> Result<Pathfinder, Fault> {
    let drag = match command { DrawingCommand::BuildShapes(payload) => Some((payload.trail.clone(), payload.spacing, payload.alternate)), _ => None };
    let preparing = matches!(command, DrawingCommand::PrepareFaces(_));
    let builder = drag.is_some() || preparing;
    let layers = selected_drawing_layers(document, selected);
    if layers.len() < if builder { 1 } else { 2 } { return Err(Fault::from(if builder { "drawing.selection.layer-required" } else { "drawing.selection.two-layers-required" })); }
    if layers.len() > MAX_TARGETS { return Err(Fault::from("drawing.selection.range")); }
    let mut sources = layers.iter().map(|layer| { let id = layer_base(layer).id.to_string_owner(); placed(document, &id).map(|source| (id, source)) }).collect::<Result<Vec<_>, _>>()?;
    if sources.iter().any(|source| source.1.parent_id != sources[0].1.parent_id) { return Err(Fault::from("drawing.selection.same-group")); }
    sources.sort_by_key(|source| source.1.index);
    let mut inputs = Vec::new();
    let mut keys = Vec::new();
    for (_, source) in &sources {
        let attributes = &layer_base(source.layer).attributes;
        inputs.push((path_segments(source.layer)?, source.world, attributes.fill_rule.clone()));
        keys.push(match &attributes.fill { Some(FillStyle::Solid { color }) => Some(format!("{color:?}")), _ => None });
    }
    if inputs.iter().map(|input| input.0.len()).sum::<usize>() > MAX_SEGMENTS { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large")); }
    let ids = sources.iter().map(|source| source.0.clone()).collect::<Vec<_>>();
    let cached = drag.as_ref().and_then(|_| face_cache::current(instance, revision, selected));
    let (normalised, found) = cached.map_or_else(|| (Vec::new(), None), |set| (set.shapes.clone(), Some(set.faces.clone())));
    let prepare = match command { DrawingCommand::PrepareFaces(payload) => Some((instance, payload.ticket)), _ => None };
    Ok(Pathfinder { mode, sources: ids, inputs, keys, drag, prepare, normalised, plan: None, found, kernel: None, retiring: None, uniting: Vec::new(), cuts: Vec::new(), owner: None, outputs: Vec::new(), decided: false, spans: Vec::new(), curves: Vec::new(), fitted: Vec::new() })
}

impl Pathfinder {
    pub(super) fn retiring(&self) -> Option<&ControlledRetirement<RegionJob>> {
        self.retiring.as_ref()
    }

    pub(super) fn sources(&self) -> &[String] {
        &self.sources
    }

    /// ▶️ One retirement turn, kernel unit, plan answer or fitted span; `true` once done.
    pub(super) fn advance(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !retire(&mut self.retiring, cx)? { return Ok(false); }
        if self.prepare.is_some_and(|(instance, ticket)| !face_cache::is_current(instance, ticket)) { return Ok(self.kernel.is_none() || { self.retiring = self.kernel.take().map(ControlledRetirement::retain); false }); }
        if let Some(job) = self.kernel.as_mut() {
            if job.result().is_err() {
                advance_kernel(job, cx)?;
                return Ok(false);
            }
            let rings = job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?.clone();
            self.retiring = self.kernel.take().map(ControlledRetirement::retain);
            self.accept(rings);
            return Ok(false);
        }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        if let Some(request) = self.request()? {
            self.kernel = Some(RegionJob::new(request));
            return Ok(false);
        }
        let Some(output) = self.outputs.get(self.fitted.len()) else { return Ok(true) };
        if self.spans.is_empty() { self.spans = ring_spans(&output.rings, FIT_TOLERANCE); }
        if let Some(span) = self.spans.get(self.curves.len()) {
            self.curves.push(fit_span(span, FIT_TOLERANCE));
        }
        if self.curves.len() == self.spans.len() {
            self.fitted.push(assemble_rings(&self.spans, &self.curves));
            (self.spans, self.curves) = (Vec::new(), Vec::new());
        }
        Ok(self.fitted.len() == self.outputs.len())
    }

    fn request(&mut self) -> Result<Option<RegionRequest>, Fault> {
        if self.found.is_none() {
            if let Some((segments, transform, fill_rule)) = self.inputs.get(self.normalised.len()) {
                return Ok(Some(resolve(BooleanOperation::Union, vec![RegionOperand::Path { segments: segments.clone(), transform: *transform, fill_rule: fill_rule.clone() }])));
            }
            let (mode, shapes, keys) = (self.mode, &self.normalised, &self.keys);
            let plan = self.plan.get_or_insert_with(|| Plan::new(mode, shapes.clone(), keys.clone(), FACE_CAPACITY));
            let request = plan.request().map(|request| {
                let operation = match request.operation { Operation::Intersect => BooleanOperation::Intersection, Operation::Subtract => BooleanOperation::Difference, Operation::Unite => BooleanOperation::Union };
                resolve(operation, vec![polyline(request.first), polyline(request.second)])
            });
            if let Some((instance, ticket)) = self.prepare {
                let (done, total) = plan.progress();
                face_cache::progress(instance, ticket, (self.inputs.len() + done, self.inputs.len() + total));
            }
            if request.is_some() { return Ok(request); }
            if plan.full() { return Err(Fault::from("drawing.selection.too-many-faces")); }
            self.found = Some(plan.faces().unwrap_or_default().to_vec());
        }
        if !self.decided { self.decide()?; }
        if self.uniting.len() > 1 {
            return Ok(Some(resolve(BooleanOperation::Union, vec![polyline(&self.uniting[0]), polyline(&self.uniting[1])])));
        }
        if let Some(&source) = self.cuts.first() {
            return Ok(Some(resolve(BooleanOperation::Difference, vec![polyline(&self.normalised[source]), polyline(&self.uniting[0])])));
        }
        if let Some(owner) = self.owner.take() {
            let rings = self.uniting.pop().unwrap_or_default();
            self.outputs.push(Output { rings, source: owner, kept: false });
        }
        Ok(None)
    }

    fn decide(&mut self) -> Result<(), Fault> {
        self.decided = true;
        let faces = self.found.take().unwrap_or_default();
        if let Some((instance, ticket)) = self.prepare {
            face_cache::finish(instance, ticket, FaceSet { shapes: std::mem::take(&mut self.normalised), faces });
            self.found = Some(Vec::new());
            return Ok(());
        }
        if let Some((trail, spacing, alternate)) = &self.drag {
            let rings = faces.iter().map(|face| face.region.clone()).collect::<Vec<_>>();
            let members = faces.iter().map(|face| face.members.clone()).collect::<Vec<_>>();
            if let Some(pick) = face_picking::pick(&rings, &members, trail, *spacing, *alternate) {
                self.uniting = pick.faces.iter().map(|&at| rings[at].clone()).collect();
                self.cuts = pick.touched;
                self.owner = (pick.action == FaceAction::Unite).then_some(pick.owner);
            }
        } else {
            if faces.is_empty() { return Err(Fault::from("drawing.path.nothing-remains")); }
            self.outputs = faces.into_iter().map(|face| Output { source: face.members.last().copied().unwrap_or(0), rings: face.region, kept: false }).collect();
        }
        self.found = Some(Vec::new());
        Ok(())
    }

    fn accept(&mut self, rings: Rings) {
        if !self.decided && self.found.is_none() && self.normalised.len() < self.inputs.len() {
            self.normalised.push(rings);
        } else if !self.decided {
            if let Some(plan) = self.plan.as_mut() { plan.accept(rings); }
        } else if self.uniting.len() > 1 {
            self.uniting.splice(0..2, [rings]);
        } else if !self.cuts.is_empty() {
            let source = self.cuts.remove(0);
            self.outputs.push(Output { rings, source, kept: true });
        }
    }

    /// 🧾️ What to publish: the operations replace their shapes by the faces; the shape builder rewrites only the shapes that lost a picked face and adds the united face above the topmost of them.
    pub(super) fn publish(&self, document: &DrawingSnapshot, admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Planned, Fault> {
        let mut planned = Planned::new(self.sources.clone());
        if self.prepare.is_some() || self.fitted.is_empty() { return Ok(planned); }
        let sources = self.sources.iter().map(|id| placed(document, id)).collect::<Result<Vec<_>, _>>()?;
        let layer = |ordinal: usize, output: &Output, fitted: &[PathSegment], keep: bool, control: &mut semio_framework_value::NativeEncodeControl<'_>| -> Result<DrawingLayerNode, Fault> {
            let source = &sources[output.source];
            let into = inverse(source.world).ok_or_else(|| Fault::from("drawing.transform.the-layer-has-a-singular-transform"))?;
            let mut base = layer_base(source.layer).clone();
            if !keep { base.id = fresh_identity(document, &self.sources[output.source], ordinal, admission, control)?.into_key(); }
            base.attributes.fill_rule = FillRule::Evenodd;
            Ok(path_layer(base, transform_path_by_matrix(fitted, into)))
        };
        if self.drag.is_none() {
            refuse_operands(document, &self.sources)?;
            planned.deleted = self.sources.clone();
            planned.ordered = true;
            if self.mode == Mode::Merge { planned.groups = groups(&self.keys); }
            for (ordinal, (output, fitted)) in self.outputs.iter().zip(&self.fitted).enumerate() {
                planned.drafts.push(Draft { node: layer(ordinal, output, fitted, false, control)?, owner: Some(output.source), anchor: Some(self.sources.len() - 1) });
            }
            return Ok(planned);
        }
        planned.ordered = true;
        let top = self.outputs.iter().filter(|output| output.kept).map(|output| output.source).max();
        for (ordinal, (output, fitted)) in self.outputs.iter().zip(&self.fitted).enumerate() {
            let id = &self.sources[output.source];
            if output.kept {
                refuse_operands(document, [id])?;
                planned.deleted.push(id.clone());
                if !fitted.is_empty() { planned.drafts.push(Draft { node: layer(ordinal, output, fitted, true, control)?, owner: Some(output.source), anchor: Some(output.source) }); }
            } else if let Some(top) = top {
                planned.drafts.push(Draft { node: layer(ordinal, output, fitted, false, control)?, owner: Some(output.source), anchor: Some(top) });
            }
        }
        planned.selected = (0..self.sources.len()).filter(|&at| !planned.deleted.contains(&self.sources[at])).collect();
        Ok(planned)
    }
}
````

**New file `E/🎮️commands/🎛️edit-selection/🧵️region-job/🔪️knife/🦀️.rs`**

The cut runs as `knife::CutJob`, one turn of about 20,000 elementary tests (`KNIFE_TURN`). A path whose closed contours cross or overlap is united first (one kernel unit per turn), refitted one span per turn and then cut; its open contours are kept out of the union.

````rust
//! 🔪️ Cuts each target path with the drawn trail, resolving a crossing region first.
use super::*;
use semio_s_artifact_draw_drawing_geometry_tools::knife::{bounded, Cut, CutJob, KNIFE_TRAIL_CAPACITY, KNIFE_TURN};

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Knife {
    id: String,
    segments: Vec<PathSegment>,
    trail: Vec<[f64; 2]>,
    even_odd: bool,
    scale: f64,
    resolved: bool,
    open: Vec<PathSegment>,
    kernel: Option<RegionJob>,
    retiring: Option<ControlledRetirement<RegionJob>>,
    spans: Vec<RingSpan>,
    curves: Vec<Vec<PathSegment>>,
    job: Option<CutJob>,
    pieces: Vec<Vec<PathSegment>>,
}

impl Knife {
    pub(super) fn retiring(&self) -> Option<&ControlledRetirement<RegionJob>> {
        self.retiring.as_ref()
    }

    pub(super) fn advance(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !retire(&mut self.retiring, cx)? { return Ok(false); }
        if let Some(job) = self.kernel.as_mut() {
            if job.result().is_err() {
                advance_kernel(job, cx)?;
                return Ok(false);
            }
            self.spans = ring_spans(job.result().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?, FIT_TOLERANCE / self.scale);
            self.retiring = self.kernel.take().map(ControlledRetirement::retain);
            self.resolved = true;
            return Ok(false);
        }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        if let Some(span) = self.spans.get(self.curves.len()) {
            self.curves.push(fit_span(span, FIT_TOLERANCE / self.scale));
            return Ok(false);
        }
        if self.job.is_none() {
            if self.resolved {
                self.segments = assemble_rings(&self.spans, &self.curves);
                self.segments.append(&mut self.open);
                self.even_odd = true;
            }
            self.job = Some(CutJob::new(&self.segments, &self.trail, self.even_odd).map_err(Fault::from)?);
            return Ok(false);
        }
        let Some(job) = self.job.as_mut() else { return Ok(true) };
        if !job.advance(KNIFE_TURN).map_err(Fault::from)? { return Ok(false); }
        match job.finish() {
            Some(Cut::Pieces(pieces)) => {
                self.pieces = pieces;
                Ok(true)
            }
            Some(Cut::NeedsResolving) if self.resolved => Err(Fault::from("drawing.knife.unresolved").into()),
            Some(Cut::NeedsResolving) => {
                let (closed, open): (Vec<_>, Vec<_>) = contours::contours(&self.segments).map_err(Fault::from)?.into_iter().partition(|contour| contour.closed);
                self.open = contours::assemble(&open);
                let fill_rule = if self.even_odd { FillRule::Evenodd } else { FillRule::Nonzero };
                let operand = RegionOperand::Path { segments: contours::assemble(&closed), transform: IDENTITY, fill_rule };
                self.kernel = Some(RegionJob::new(RegionRequest::Resolve { nodes: vec![RegionNode { operation: BooleanOperation::Union, operands: vec![operand] }], flatness: (FLATTEN_TOLERANCE / self.scale).max(1e-4) }));
                self.job = None;
                Ok(false)
            }
            _ => Ok(true),
        }
    }
}

pub(super) fn gather(document: &DrawingSnapshot, command: &KnifePaths, selected: &[String]) -> Result<Vec<(String, Step)>, Fault> {
    let chosen = !selected.is_empty();
    let layers = if chosen { selected_drawing_layers(document, selected) } else { flatten_drawing_layers(&document.layers) };
    let trail = bounded(&command.trail, KNIFE_TRAIL_CAPACITY);
    let mut out = Vec::new();
    for layer in layers {
        if !chosen && !matches!(layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)) { continue; }
        let id = layer_base(layer).id.to_string_owner();
        let source = match placed(document, &id) { Ok(source) => source, Err(fault) => { if chosen { return Err(fault); } continue; } };
        let Some(into) = inverse(source.world) else { continue };
        let local = trail.iter().map(|&[x, y]| [into[0] * x + into[2] * y + into[4], into[1] * x + into[3] * y + into[5]]).collect();
        let even_odd = layer_base(source.layer).attributes.fill_rule == FillRule::Evenodd;
        out.push((id.clone(), Step::Knife(Knife { id, segments: path_segments(source.layer)?, trail: local, even_odd, scale: scale_of(source.world), resolved: false, open: Vec::new(), kernel: None, retiring: None, spans: Vec::new(), curves: Vec::new(), job: None, pieces: Vec::new() })));
    }
    Ok(out)
}

pub(super) fn publish(document: &DrawingSnapshot, jobs: &[Step], admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Planned, Fault> {
    let mut planned = Planned::new(Vec::new());
    for step in jobs {
        let Step::Knife(job) = step else { continue };
        if job.pieces.is_empty() { continue; }
        refuse_operands(document, [&job.id])?;
        let source = placed(document, &job.id)?;
        let at = planned.sources.len();
        planned.sources.push(job.id.clone());
        planned.deleted.push(job.id.clone());
        for (ordinal, piece) in job.pieces.iter().enumerate() {
            let mut base = layer_base(source.layer).clone();
            if ordinal > 0 { base.id = fresh_identity(document, &job.id, ordinal, admission, control)?.into_key(); }
            if job.resolved { base.attributes.fill_rule = FillRule::Evenodd; }
            planned.drafts.push(Draft { node: path_layer(base, piece.clone()), owner: Some(at), anchor: Some(at) });
        }
    }
    Ok(planned)
}
````

**New file `E/🎮️commands/🎛️edit-selection/🧵️region-job/🫧️blob/🦀️.rs`**

````rust
//! 🫧️ Unites a blob stroke with the layers of its colour it touches, or adds it as a new layer.
use super::*;
use semio_s_artifact_draw_drawing_geometry_tools::blob_merge::{targets, Candidate};
use semio_s_artifact_draw_drawing_geometry::{drawing_layer_bounds_with_parent, path_segments_bounds};
use semio_s_artifact_draw_drawing_model::create_drawing_path_layer;
use semio_s_artifact_draw_drawing_geometry::brush::BrushStroke;

const BLOB_FILL: [f64; 4] = [0.1, 0.15, 0.2, 1.0];

/// 🎨️ The solid fill of the first selected layer, else the brush default.
fn paint(document: &DrawingSnapshot, selected: &[String]) -> [f64; 4] {
    match selected.first().and_then(|id| find_drawing_layer(document, id)).and_then(|layer| layer_base(layer).attributes.fill.as_ref()) { Some(FillStyle::Solid { color }) => *color, _ => BLOB_FILL }
}

fn stroke(command: &BlobPaint) -> Vec<PathSegment> {
    BrushStroke::from_nodes(command.nodes.clone()).outline().iter().enumerate().map(|(at, &to)| if at == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).chain([PathSegment::Close]).collect()
}

fn met(document: &DrawingSnapshot, command: &BlobPaint, fill: [f64; 4]) -> Vec<String> {
    let Some((x, y, width, height)) = path_segments_bounds(&stroke(command)) else { return Vec::new() };
    let candidates = flatten_drawing_layers(&document.layers).into_iter().filter(|layer| matches!(layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_))).filter_map(|layer| {
        let base = layer_base(layer);
        let id = base.id.to_string_owner();
        let source = placed(document, &id).ok()?;
        let bounds = drawing_layer_bounds_with_parent(layer, source.parent)?;
        Some(Candidate { id, locked: false, visible: true, fill: match base.attributes.fill { Some(FillStyle::Solid { color }) => Some(color), _ => None }, stroked: base.attributes.stroke.as_ref().is_some_and(|stroke| stroke.width > 0.0), plain: base.opacity == 1.0 && base.blend_mode.to_string_owner() == "normal" && base.attributes.compositing.is_none(), bounds: [bounds.0, bounds.1, bounds.2, bounds.3] })
    }).collect::<Vec<_>>();
    targets(&candidates, fill, [x, y, width, height])
}

pub(super) fn gather(document: &DrawingSnapshot, command: &BlobPaint, selected: &[String]) -> Result<Vec<(String, Step)>, Fault> {
    if command.nodes.is_empty() || command.nodes.iter().flatten().any(|value| !value.is_finite()) { return Err(Fault::from("drawing.path.the-layer-has-no-usable-path-geometry")); }
    let ids = met(document, command, paint(document, selected));
    if ids.len() > MAX_TARGETS { return Err(Fault::from("drawing.selection.range")); }
    let mut operands = vec![RegionOperand::Path { segments: stroke(command), transform: IDENTITY, fill_rule: FillRule::Nonzero }];
    for id in &ids {
        let source = placed(document, id)?;
        operands.push(RegionOperand::Path { segments: path_segments(source.layer)?, transform: source.world, fill_rule: layer_base(source.layer).attributes.fill_rule.clone() });
    }
    let request = RegionRequest::Resolve { nodes: vec![RegionNode { operation: BooleanOperation::Union, operands }], flatness: FLATTEN_TOLERANCE };
    Ok(vec![(String::new(), Step::Region(Region { job: RegionJob::new(request), tolerance: FIT_TOLERANCE, prepared: false, spans: Vec::new(), curves: Vec::new() }))])
}

/// 🧷️ The layers this stroke unites with, fixed when the job starts.
pub(super) fn sources(document: &DrawingSnapshot, command: &BlobPaint, selected: &[String]) -> Vec<String> {
    met(document, command, paint(document, selected))
}

pub(super) fn publish(document: &DrawingSnapshot, command: &BlobPaint, selected: &[String], sources: &[String], fitted: Vec<PathSegment>, admission: &AppOperationContext, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Planned, Fault> {
    let fill = paint(document, selected);
    let ids = sources.to_vec();
    refuse_operands(document, &ids)?;
    let mut planned = Planned::new(ids.clone());
    planned.color = Some(fill);
    let Some(top) = ids.last() else {
        let mut layer = create_drawing_path_layer(fresh_identity(document, "blob", 0, admission, control)?, "", fitted.into_iter().collect());
        let attributes = &mut semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes;
        attributes.fill = Some(FillStyle::Solid { color: fill });
        attributes.fill_rule = FillRule::Evenodd;
        planned.drafts.push(Draft { node: layer, owner: None, anchor: None });
        return Ok(planned);
    };
    let source = placed(document, top)?;
    let into = inverse(source.world).ok_or_else(|| Fault::from("drawing.transform.the-layer-has-a-singular-transform"))?;
    let mut base = layer_base(source.layer).clone();
    base.attributes.fill_rule = FillRule::Evenodd;
    planned.deleted = ids.clone();
    planned.drafts.push(Draft { node: path_layer(base, transform_path_by_matrix(&fitted, into)), owner: Some(ids.len() - 1), anchor: Some(ids.len() - 1) });
    Ok(planned)
}
````

**`S/🧬️schema/📢️fault-notices/🦀️.rs`**

Find:
````
            ("drawing.path.nothing-remains", 
````
Replace:
````
            ("drawing.edit.too-large", LocalizedLabel::native("This change is too large for a shared drawing. Select fewer layers or simplify them.", "Diese Änderung ist für eine geteilte Zeichnung zu groß. Wähle weniger Ebenen aus oder vereinfache sie.")),
            ("drawing.selection.result-too-large", LocalizedLabel::native("The result has too many parts to apply. Select fewer layers.", "Das Ergebnis hat zu viele Teile. Wähle weniger Ebenen aus.")),
            ("drawing.selection.too-many-faces", LocalizedLabel::native("These shapes overlap in more than 256 pieces. Select fewer shapes.", "Diese Formen überschneiden sich in mehr als 256 Teilen. Wähle weniger Formen aus.")),
            ("drawing.boolean.operand-in-use", LocalizedLabel::native("A Boolean layer still uses this layer. Flatten or delete the Boolean layer first.", "Eine Boolean-Ebene verwendet diese Ebene noch. Reduziere oder lösche zuerst die Boolean-Ebene.")),
            ("drawing.knife.unresolved", LocalizedLabel::native("This path could not be untangled for cutting. Simplify it first.", "Dieser Pfad ließ sich zum Schneiden nicht entwirren. Vereinfache ihn zuerst.")),
            ("drawing.knife.capacity", LocalizedLabel::native("This cut is too large. Cut fewer segments or draw a shorter line.", "Dieser Schnitt ist zu groß. Schneide weniger Segmente oder zeichne eine kürzere Linie.")),
            ("drawing.path.nothing-remains", 
````

**The source ids stay in the job state.** The later step reads them there.

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
    ids: Vec<String>,
    workspace: Option<ControlledRetirement<Workspace>>,

````
Replace:
````
    ids: Vec<String>,
    sources: Vec<String>,
    workspace: Option<ControlledRetirement<Workspace>>,

````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`**

Find:
````
ids: Vec::new(), workspace: None,
````
Replace:
````
ids: Vec::new(), sources: Vec::new(), workspace: None,
````

**Placement** is the module `E/🎮️commands/🎛️edit-selection/🧵️region-job/🧭️place` (written: Rust, TypeScript, twelve-row fixture, both tests), mounted above; its checks are used only by the later step.

### Size of one edit on a shared drawing

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`** — apply after the edit above that adds the helpers before this docstring

Find:
````
/// 🧾️ Publishes every finished region of one command as one edit and the layers to select afterwards.

````
Replace:
````
/// 🤝️ Whether this drawing is shared. **Adapter:** a command cannot tell today, so nothing is refused; the framework has to say it here.
fn shared_drawing<A: DrawingApp>(_input: &ArtifactCommandInputs<'_, A>) -> bool {
    false
}

/// 🧾️ Publishes every finished region of one command as one edit and the layers to select afterwards.

````

**Limits** (`🚚️large-edits.md`; the store's own constants `ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` 258,048 and `ARTIFACT_STORE_EDIT_MAXIMUM_BYTES` 983,040 in `🏪️store/🎮️one-item/🦀️.rs:21-25`, 512 bytes charged per operation, 8,192 operations), kept in `🧵️region-job/🧮️edit-limits`. The exact length of each operation is taken from `encode_op` at publication, the whole edit or nothing.

**What fits, estimated** (the encoder is Rust only and was not run; from the encoder source `📝️record-encode/🦀️.rs` a point is a packed pair of 18 bytes, so about 60 bytes per cubic segment and 24 per line; assumed 700 per layer without its outline; smallest test: `encode_op` of a created layer with 1,000 cubic segments):

| Created layer | Bytes | With header | Layers per edit |
|---|---|---|---|
| small, 8 curves | 1.2 KB | 1.7 KB | about 570 |
| typical, 64 curves | 4.5 KB | 5.0 KB | about 195 |
| large, 1,000 curves | 61 KB | 61 KB | 15 |
| a deleted layer | 40 B | 0.55 KB | about 1,700 |

One created layer holds at most about 4,200 curves (10,700 lines). So on a shared drawing 256 faces fit only when small; the caps (256 faces, 64 sources, 4,096 created layers, knife without a selection) are upper bounds for work, not promises of a publication.

**Before the work starts** only the number of sources is known to bound the edit, and 64 sources never reach it; input segments give no lower bound of what a Boolean keeps. So the refusal comes before publication, with the drawing unchanged.

**Local drawings:** unchanged. Draw's operations are not `sync_bounded`, so no byte limit applies to them today (`one-item/🦀️.rs:69-91`). Our code cannot tell a shared drawing from a local one: the runtime knows (`backbone_ref().is_some()`, `📬️typed-operation-unit/🦀️.rs`), the command inputs do not. `shared_drawing` therefore answers `false`; smallest addition: a `shared` flag in the command inputs.

**List operations** replace `create_layers` and `delete_layers` in `🧭️place/🦀️.rs`, the only place where divide, trim, merge, crop, knife, shape builder and blob brush create or delete layers.

### The region jobs crate

The region job runs in `E/🧵️region-jobs` and sees commands only through its borrowed `DrawingCommand` view. **Every new region command needs a variant there and an arm in the editor's `RegionCommandSource` impl**, or the job answers `drawing-region-command-required`. Here these are `knifePaths`, `buildShapes`, `blobPaint` and `prepareFaces`. Divide, trim, merge and crop are operations of `editSelection` and need none.

**`E/🧵️region-jobs/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_commands::{edit_selection, erase_paths, flatten_boolean, offset_path, outline_stroke, preview_path_operation, simplify_paths};
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_commands::{blob_paint, build_shapes, knife_paths, prepare_faces, edit_selection, erase_paths, flatten_boolean, offset_path, outline_stroke, preview_path_operation, simplify_paths};
````

**`E/🧵️region-jobs/🦀️.rs`**

Find:
````
    PreviewPathOperation(&'a preview_path_operation::PreviewPathOperation),
````
Replace:
````
    PreviewPathOperation(&'a preview_path_operation::PreviewPathOperation),
    KnifePaths(&'a knife_paths::KnifePaths),
    BuildShapes(&'a build_shapes::BuildShapes),
    BlobPaint(&'a blob_paint::BlobPaint),
    PrepareFaces(&'a prepare_faces::PrepareFaces),
````

**`E/🦀️.rs`**

Find:
````
            Self::PreviewPathOperation(payload) => Some(Region::PreviewPathOperation(payload)),
````
Replace:
````
            Self::PreviewPathOperation(payload) => Some(Region::PreviewPathOperation(payload)),
            Self::KnifePaths(payload) => Some(Region::KnifePaths(payload)),
            Self::BuildShapes(payload) => Some(Region::BuildShapes(payload)),
            Self::BlobPaint(payload) => Some(Region::BlobPaint(payload)),
            Self::PrepareFaces(payload) => Some(Region::PrepareFaces(payload)),
````
## D. Tools

**`S/🧬️schema/🦀️.rs`**

Find:
````
"pencil", "brush", "eraser", "text", 
````
Replace:
````
"pencil", "brush", "blobBrush", "eraser", "knife", "text", 
````

**`S/🧬️schema/🦀️.rs`**

Find:
````
"booleanCombine", "trace", "transformMove"];
````
Replace:
````
"booleanCombine", "shapeBuilder", "trace", "transformMove"];
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .utility(UtilityDefinition { keys: Some("e".into()), 
````
Replace:
````
            .utility(UtilityDefinition { keys: Some("shift+b".into()), ..drawing_utility("blobBrush", LocalizedLabel::native("Blob Brush", "Tropfenpinsel"), "brush", "Drawing", UtilityCategory::Utilities) })
            .utility(UtilityDefinition { keys: Some("e".into()), 
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .utility(UtilityDefinition { keys: Some("t".into()), 
````
Replace:
````
            .utility(UtilityDefinition { keys: Some("c".into()), ..drawing_utility("knife", LocalizedLabel::native("Knife", "Messer"), "scissors", "Drawing", UtilityCategory::Utilities) })
            .utility(UtilityDefinition { keys: Some("t".into()), 
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .utility(drawing_utility("trace", 
````
Replace:
````
            .utility(UtilityDefinition { keys: Some("shift+m".into()), ..drawing_utility("shapeBuilder", LocalizedLabel::native("Shape Builder", "Formen-Ersteller"), "shapes", "Combine", UtilityCategory::Utilities) })
            .utility(drawing_utility("trace", 
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
"pen".into(), "pencil".into(), "brush".into(), "eraser".into(), "text".into(), 
````
Replace:
````
"pen".into(), "pencil".into(), "brush".into(), "blobBrush".into(), "eraser".into(), "knife".into(), "text".into(), 
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
"booleanCombine".into(), "trace".into(), "transformMove".into(),
````
Replace:
````
"booleanCombine".into(), "shapeBuilder".into(), "trace".into(), "transformMove".into(),
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .action_interactive_job("erasePaths", semio_plugin::InteractiveJobClassification::Migrated)

````
Replace:
````
            .action_interactive_job("erasePaths", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("knifePaths", LocalizedLabel::native("Cut Paths", "Pfade schneiden"), ActionKind::Mutation))
            .action_interactive_job("knifePaths", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("buildShapes", LocalizedLabel::native("Build Shapes", "Formen erstellen"), ActionKind::Mutation))
            .action_interactive_job("buildShapes", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("blobPaint", LocalizedLabel::native("Paint Blob", "Tropfen malen"), ActionKind::Mutation))
            .action_interactive_job("blobPaint", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_internal_action("prepareFaces", LocalizedLabel::native("Find Faces", "Flächen ermitteln"), ActionKind::Mutation))
            .action_interactive_job("prepareFaces", semio_plugin::InteractiveJobClassification::Migrated)

````

**`E/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`**

Find:
````
"pencil", "brush", "eraser", "text", 
````
Replace:
````
"pencil", "brush", "blobBrush", "eraser", "knife", "text", 
````

**`E/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`**

Find:
````
"booleanCombine", "trace", "transformMove"],
````
Replace:
````
"booleanCombine", "shapeBuilder", "trace", "transformMove"],
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
"minItems": 21, "maxItems": 21,
````
Replace:
````
"minItems": 24, "maxItems": 24,
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
"pencil", "brush", "eraser", "text", 
````
Replace:
````
"pencil", "brush", "blobBrush", "eraser", "knife", "text", 
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
"booleanCombine", "trace", "transformMove"]},
````
Replace:
````
"booleanCombine", "shapeBuilder", "trace", "transformMove"]},
````

**`E/🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
  {"id": "eraser", "allowsActionsWhileActive": true},

````
Replace:
````
  {"id": "blobBrush", "allowsActionsWhileActive": true},
  {"id": "eraser", "allowsActionsWhileActive": true},
  {"id": "knife", "allowsActionsWhileActive": true},

````

**`E/🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
  {"id": "trace", "allowsActionsWhileActive": true},

````
Replace:
````
  {"id": "shapeBuilder", "allowsActionsWhileActive": true},
  {"id": "trace", "allowsActionsWhileActive": true},

````

**`E/🪛️utilities/🎬️actions/🧪️tests/🟦️.ts`**

Find:
````
{utilities:21,interruptions:8}
````
Replace:
````
{utilities:24,interruptions:8}
````

**`CP/🦀️.rs`**

Find:
````
let painting = matches!(pointer.utility.as_str(), "brush" | "eraser");
````
Replace:
````
let painting = matches!(pointer.utility.as_str(), "brush" | "blobBrush" | "eraser" | "knife" | "shapeBuilder");
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
pressed(event).is_some_and(|pointer| matches!(pointer.utility.as_str(), "brush" | "eraser"))
````
Replace:
````
pressed(event).is_some_and(|pointer| matches!(pointer.utility.as_str(), "brush" | "blobBrush" | "eraser" | "knife" | "shapeBuilder"))
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        let erasing = self.tool.context().utility == "eraser";
        let options = if erasing { BrushOptions { size: self.window_config.eraser_size, smoothing: 0.0, thinning: 0.0 } } else { self.window_config.brush_options() };
        let samples = if erasing { samples.into_iter().map(|(point, _)| (point, None)).collect() } else { samples };
````
Replace:
````
        let utility = self.tool.context().utility.clone();
        let options = match utility.as_str() {
            "eraser" => BrushOptions { size: self.window_config.eraser_size, smoothing: 0.0, thinning: 0.0 },
            "knife" | "shapeBuilder" => BrushOptions { size: pixel, smoothing: 0.0, thinning: 0.0 },
            _ => self.window_config.brush_options(),
        };
        let samples = if matches!(utility.as_str(), "brush" | "blobBrush") { samples } else { samples.into_iter().map(|(point, _)| (point, None)).collect() };
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        if self.tool.matches("painting") && self.tool.context().utility == "eraser" {
            return self.release_eraser(pointer.world).map(Some);
        }
````
Replace:
````
        if self.tool.matches("painting") && self.tool.context().utility == "eraser" {
            return self.release_eraser(pointer.world).map(Some);
        }
        if self.tool.matches("painting") && self.tool.context().utility != "brush" {
            return self.release_trail(&pointer).map(Some);
        }
````

**`CP/🖌️drawing-session/🦀️.rs`** — `brush` keeps the existing `commit_paint` path

Find:
````
    /// 🎚️ The newest value wins: the canvas paints these edits until they commit or Escape drops them.

````
Replace:
````
    /// 🔪️ Ends a knife, shape builder or blob stroke: no edit of its own, one cancellable region command.
    fn release_trail(&mut self, pointer: &DrawingPointer) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let Some(mut stroke) = self.tool.context().brush.clone() else { return Ok(self.cancel()) };
        let utility = self.tool.context().utility.clone();
        stroke.end(pointer.world);
        let round = |value: f64| (value * 1000.0).round() / 1000.0;
        let nodes = bounded(stroke.nodes(), BLOB_NODE_LIMIT).into_iter().map(|node| node.map(round)).collect::<Vec<_>>();
        let mut trail = bounded(&stroke.nodes().iter().map(|node| [round(node[0]), round(node[1])]).collect::<Vec<_>>(), KNIFE_TRAIL_CAPACITY);
        if utility == "knife" && pointer.shift && trail.len() > 2 { trail.drain(1..trail.len() - 1); }
        let value = semio_framework_value::ToValue::to_value;
        let (action, args) = match utility.as_str() {
            "knife" => ("knifePaths", vec![("trail".to_string(), value(&trail))]),
            "shapeBuilder" => ("buildShapes", vec![("trail".to_string(), value(&trail)), ("spacing".to_string(), semio_framework_value::ToValue::to_value(&(self.threshold() / 2.0))), ("alternate".to_string(), semio_framework_value::ToValue::to_value(&pointer.alt))]),
            _ => ("blobPaint", vec![("nodes".to_string(), semio_framework_value::ToValue::to_value(&nodes))]),
        };
        let mut emit = self.step(canvas_tool::Event::Escape)?;
        emit.effects.push(Effect::DispatchAction { req: RequestId(NEXT_ERASE_REQUEST.fetch_add(1, Ordering::Relaxed)), action: action.into(), args: Some(semio_framework_value::DslValue::object(args)), delay_ms: 0 });
        Ok(emit)
    }

    /// 🎚️ The newest value wins: the canvas paints these edits until they commit or Escape drops them.

````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_geometry::pick_depth::{below, picked};

````
Replace:
````
use semio_s_artifact_draw_drawing_geometry::pick_depth::{below, picked};
use semio_s_artifact_draw_drawing_geometry_tools::knife::{bounded, KNIFE_TRAIL_CAPACITY};

/// 🧮️ Most brush nodes one blob stroke sends, so the command stays within its byte limit.
const BLOB_NODE_LIMIT: usize = 768;

````

**`G/🖌️brush/🦀️.rs`**

Find:
````
    /// 📍️ The stored nodes.

````
Replace:
````
    /// 🧵️ A finished stroke from stored nodes, for its outline only.
    pub fn from_nodes(nodes: Vec<[f64; 3]>) -> Self {
        Self { options: BrushOptions { size: 0.0, smoothing: 0.0, thinning: 0.0 }, pixel: 0.0, nodes, raw: [0.0, 0.0] }
    }

    /// 📍️ The stored nodes.

````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
"pencil" | "brush" | "eraser" | "measure" => Some("drag"),
````
Replace:
````
"pencil" | "brush" | "blobBrush" | "eraser" | "knife" | "shapeBuilder" | "measure" => Some("drag"),
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`** — points are document coordinates, the overlay transform stays identity

Find:
````
        let ring = preview.context.brush.as_ref().map(BrushStroke::outline).unwrap_or_default();
        let mut segments = ring.iter().enumerate().map(|(index, &to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect::<Vec<_>>();
        if !segments.is_empty() { segments.push(PathSegment::Close); }
        let fill = if preview.context.utility == "eraser" { DRAWING_OVERLAY_MARQUEE_FILL } else { DRAWING_OVERLAY_SELECTION_FILL };
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, Some(fill), DRAWING_OVERLAY_SELECTION_STROKE, 1.0));
````
Replace:
````
        let line = matches!(preview.context.utility.as_str(), "knife" | "shapeBuilder");
        let ring = preview.context.brush.as_ref().map(|stroke| if line { stroke.nodes().iter().map(|node| [node[0], node[1]]).collect() } else { stroke.outline() }).unwrap_or_default();
        let mut segments = ring.iter().enumerate().map(|(index, &to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect::<Vec<_>>();
        if !line && !segments.is_empty() { segments.push(PathSegment::Close); }
        let fill = (!line).then_some(if preview.context.utility == "eraser" { DRAWING_OVERLAY_MARQUEE_FILL } else { DRAWING_OVERLAY_SELECTION_FILL });
        records.push(overlay_record("overlay:preview", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, fill, DRAWING_OVERLAY_SELECTION_STROKE, 1.0));
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/🌟️shapes/🦀️.rs`**

Find:
````
        "brush" => {

````
Replace:
````
        "brush" | "blobBrush" => {

````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/🌟️shapes/🦀️.rs`**

Find:
````
"shapeLine" | "shapePolygon" | "trace" => Vec::new(),
````
Replace:
````
"shapeLine" | "shapePolygon" | "trace" | "knife" | "shapeBuilder" => Vec::new(),
````

## D2. Shape builder feedback
Faces are computed by `prepareFaces` (the resumable pathfinder job), held as ephemeral local state per app instance and window, highlighted under the pointer and along the drag, and reused on release while selection and revision are unchanged. A new selection or revision supersedes, Escape drops them. A window with another tool shows nothing and drops nothing: rendering only reads. The app has no utility-change hook to drop them from (`🖐️gesture-owners/🦀️.rs:427` notices a switch only while projecting a preview), hence the key by window.

**New file `E/🎮️commands/🧩️face-cache/🦀️.rs`**

````rust
//! 🧩️ The shape builder's faces: ephemeral and local-only, one set per app instance and window for one selection and document revision.
use semio_plugin::{kernel::Effect, RequestId};
use semio_s_artifact_draw_drawing_geometry_tools::divide::Face;
use semio_s_artifact_draw_drawing_geometry_tools::face_picking::{face_at, faces_along, Rings};
use semio_s_artifact_draw_drawing_model::PathSegment;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// 🧱️ The normalised shapes bottom first and their faces.
pub struct FaceSet {
    pub shapes: Vec<Rings>,
    pub faces: Vec<Face>,
}

/// 🎨️ What the canvas paints: one path per face, all its rings, with whether it is under the pointer or picked; or the progress while computing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceView {
    pub outlines: Vec<(Vec<PathSegment>, bool)>,
    pub progress: Option<(usize, usize)>,
}

struct Entry {
    ticket: u64,
    revision: [u8; 32],
    ids: BTreeSet<String>,
    progress: (usize, usize),
    set: Option<Arc<FaceSet>>,
    rings: Vec<Rings>,
    hover: Option<usize>,
    picked: Vec<usize>,
    last: Option<[f64; 2]>,
}

impl Entry {
    fn matches(&self, revision: [u8; 32], ids: &[String]) -> bool {
        self.revision == revision && self.ids.iter().eq(ids.iter().collect::<BTreeSet<_>>().into_iter())
    }
}

thread_local! {
    static FACES: RefCell<BTreeMap<(u32, String), Entry>> = RefCell::default();
}

static TICKETS: AtomicU64 = AtomicU64::new(1);
static REQUESTS: AtomicU64 = AtomicU64::new(1);

fn held<T>(instance: u32, ticket: u64, write: impl FnOnce(&mut Entry) -> T) -> Option<T> {
    FACES.with_borrow_mut(|store| store.iter_mut().find(|(key, entry)| key.0 == instance && entry.ticket == ticket).map(|(_, entry)| write(entry)))
}

fn shown<T>(instance: u32, window: &str, write: impl FnOnce(&mut Entry) -> T) -> Option<T> {
    FACES.with_borrow_mut(|store| store.get_mut(&(instance, window.to_owned())).map(write))
}

/// 🚦️ Starts the computation for this window unless it exists for this selection and revision; the effect dispatches it.
pub fn ensure(instance: u32, window: &str, revision: [u8; 32], ids: &[String]) -> Option<Effect> {
    if ids.is_empty() || shown(instance, window, |entry| entry.matches(revision, ids)).unwrap_or(false) { return None; }
    let ticket = TICKETS.fetch_add(1, Ordering::Relaxed);
    let entry = Entry { ticket, revision, ids: ids.iter().cloned().collect(), progress: (0, ids.len() * 2), set: None, rings: Vec::new(), hover: None, picked: Vec::new(), last: None };
    FACES.with_borrow_mut(|store| store.insert((instance, window.to_owned()), entry));
    let args = Some(semio_framework_value::DslValue::object([("ticket".to_string(), semio_framework_value::ToValue::to_value(&ticket))]));
    Some(Effect::DispatchAction { req: RequestId(REQUESTS.fetch_add(1, Ordering::Relaxed)), action: "prepareFaces".into(), args, delay_ms: 0 })
}

pub fn is_current(instance: u32, ticket: u64) -> bool {
    held(instance, ticket, |_| ()).is_some()
}

pub fn progress(instance: u32, ticket: u64, progress: (usize, usize)) {
    held(instance, ticket, |entry| entry.progress = progress);
}

pub fn finish(instance: u32, ticket: u64, set: FaceSet) {
    held(instance, ticket, |entry| {
        entry.rings = set.faces.iter().map(|face| face.region.clone()).collect();
        entry.set = Some(Arc::new(set));
    });
}

/// 🎁️ Finished faces of this selection and revision, from whichever window computed them.
pub fn current(instance: u32, revision: [u8; 32], ids: &[String]) -> Option<Arc<FaceSet>> {
    FACES.with_borrow(|store| store.iter().filter(|(key, entry)| key.0 == instance && entry.matches(revision, ids)).find_map(|(_, entry)| entry.set.clone()))
}

/// 👆️ Moves the highlight.
pub fn hover(instance: u32, window: &str, point: [f64; 2]) {
    shown(instance, window, |entry| entry.hover = face_at(&entry.rings, point));
}

/// 🖱️ Starts a drag at `point`.
pub fn press(instance: u32, window: &str, point: [f64; 2]) {
    shown(instance, window, |entry| {
        entry.picked = face_at(&entry.rings, point).into_iter().collect();
        entry.hover = None;
        entry.last = Some(point);
    });
}

/// 🖱️ Adds the faces the new samples run through; the work grows with the new samples only.
pub fn drag(instance: u32, window: &str, samples: &[[f64; 2]], spacing: f64) {
    shown(instance, window, |entry| {
        let trail = entry.last.into_iter().chain(samples.iter().copied()).collect::<Vec<_>>();
        for face in faces_along(&entry.rings, &trail, spacing) {
            if !entry.picked.contains(&face) { entry.picked.push(face); }
        }
        entry.last = trail.last().copied();
    });
}

/// 🎨️ Reads what `window` shows; changes nothing.
pub fn view(instance: u32, window: &str, revision: [u8; 32], ids: &[String]) -> Option<FaceView> {
    FACES.with_borrow(|store| {
        let entry = store.get(&(instance, window.to_owned())).filter(|entry| entry.matches(revision, ids))?;
        if entry.set.is_none() { return Some(FaceView { outlines: Vec::new(), progress: Some(entry.progress) }); }
        let limit = (crate::region_preview::PREVIEW_POINT_LIMIT / entry.rings.len().max(1)).max(16);
        let outlines = entry.rings.iter().enumerate().map(|(at, rings)| (crate::region_preview::outline_segments(rings, limit).concat(), entry.hover == Some(at) || entry.picked.contains(&at))).collect();
        Some(FaceView { outlines, progress: None })
    })
}

/// 🚪️ Drops the faces of every window of `instance` and supersedes running computations.
pub fn cancel(instance: u32) -> bool {
    FACES.with_borrow_mut(|store| {
        let before = store.len();
        store.retain(|key, _| key.0 != instance);
        store.len() != before
    })
}
````

Each face is one overlay record holding all its rings; `overlay_record` already writes `fillRule` `evenodd` (`🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:70`), so holes stay unfilled.

**`CP/🦀️.rs`**

Find:
````
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/👻️region-preview/🦀️.rs"]
pub mod region_preview;

````
Replace:
````
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/👻️region-preview/🦀️.rs"]
pub mod region_preview;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧩️face-cache/🦀️.rs"]
pub mod face_cache;

````

**`CP/🖌️drawing-session/🦀️.rs`** — the gesture owners below call it from outside the module

Find:
````
    pub(super) fn threshold(&self) -> f64 {

````
Replace:
````
    pub fn threshold(&self) -> f64 {

````

**`E/🖐️gesture-owners/🦀️.rs`** — fills the selection at press for the new tools

Find:
````
        if active_utility_id=="pen" && matches!(command,DrawingCommand::CanvasPointerDown(_)) {
````
Replace:
````
        if active_utility_id=="shapeBuilder" {
            use semio_s_artifact_draw_drawing_editor_tool::face_cache;
            let window = original.context.view_state.as_deref().and_then(|view| view.window_id.clone()).unwrap_or_default();
            let view = &session.window_config.viewport;
            match command {
                DrawingCommand::CanvasPointerDown(pointer) => {
                    let (x, y) = canvas_pointer_down::canvas_point_to_world(view, pointer.x, pointer.y, pointer.width, pointer.height);
                    face_cache::press(operation.app_instance_id, &window, [x, y]);
                }
                DrawingCommand::CanvasPointerMove(pointer) if session.tool.matches("painting") => {
                    let samples = pointer.samples_or_last().into_iter().map(|[x, y]| canvas_pointer_down::canvas_point_to_world(view, x, y, pointer.width, pointer.height).into()).collect::<Vec<[f64; 2]>>();
                    face_cache::drag(operation.app_instance_id, &window, &samples, session.threshold() / 2.0);
                }
                _ => {}
            }
        }
        if matches!(active_utility_id,"pen"|"shapeBuilder"|"blobBrush"|"knife") && matches!(command,DrawingCommand::CanvasPointerDown(_)) {
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
                if session.active_utility_id == "pen" {
````
Replace:
````
                if session.active_utility_id == "shapeBuilder" {
                    let ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                    let window = original.context.view_state.as_deref().and_then(|view| view.window_id.clone()).unwrap_or_default();
                    let instance = operation.app_instance_id;
                    let mut emit = Emit::default();
                    emit.effects.extend(semio_s_artifact_draw_drawing_editor_tool::face_cache::ensure(instance, &window, operation.canonical_base_revision, &ids));
                    semio_s_artifact_draw_drawing_editor_tool::face_cache::hover(instance, &window, [world_x, world_y]);
                    return Ok(Some((emit, session.window_transient.clone())));
                }
                if session.active_utility_id == "pen" {
````

**`E/🎮️commands/🚪️canvas-escape/🦀️.rs`**

Find:
````
    if crate::region_preview::cancel(operation.app_instance_id) { return Ok(Emit::default()); }

````
Replace:
````
    crate::face_cache::cancel(operation.app_instance_id);
    if crate::region_preview::cancel(operation.app_instance_id) { return Ok(Emit::default()); }

````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
        preview.peers=peers;

````
Replace:
````
        if let Some(operation)=doc.render_operation().filter(|_|drawing_active_utility(view_state)=="shapeBuilder") {
            preview.faces=semio_s_artifact_draw_drawing_editor_tool::face_cache::view(operation.app_instance_id,view_state.window_id.as_deref().unwrap_or_default(),operation.canonical_base_revision,&interaction.selection(DRAWING_INTERACTION_DOMAIN).ids);
        }
        preview.peers=peers;

````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    pub outlines: Vec<Vec<PathSegment>>,

````
Replace:
````
    pub outlines: Vec<Vec<PathSegment>>,
    /// 🧩️ The shape builder's faces, or the progress of computing them.
    pub faces: Option<crate::face_cache::FaceView>,

````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
DrawingGesturePreview { measure: None, instance: 0, text_path, peers: Vec::new(), 
````
Replace:
````
DrawingGesturePreview { faces: None, measure: None, instance: 0, text_path, peers: Vec::new(), 
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`** — the bar sits at the view centre

Find:
````
    for (index,segments) in preview.outlines.iter().enumerate() {

````
Replace:
````
    if let Some(faces)=&preview.faces {
        let zoom=config.viewport.zoom.max(1e-6);
        for (index,(segments,marked)) in faces.outlines.iter().enumerate() {
            records.push(overlay_record(&format!("overlay:face:{index}"),[1.0,0.0,0.0,1.0,0.0,0.0],segments,marked.then_some(DRAWING_OVERLAY_SELECTION_FILL),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
        if let Some((done,total))=faces.progress {
            let (x,y)=(config.viewport.x-60.0/zoom,config.viewport.y);
            let bar=|width:f64|[PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+width/zoom,y]}];
            records.push(overlay_record("overlay:face-progress:track",[1.0,0.0,0.0,1.0,0.0,0.0],&bar(120.0),None,DRAWING_OVERLAY_GUIDE_STROKE,1.0/zoom));
            records.push(overlay_record("overlay:face-progress",[1.0,0.0,0.0,1.0,0.0,0.0],&bar(120.0*done as f64/total.max(1) as f64),None,DRAWING_OVERLAY_SELECTION_STROKE,4.0/zoom));
        }
    }
    for (index,segments) in preview.outlines.iter().enumerate() {

````

### The commands

**New file `E/🎮️commands/🔪️knife-paths/🦀️.rs`**

````rust
//! 🔪️ Drawing play app command `knife-paths`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🔪️ Cuts the given or selected paths along `trail` (document coordinates).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "knife-paths")]
pub struct KnifePaths {
    pub trail: Vec<[f64; 2]>,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(_payload:&KnifePaths,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "knife-paths runs as a retained region job"))
}
````

**New file `E/🎮️commands/🏗️build-shapes/🦀️.rs`**

````rust
//! 🏗️ Drawing play app command `build-shapes`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🏗️ Unites, or with `alternate` removes, the faces of the selection that `trail` runs through.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "build-shapes")]
pub struct BuildShapes {
    pub trail: Vec<[f64; 2]>,
    pub spacing: f64,
    #[value(default)]
    pub alternate: bool,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(_payload:&BuildShapes,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "build-shapes runs as a retained region job"))
}
````

**New file `E/🎮️commands/🫧️blob-paint/🦀️.rs`**

````rust
//! 🫧️ Drawing play app command `blob-paint`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🫧️ Paints the blob stroke through `nodes` `[x, y, radius]` (document coordinates).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "blob-paint")]
pub struct BlobPaint {
    pub nodes: Vec<[f64; 3]>,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(_payload:&BlobPaint,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "blob-paint runs as a retained region job"))
}
````

**New file `E/🎮️commands/🧩️prepare-faces/🦀️.rs`**

````rust
//! 🧩️ Drawing play app command `prepare-faces`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

/// 🧩️ Computes the shape builder faces of the given or selected layers without changing the document.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "prepare-faces")]
pub struct PrepareFaces {
    pub ticket: u64,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(_payload:&PrepareFaces,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "prepare-faces runs as a retained region job"))
}
````

**`E/🎮️commands/🪜️commands-2/🦀️.rs`**

Find:
````
#[path = "../🧽️erase-paths/🦀️.rs"]
pub mod erase_paths;

````
Replace:
````
#[path = "../🧽️erase-paths/🦀️.rs"]
pub mod erase_paths;
#[path = "../🔪️knife-paths/🦀️.rs"]
pub mod knife_paths;
#[path = "../🏗️build-shapes/🦀️.rs"]
pub mod build_shapes;
#[path = "../🫧️blob-paint/🦀️.rs"]
pub mod blob_paint;
#[path = "../🧩️prepare-faces/🦀️.rs"]
pub mod prepare_faces;

````

**`E/🎮️commands/🦀️.rs`**

Find:
````
edit_path, edit_selection, erase_paths, 
````
Replace:
````
edit_path, edit_selection, erase_paths, knife_paths, build_shapes, blob_paint, prepare_faces, 
````

**`E/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_commands::{flatten_boolean, erase_paths, 
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_commands::{knife_paths, build_shapes, blob_paint, prepare_faces, flatten_boolean, erase_paths, 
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
        "knifePaths" as "knife-paths" => knife_paths::KnifePaths,
        "buildShapes" as "build-shapes" => build_shapes::BuildShapes,
        "blobPaint" as "blob-paint" => blob_paint::BlobPaint,
        "prepareFaces" as "prepare-faces" => prepare_faces::PrepareFaces,
    }
}

// 🧷️ `app_commands!`
````

**`E/🌉️args-bridge/🦀️.rs`**

Find:
````
| "erasePaths" | "simplifyPaths" |
````
Replace:
````
| "erasePaths" | "knifePaths" | "buildShapes" | "blobPaint" | "prepareFaces" | "simplifyPaths" |
````

**`E/🧵️region-jobs/🦀️.rs`** — the region tool ids and contracts live in the region jobs crate

Find:
````
pub const DRAWING_REGION_TOOL_IDS: &[&str] = &["erasePaths", 
````
Replace:
````
pub const DRAWING_REGION_TOOL_IDS: &[&str] = &["knifePaths", "buildShapes", "blobPaint", "prepareFaces", "erasePaths", 
````

**`E/🧵️region-jobs/🦀️.rs`** — the region tool ids and contracts live in the region jobs crate

Find:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "erasePaths", 
````
Replace:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "knifePaths", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "buildShapes", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "blobPaint", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "prepareFaces", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "erasePaths", 
````

**`E/🔏️proof-catalogs/🦀️.rs`**

Find:
````
tools: ["outlineStroke", 
````
Replace:
````
tools: ["knifePaths", "buildShapes", "blobPaint", "prepareFaces", "outlineStroke", 
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
    ];
    assert_eq!(every_command().len(), expected_keywords.len()
````
Replace:
````
        "knife-paths",
        "build-shapes",
        "blob-paint",
        "prepare-faces",
    ];
    assert_eq!(every_command().len(), expected_keywords.len()
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
    ]
}

#[test]
fn drawing_action_brid
````
Replace:
````
        DrawingCommand::KnifePaths(semio_s_artifact_draw_drawing_editor_commands::knife_paths::KnifePaths { trail: vec![[0.0, 0.0]], ids: vec![] }),
        DrawingCommand::BuildShapes(semio_s_artifact_draw_drawing_editor_commands::build_shapes::BuildShapes { trail: vec![[0.0, 0.0]], spacing: 1.0, alternate: false, ids: vec![] }),
        DrawingCommand::BlobPaint(semio_s_artifact_draw_drawing_editor_commands::blob_paint::BlobPaint { nodes: vec![[0.0, 0.0, 1.0]], ids: vec![] }),
        DrawingCommand::PrepareFaces(semio_s_artifact_draw_drawing_editor_commands::prepare_faces::PrepareFaces { ticket: 1, ids: vec![] }),
    ]
}

#[test]
fn drawing_action_brid
````

## D3. Later step: edits elsewhere
**Waits for the released store changes; contract details may still change.** Apply to the text the first step leaves behind, after `🛂️sources` of `🪡️path-operations.md`. Version 3 brings a shared id index (one slot per publication, filled by `publication_source_changed`) and a cursor for `rebase_publication`: our index is read in one place, `Index` inside `🧵️region-job/🧭️place/🦀️.rs`; swap it there and let `place` and `check` resume by cursor.

**Sources and reads.** Existence, geometry, effective transform, lock and visibility always count; style is taken from the current document, so only the fill rule is read.

| Verb | Sources | Own checks after theirs |
|---|---|---|
| divide, trim, crop (`editSelection`) | the selected layers | order, operand |
| merge (`editSelection`) | the selected layers | order, fill grouping, operand |
| knife (`knifePaths`) | only the layers that got pieces | operand |
| shape builder (`buildShapes`) | the selected layers of the face cache | order, operand of a rewritten source |
| blob brush (`blobPaint`) | the layers it united with at the start | stroke colour, no own stroke, operand |
| corner rounding | none: a direct command that stays `Strict`; it can go stale only within its own few turns and is rerun | |

Their `🔀️settle` is not used: it styles a new layer from its previous sibling, ours takes the owner's style, the owner's effective transform and a free id, which `place` already does.

One word in their file: `"offsetPath" | "flattenBoolean" => Self { rule: true, ..Default::default() },` in `🛂️sources/🦀️.rs` gets `| "editSelection" | "knifePaths" | "buildShapes" | "blobPaint"`.

**Emission** (`🧵️region-job/🦀️.rs`, the region branch of the first step)

Find:
````
            let (mutations, selection) = planned.place(input.snapshot)?;
````
Replace:
````
            let facts = planned.facts();
            let (mutations, selection) = planned.place(input.snapshot)?;
````

Find:
````
            emit.effects.push(interaction_select_effect(&selection, "replace"));
            return Ok(ArtifactCommandWorkStep::Complete(emit));
````
Replace:
````
            emit.effects.push(interaction_select_effect(&selection, "replace"));
            if planned.sources.len() > semio_plugin::PUBLICATION_SOURCES_MAXIMUM { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large").into()); }
            emit.depends = semio_plugin::PublicationDependency::Sources(planned.sources);
            emit.prepared = Some(facts);
            return Ok(ArtifactCommandWorkStep::Complete(emit));
````

**`🧭️place/🦀️.rs`**

Find:
````
/// 🧮️ Most layers one result may create.
````
Replace:
````
#[path = "🔁️republish/🦀️.rs"]
mod republish;
pub use republish::republish;

/// 🧮️ Most layers one result may create.
````

Note for draw-paths-tools: when step C is written, `republish` needs explicit arms over `DrawingMutation` instead of `_ => return None`, so that the compiler names every later event here.

**New file `E/🎮️commands/🎛️edit-selection/🧵️region-job/🧭️place/🔁️republish/🦀️.rs`**
````rust
//! 🔁️ Carries what `place` needs through a publication and places the job's result again on the current document.
use super::*;
use semio_framework_value::DslValue;

impl Planned {
    /// 📦️ What `place` needs and the mutations do not say.
    pub fn facts(&self) -> DslValue {
        let places = |values: Vec<Option<usize>>| semio_framework_value::ToValue::to_value(&values);
        DslValue::object([
            ("owners".to_string(), places(self.drafts.iter().map(|draft| draft.owner).collect())),
            ("anchors".to_string(), places(self.drafts.iter().map(|draft| draft.anchor).collect())),
            ("selected".to_string(), semio_framework_value::ToValue::to_value(&self.selected)),
            ("ordered".to_string(), semio_framework_value::ToValue::to_value(&self.ordered)),
            ("groups".to_string(), semio_framework_value::ToValue::to_value(&self.groups)),
            ("color".to_string(), semio_framework_value::ToValue::to_value(&self.color)),
        ])
    }
}

/// 🔁️ The job's result rebuilt on `current` from its own emission; `None` for an emission of another shape.
pub fn republish(current: &DrawingSnapshot, sources: &[String], facts: Option<&DslValue>, mutations: &[DrawingMutation]) -> Result<Option<(Vec<DrawingMutation>, Vec<String>)>, Fault> {
    let Some(DslValue::Object(fields)) = facts else { return Ok(None) };
    let field = |name: &str| fields.iter().find(|(key, _)| key.as_str() == name).map(|(_, value)| value.clone());
    let read = || -> Option<Planned> {
        let owners: Vec<Option<usize>> = semio_framework_value::FromValue::from_value(field("owners")?).ok()?;
        let anchors: Vec<Option<usize>> = semio_framework_value::FromValue::from_value(field("anchors")?).ok()?;
        let mut planned = Planned::new(sources.to_vec());
        planned.selected = semio_framework_value::FromValue::from_value(field("selected")?).ok()?;
        planned.ordered = semio_framework_value::FromValue::from_value(field("ordered")?).ok()?;
        planned.groups = semio_framework_value::FromValue::from_value(field("groups")?).ok()?;
        planned.color = semio_framework_value::FromValue::from_value(field("color")?).ok()?;
        for mutation in mutations {
            match mutation {
                DrawingMutation::DeleteLayer(value) => planned.deleted.push(value.layer_id.to_string_owner()),
                DrawingMutation::CreateLayer(value) => {
                    let at = planned.drafts.len();
                    planned.drafts.push(Draft { node: value.layer.clone(), owner: *owners.get(at)?, anchor: *anchors.get(at)? });
                }
                _ => return None,
            }
        }
        Some(planned)
    };
    let Some(planned) = read() else { return Ok(None) };
    planned.check(current)?;
    planned.place(current).map(Some)
}
````

**Draw's editor impl**: `publication_source_changed` is theirs (`sources::source_changed(base, current, id, sources::Reads::of(verb), cursor)`). Arm in `rebase_publication` beside theirs:
````rust
        "editSelection" | "knifePaths" | "buildShapes" | "blobPaint" => {
            if let Some(id) = emission.changed.first() {
                return PublicationRebase::Refused(Fault::from(match sources::refusal(base, current, id) {
                    sources::Refusal::Gone => "drawing.publication.source-gone",
                    sources::Refusal::Locked => "drawing.publication.source-locked",
                    sources::Refusal::Changed => "drawing.publication.source-changed",
                }));
            }
            match place::republish(current, emission.sources, emission.prepared, emission.mutations) {
                Ok(Some((mutations, selection))) => PublicationRebase::Settled(PublicationResult { mutations: mutations.into_iter().map(PublicationStep::New).collect(), effects: Some(vec![interaction_select_effect(&selection, "replace")]), selection: None }),
                Ok(None) => PublicationRebase::Unhandled,
                Err(fault) => PublicationRebase::Refused(fault),
            }
        }
````

**Notices** (`S/🧬️schema/📢️fault-notices`; `source-changed` is the colour session's, `source-gone` and `source-locked` are theirs):

| Code | EN | DE |
|---|---|---|
| `drawing.publication.source-order` | The order of these layers changed in the meantime, so nothing was applied. Run it again. | Die Reihenfolge dieser Ebenen wurde inzwischen geändert; es wurde nichts übernommen. Führe die Aktion erneut aus. |
| `drawing.publication.fills-differ` | The fills of these layers no longer match as before, so nothing was applied. Run it again. | Die Füllungen dieser Ebenen passen nicht mehr wie zuvor zusammen; es wurde nichts übernommen. Führe die Aktion erneut aus. |
| `drawing.publication.source-in-boolean` | A layer this action was changing became part of a Boolean layer, so nothing was applied. | Eine Ebene, die diese Aktion ändern sollte, ist inzwischen Teil einer Boolean-Ebene; es wurde nichts übernommen. |

**Work of one settling turn**, counted as the contract counts it (visited layers and path segments): the walk visits the N layers of the current document and the B operand entries of its Booleans, no segments; `check` and `place` each walk once, so 2·N + B. At N = 4,096 that is below 65,536; it grows with the document, not with the emission.

## Layer storage (for the later conversion to shared pages)
No document and no layer list is cloned by the new code (single layers are). Direct reads of the lists that remain, each without an access function that gives sibling order:

| Where | What |
|---|---|
| `🧵️region-job/🧭️place/🦀️.rs` `Index::of` and `walk` | `document.layers.iter()`, `group.children.iter()`: the one walk for parents and sibling order |
| section B, blob: new layer without targets | replaced by `place` (appends at the root without reading the list) |
| section C, `similarity_items` | `document.layers.iter()`, `group.children`: paint order that skips hidden and locked subtrees |

Places that change more than one layer in one edit: divide, trim, merge, crop (all sources deleted, faces created), shape builder (rewritten sources and the united face), knife (every cut layer and its pieces), blob brush (targets deleted, union created). All go through `Planned::place`. Select same changes no layer.

## E. Checks to write and run
- `repo test-file` on the four module tests (`G/{✂️divide,🧩️face-picking,🔪️knife,🫧️blob-merge}/🧪️tests/🔬️unit/🟦️.ts`), then the properties `🎬️actions` and utility `🎬️actions` tests.
- New language-neutral rows: each command in `🧵️region-job/🧪️tests/🧫️fixtures` (locked layer refused, hidden layer refused, one edit, cancel leaves the document unchanged).
- `E/🧪️tests/🌉️args-bridge`, the fault-notice law, and the manifest/schema option law.

## Open
1. Context menu: unchanged by decision.
2. Finished kernel jobs are retired one at a time (`retire`). `close_original_effect_step` (`🧰️framework/…/🧵️job/♻️retirement/🎟️context/🦀️.rs:52`, admission in `close_original_admission`) needs a valid original source parent, a turn that need not yield, at least one item and a grant covering the demand; else it returns `Pending` without moving, and a demand above the whole source grant is a `WorkLimit` error. It is already called from a retained command work step in `📕️norm/…/📇️iso16757/…/✏️editor/📤️step-work/🦀️.rs:110`, and inside `with_original_retirement` in `📐️cad/…/📂️picked-import-job/🦀️.rs:113`; `retire` follows the latter and `work_demands` reports the demand. That the turn grant covers releasing a large kernel buffer is not verified.
3. Progress is a fixed label per stage; `Plan::progress()` counts are not shown because `preview` is `&'static [u8]`.
4. Job progress does not repaint the canvas. A `Progress` turn only sets stage, counters and a preview publication (`🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs:640` and `work_preview` at `:450`). A repaint follows a completed command: `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:134` sets `ui_pending` for every successful `Emit`, and `:627` pushes its `ui_scope` (default `Full`, `📜️declaration/📨️emission/🦀️.rs:84`). That is how `👻️region-preview` appears when its job ends; in between nothing redraws it. So the face progress bar moves only when another command completes, such as the hover of a moving pointer, and the faces appear at the job's end.
5. Every face is fitted to curves on its own, so neighbours may show hairline gaps or overlaps.
6. Blob targets are found by the fill of the first selected layer; the live stroke preview keeps the default overlay colour.
7. Blob touch test is by bounds: a near but not overlapping same-colour shape joins the compound path.
8. Browser journeys (`draw/🧪️tests/🌐️browser/🧭️journeys.mjs`) list tools and may need the three new ones.
9. The shape builder press relies on the retained owner filling the selection: today only the pen gets it at press (`🖐️gesture-owners/🦀️.rs:216`); section D2 adds the three new tools there.

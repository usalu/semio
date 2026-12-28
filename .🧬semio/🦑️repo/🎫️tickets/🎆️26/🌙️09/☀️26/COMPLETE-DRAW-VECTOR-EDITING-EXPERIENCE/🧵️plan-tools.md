# 🧵️ Plan: tools and transforms (package 3)

> Adapted 2026-12-23 for the crate split (files, anchors and crate paths only): `fitting` moved to `geometry-base`; the root-free modules mount there; `knife`, `width_profile`, `curvature`, `parallel`, `divide`, `face_picking` and `blob_merge` are the `geometry-tools` crate (list `geometry-tools`).

Status: the new unmounted modules are written; no Rust was compiled or run. The TypeScript suites of the new modules passed in a Node hand check.
Paths: `D`, `S`, `E`, `CP` as in `🧭️feature-brief-dec22.md`; `G` = `S/🧬️schema/🧮️geometry`; paths starting with `🧰️framework` are relative to the repository root.
The find texts are written against the tree as `check-all-plans.py` sees it before the source `tools` (German spelling, prepared copies, regions).

**Moved by the crate split (2026-12-23, aae0).** `editor-tool` became three crates. What the canvas tool itself calls now mounts in the gesture crate (`✋️canvas-gesture/🦀️.rs`): `curvature-draft`, `edit_limits` and `admit_edit`; their `#[path]` is written from there. The session part of the curvature tool is in `CP/🖊️curve-session` (one added mount), `drafting` is in `CP/🖊️pen-session`, and the canvas window re-exports `outline` instead of mounting it. The content of the edits is unchanged.

## Decisions
- "Scale strokes and effects" is on by default (today's behaviour). Stroke, dash, blur and shadow lengths are stored in layer units under the layer matrix, so a scale already scales them; off divides them by `sqrt|det|` of the world motion.
- Gradient tool `g`, curvature tool `shift+c` (the knife keeps `c`), transform again `mod+alt+r`; no shortcut for anchor alignment (`mod+alt+j` opens the Chrome console).
- Icons `paint-bucket` and `waypoints` (`blend` is only an alias of `combine`).
- Two selected layers show their distances in a read-only inspector row and in the canvas outline, with no canvas lines: two selected is the ordinary state before align, Boolean, clipping and group.
- One source for every measured number: the bounds behind X, Y, width and height (geometry, no stroke or effect), exact glyph rectangles for text.
- Views may rotate: points enter through `canvas_point_to_world`, tolerances divide by the view scale only, overlays are document records, labels get an upright transform.
- Utility counts after this plan: 27 in the manifest and the policy list, 26 ids in `DRAWING_UTILITY_IDS`.
- The new command `canvasPinch` is the last row of the dispatch table.

## Size of one edit on a shared drawing

Limits and the check are the regions plan's `🧮️edit-limits` (mounted here in the tool crate) and notice `drawing.edit.too-large`. `CP/🚦️admit-edit` measures with `encode_op`, refuses the whole edit before publication, and holds the one `shared_drawing` adapter. It answers `false` until the framework tells a command whether a drawing is shared, so nothing is refused today.

Layers per edit, with 512 bytes charged per operation and ids of 40 bytes; content sizes are estimates read from the encoder source (the Rust test measures a transform):

| Edit | Operations per layer | Layers |
|---|---|---|
| transform again, typed field, scaling on | 1 transform | about 1,575 |
| the same, "scale strokes and effects" off | and 1 or 2 appearance | about 735 or 490 |
| resize handle, scaling off | 1 or 2 appearance beside one list | about 1,380 or 710 |
| align or average anchors | 1 path (10 curves) | about 810 paths; one path at most about 4,200 curves |
| two fingers, scaling on | none; three lists of ids | about 5,800 |
| two fingers, scaling off | 1 or 2 appearance | about 1,160 or 650 |

Found out: a typed field at its preview, a resize handle at the press, two fingers at the first move; release and end check again.

## Where the two-finger hook lives
The shared canvas is TypeScript (`react-renderer` and `📐️Canvas2dHost`) and compiles now: it imports the motion module of the framework and the view session's `📷️camera/🔄️rotation/🟦️.ts`, an ordinary file that needs no mount. It passes `rotation: 0` and a turn-free matrix while the camera has no rotation. So the web hook, the motion mounts and the plugin's `canvasPinch` are in Phase B. The calculation is in the framework (`👆️gesture/🤏️motion`) because the framework may not depend on a plugin. The native wgpu hook calls the Rust camera module, which the view session still has to mount: Later.

### Contract of the hook (for the view session)
- Types: `PinchMotion {midpoint, scale, turn, rotation, matrix}` since touch-down, `PinchViewMove {matrix, from, to}`; functions `pinchStart`, `pinchMotion`, `pinchViewMove`, `pinchDocumentMatrix`.
- Units: logical canvas pixels from the canvas top left; `[a,b,c,d,e,f]` with `x' = a*x+c*y+e`, `y' = b*x+d*y+f`; radians from +x towards +y; the 5° dead zone is applied; fingers closer than 8 px keep the last scale and turn.
- Touch-down (the second finger lands): the target, selection or view, is decided by hit-testing both fingers through the full view matrix and kept until all fingers lift.
- View: per move `{matrix, from, to}` relative to the previous move, `matrix` maps `from` to `to`; the view clamps the zoom and keeps the document point under `from` under `to`.
- Selection: the document matrix since touch-down, previewed; committed once when either of the two fingers lifts.
- Cancel (`pointercancel`, pen, hidden window, capture lost): the selection commits nothing; the view keeps what was applied.
- A third finger is ignored; if one of the two lifts, the gesture ends; nothing starts until every finger is up.

## Unmounted modules of this package
In `G`: `🌀️curvature` (with `✏️draft`), `🌈️gradient-drag`, `⚖️appearance-scale`, `⚓️anchor-alignment`, `📏️measure`, `🏷️measure-labels`, `🤲️similarity-parts`. Elsewhere: `CP/🌀️curvature-draft`, `E/🎮️commands/🤏️canvas-pinch`, `E/📌️panels/🔍️properties/📏️pair-distances`, the canvas window's `📏️measure-overlay`, and `👆️gesture/🤏️motion` in the framework.

## Phase B

### 1. Mounts
`similarity` is mounted by the list select-same. `measure` is mounted by the list measure and `anchor_alignment` by the list anchor-align (both go first, coordinator 2026-12-24), so their mounts are gone from here.

**`S/🧬️schema/🧱️geometry-base/🦀️.rs`**

Find:
````
//#endregion 🪢️TaxonomyMounts
````
Replace:
````
#[path = "../🧮️geometry/⚖️appearance-scale/🦀️.rs"]
pub mod appearance_scale;
#[path = "../🧮️geometry/🤲️similarity-parts/🦀️.rs"]
pub mod similarity_parts;
//#endregion 🪢️TaxonomyMounts
````

**`G/🦀️.rs`**

Find:
````
#[path = "🎛️handles/🦀️.rs"]
````
Replace:
````
#[path = "🌈️gradient-drag/🦀️.rs"]
pub mod gradient_drag;
#[path = "🏷️measure-labels/🦀️.rs"]
pub mod measure_labels;
pub use semio_s_artifact_draw_drawing_geometry_base::{appearance_scale, similarity_parts};
#[path = "🎛️handles/🦀️.rs"]
````

### 2. Setting "scale strokes and effects" (`scale:true|false`)

**`G/🎚️transform-panel/🦀️.rs`**

Find:
````
    pub large: f64,
````
Replace:
````
    pub large: f64,
    pub scale: bool,
````

**`G/🎚️transform-panel/🦀️.rs`**

Find:
````
    fn default() -> Self { Self { reference: 0, lock: false, unit: "px", small: 1.0, large: 10.0 } }
````
Replace:
````
    fn default() -> Self { Self { reference: 0, lock: false, unit: "px", small: 1.0, large: 10.0, scale: true } }
````

**`G/🎚️transform-panel/🦀️.rs`**

Find:
````
            "lock" => options.lock = value == "true",
````
Replace:
````
            "scale" => options.scale = value != "false",
            "lock" => options.lock = value == "true",
````

**`G/🎚️transform-panel/🦀️.rs`**

Find:
````
pub fn option_ids(options: &PanelOptions) -> [String; 5] {
    [format!("reference:{}", options.reference), format!("lock:{}", options.lock), format!("unit:{}", options.unit), format!("small:{}", options.small), format!("large:{}", options.large)]
}
````
Replace:
````
pub fn option_ids(options: &PanelOptions) -> [String; 6] {
    [format!("reference:{}", options.reference), format!("lock:{}", options.lock), format!("unit:{}", options.unit), format!("small:{}", options.small), format!("large:{}", options.large)]
}
````

**`G/🎚️transform-panel/🦀️.rs`**

Find:
````
    [format!("reference:{}", options.reference), format!("lock:{}", options.lock), format!("unit:{}", options.unit), format!("small:{}", options.small), format!("large:{}", options.large)]
````
Replace:
````
    [format!("reference:{}", options.reference), format!("lock:{}", options.lock), format!("unit:{}", options.unit), format!("small:{}", options.small), format!("large:{}", options.large), format!("scale:{}", options.scale)]
````

**`G/🎚️transform-panel/🟦️.ts`**

Find:
````
export type PanelOptions = { reference: number; lock: boolean; unit: string; small: number; large: number };
````
Replace:
````
export type PanelOptions = { reference: number; lock: boolean; unit: string; small: number; large: number; scale: boolean };
````

**`G/🎚️transform-panel/🟦️.ts`**

Find:
````
  const options: PanelOptions = { reference: 0, lock: false, unit: "px", small: 1, large: 10 };
````
Replace:
````
  const options: PanelOptions = { reference: 0, lock: false, unit: "px", small: 1, large: 10, scale: true };
````

**`G/🎚️transform-panel/🟦️.ts`**

Find:
````
    if (name === "lock") options.lock = value === "true";
````
Replace:
````
    if (name === "scale") options.scale = value !== "false";
    if (name === "lock") options.lock = value === "true";
````

**`G/🎚️transform-panel/🟦️.ts`**

Find:
````
  return [`reference:${options.reference}`, `lock:${options.lock}`, `unit:${options.unit}`, `small:${options.small}`, `large:${options.large}`];
````
Replace:
````
  return [`reference:${options.reference}`, `lock:${options.lock}`, `unit:${options.unit}`, `small:${options.small}`, `large:${options.large}`, `scale:${options.scale}`];
````

**`S/🧪️tests/🧫️fixtures/🧮️geometry/🎚️transform-panel/🔣️.json`**

Find:
````
    { "ids": [], "options": { "reference": 0, "lock": false, "unit": "px", "small": 1, "large": 10 } },
````
Replace:
````
    { "ids": [], "options": { "reference": 0, "lock": false, "unit": "px", "small": 1, "large": 10, "scale": true } },
````

**`S/🧪️tests/🧫️fixtures/🧮️geometry/🎚️transform-panel/🔣️.json`**

Find:
````
    { "ids": ["reference:8", "lock:true", "unit:mm", "small:0.1", "large:100"], "options": { "reference": 8, "lock": true, "unit": "mm", "small": 0.1, "large": 100 } },
````
Replace:
````
    { "ids": ["reference:8", "lock:true", "unit:mm", "small:0.1", "large:100"], "options": { "reference": 8, "lock": true, "unit": "mm", "small": 0.1, "large": 100, "scale": true } },
````

**`S/🧪️tests/🧫️fixtures/🧮️geometry/🎚️transform-panel/🔣️.json`**

Find:
````
    { "ids": ["reference:9", "unit:cm", "small:3", "nonsense"], "options": { "reference": 0, "lock": false, "unit": "px", "small": 1, "large": 10 } }
````
Replace:
````
    { "ids": ["reference:9", "unit:cm", "small:3", "nonsense"], "options": { "reference": 0, "lock": false, "unit": "px", "small": 1, "large": 10, "scale": true } },
    { "ids": ["scale:false"], "options": { "reference": 0, "lock": false, "unit": "px", "small": 1, "large": 10, "scale": false } }
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
fn choices(options: &PanelOptions, labels: &DrawingPlayLabels) -> [Row; 5] {
````
Replace:
````
fn choices(options: &PanelOptions, labels: &DrawingPlayLabels) -> [Row; 6] {
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
    let [reference, lock, unit, small, large] = option_ids(options);
````
Replace:
````
    let [reference, lock, unit, small, large, scale] = option_ids(options);
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
        Row::Choice { id: "lock", label: labels.proportion_lock, value: lock, items: vec![("lock:false".into(), labels.toggle_off.as_str().into()), ("lock:true".into(), labels.toggle_on.as_str().into())] },
````
Replace:
````
        Row::Choice { id: "lock", label: labels.proportion_lock, value: lock, items: vec![("lock:false".into(), labels.toggle_off.as_str().into()), ("lock:true".into(), labels.toggle_on.as_str().into())] },
        Row::Choice { id: "scale", label: labels.scale_appearance, value: scale, items: vec![("scale:true".into(), labels.toggle_on.as_str().into()), ("scale:false".into(), labels.toggle_off.as_str().into())] },
````

### 3. Terminology (every new label of this package)

**`E/🗣️terminology/🦀️.rs`**

Find:
````
        duplicate_again: native_en "Duplicate Again", native_de "Erneut duplizieren", reuse_en "Duplicate Again", reuse_de "Erneut duplizieren";
````
Replace:
````
        scale_appearance: native_en "Scale Strokes and Effects", native_de "Konturen und Effekte skalieren", reuse_en "Scale Strokes and Effects", reuse_de "Konturen und Effekte skalieren";
        transform_again: native_en "Transform Again", native_de "Erneut transformieren", reuse_en "Transform Again", reuse_de "Erneut transformieren";
        measure_distance: native_en "Distance to {name}: {distances}", native_de "Abstand zu {name}: {distances}", reuse_en "Distance to {name}: {distances}", reuse_de "Abstand zu {name}: {distances}";
        measure_none: native_en "No distance to {name}", native_de "Kein Abstand zu {name}", reuse_en "No distance to {name}", reuse_de "Kein Abstand zu {name}";
        measure_left: native_en "left {length}", native_de "links {length}", reuse_en "left {length}", reuse_de "links {length}";
        measure_right: native_en "right {length}", native_de "rechts {length}", reuse_en "right {length}", reuse_de "rechts {length}";
        measure_top: native_en "top {length}", native_de "oben {length}", reuse_en "top {length}", reuse_de "oben {length}";
        measure_bottom: native_en "bottom {length}", native_de "unten {length}", reuse_en "bottom {length}", reuse_de "unten {length}";
        measure_horizontal: native_en "horizontal {length}", native_de "waagrecht {length}", reuse_en "horizontal {length}", reuse_de "waagrecht {length}";
        measure_vertical: native_en "vertical {length}", native_de "senkrecht {length}", reuse_en "vertical {length}", reuse_de "senkrecht {length}";
        duplicate_again: native_en "Duplicate Again", native_de "Erneut duplizieren", reuse_en "Duplicate Again", reuse_de "Erneut duplizieren";
````

### 4. Stroke and effect leaves

**`CP/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_style::replace_layer_fill::mutation::replace_layer_fill;
````
Replace:
````
use semio_s_artifact_draw_drawing_style::replace_layer_fill::mutation::replace_layer_fill;
use semio_s_artifact_draw_drawing_geometry::appearance_scale::{scaled_compositing, scaled_stroke, stored_factor};
use semio_s_artifact_draw_drawing_geometry::gradient_drag::{drawn_gradient, GradientKind};
use semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke;
use semio_s_artifact_draw_drawing_style::replace_layer_compositing::mutation::replace_layer_compositing;
````

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
//#endregion 🔖️DocumentHelpers
````
Replace:
````
/// ⚖️ The stroke and effect leaves that keep the look of everything `targets` hold while `world` scales them. The one place
/// that writes stroke and effect changes of many layers, so that list operations can replace its leaves here.
pub fn appearance_leaves(document: &DrawingSnapshot, targets: &[String], world: [f64; 6], scaling: bool) -> Vec<DrawingMutation> {
    let factor = stored_factor(world, scaling);
    if factor == 1.0 {
        return Vec::new();
    }
    let mut stack: Vec<&DrawingLayerNode> = semio_s_artifact_draw_drawing_geometry::drawing_placed_layers(document, targets).into_iter().filter(|entry| entry.editable && entry.addressed_ancestor.is_none()).map(|entry| entry.layer).collect();
    let mut leaves = Vec::new();
    while let Some(layer) = stack.pop() {
        let base = layer_base(layer);
        if let Some(stroke) = base.attributes.stroke.as_ref().and_then(|stroke| scaled_stroke(stroke, factor)) {
            leaves.push(replace_layer_stroke(base.id.clone(), Some(stroke)));
        }
        if let Some(effects) = base.attributes.compositing.as_ref().and_then(|value| scaled_compositing(value, factor)) {
            leaves.push(replace_layer_compositing(base.id.clone(), Some(effects)));
        }
        if let DrawingLayerNode::Group(group) = layer {
            stack.extend(group.children.iter());
        }
    }
    leaves
}
//#endregion 🔖️DocumentHelpers
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`** — the limits move below every command that needs them

Find:
````
#[path = "🧮️edit-limits/🦀️.rs"]
pub mod edit_limits;
````
Replace:
````
pub use semio_s_artifact_draw_drawing_editor_tool::edit_limits;
````

**`E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`** — one adapter for every command

Find:
````
fn shared_drawing<A: DrawingApp>(_input: &ArtifactCommandInputs<'_, A>) -> bool {
    false
}
````
Replace:
````
fn shared_drawing<A: DrawingApp>(_input: &ArtifactCommandInputs<'_, A>) -> bool {
    semio_s_artifact_draw_drawing_editor_tool::shared_drawing()
}
````

**`D/✏️editor/🪆️1-any/🎮️commands/✋️canvas-gesture/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_transform::scale_layers::mutation::scale_layers;
````
Replace:
````
use semio_s_artifact_draw_drawing_transform::scale_layers::mutation::scale_layers;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧮️edit-limits/🦀️.rs"]
pub mod edit_limits;
#[path = "../🖱️canvas-pointer-down/🚦️admit-edit/🦀️.rs"]
pub mod admit_edit;
pub use admit_edit::{admit_edit, shared_drawing};
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
    pub options: GeneratorOptions,
````
Replace:
````
    pub options: GeneratorOptions,
    pub scaling: bool,
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
    let leaf = (skew.is_none() && (adds_stop || ctx.active && ctx.cursor != ctx.start)).then(|| ctx.grab.as_ref().and_then(|grab| drawing_grab_leaf(grab, ctx.start, ctx.cursor, ctx.constrained, ctx.centered))).flatten();
````
Replace:
````
    let leaf = (skew.is_none() && (adds_stop || ctx.active && ctx.cursor != ctx.start)).then(|| ctx.grab.as_ref().and_then(|grab| drawing_grab_leaf(grab, ctx.start, ctx.cursor, ctx.constrained, ctx.centered))).flatten();
    let leaf_kept = leaf.clone();
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
    }));
    sink.push(Command::Effect(ToolYield::Commit));
    ctx.grab = None;
````
Replace:
````
    }));
    if let Some(DrawingMutation::ScaleLayers(scaled)) = &leaf_kept {
        let targets = scaled.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
        let world = semio_s_artifact_draw_drawing_geometry::drawing_scaling_matrix(scaled.pivot_x, scaled.pivot_y, scaled.scale_x, scaled.scale_y);
        for (index, extra) in appearance_leaves(&release.base.document, &targets, world, release.scaling).into_iter().enumerate() {
            sink.push(Command::Effect(ToolYield::upsert(format!("{DRAWING_TOOL_LEAF_KEY}-appearance-{index}"), extra)));
        }
    }
    sink.push(Command::Effect(ToolYield::Commit));
    ctx.grab = None;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer: pointer.clone(), threshold, base,identity:None,options:self.window_config.generator_options() }))?;
````
Replace:
````
            self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer: pointer.clone(), threshold, base,identity:None,options:self.window_config.generator_options(), scaling: self.scales_appearance() }))?;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            return Ok(Some(self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base, identity, options }))?));
````
Replace:
````
            return Ok(Some(self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base, identity, options, scaling: self.scales_appearance() }))?));
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        let mut emit = self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base,identity,options:self.window_config.generator_options() }))?;
````
Replace:
````
        let mut emit = self.step(canvas_tool::Event::PointerUp(DrawingRelease { pointer, threshold, base,identity,options:self.window_config.generator_options(), scaling: self.scales_appearance() }))?;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    /// 🖱️ One press on the canvas.
````
Replace:
````
    /// ⚖️ The panel setting "scale strokes and effects".
    fn scales_appearance(&self) -> bool {
        semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options(self.interaction.options.iter().map(String::as_str)).scale
    }

    /// 🚦️ Refuses at the press a resize whose edit a shared drawing cannot take, before anything is dragged.
    pub fn admit_resize(&self, document: &DrawingSnapshot) -> Result<(), Fault> {
        let Some(DrawingGrab::Layers { targets, handle: Some((0..=7, _)) }) = self.tool.context().grab.as_ref() else { return Ok(()) };
        if !crate::shared_drawing() {
            return Ok(());
        }
        let names = targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
        let mut edit = vec![scale_layers(targets.clone(), 0.0, 0.0, 2.0, 2.0)];
        edit.extend(crate::appearance_leaves(document, &names, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], self.scales_appearance()));
        crate::admit_edit(&edit)
    }
    /// 🖱️ One press on the canvas.
````

**`E/🖐️gesture-owners/🦀️.rs`** — the settings are read before the release

Find:
````
                let mut released = session.release(command.command_id(), pointer, base)?;
                if let Some(emit) = released.as_mut() {
                    session.interaction.options = original.interaction_state.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
````
Replace:
````
                session.interaction.options = original.interaction_state.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                let mut released = session.release(command.command_id(), pointer, base)?;
                if let Some(emit) = released.as_mut() {
````

**`E/🖐️gesture-owners/🦀️.rs`** — a resize too large to share is refused at the press

Find:
````
            match session.prepare_grab(snapshot,ids,point_ids) {
                Ok(false)=>return Ok(None),
                Err(fault)=>{ self.abandon(live_key); return Err(fault); },
                Ok(true)=>{},
            }
````
Replace:
````
            match session.prepare_grab(snapshot,ids,point_ids) {
                Ok(false)=>return Ok(None),
                Err(fault)=>{ self.abandon(live_key); return Err(fault); },
                Ok(true)=>{},
            }
            session.interaction.options = original.interaction_state.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
            if let Err(fault)=session.admit_resize(snapshot) { self.abandon(live_key); return Err(fault); }
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    let moved=preview.transformation.as_ref().filter(|(ids,_)|shared&&!preview.duplicate&&ids.len()>DRAWING_SHARED_MOVE_LIMIT);
````
Replace:
````
    let kept=preview.transformation.as_ref().filter(|_|!semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options(options.iter().map(String::as_str)).scale&&matches!(preview.context.grab,Some(crate::DrawingGrab::Layers { handle: Some(_), .. })));
    let restroked=match (kept,plan) {
        (Some((ids,matrix)),Some(plan))=>{
            let factor=semio_s_artifact_draw_drawing_geometry::appearance_scale::stored_factor(*matrix,false);
            semio_s_artifact_draw_drawing_scene::view::selected_ids(plan,ids).into_iter().filter_map(|id|semio_s_artifact_draw_drawing_model::find_drawing_layer(document,id).and_then(|layer|semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.stroke.as_ref()).and_then(|stroke|semio_s_artifact_draw_drawing_geometry::appearance_scale::scaled_stroke(stroke,factor)).map(|stroke|(id.to_string(),stroke))).collect::<Vec<_>>()
        }
        _=>Vec::new(),
    };
    let moved=preview.transformation.as_ref().filter(|(ids,_)|shared&&!preview.duplicate&&ids.len()>DRAWING_SHARED_MOVE_LIMIT);
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    let moved=preview.transformation.as_ref().filter(|(ids,_)|shared&&!preview.duplicate&&ids.len()>DRAWING_SHARED_MOVE_LIMIT);
````
Replace:
````
    let moved=preview.transformation.as_ref().filter(|(ids,_)|shared&&!preview.duplicate&&ids.len()>DRAWING_SHARED_MOVE_LIMIT&&kept.is_none());
````

### 5. Gradient tool

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
    Gradient { layer_id: String, source: FillStyle, matrix: [f64; 6], part: GradientPart, tolerance: f64 },
````
Replace:
````
    Gradient { layer_id: String, source: FillStyle, matrix: [f64; 6], part: GradientPart, tolerance: f64 },
    GradientDraw { layer_id: String, source: Option<FillStyle>, matrix: [f64; 6] },
````

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
        DrawingGrab::Gradient { layer_id, source, matrix, part, tolerance } => gradient_drag(source, *part, *matrix, start, cursor, *tolerance).map(|fill| replace_layer_fill(layer_id.clone().into(), Some(fill))),
````
Replace:
````
        DrawingGrab::GradientDraw { layer_id, source, matrix } => {
            let radial = matches!(source, Some(FillStyle::RadialGradient { .. })) != centered;
            let kind = if radial { GradientKind::Radial } else { GradientKind::Linear };
            drawn_gradient(source.as_ref(), kind, *matrix, start, cursor, constrained).map(|fill| replace_layer_fill(layer_id.clone().into(), Some(fill)))
        }
        DrawingGrab::Gradient { layer_id, source, matrix, part, tolerance } => gradient_drag(source, *part, *matrix, start, cursor, *tolerance).map(|fill| replace_layer_fill(layer_id.clone().into(), Some(fill))),
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
    pressed(event).is_some_and(|pointer| pointer.utility == "editNodes" || (pointer.utility == "selectDirect" && !pointer.ctrl && !pointer.meta))
````
Replace:
````
    pressed(event).is_some_and(|pointer| matches!(pointer.utility.as_str(), "editNodes" | "gradient") || (pointer.utility == "selectDirect" && !pointer.ctrl && !pointer.meta))
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
impl LayerGrabPreparation {
````
Replace:
````
/// 🌈️ What the gradient tool fills: the visible, unlocked, fillable layer at `path`.
fn gradient_target(document: &DrawingSnapshot, path: TracePath) -> Option<DrawingGrab> {
    let mut prefix = path;
    while prefix.len > 0 {
        let base = trace_layer_base(drawing_layer_at_path(&document.layers, &prefix)?);
        if base.locked || !base.visible { return None; }
        prefix.len -= 1;
    }
    let layer = drawing_layer_at_path(&document.layers, &path)?;
    if matches!(layer, DrawingLayerNode::Group(_) | DrawingLayerNode::Image(_)) { return None; }
    let base = trace_layer_base(layer);
    Some(DrawingGrab::GradientDraw { layer_id: base.id.to_string_owner(), source: base.attributes.fill.clone(), matrix: trace_path_matrix(&document.layers, &path)? })
}

impl LayerGrabPreparation {
````

**`CP/🖌️drawing-session/🦀️.rs`** — after the handle test, so handles win

Find:
````
            let start=query.drag_start.expect("a grab preparation starts at its press");
            let handle=query.cursor.selection_bounds.and_then(|bounds|semio_s_artifact_draw_drawing_geometry::handles::hit_handle(bounds,start,self.window_config.viewport.zoom).map(|handle|(handle,bounds)));
````
Replace:
````
            if self.active_utility_id == "gradient" {
                query.grab_prepared = true;
                let hit = query.cursor.best.as_ref().map(|candidate| candidate.path);
                let selected = match ids {
                    [id] => query.cursor.selected_paths.iter().copied().find(|path| drawing_layer_at_path(&document.layers, path).is_some_and(|layer| trace_layer_base(layer).id.eq_str(id))),
                    _ => None,
                };
                query.preserve_selection = hit.is_none() && selected.is_some();
                if let Some(grab) = hit.or(selected).and_then(|path| gradient_target(document, path)) {
                    self.step(canvas_tool::Event::Grab(grab))?;
                }
                return Ok(true);
            }
            let start=query.drag_start.expect("a grab preparation starts at its press");
            let handle=query.cursor.selection_bounds.and_then(|bounds|semio_s_artifact_draw_drawing_geometry::handles::hit_handle(bounds,start,self.window_config.viewport.zoom).map(|handle|(handle,bounds)));
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
            if (active_utility_id=="editNodes" || active_utility_id=="selectDirect") && pointer.generation.is_none() && !session.tool.matches("cropping") {
````
Replace:
````
            if matches!(active_utility_id,"editNodes"|"selectDirect"|"gradient") && pointer.generation.is_none() && !session.tool.matches("cropping") {
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
                query.constrained=pointer.shift || active_utility_id=="selectDirect" && (pointer.ctrl || pointer.meta);
````
Replace:
````
                query.constrained=active_utility_id!="gradient" && (pointer.shift || active_utility_id=="selectDirect" && (pointer.ctrl || pointer.meta));
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
                query.pick_deep=(pointer.ctrl || pointer.meta) && active_utility_id!="editNodes";
````
Replace:
````
                query.pick_deep=active_utility_id=="gradient" || (pointer.ctrl || pointer.meta) && active_utility_id!="editNodes";
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            DrawingGrab::Gradient { ref layer_id, .. } | DrawingGrab::TextPath { ref layer_id, .. } => {
````
Replace:
````
            DrawingGrab::Gradient { ref layer_id, .. } | DrawingGrab::GradientDraw { ref layer_id, .. } | DrawingGrab::TextPath { ref layer_id, .. } => {
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            Some(DrawingGrab::Gradient { .. } | DrawingGrab::TextPath { .. }) | None => (None, None),
````
Replace:
````
            Some(DrawingGrab::Gradient { .. } | DrawingGrab::GradientDraw { .. } | DrawingGrab::TextPath { .. }) | None => (None, None),
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            (DrawingGrab::Gradient { layer_id, .. }, Some(DrawingMutation::ReplaceLayerFill(replacement))) => replacement.fill.map(|fill| (layer_id.clone(), fill)),
````
Replace:
````
            (DrawingGrab::Gradient { layer_id, .. } | DrawingGrab::GradientDraw { layer_id, .. }, Some(DrawingMutation::ReplaceLayerFill(replacement))) => replacement.fill.map(|fill| (layer_id.clone(), fill)),
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`** — preview on a layer without fill, then the unscaled strokes

Find:
````
    if let Some((layer_id,fill))=&preview.gradient {
        for node in &mut scene_nodes {
            if node.id==layer_id.as_str()&&node.fill.is_some() {node.fill=Some(fill);}
        }
    }
````
Replace:
````
    if let Some((layer_id,fill))=&preview.gradient {
        for node in &mut scene_nodes {
            if node.id==layer_id.as_str()&&(node.fill.is_some()||matches!(preview.context.grab,Some(crate::DrawingGrab::GradientDraw { .. }))&&!node.segments.is_empty()) {node.fill=Some(fill);}
        }
    }
    for node in &mut scene_nodes {
        if node.stroke.is_some() { if let Some((_,stroke))=restroked.iter().find(|(id,_)|id.as_str()==node.id) { node.stroke=Some(stroke); } }
    }
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    if let Some(group)=crate::entered_group(document,selection) {
````
Replace:
````
    if active_utility=="gradient"&&preview.transformation.is_none() { records.extend(gradient_overlay_records(document,&scene_nodes,selection,config.viewport.zoom.max(1e-6))); }
    if let Some(group)=crate::entered_group(document,selection) {
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
        "pen" | "shapePolygon" | "text" | "eyedropper" | "booleanCombine" | "trace" => Some("click"),
````
Replace:
````
        "pen" | "shapePolygon" | "text" | "eyedropper" | "booleanCombine" | "trace" | "curvature" => Some("click"),
        "gradient" => Some("drag"),
````

### 6. Utility lists (both new tools), written against the regions result

**`S/🧬️schema/🦀️.rs`**

Find:
````
pub const DRAWING_UTILITY_IDS: &[&str] = &["selectMarquee", "selectLasso", "selectDirect", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "measure", "booleanCombine", "shapeBuilder", "trace", "transformMove"];
````
Replace:
````
pub const DRAWING_UTILITY_IDS: &[&str] = &["selectMarquee", "selectLasso", "selectDirect", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "measure", "booleanCombine", "shapeBuilder", "trace", "transformMove", "curvature", "gradient"];
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .utility(drawing_utility("trace", LocalizedLabel::native("Trace", "Nachzeichnen"), "scan-line", Some("Combine"), UtilityCategory::Utilities))
````
Replace:
````
            .utility(UtilityDefinition { keys: Some("g".into()), ..drawing_utility("gradient", LocalizedLabel::native("Gradient", "Verlauf"), "paint-bucket", Some("Drawing"), UtilityCategory::Utilities) })
            .utility(UtilityDefinition { keys: Some("shift+c".into()), ..drawing_utility("curvature", LocalizedLabel::native("Curvature", "Kurvenzug"), "waypoints", Some("Drawing"), UtilityCategory::Utilities) })
            .utility(drawing_utility("trace", LocalizedLabel::native("Trace", "Nachzeichnen"), "scan-line", Some("Combine"), UtilityCategory::Utilities))
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
                "pen".into(), "pencil".into(), "brush".into(), "blobBrush".into(), "eraser".into(), "knife".into(), "text".into(), "shapeRect".into(), "shapeRoundedRect".into(), "shapeEllipse".into(), "shapeLine".into(), "shapePolygon".into(), "shapeRegularPolygon".into(), "shapeStar".into(), "shapeArc".into(), "shapeSpiral".into(), "eyedropper".into(),
````
Replace:
````
                "pen".into(), "pencil".into(), "brush".into(), "blobBrush".into(), "eraser".into(), "knife".into(), "text".into(), "shapeRect".into(), "shapeRoundedRect".into(), "shapeEllipse".into(), "shapeLine".into(), "shapePolygon".into(), "shapeRegularPolygon".into(), "shapeStar".into(), "shapeArc".into(), "shapeSpiral".into(), "eyedropper".into(), "gradient".into(), "curvature".into(),
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
   "type": "array", "minItems": 24, "maxItems": 24, "uniqueItems": true,
````
Replace:
````
   "type": "array", "minItems": 26, "maxItems": 26, "uniqueItems": true,
````

**`E/🪛️utilities/🎬️actions/🧬️schema/🔣️.json`**

Find:
````
     "id": {"enum": ["selectLasso", "selectDirect", "editNodes", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "measure", "booleanCombine", "shapeBuilder", "trace", "transformMove"]},
````
Replace:
````
     "id": {"enum": ["selectLasso", "selectDirect", "editNodes", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "measure", "booleanCombine", "shapeBuilder", "trace", "transformMove", "gradient", "curvature"]},
````

**`E/🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json`**

Find:
````
  {"id": "trace", "allowsActionsWhileActive": true},
````
Replace:
````
  {"id": "gradient", "allowsActionsWhileActive": true},
  {"id": "curvature", "allowsActionsWhileActive": true},
  {"id": "trace", "allowsActionsWhileActive": true},
````

**`E/🪛️utilities/🎬️actions/🧪️tests/🟦️.ts`**

Find:
````
 const db=new Database(":memory:");try{const actual=db.query("SELECT json_array_length(json_extract(?1,'$.utilities')) AS utilities, json_array_length(json_extract(?2,'$.cases')) AS interruptions").get(JSON.stringify(policy),JSON.stringify(interruption));expect(actual).toEqual({utilities:24,interruptions:8});expect(interruption.cases.every(row=>policy.utilities.some(utility=>utility.id===row.utility))).toBe(true);}finally{db.close();}
````
Replace:
````
 const db=new Database(":memory:");try{const actual=db.query("SELECT json_array_length(json_extract(?1,'$.utilities')) AS utilities, json_array_length(json_extract(?2,'$.cases')) AS interruptions").get(JSON.stringify(policy),JSON.stringify(interruption));expect(actual).toEqual({utilities:26,interruptions:8});expect(interruption.cases.every(row=>policy.utilities.some(utility=>utility.id===row.utility))).toBe(true);}finally{db.close();}
````

**`E/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`**

Find:
````
    assert_eq!(utility_ids, ["selectLasso", "selectDirect", "editNodes", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "booleanCombine", "shapeBuilder", "trace", "transformMove"],);
````
Replace:
````
    assert_eq!(utility_ids, ["selectLasso", "selectDirect", "editNodes", "pen", "pencil", "brush", "blobBrush", "eraser", "knife", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "booleanCombine", "shapeBuilder", "gradient", "curvature", "trace", "transformMove"],);
````

### 7. Curvature tool

**`CP/🦀️.rs`**

Find:
````
mod pen_session;
````
Replace:
````
mod pen_session;
#[path = "🖊️curve-session/🦀️.rs"]
mod curve_session;
````

**`D/✏️editor/🪆️1-any/🎮️commands/✋️canvas-gesture/🦀️.rs`**

Find:
````
pub use pen_draft::*;
````
Replace:
````
pub use pen_draft::*;
#[path = "../🖱️canvas-pointer-down/🌀️curvature-draft/🦀️.rs"]
mod curvature_draft;
pub use curvature_draft::*;
````

**`CP/🎯️tool-context/🦀️.rs`**

Find:
````
    pub crop: Option<DrawingCropDraft>,
````
Replace:
````
    pub crop: Option<DrawingCropDraft>,
    pub curve: semio_s_artifact_draw_drawing_geometry_tools::curvature::CurvatureDraftState,
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
            PenDown(DrawingPenPress),
````
Replace:
````
            PenDown(DrawingPenPress),
            CurveDown(DrawingCurvePress),
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
            on Once => idle do yield_once;
````
Replace:
````
            on Once => idle do yield_once;
            on CurveDown => bending do start_curve;
````

**`CP/🛠️canvas-tool/🦀️.rs`**

Find:
````
        state pulling {
````
Replace:
````
        state curving {
            on PointerMove => curving do track_draft;
            on CurveDown => bending do press_curve;
            on CommitDraft => idle do yield_curve;
            on RemoveAnchor if curve_keeps_points => curving do remove_curve_point;
            on RemoveAnchor => idle do discard_curve;
            on Escape => idle do discard_curve;
        }
        state bending {
            on PointerMove => bending do drag_curve;
            on PointerUp if curve_closing => idle do close_curve;
            on PointerUp => curving do release_curve;
            on PressLost => curving do release_curve;
            on CommitDraft => idle do yield_curve;
            on RemoveAnchor if curve_keeps_points => curving do remove_curve_point;
            on RemoveAnchor => idle do discard_curve;
            on Escape => idle do discard_curve;
        }
        state pulling {
````

**`CP/🖊️pen-draft/🦀️.rs`**

Find:
````
pub fn draft_preview_segments(ctx: &DrawingToolContext, pressed: bool) -> Vec<PathSegment> {
````
Replace:
````
pub fn draft_preview_segments(ctx: &DrawingToolContext, pressed: bool) -> Vec<PathSegment> {
    if ctx.utility == "curvature" {
        return curve_preview_segments(ctx, pressed);
    }
````

**`CP/🖊️pen-session/🦀️.rs`**

Find:
````
    pub fn drafting(&self) -> bool {
        self.tool.matches("drafting") || self.tool.matches("pulling")
    }
````
Replace:
````
    pub fn drafting(&self) -> bool {
        ["drafting", "pulling", "curving", "bending"].iter().any(|state| self.tool.matches(state))
    }
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        if pointer.utility == "pen" {
````
Replace:
````
        if pointer.utility == "curvature" {
            return self.press_curve_tool(pointer);
        }
        if pointer.utility == "pen" {
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        let world = if ["pressing", "dragging", "shaping", "drafting"].iter().any(|state| self.tool.matches(state)) { self.snap_pointer(world, constrained, centered) } else { world };
````
Replace:
````
        let world = if ["pressing", "dragging", "shaping", "drafting", "curving", "bending"].iter().any(|state| self.tool.matches(state)) { self.snap_pointer(world, constrained, centered) } else { world };
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        if self.tool.matches("pulling") {
````
Replace:
````
        if self.tool.matches("pulling") || self.tool.matches("bending") {
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            let identity=if context.pen.closing {self.draft_identity(&base,&context)?} else {None};
````
Replace:
````
            let identity=if context.pen.closing || context.curve.closing() {self.draft_identity(&base,&context)?} else {None};
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        if context.points.len()<2 || context.pen.continuation.is_some() { return Ok(None); }
````
Replace:
````
        if (if context.utility=="curvature" {context.curve.points.len()} else {context.points.len()})<2 || context.pen.continuation.is_some() { return Ok(None); }
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        Ok(Some(self.with_identity_control(|control|crate::prepare_identity(&base.document,if context.utility=="pen"{"path"}else{"shape:polygon"},operation,control))?))
````
Replace:
````
        Ok(Some(self.with_identity_control(|control|crate::prepare_identity(&base.document,if matches!(context.utility.as_str(),"pen"|"curvature"){"path"}else{"shape:polygon"},operation,control))?))
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
pressed: self.tool.matches("pulling"), pen_hint: 
````
Replace:
````
pressed: self.tool.matches("pulling") || self.tool.matches("bending"), pen_hint: 
````

**`CP/🦀️.rs`**

Find:
````
    if pointer.utility == "pen" && session.base.is_none() {
````
Replace:
````
    if matches!(pointer.utility.as_str(), "pen" | "curvature") && session.base.is_none() {
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
            records.push(overlay_record("overlay:pen:anchors",identity,&anchors,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
````
Replace:
````
            records.push(overlay_record("overlay:pen:anchors",identity,&anchors,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,1.0/zoom));
        }
        if ctx.utility == "curvature" {
            let radius=4.0/config.viewport.zoom.max(1e-6);
            let (mut smooth,mut corners)=(Vec::new(),Vec::new());
            for entry in &ctx.curve.points {
                let [x,y]=entry.point;
                if entry.corner { corners.extend([PathSegment::Move {to:[x,y-radius]},PathSegment::Line {to:[x+radius,y]},PathSegment::Line {to:[x,y+radius]},PathSegment::Line {to:[x-radius,y]},PathSegment::Close]); }
                else { smooth.extend([PathSegment::Move {to:[x-radius,y-radius]},PathSegment::Line {to:[x+radius,y-radius]},PathSegment::Line {to:[x+radius,y+radius]},PathSegment::Line {to:[x-radius,y+radius]},PathSegment::Close]); }
            }
            let identity=[1.0,0.0,0.0,1.0,0.0,0.0];
            records.push(overlay_record("overlay:curvature:smooth",identity,&smooth,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,radius/4.0));
            records.push(overlay_record("overlay:curvature:corners",identity,&corners,Some([1.0;4]),DRAWING_OVERLAY_SELECTION_STROKE,radius/4.0));
        }
````

### 8. Transform again

> Anchor alignment is not part of this section any more: the list anchor-align goes first and defines the same names (coordinator 2026-12-24).

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::transform_section::{enclosing, last_transform, read, roots, union, Items, AGAIN};
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::transform_section::{enclosing, last_transform, read, roots, union, Items, AGAIN};
use semio_s_artifact_draw_drawing_editor_tool::appearance_leaves;
use semio_s_artifact_draw_drawing_editor_tool::admit_edit;
use semio_s_artifact_draw_drawing_geometry::{drawing_rotation_matrix, drawing_scaling_matrix};
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
pub fn measures(operation: &str) -> bool {
    FIELDS.iter().any(|(name, _)| *name == operation) || SPACINGS.contains(&operation) || operation.ends_with("ToArtboard") || operation.ends_with("ToKey")
}
````
Replace:
````
pub fn measures(operation: &str) -> bool {
    FIELDS.iter().any(|(name, _)| *name == operation) || SPACINGS.contains(&operation) || operation.ends_with("ToArtboard") || operation.ends_with("ToKey") || operation == "transformAgain"
}
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
pub fn handles(operation: &str) -> bool {
    measures(operation) || matches!(operation, "duplicateAgain" | "option" | "find" | "searchLayers" | "renameLayer" | "moveIntoGroup" | "moveOutOfGroup" | "enterGroup" | "leaveGroup")
}
````
Replace:
````
pub fn handles(operation: &str) -> bool {
    measures(operation) || matches!(operation, "duplicateAgain" | "transformAgain" | "option" | "find" | "searchLayers" | "renameLayer" | "moveIntoGroup" | "moveOutOfGroup" | "enterGroup" | "leaveGroup")
}
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
fn translations(deltas: Vec<[f64; 2]>) -> impl Iterator<Item = [f64; 6]> { deltas.into_iter().map(|[x, y]| [1.0, 0.0, 0.0, 1.0, x, y]) }
````
Replace:
````
fn targets(items: &Items<'_>) -> Vec<String> { items.iter().map(|(layer, _, _)| layer_base(layer).id.to_string_owner()).collect() }
fn translations(deltas: Vec<[f64; 2]>) -> impl Iterator<Item = [f64; 6]> { deltas.into_iter().map(|[x, y]| [1.0, 0.0, 0.0, 1.0, x, y]) }
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
    Ok((moved(&items, std::iter::repeat(world))?, Some(world)))
````
Replace:
````
    let mut mutations = moved(&items, std::iter::repeat(world))?;
    if matches!(field, "width" | "height") {
        mutations.extend(appearance_leaves(document, &targets(&items), world, options.scale));
    }
    admit_edit(&mutations)?;
    Ok((mutations, Some(world)))
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
    if measures(operation) { return Ok(transformed(plan_aligned(document, ids, operation, texts)?, &settings, None)); }
````
Replace:
````
    if operation == "transformAgain" {
        let world = last_transform(&settings).ok_or_else(|| Fault::from("drawing.transform.repeat-nothing"))?;
        let items = roots(document, ids, texts)?;
        let mut mutations = moved(&items, std::iter::repeat(world))?;
        mutations.extend(appearance_leaves(document, &targets(&items), world, options.scale));
        admit_edit(&mutations)?;
        return Ok(transformed(mutations, &settings, None));
    }
    if measures(operation) { return Ok(transformed(plan_aligned(document, ids, operation, texts)?, &settings, None)); }
````

**`E/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`**

Find:
````
    let [DrawingMutation::DragLayers(drag)] = emit.artifact_mutations.as_slice() else { return Ok(()) };
    let world = [1.0, 0.0, 0.0, 1.0, drag.dx, drag.dy];
    let targets = drag.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>();
    emit.effects.push(option_selection_effect(&remembering(&session.interaction.options, world)));
    if alt {
        let (mutations, copies) = plan_repeated(document, &targets, world, session, admission)?;
        emit.artifact_mutations = mutations;
        emit.effects.push(interaction_select_effect(&copies, "replace"));
    }
    Ok(())
````
Replace:
````
    admit_edit(&emit.artifact_mutations)?;
    let (world, copied) = match emit.artifact_mutations.first() {
        Some(DrawingMutation::DragLayers(drag)) => ([1.0, 0.0, 0.0, 1.0, drag.dx, drag.dy], Some(drag.targets.iter().map(|target| target.to_string_owner()).collect::<Vec<_>>())),
        Some(DrawingMutation::RotateLayers(turn)) => (drawing_rotation_matrix(turn.pivot_x, turn.pivot_y, turn.angle), None),
        Some(DrawingMutation::ScaleLayers(scaled)) => (drawing_scaling_matrix(scaled.pivot_x, scaled.pivot_y, scaled.scale_x, scaled.scale_y), None),
        _ => return Ok(()),
    };
    emit.effects.push(option_selection_effect(&remembering(&session.interaction.options, world)));
    if let (true, Some(targets)) = (alt, copied) {
        let (mutations, copies) = plan_repeated(document, &targets, world, session, admission)?;
        emit.artifact_mutations = mutations;
        emit.effects.push(interaction_select_effect(&copies, "replace"));
    }
    Ok(())
````

**`E/🎮️commands/🎛️edit-selection/🧬️schema/🔣️.json`**

Find:
````
        "duplicateAgain",
````
Replace:
````
        "duplicateAgain", "transformAgain",
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
                    semio_plugin::ActionArgOption::new("duplicateAgain", LocalizedLabel::native("Duplicate Again", "Erneut duplizieren")),
````
Replace:
````
                    semio_plugin::ActionArgOption::new("duplicateAgain", LocalizedLabel::native("Duplicate Again", "Erneut duplizieren")),
                    semio_plugin::ActionArgOption::new("transformAgain", LocalizedLabel::native("Transform Again", "Erneut transformieren")),
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .keybinding_with_args("mod+shift+d", "editSelection", drawing_operation_args("duplicateAgain"))
````
Replace:
````
            .keybinding_with_args("mod+shift+d", "editSelection", drawing_operation_args("duplicateAgain"))
            .keybinding_with_args("mod+alt+r", "editSelection", drawing_operation_args("transformAgain"))
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
    if last_transform(settings).is_some() { rows.push(Row::Action { operation: "duplicateAgain".into(), label: labels.duplicate_again.as_str().into() }); }
````
Replace:
````
    if last_transform(settings).is_some() { rows.push(Row::Action { operation: "duplicateAgain".into(), label: labels.duplicate_again.as_str().into() }); }
    if last_transform(settings).is_some() { rows.push(Row::Action { operation: "transformAgain".into(), label: labels.transform_again.as_str().into() }); }
````

### 10. Two fingers: plugin

**`CP/🦀️.rs`**

Find:
````
pub mod canvas_escape;
````
Replace:
````
pub mod canvas_escape;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🤏️canvas-pinch/🦀️.rs"]
pub mod canvas_pinch;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        let gradient = context.grab.as_ref().filter(|grab| dragging || matches!(grab, DrawingGrab::Gradient { part: GradientPart::Line, .. })).and_then(|grab| match (grab, drawing_grab_leaf(grab, context.start, context.cursor, context.constrained, context.centered)) {
````
Replace:
````
        let transformation = transformation.or_else(|| self.pinch.clone());
        let gradient = context.grab.as_ref().filter(|grab| dragging || matches!(grab, DrawingGrab::Gradient { part: GradientPart::Line, .. })).and_then(|grab| match (grab, drawing_grab_leaf(grab, context.start, context.cursor, context.constrained, context.centered)) {
````

**`E/🦀️.rs`**

Find:
````
use semio_s_artifact_draw_drawing_editor_tool::{canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pointer_move, canvas_pointer_up};
````
Replace:
````
use semio_s_artifact_draw_drawing_editor_tool::{canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pinch, canvas_pointer_move, canvas_pointer_up};
````

**`E/🦀️.rs`** — last row of the table

Find:
````
    }
}

// 🧷️ `app_commands!`
````
Replace:
````
        "canvasPinch" as "canvas-pinch" => canvas_pinch::CanvasPinch,
    }
}

// 🧷️ `app_commands!`
````

**`E/🛂️manifest/🦀️.rs`**

Find:
````
            .action_interactive_job("canvasPointerMove", semio_plugin::InteractiveJobClassification::Migrated)
````
Replace:
````
            .action_interactive_job("canvasPointerMove", semio_plugin::InteractiveJobClassification::Migrated)
            .action_with(drawing_input_event("canvasPinch", LocalizedLabel::native("Transform with Two Fingers", "Mit zwei Fingern transformieren"), ActionKind::Mutation))
            .action_interactive_job("canvasPinch", semio_plugin::InteractiveJobClassification::Migrated)
````

**`E/🔏️proof-catalogs/🦀️.rs`**

Find:
````
        tools: ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape"]
````
Replace:
````
        tools: ["canvasPointerDown", "canvasPinch", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape"]
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
pub const DRAWING_GESTURE_TOOL_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape"];
````
Replace:
````
pub const DRAWING_GESTURE_TOOL_IDS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape", "canvasPinch"];
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact] },
````
Replace:
````
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasPinch", lanes: &[semio_plugin::ArtifactToolPublicationLane::Presence, semio_plugin::ArtifactToolPublicationLane::Artifact] },
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
            _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.command"), "the retained Drawing gesture owner rejects non-gesture commands")),
````
Replace:
````
            DrawingCommand::CanvasPinch(payload) => {
                session.interaction.ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                session.interaction.options = original.interaction_state.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                canvas_pointer_down::canvas_pinch::handle(payload, &doc, &cfg, session).map(|mut emit| {
                    if let Some(world) = payload.motion().filter(|_| payload.phase == "end" && !emit.artifact_mutations.is_empty()) {
                        emit.effects.push(canvas_pointer_down::option_selection_effect(&semio_s_artifact_draw_drawing_editor_commands::edit_selection::panel::remembering(&session.interaction.options, world)));
                    }
                    emit
                })
            }
            _ => Err(Fault::new(FaultOrigin::App, FaultCode::new("drawing.gesture.command"), "the retained Drawing gesture owner rejects non-gesture commands")),
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
        if session.tool.at_rest() && session.trace_pointer.is_none() {
````
Replace:
````
        if session.tool.at_rest() && session.trace_pointer.is_none() && session.pinch.is_none() {
````

**`E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`**

Find:
````
    ];
    assert_eq!(every_command().len(), expected_keywords.len()
````
Replace:
````
        "canvas-pinch",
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
        DrawingCommand::CanvasPinch(canvas_pinch::CanvasPinch { matrix: vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0], scale: 1.0, turn: 0.0, phase: "cancel".into() }),
    ]
}

#[test]
fn drawing_action_brid
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    if !shared { meta.push(("selectionIds".to_string(), DslValue::Array(selection.iter().cloned().map(DslValue::String).collect()))); }
````
Replace:
````
    if active_utility.starts_with("select") && !selection.iter().any(|id|semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,id)) {
        if let Some(scene)=prepared {
            if let Ok(Some([x,y,r,b]))=semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(scene,selection) {
                let quad=DslValue::Array([[x,y],[r,y],[r,b],[x,b]].iter().map(|corner|semio_framework_value::ToValue::to_value(&corner.to_vec())).collect());
                meta.push(("pinch".to_string(), DslValue::object([("quad".to_string(), quad)])));
            }
        }
    }
    if !shared { meta.push(("selectionIds".to_string(), DslValue::Array(selection.iter().cloned().map(DslValue::String).collect()))); }
````

### 11. Two fingers: motion module and shared web canvas

**`🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🦀️.rs`**

Find:
````
pub use grip_pick::*;
````
Replace:
````
pub use grip_pick::*;

#[path = "🤏️motion/🦀️.rs"]
mod motion;
pub use motion::*;
````

**`🧰️framework/📦️packages/🟦️typescript/🟦️.ts`**

Find:
````
export type { PalmVerdict, GesturePointer, GesturePointers, GestureRecognizerState, GestureTransition, GestureVerdict, OrbitPose, OrbitProjection, OrbitVector, PinchFrame, PinchStep, ZoomBounds, ZoomNotchFactors } from "../../🔨️modules/🕹️interaction/👆️gesture/🟦️.ts";
````
Replace:
````
export type { PalmVerdict, GesturePointer, GesturePointers, GestureRecognizerState, GestureTransition, GestureVerdict, OrbitPose, OrbitProjection, OrbitVector, PinchFrame, PinchStep, ZoomBounds, ZoomNotchFactors } from "../../🔨️modules/🕹️interaction/👆️gesture/🟦️.ts";
export * from "../../🔨️modules/🕹️interaction/👆️gesture/🤏️motion/🟦️.ts";
````

**`🧰️framework/🧪️tests/🎚️config/🟦️.ts`**

Find:
````
    include: ["🔨️modules/🕹️interaction/👆️gesture/🧪️tests/🔬️unit/✋️palm-guard.test.ts", "🔨️modules/🎠️kernel/🚪️io-router/🧪️tests/🟦️.ts", "🔨️modules/🎠️kernel/🧪️tests/🧪️createturnoutcomebroadcast/🟦️.ts", "🔨️modules/🖼️assets/🧪️tests/🧪️metabolism-icon-codegen/🟦️.ts"],
````
Replace:
````
    include: ["🔨️modules/🕹️interaction/👆️gesture/🧪️tests/🔬️unit/✋️palm-guard.test.ts", "🔨️modules/🕹️interaction/👆️gesture/🤏️motion/🧪️tests/🔬️unit/🟦️.ts", "🔨️modules/🎠️kernel/🚪️io-router/🧪️tests/🟦️.ts", "🔨️modules/🎠️kernel/🧪️tests/🧪️createturnoutcomebroadcast/🟦️.ts", "🔨️modules/🖼️assets/🧪️tests/🧪️metabolism-icon-codegen/🟦️.ts"],
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
import { GestureRecognizer, PalmGuard, type PinchStep } from "@semio-tech/framework";
````
Replace:
````
import { GestureRecognizer, PalmGuard, type PinchPoint } from "@semio-tech/framework";
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
  /** 🤏️ One two-finger step from the shared `👆️gesture` recognizer (surface pixels). A session without it
   * still gets the recognizer's suppression: its single-pointer lane never sees a pinch's contacts. */
  pinch?(step: PinchStep): void;
````
Replace:
````
  /** 🤏️ Two fingers from the shared `👆️gesture` recognizer, in surface pixels and finger order: the second one landed, one
   * of them moved, the gesture ended. A session without these still gets the recognizer's suppression. */
  pinchBegin?(fingers: readonly [PinchPoint, PinchPoint]): void;
  pinchMove?(fingers: readonly [PinchPoint, PinchPoint]): void;
  pinchEnd?(cancelled: boolean): void;
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
    let pressed: number | null = null;
````
Replace:
````
    let pressed: number | null = null;
    let pair: readonly [number, number] | null = null;
    const fingers = () => pair!.map((id) => { const found = gestures.pointers.find((candidate) => candidate.pointerId === id)!; return [found.x, found.y] as const; }) as unknown as readonly [PinchPoint, PinchPoint];
    const endPinch = (cancelled: boolean) => { if (!pair) return; pair = null; session.pinchEnd?.(cancelled); };
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
    const abort = () => {
````
Replace:
````
    const abort = () => {
      endPinch(true);
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
        session.pointerCancel?.(pressed ?? ev.pointerId);
````
Replace:
````
        session.pointerCancel?.(pressed ?? ev.pointerId);
        pair = [gestures.pointers[0]!.pointerId, gestures.pointers[1]!.pointerId];
        session.pinchBegin?.(fingers());
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
        session.pinch?.(verdict.step);
````
Replace:
````
        if (pair) session.pinchMove?.(fingers());
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
      if (gestures.up(ev.pointerId).kind !== "single" || pressed !== ev.pointerId) return;
````
Replace:
````
      if (pair?.includes(ev.pointerId)) endPinch(false);
      if (gestures.up(ev.pointerId).kind !== "single" || pressed !== ev.pointerId) return;
````

**`🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx`**

Find:
````
      if (ev.type !== "pointerleave" && gestures.up(ev.pointerId).kind !== "single") return;
````
Replace:
````
      if (ev.type !== "pointerleave" && pair?.includes(ev.pointerId)) endPinch(true);
      if (ev.type !== "pointerleave" && gestures.up(ev.pointerId).kind !== "single") return;
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts`**

Find:
````
import { canvas2dLayerRecords, fitCanvasFrame, type Canvas2dFrameInsets, type Canvas2dFraming, type MergeMode, type PinchStep } from "@semio-tech/framework";
````
Replace:
````
import { canvas2dLayerRecords, fitCanvasFrame, type Canvas2dFrameInsets, type Canvas2dFraming, type MergeMode, type PinchMatrix, type PinchMotion, type PinchPoint, type PinchViewMove, pinchDocumentMatrix, pinchMotion, pinchStart, pinchViewMove, ROTATION_DEAD_ZONE } from "@semio-tech/framework";
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts`**

Find:
````
import { type CanvasCamera, canvasPinchCamera, sameCanvasCamera, screenToWorldLogical, wheelCameraAtScreen, zoomCameraAtScreen } from "../📷️camera-math/🟦️.ts";
````
Replace:
````
import { type CanvasCamera, sameCanvasCamera, screenToWorldLogical, wheelCameraAtScreen, zoomCameraAtScreen } from "../📷️camera-math/🟦️.ts";
import { applyGesture, rotatedScreenToWorld, viewMatrix, type RotatedCamera, type ViewPoint } from "../../../../../../../../🔨️modules/🖼️canvas/📷️camera/🔄️rotation/🟦️.ts";
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🖍️layer-paint/🟦️.ts`**

Find:
````
  /** 💤️ On the meta layer: `false` says the app wants no pointer moves while the selection utility is armed, nothing is pressed and no gesture runs. */
````
Replace:
````
  /** 🤏️ On the meta layer: the world corners two fingers must both start in to transform the selection. */
  readonly pinch?: { readonly quad: readonly (readonly [number, number])[] };
  /** 💤️ On the meta layer: `false` says the app wants no pointer moves while the selection utility is armed, nothing is pressed and no gesture runs. */
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts`**

Find:
````
  pinch(step: PinchStep): void {
    const next = canvasPinchCamera(this.camera, step, this.logicalWidth, this.logicalHeight);
    this.camera = next;
    this.onCameraChange(next, "gesture");
  }
````
Replace:
````
  private pinching: { readonly target: PinchTarget; readonly from: readonly [PinchPoint, PinchPoint]; readonly view: PinchMatrix; motion: PinchMotion } | null = null;

  private pendingPinch: Record<string, unknown> | null = null;
  private readonly pinchFrame = createFrameCoalescer(() => this.flushPinch());

  private turnedCamera(): RotatedCamera {
    return { x: this.camera.x, y: this.camera.y, zoom: this.camera.zoom || 1, rotation: 0 };
  }

  private viewSize(): ViewPoint {
    return [this.logicalWidth, this.logicalHeight];
  }

  private onSelection([x, y]: PinchPoint, quad: readonly (readonly [number, number])[]): boolean {
    const [atX, atY] = rotatedScreenToWorld(this.turnedCamera(), this.viewSize(), [x, y]);
    const sides = quad.map(([ax, ay], index) => { const [bx, by] = quad[(index + 1) % quad.length]!; return Math.sign((bx - ax) * (atY - ay) - (by - ay) * (atX - ax)); });
    return sides.every((side) => side >= 0) || sides.every((side) => side <= 0);
  }

  pinchBegin(from: readonly [PinchPoint, PinchPoint]): void {
    const quad = this.parseLayers().find((record) => record.role === "meta" && record.pinch)?.pinch?.quad;
    const target: PinchTarget = quad && from.every((finger) => this.onSelection(finger, quad)) ? "selection" : "view";
    this.pinching = { target, from, view: viewMatrix(this.turnedCamera(), this.viewSize()), motion: pinchStart(from) };
  }

  pinchMove(to: readonly [PinchPoint, PinchPoint]): void {
    const held = this.pinching;
    if (!held) return;
    const next = pinchMotion(held.from, to, held.motion, ROTATION_DEAD_ZONE);
    if (held.target === "view") this.applyViewMove(pinchViewMove(held.motion, next));
    else this.sendPinch(held.view, next, "move");
    held.motion = next;
  }

  pinchEnd(cancelled: boolean): void {
    const held = this.pinching;
    this.pinching = null;
    if (held?.target === "selection") this.sendPinch(held.view, held.motion, cancelled ? "cancel" : "end");
  }

  private sendPinch(view: PinchMatrix, motion: PinchMotion, phase: "move" | "end" | "cancel"): void {
    const matrix = pinchDocumentMatrix(view, motion.matrix);
    if (!matrix) return;
    this.pendingPinch = { matrix: [...matrix], scale: motion.scale, turn: motion.turn, phase };
    if (phase === "move") return this.pinchFrame.request();
    this.pinchFrame.cancel();
    this.flushPinch();
  }

  private flushPinch(): void {
    const args = this.pendingPinch;
    this.pendingPinch = null;
    if (args) void this.onPointer?.("canvasPinch", args);
  }

  /** 🔭️ Pan, zoom and turn of one two-finger step. */
  applyViewMove({ matrix, from, to }: PinchViewMove): void {
    const scale = Math.hypot(matrix[0], matrix[1]);
    const upright: PinchMatrix = [scale, 0, 0, scale, to[0] - scale * from[0], to[1] - scale * from[1]];
    const next = applyGesture(this.turnedCamera(), this.viewSize(), { matrix: upright, from, to });
    if (!next) return;
    this.camera = { x: next.x, y: next.y, zoom: next.zoom };
    this.onCameraChange(this.camera, "gesture");
  }
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎞️camera-paint-count/paint-count.test.ts`**

Find:
````
    s.pinch({ scale: 1.1, centerX: 400, centerY: 300, panX: 4, panY: 2 } as never);
````
Replace:
````
    s.applyViewMove({ matrix: [1.1, 0, 0, 1.1, 4, 2], from: [400, 300], to: [444, 332] });
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️touch/🟦️.tsx`**

Find:
````
  const session: WasmCanvasSession = { attachCanvas: async () => {}, setSize: () => {}, renderFrame: () => {}, pointerDown: at("down"), pointerMove: at("move"), pointerUp: at("up"), doubleClick: at("double"), pointerCancel: () => void (calls.at(-1) === "cancel" || calls.push("cancel")), pinch: () => void (calls.at(-1) === "pinch" || calls.push("pinch")) };
````
Replace:
````
  const session: WasmCanvasSession = { attachCanvas: async () => {}, setSize: () => {}, renderFrame: () => {}, pointerDown: at("down"), pointerMove: at("move"), pointerUp: at("up"), doubleClick: at("double"), pointerCancel: () => void (calls.at(-1) === "cancel" || calls.push("cancel")), pinchMove: () => void (calls.at(-1) === "pinch" || calls.push("pinch")) };
````

## Later

Apply only when the named prerequisite has landed.

### 12. Native wgpu canvas
Prerequisite: the view session's `pub mod rotation;` in `📷️camera`. The pinch is recognised in `⌨️scene-input` (no file is missing), compiled by `semio-renderer-wgpu-scene-render`, which already reaches `interaction::gesture` through `semio-framework`.

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪞️scene-render/📦️packages/🦀️rust/Cargo.toml`**

Find:
````
semio-framework = { path = "../../../../../../../../../../📦️packages/🦀️rust" }
````
Replace:
````
semio-framework = { path = "../../../../../../../../../../📦️packages/🦀️rust" }
semio-framework-canvas-camera = { path = "../../../../../../../../../../🔨️modules/🖼️canvas/📷️camera/📦️packages/🦀️rust" }
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
use super::*;
````
Replace:
````
use super::*;
use semio_framework::interaction::gesture::{pinch_document_matrix, pinch_motion, pinch_view_move, PinchMotion, ROTATION_DEAD_ZONE};
use semio_framework_canvas_camera::rotation::{apply_gesture, view_matrix, RotatedCamera};
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
/// 🤏️ Moves one finger of a two-finger gesture: the world point between the fingers stays between them while the
````
Replace:
````
#[derive(Clone, Copy)]
struct CanvasPinch { pointers: [ui_render::PointerId; 2], from: [[f64; 2]; 2], view: [f64; 6], selection: bool, motion: PinchMotion }

thread_local! { static CANVAS_PINCH: std::cell::RefCell<std::collections::BTreeMap<String, CanvasPinch>> = Default::default(); }

fn canvas_turned(viewport: &Viewport) -> RotatedCamera {
    RotatedCamera { x: f64::from(viewport.x), y: f64::from(viewport.y), zoom: f64::from(viewport.zoom.max(0.01)), rotation: 0.0 }
}

fn canvas_on_selection(scene: &UiComponentSceneNode, view: [f64; 6], fingers: [[f64; 2]; 2]) -> bool {
    let Some(canvas) = scene.canvas_2d.as_ref() else { return false };
    let layers = semio_renderer_wgpu_scene_state::canvas_meta_layers(canvas);
    let Some(quad) = layers.iter().find_map(|layer| layer["pinch"]["quad"].as_array()) else { return false };
    let corners: Vec<[f64; 2]> = quad.iter().filter_map(|corner| Some([corner[0].as_f64()?, corner[1].as_f64()?])).map(|[x, y]| [view[0] * x + view[2] * y + view[4], view[1] * x + view[3] * y + view[5]]).collect();
    corners.len() == 4 && fingers.iter().all(|finger| {
        let sides = (0..4).map(|at| { let (a, b) = (corners[at], corners[(at + 1) % 4]); (b[0] - a[0]) * (finger[1] - a[1]) - (b[1] - a[1]) * (finger[0] - a[0]) }).collect::<Vec<_>>();
        sides.iter().all(|side| *side >= 0.0) || sides.iter().all(|side| *side <= 0.0)
    })
}

fn write_canvas_pinch_action(controller_id: &str, surface_id: &str, matrix: [f64; 6], motion: &PinchMotion, phase: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    let bytes = semio_ui_action::checked_action_string_bytes(&[controller_id, "canvasPinch", "surfaceId", surface_id, "matrix", "scale", "turn", "phase", phase])?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(controller_id, "canvasPinch", bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), surface_id)?;
        builder.begin_array(Some("matrix"))?;
        for entry in matrix {
            builder.number(None, entry)?;
        }
        builder.end_container()?;
        builder.number(Some("scale"), motion.scale)?;
        builder.number(Some("turn"), motion.turn)?;
        builder.string(Some("phase"), phase)?;
        builder.end_container()
    })?;
    batch.publish_with(|| {})
}

fn finish_canvas_pinch(host_id: &str, controller_id: &str, surface_id: &str, phase: &str, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    let Some(held) = CANVAS_PINCH.with(|cell| cell.borrow_mut().remove(host_id)) else { return Ok(()) };
    match pinch_document_matrix(held.view, held.motion.matrix) {
        Some(document) if held.selection => write_canvas_pinch_action(controller_id, surface_id, document, &held.motion, phase, input),
        _ => Ok(()),
    }
}
/// 🤏️ Moves one finger of a two-finger gesture: the world point between the fingers stays between them while the
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
fn canvas_pinch_move(scene: &UiComponentSceneNode, inner: Rect, moved: &CanvasGesture, x: f32, y: f32) {
    let other = CANVAS_GESTURE.with(|cell| cell.borrow().slots.iter().flatten().find(|active| active.kind == CanvasGestureKind::Pinch && active.host_id == moved.host_id && active.pointer_id != moved.pointer_id).map(|active| (active.last_x, active.last_y)));
    if let Some((ox, oy)) = other {
        let distance = |ax: f32, ay: f32| (ax - ox).hypot(ay - oy).max(1.0);
        let scale = distance(x, y) / distance(moved.last_x, moved.last_y);
        mutate_scene_state(&scene.host_id, |state| {
            let zoom = state.viewport.zoom.max(0.01);
            let anchor = state.viewport.screen_to_world((moved.last_x + ox) * 0.5, (moved.last_y + oy) * 0.5, inner);
            let next = (zoom * scale).clamp(0.05, 32.0);
            state.viewport = Viewport { x: anchor.0 - ((x + ox) * 0.5 - inner.x - inner.w * 0.5) / next, y: anchor.1 - ((y + oy) * 0.5 - inner.y - inner.h * 0.5) / next, zoom: next };
            state.camera_dispatch_controller_id = Some(scene.controller_id.clone());
        });
        schedule_scene_camera_dispatch(&scene.host_id, &scene.surface_id);
    }
    CANVAS_GESTURE.with(|cell| {
        if let Some(active) = cell.borrow_mut().get_mut(moved.pointer_id) {
            (active.last_x, active.last_y) = (x, y);
        }
    });
}
````
Replace:
````
fn canvas_pinch_move(scene: &UiComponentSceneNode, inner: Rect, moved: &CanvasGesture, x: f32, y: f32, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    let other = CANVAS_GESTURE.with(|cell| cell.borrow().slots.iter().flatten().find(|active| active.kind == CanvasGestureKind::Pinch && active.host_id == moved.host_id && active.pointer_id != moved.pointer_id).map(|active| (active.last_x, active.last_y)));
    let held = CANVAS_PINCH.with(|cell| cell.borrow().get(&moved.host_id).copied());
    if let (Some((ox, oy)), Some(mut held)) = (other, held) {
        let local = |x: f32, y: f32| [f64::from(x - inner.x), f64::from(y - inner.y)];
        let to = if moved.pointer_id == held.pointers[0] { [local(x, y), local(ox, oy)] } else { [local(ox, oy), local(x, y)] };
        let next = pinch_motion(held.from, to, &held.motion, ROTATION_DEAD_ZONE);
        if held.selection {
            if let Some(document) = pinch_document_matrix(held.view, next.matrix) {
                write_canvas_pinch_action(&scene.controller_id, &scene.surface_id, document, &next, "move", input)?;
            }
        } else {
            let step = pinch_view_move(&held.motion, &next);
            let [a, b, ..] = step.matrix;
            let scale = a.hypot(b);
            let upright = [scale, 0.0, 0.0, scale, step.to[0] - scale * step.from[0], step.to[1] - scale * step.from[1]];
            mutate_scene_state(&scene.host_id, |state| {
                let size = [f64::from(inner.w), f64::from(inner.h)];
                if let Some(turned) = apply_gesture(&canvas_turned(&state.viewport), size, upright, step.from, step.to) {
                    state.viewport = Viewport { x: turned.x as f32, y: turned.y as f32, zoom: turned.zoom as f32 };
                    state.camera_dispatch_controller_id = Some(scene.controller_id.clone());
                }
            });
            schedule_scene_camera_dispatch(&scene.host_id, &scene.surface_id);
        }
        held.motion = next;
        CANVAS_PINCH.with(|cell| cell.borrow_mut().insert(moved.host_id.clone(), held));
    }
    CANVAS_GESTURE.with(|cell| {
        if let Some(active) = cell.borrow_mut().get_mut(moved.pointer_id) {
            (active.last_x, active.last_y) = (x, y);
        }
    });
    Ok(())
}
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
        canvas_pinch_move(scene, inner, pinching, x, y);
````
Replace:
````
        canvas_pinch_move(scene, inner, pinching, x, y, input)?;
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
    for (contact, last_x, last_y) in [(first.pointer_id, first.last_x, first.last_y), (pointer_id, x, y)] {
        CANVAS_GESTURE.with(|cell| {
            cell.borrow_mut().insert(CanvasGesture {
                pointer_id: contact,
                kind: CanvasGestureKind::Pinch,
                window_id: window_id.to_string(),
                document_generation,
                host_id: scene.host_id.clone(),
                surface_id: scene.surface_id.clone(),
                controller_id: scene.controller_id.clone(),
                rect: inner,
                viewport,
                last_x,
                last_y,
                button: 0,
                pen: false,
                cancellation_requested: false,
            })
        });
    }
    Ok(true)
}
````
Replace:
````
    for (contact, last_x, last_y) in [(first.pointer_id, first.last_x, first.last_y), (pointer_id, x, y)] {
        CANVAS_GESTURE.with(|cell| {
            cell.borrow_mut().insert(CanvasGesture {
                pointer_id: contact,
                kind: CanvasGestureKind::Pinch,
                window_id: window_id.to_string(),
                document_generation,
                host_id: scene.host_id.clone(),
                surface_id: scene.surface_id.clone(),
                controller_id: scene.controller_id.clone(),
                rect: inner,
                viewport,
                last_x,
                last_y,
                button: 0,
                pen: false,
                cancellation_requested: false,
            })
        });
    }
    let local = |x: f32, y: f32| [f64::from(x - inner.x), f64::from(y - inner.y)];
    let from = [local(first.last_x, first.last_y), local(x, y)];
    let view = view_matrix(&canvas_turned(&viewport), [f64::from(inner.w), f64::from(inner.h)]);
    let pinch = CanvasPinch { pointers: [first.pointer_id, pointer_id], from, view, selection: canvas_on_selection(scene, view, from), motion: PinchMotion::start(from) };
    CANVAS_PINCH.with(|cell| cell.borrow_mut().insert(scene.host_id.clone(), pinch));
    Ok(true)
}
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
    if !down && active.is_none() {
        return Ok(false);
    }
````
Replace:
````
    if !down && active.is_none() {
        return Ok(false);
    }
    if !down && active.as_ref().is_some_and(|active| active.kind == CanvasGestureKind::Pinch) {
        finish_canvas_pinch(&scene.host_id, &scene.controller_id, &scene.surface_id, "end", input)?;
    }
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs`**

Find:
````
        if !retired {
            return Ok(false);
        }
````
Replace:
````
        if !retired {
            return Ok(false);
        }
        if active.kind == CanvasGestureKind::Pinch {
            finish_canvas_pinch(&active.host_id, &active.controller_id, &active.surface_id, "cancel", input)?;
        }
````

### 13. The camera gains a rotation (web)
Prerequisite: the view session gave `CanvasCamera` a `rotation` field. Until then these lines do not type-check.

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts`**

Find:
````
    return { x: this.camera.x, y: this.camera.y, zoom: this.camera.zoom || 1, rotation: 0 };
````
Replace:
````
    return { x: this.camera.x, y: this.camera.y, zoom: this.camera.zoom || 1, rotation: this.camera.rotation ?? 0 };
````

**`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts`**

Find:
````
  applyViewMove({ matrix, from, to }: PinchViewMove): void {
    const scale = Math.hypot(matrix[0], matrix[1]);
    const upright: PinchMatrix = [scale, 0, 0, scale, to[0] - scale * from[0], to[1] - scale * from[1]];
    const next = applyGesture(this.turnedCamera(), this.viewSize(), { matrix: upright, from, to });
    if (!next) return;
    this.camera = { x: next.x, y: next.y, zoom: next.zoom };
    this.onCameraChange(this.camera, "gesture");
  }
````
Replace:
````
  applyViewMove(move: PinchViewMove): void {
    const next = applyGesture(this.turnedCamera(), this.viewSize(), move);
    if (!next) return;
    this.camera = next;
    this.onCameraChange(this.camera, "gesture");
  }
````

## Later: what the list measure does not have (pair distances, the screen reader sentence, the Alt-hover distances)

> Moved out of the applied sections 2026-12-24: the list measure goes first and defines `measure` and `measure_overlay`. Re-author this against that list before applying it.

> The list measure brings the two-point Measure tool and mounts the geometry module measure. Skip that mount here; the Alt-hover overlay of this section is still open.
The outline summary is already a polite live region (`📐️Canvas2dHost/🌳️outline`), so the sentence goes there. Alt-hover has priority while Alt is held. Limits: releasing Alt without moving leaves the lines until the next move; the keyboard way to choose a second layer is selecting two.

**`E/📌️panels/🔍️properties/🦀️.rs`**

Find:
````
pub mod transform_section;
````
Replace:
````
pub mod transform_section;
#[path="📏️pair-distances/🦀️.rs"]
pub mod pair_distances;
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
    Action { operation: String, label: String },
````
Replace:
````
    Action { operation: String, label: String },
    Reading { sentence: String },
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
        Row::Action { operation, label } => {
````
Replace:
````
        Row::Reading { sentence } => {
            return ui::tree_item(ui::Label(text(sentence)?)).try_id(format!("{ROOT}.distance")).map_err(|_| error())?.try_build().map_err(|_| error());
        }
        Row::Action { operation, label } => {
````

**`E/📌️panels/🔍️properties/🎚️transform/🦀️.rs`**

Find:
````
    rows(document, ids, selected, eligibility, settings, texts, labels)
}
````
Replace:
````
    let mut panel = rows(document, ids, selected, eligibility, settings, texts, labels);
    if let Some(sentence) = super::pair_distances::pair_sentence(document, ids, settings, texts, labels) { panel.align.push(Row::Reading { sentence }); }
    panel
}
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
fn panel_texts(document: &DrawingSnapshot, operation: Option<semio_plugin::AppRenderOperationContext>) -> std::collections::BTreeMap<String, [f64; 4]> {
````
Replace:
````
fn panel_texts(document: &DrawingSnapshot, operation: Option<semio_plugin::AppRenderOperationContext>, selected: bool) -> std::collections::BTreeMap<String, [f64; 4]> {
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
    operation.filter(|_| document.artboard.is_none()).map(|operation| semio_s_artifact_draw_drawing_scene_mounted::text_rectangles(operation.app_instance_id, operation.canonical_base_revision)).unwrap_or_default()
````
Replace:
````
    operation.filter(|_| selected || document.artboard.is_none()).map(|operation| semio_s_artifact_draw_drawing_scene_mounted::text_rectangles(operation.app_instance_id, operation.canonical_base_revision)).unwrap_or_default()
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
        DRAWING_PLAY_BODY_PROPERTIES => properties_panel::render_with_preview(document, &[], &[], &[], None, &panel_texts(document, doc.render_operation()), labels, &windows),
````
Replace:
````
        DRAWING_PLAY_BODY_PROPERTIES => properties_panel::render_with_preview(document, &[], &[], &[], None, &panel_texts(document, doc.render_operation(), false), labels, &windows),
````

**`E/🖥️play-app/🦀️.rs`**

Find:
````
            return properties_panel::render_with_preview(doc.snapshot, &interaction.selection(DRAWING_INTERACTION_DOMAIN).ids, &interaction.selection(DRAWING_POINT_DOMAIN).ids, &interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids, preview.as_ref(), &panel_texts(doc.snapshot, doc.render_operation()), semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state), &semio_plugin::TreeWindows::for_body(view_state, body_key)).map(semio_plugin::built_to_component_tree);
````
Replace:
````
            return properties_panel::render_with_preview(doc.snapshot, &interaction.selection(DRAWING_INTERACTION_DOMAIN).ids, &interaction.selection(DRAWING_POINT_DOMAIN).ids, &interaction.selection(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).ids, preview.as_ref(), &panel_texts(doc.snapshot, doc.render_operation(), !interaction.selection(DRAWING_INTERACTION_DOMAIN).ids.is_empty()), semio_plugin::resolve_labels::<DrawingPlayLabels>(view_state), &semio_plugin::TreeWindows::for_body(view_state, body_key)).map(semio_plugin::built_to_component_tree);
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
pub use crate::outline;
````
Replace:
````
pub use crate::outline;
#[path = "📏️measure-overlay/🦀️.rs"]
mod measure_overlay;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    pub field_preview: Vec<DrawingMutation>,
````
Replace:
````
    pub field_preview: Vec<DrawingMutation>,
    /// 📏️ The layer an Alt-hover measures to, and whether the running hover asks for it.
    pub measure: Option<String>,
    pub measuring: bool,
    /// 🤏️ What two fingers would do to the selection.
    pub pinch: Option<(Vec<String>, [f64; 6])>,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
            field_preview: Vec::new(),
````
Replace:
````
            field_preview: Vec::new(),
            measure: None,
            measuring: false,
            pinch: None,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    pub effect: Vec<DrawingMutation>,
````
Replace:
````
    pub effect: Vec<DrawingMutation>,
    /// 📏️ The layer an Alt-hover measures to.
    pub measure: Option<String>,
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
        DrawingGesturePreview { faces: None, text_path, peers: Vec::new(), crop: context.crop.as_ref().and_then(DrawingCropDraft::preview), duplicate, outlines: Vec::new(), sequence: self.preview_seq, phase, context: context.clone(), transformation, node_translation, gradient, guides: if self.tool.at_rest() { Vec::new() } else { self.snapping.guides.clone() }, pressed: self.tool.matches("pulling") || self.tool.matches("bending"), pen_hint: self.visible_pen_hint(), text_edit: None, effect: self.field_preview.clone() }
````
Replace:
````
        DrawingGesturePreview { faces: None, text_path, peers: Vec::new(), crop: context.crop.as_ref().and_then(DrawingCropDraft::preview), duplicate, outlines: Vec::new(), sequence: self.preview_seq, phase, context: context.clone(), transformation, node_translation, gradient, guides: if self.tool.at_rest() { Vec::new() } else { self.snapping.guides.clone() }, pressed: self.tool.matches("pulling") || self.tool.matches("bending"), pen_hint: self.visible_pen_hint(), text_edit: None, effect: self.field_preview.clone(), measure: self.measure.clone() }
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    pub fn press(&mut self, mut pointer: DrawingPointer) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
````
Replace:
````
    pub fn press(&mut self, mut pointer: DrawingPointer) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        self.measure = None;
        self.measuring = false;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    pub fn cancel(&mut self) -> Emit<DrawingMutation, NoConfigMutation> {
````
Replace:
````
    pub fn cancel(&mut self) -> Emit<DrawingMutation, NoConfigMutation> {
        self.measure = None;
        self.measuring = false;
````

**`CP/🖌️drawing-session/🦀️.rs`**

Find:
````
    /// 🖱️ One press on the canvas.
````
Replace:
````
    /// 📏️ Measures to `target` from the selection; `None` ends it.
    pub fn preview_measure(&mut self, target: Option<String>) {
        if self.measure != target {
            self.measure = target;
            self.preview_seq = self.preview_seq.wrapping_add(1);
        }
    }
    /// 🖱️ One press on the canvas.
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
                if session.active_utility_id == "pen" {
````
Replace:
````
                session.interaction.ids = original.interaction_state.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.as_slice().to_vec()).unwrap_or_default();
                session.measuring = payload.alt && !session.interaction.ids.is_empty() && (session.active_utility_id.starts_with("select") || session.active_utility_id == "editNodes");
                if session.active_utility_id == "pen" {
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
            let query = session.point_query.take().expect("the exact published query remains retained");
````
Replace:
````
            let query = session.point_query.take().expect("the exact published query remains retained");
            if query.hover {
                let measured = query.cursor.best.as_ref().map(|candidate| candidate.layer_id.clone()).filter(|id| session.measuring && !ids.contains(id));
                if session.measure != measured { session.preview_measure(measured); }
            }
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
            if session.tool.at_rest() && session.trace_pointer.is_none() && !session.pen_hovering() {
````
Replace:
````
            if session.tool.at_rest() && session.trace_pointer.is_none() && !session.pen_hovering() && session.measure.is_none() && session.pinch.is_none() {
````

**`E/🖐️gesture-owners/🦀️.rs`**

Find:
````
        if session.tool.at_rest() && session.trace_pointer.is_none() && session.point_query.is_none() && !session.pen_hovering() {
````
Replace:
````
        if session.tool.at_rest() && session.trace_pointer.is_none() && session.point_query.is_none() && !session.pen_hovering() && session.measure.is_none() && session.pinch.is_none() {
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    meta.push(("outline".to_string(), picture.memo.outline(state, [labels.outline_label.as_str(), active_utility], selection, &[point_selection, options].concat(), || outline::canvas_outline_indexed(document, labels, active_utility, selection, point_selection, options, &scene_nodes, &picture.index))));
````
Replace:
````
    let chosen_unit=semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options(options.iter().map(String::as_str)).unit;
    let zoom=config.viewport.zoom.max(1e-6);
    let found=prepared.and_then(|scene|measure_overlay::measured_once(document,revision,scene,selection,preview.measure.as_deref(),labels));
    let measured=found.as_ref().map(|found|{
        let view=[zoom,0.0,0.0,zoom,-config.viewport.x*zoom,-config.viewport.y*zoom];
        let factor=semio_s_artifact_draw_drawing_geometry::transform_panel::unit_factor(chosen_unit).unwrap_or(1.0);
        (semio_s_artifact_draw_drawing_geometry::measure_labels::measure_lines(found.boxes[0],found.boxes[1],view,factor,chosen_unit),found.name.as_str())
    });
    let mut outline=picture.memo.outline(state, [labels.outline_label.as_str(), active_utility], selection, &[point_selection, options].concat(), || outline::canvas_outline_indexed(document, labels, active_utility, selection, point_selection, options, &scene_nodes, &picture.index));
    if let (Some((lines,name)),DslValue::Object(fields))=(&measured,&mut outline) {
        let words=semio_s_artifact_draw_drawing_editor_interaction::panels::properties::pair_distances::measure_words(labels);
        let sentence=semio_s_artifact_draw_drawing_geometry::measure_labels::measure_sentence(lines,name,&words);
        if let Some((_,DslValue::String(summary)))=fields.iter_mut().find(|(key,_)|key=="summary") { summary.push_str(". "); summary.push_str(&sentence); }
    }
    meta.push(("outline".to_string(), outline));
````

**`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`**

Find:
````
    if !preview.guides.is_empty() {
````
Replace:
````
    if let (true,Some((lines,_)))=(preview.measure.is_some(),&measured) { records.extend(measure_overlay::measure_records(lines,zoom)); }
    if !preview.guides.is_empty() {
````

**`E/✋️gesture-modifiers/🔣️.json`**

Find:
````
  {"id": "shape.move", "keys": ["space"], "gesture": {"en": "Draw a shape", "de": "Form zeichnen"}, "effect": {"en": "move it", "de": "verschieben"}, "utilities": ["shapeRect", "shapeEllipse", "shapeRoundedRect", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "text", "shapeLine"]}
````
Replace:
````
  {"id": "measure.distances", "keys": ["alt"], "gesture": {"en": "Point at another object", "de": "Auf ein anderes Objekt zeigen"}, "effect": {"en": "show the distances", "de": "Abstände anzeigen"}, "utilities": ["selectMarquee", "selectLasso", "selectDirect", "editNodes"]},
  {"id": "gradient.radial", "keys": ["alt"], "gesture": {"en": "Drag a gradient", "de": "Verlauf ziehen"}, "effect": {"en": "radial instead of linear", "de": "radial statt linear"}, "utilities": ["gradient"]},
  {"id": "curvature.corner", "keys": ["alt"], "gesture": {"en": "Click", "de": "Klicken"}, "effect": {"en": "corner point", "de": "Eckpunkt"}, "utilities": ["curvature"]},
  {"id": "shape.move", "keys": ["space"], "gesture": {"en": "Draw a shape", "de": "Form zeichnen"}, "effect": {"en": "move it", "de": "verschieben"}, "utilities": ["shapeRect", "shapeEllipse", "shapeRoundedRect", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "text", "shapeLine"]}
````

## Not expressed as edits
- The native viewport with a rotation (`canvas_turned` reading it and writing it back): the field does not exist yet and the view session decides where it lives.
- The `view` matrix of the measure labels in the canvas window becomes the view session's `view_matrix` once the window camera has a rotation; the field name is theirs.
- App-level laws (gradient drag commits one `replace-layer-fill`; curvature three clicks and Enter commit one layer; a scale with the setting off commits stroke leaves and one undo restores them; `transformAgain` after a rotate drag; claimed and unclaimed two-finger rows): they need the mounted app harness and are still to be written.

## Open: size limits

Done: every site above checks before publication; the fixture of `CP/🚦️admit-edit` holds the rows (TypeScript passed by hand, Rust written, not run).

1. `shared_drawing` (`CP/🚦️admit-edit/🦀️.rs`) answers `false`: the command inputs need a `shared` flag from the framework. Until then no refusal or notice occurs, and no test can drive the three early refusals.
2. Compile `CP`: `🧮️edit-limits` moved there, so `serde_json` must be among its test dependencies and `store::os_store::one_item` visible to it.
3. Run `encoded_transforms_fill_one_edit_exactly`; stroke, effect and path sizes in the table are estimates to measure the same way.
4. The first-move probe of two fingers and the press probe of a resize assume scaling, so with a flag they may refuse a pure turn or a skew that would fit.
5. Edits of other packages that write per layer (align, distribute, spacing, layer drag with Alt) are not checked here.
6. List operations for stroke and effects replace the leaves inside `appearance_leaves` only.

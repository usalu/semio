//! 🖌️ Lowpoly play app commands — painting (`paintAt`/`paintStroke` from World3d picks, `canvasPointerDown`/
//! `canvasPointerMove`/`canvasPointerUp` from the UV canvas), one-shot fills (`paintFill`/`fillBucket`), sampling
//! (`paintSample`) and paint-layer creation (`addPaintLayer`).
//!
//! 🛠️ A press-drag-release is ONE paint gesture of the lowpoly TOOL (`🖌️session`'s `lowpoly_tool` under the
//! `🛠️tool-machine` runner): the brush and eraser yield ONE `apply-paint-stroke` whose dabs grow tick by tick, the fill
//! yields ONE `edit-paint-layer` at its press point. The open transaction lives in the artifact transient keyed by the
//! owning window (previewed by every window, never history) until the release commits it as one edit; a host abort
//! (`blur`, `captureLost`, `baseMoved`, …) leaves zero trace. A dispatch without `phase` is a one-shot gesture. The
//! eyedropper only samples into config (design
//! `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5).

extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetActivePaintLayerEdit, SetPaintColorEdit, SetUtilityParamsEdit};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::lowpoly_fit_leaves, editor::lowpoly::session::lowpoly_tool_emit, editor::lowpoly::session::paint_uv_from_command, editor::lowpoly::session::LowpolyScratch};
use semio_framework_tool_machine::GesturePhase;
use semio_s_artifact_lowpoly_lowpoly_view::{is_paint_tool, resolve_active_object_id, utility_param_bool, utility_param_f32, utility_params_value};
use semio_s_artifact_lowpoly_lowpoly_model::PixelRun;
use semio_s_artifact_lowpoly_lowpoly_mut_paint::{apply_paint_stroke::ApplyPaintStroke, edit_paint_layer::EditPaintLayer};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::{composite_layer_pixels, pixel_runs_from_diff, sample_pixel_from};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{fill_paint_mask, paint_pixel, PaintFlood, uv_island, uv_mask, uv_triangle_at};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyObject;
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyPaintLayer, snapshot::LowpolySnapshot};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

//#region 🖌️PaintTick
/// 🎯️ What one paint tick at `points` on `object_id` amounts to under the active paint utility: the leaf it yields
/// (a brush or eraser stroke of those dabs, a flood fill at the first point), the colour the eyedropper samples into
/// config, or nothing (no such object or layer, a brush the stroke leaf refuses).
pub enum LowpolyPaintTick {
    Leaf(LowpolyMutation),
    Sample(LowpolyConfigMutation),
    Nothing,
}

/// 🪣️ The fill of `pixels` at `point` under the config's `fillScope` (`object`, `island`, `face`, else the connected colour
/// within `fillTolerance`); islands and faces bleed two pixels over their border.
fn fill_layer(pixels: &mut [u8], object: &LowpolyObject, config: &LowpolyConfig, point: [f32; 2], color: [u8; 4]) -> Result<(), Fault> {
    if let Some(mut flood) = begin_fill(pixels, object, config, point, color)? {
        flood.step(pixels, None, usize::MAX);
    }
    Ok(())
}

/// 🌱️ Applies a mask scope at once; a connected-colour fill returns its flood, still to be run.
fn begin_fill(pixels: &mut [u8], object: &LowpolyObject, config: &LowpolyConfig, point: [f32; 2], color: [u8; 4]) -> Result<Option<PaintFlood>, Fault> {
    let params = utility_params_value(config);
    let side = object.texture_side();
    match params.get("fillScope").and_then(serde_json::Value::as_str).unwrap_or("color") {
        "object" => fill_paint_mask(pixels, &vec![true; side * side], color),
        scope @ ("island" | "face") => {
            let data = cached_mesh(object)?.data()?;
            let uv = |index: u32| [data.uvs.get(index as usize * 2).copied().unwrap_or_default(), data.uvs.get(index as usize * 2 + 1).copied().unwrap_or_default()];
            let triangles: Vec<[[f32; 2]; 3]> = data.indices.chunks_exact(3).map(|corner| [uv(corner[0]), uv(corner[1]), uv(corner[2])]).collect();
            let Some(start) = uv_triangle_at(&triangles, point) else { return Ok(None) };
            let chosen = if scope == "island" { uv_island(&triangles, start) } else { (0..triangles.len()).filter(|index| data.face_ids.get(*index) == data.face_ids.get(start)).collect() };
            fill_paint_mask(pixels, &uv_mask(&triangles, &chosen, side, 2.0), color);
        }
        _ => {
            let (x, y) = paint_pixel(side, point[0], point[1]);
            return Ok(PaintFlood::new(pixels, side, (x as usize, y as usize), color, utility_param_f32(&params, "fillTolerance", 0.0).clamp(0.0, 255.0) as u8, None));
        }
    }
    Ok(None)
}

/// 🧵️ The `edit-paint-layer` leaf of the pixels a fill changed; `None` when it changed none.
fn fill_leaf(object_id: &str, layer_index: usize, layer_id: &str, base: &[u8], filled: &[u8]) -> Option<LowpolyMutation> {
    let runs: Vec<PixelRun> = pixel_runs_from_diff(base, filled).into_iter().map(|(offset, bytes)| PixelRun { offset, bytes }).collect();
    (!runs.is_empty()).then(|| LowpolyMutation::EditPaintLayer(EditPaintLayer { object_id: object_id.to_string(), layer_index, runs, layer_id: Some(layer_id.to_string()) }))
}

/// 🪜️ A one-shot fill in progress: the layer as it was, the layer being filled and the flood still to run.
pub struct FillSteps {
    object_id: String,
    layer_index: usize,
    layer_id: String,
    base: Vec<u8>,
    filled: Vec<u8>,
    flood: Option<PaintFlood>,
}

impl FillSteps {
    /// 🌱️ Prepares the fill of a one-shot command; `None` when there is nothing to fill.
    pub fn new(object_id: Option<&str>, point: Option<(f32, f32)>, snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> Result<Option<Self>, Fault> {
        let unit = |value: f32| if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.5 };
        let object_id = object_id.map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string);
        let layer_index = config.active_paint_layer as usize;
        let Some(object) = snapshot.objects.iter().find(|object| object.id == object_id) else { return Ok(None) };
        let Some(layer) = object.paint_layers.get(layer_index) else { return Ok(None) };
        let (u, v) = point.unwrap_or((0.5, 0.5));
        let base = layer.materialized_pixels(object.texture_side()).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"), error.to_string()))?;
        let mut filled = base.clone();
        let color = [config.paint_color_r, config.paint_color_g, config.paint_color_b, config.paint_color_a];
        let flood = begin_fill(&mut filled, object, config, [unit(u), unit(v)], color)?;
        Ok(Some(Self { object_id, layer_index, layer_id: layer.id.clone(), base, filled, flood }))
    }

    /// ✅️ Whether the flood is complete.
    pub fn done(&self) -> bool {
        self.flood.as_ref().is_none_or(PaintFlood::done)
    }

    /// 📏️ Pixels of the layer, the most a flood can visit.
    pub fn extent(&self) -> usize {
        self.base.len() / 4
    }

    /// 📏️ Pixels visited so far.
    pub fn visited(&self) -> usize {
        self.flood.as_ref().map_or(0, PaintFlood::visited)
    }

    /// 🪜️ Floods at most `pixels` pixels and returns how many it visited.
    pub fn step(&mut self, pixels: usize) -> usize {
        self.flood.as_mut().map_or(0, |flood| flood.step(&mut self.filled, None, pixels))
    }

    /// 🧵️ The fill's one leaf; `None` when it changed nothing.
    pub fn leaf(&self) -> Option<LowpolyMutation> {
        fill_leaf(&self.object_id, self.layer_index, &self.layer_id, &self.base, &self.filled)
    }

    /// 📤️ The fill as ONE tool transaction of `verb`.
    pub fn publish(self, verb: &str, doc: &ArtifactView<'_, LowpolySnapshot>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        match self.leaf() {
            Some(leaf) => lowpoly_tool_emit(verb, doc, vec![leaf]),
            None => Ok(Emit::default()),
        }
    }
}

/// 🛠️ `config` with the app-wide paint tool selected in view state.
pub fn armed_config<'a>(config: &'a LowpolyConfig, tool: Option<&str>) -> std::borrow::Cow<'a, LowpolyConfig> {
    match tool {
        Some(tool) if is_paint_tool(tool) && tool != config.paint_utility => std::borrow::Cow::Owned(LowpolyConfig { paint_utility: tool.to_string(), ..config.clone() }),
        _ => std::borrow::Cow::Borrowed(config),
    }
}

/// 🔍️ The brush size `steps` key presses from `size`: each a quarter larger or smaller, at least one pixel, within 1 to 128.
pub fn stepped_brush_size(size: f32, steps: i32) -> f32 {
    (0..steps.unsigned_abs().min(64)).fold(size.round().clamp(1.0, 128.0), |size, _| {
        let next = if steps > 0 { (size * 1.25).round().max(size + 1.0) } else { (size / 1.25).round().min(size - 1.0) };
        next.clamp(1.0, 128.0)
    })
}

/// 🔍️ The config edit of `steps` brush size key presses while the brush or eraser is armed; `None` leaves the keys to
/// whatever else they mean, among it an open operation.
pub fn brush_size_steps(config: &LowpolyConfig, tool: Option<&str>, steps: Option<f32>, operating: bool) -> Option<LowpolyConfigMutation> {
    let steps = steps.filter(|_| !operating && matches!(tool, Some("brush" | "eraser")))?;
    let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
    let size = params.get("brushSize").and_then(serde_json::Value::as_f64).unwrap_or(16.0) as f32;
    params.insert("brushSize".into(), serde_json::json!(stepped_brush_size(size, steps.round() as i32)));
    Some(LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() }))
}

/// 📏️ The dabs of a straight line from `from` to `to` (UV), no two farther apart than a fifth of the texture, so the
/// stroke leaf fills every gap between them.
pub fn straight_line(from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 0.2).ceil().max(1.0) as u32;
    (0..=steps).map(|step| {
        let along = step as f32 / steps as f32;
        (from.0 + (to.0 - from.0) * along, from.1 + (to.1 - from.1) * along)
    }).collect()
}

/// ⚓️ Where the last canvas stroke on `object_id` ended, the start of a Shift line.
pub fn brush_anchor(config: &LowpolyConfig, object_id: &str) -> Option<(f32, f32)> {
    let params = utility_params_value(config);
    let anchor = params.get("brushAnchor").filter(|anchor| anchor.get("object").and_then(serde_json::Value::as_str) == Some(object_id))?;
    Some((anchor.get("u")?.as_f64()? as f32, anchor.get("v")?.as_f64()? as f32))
}

/// ⚓️ The config edit remembering that the last canvas stroke on `object_id` ended at `point`.
pub fn anchor_edit(config: &LowpolyConfig, object_id: &str, point: [f32; 2]) -> LowpolyConfigMutation {
    let mut params = utility_params_value(config).as_object().cloned().unwrap_or_default();
    params.insert("brushAnchor".into(), serde_json::json!({ "object": object_id, "u": point[0], "v": point[1] }));
    LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })
}

/// 🧮️ The tick of `points` (UV, v up) on `object_id` under `config`'s paint utility, brush and active layer.
pub fn lowpoly_paint_tick(projection: &LowpolySnapshot, config: &LowpolyConfig, object_id: &str, points: &[(f32, f32)]) -> Result<LowpolyPaintTick,Fault> {
    let unit = |value: f32| if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.5 };
    let Some(object) = projection.objects.iter().find(|object| object.id == object_id) else { return Ok(LowpolyPaintTick::Nothing) };
    let Some(&(u, v)) = points.first() else { return Ok(LowpolyPaintTick::Nothing) };
    let layer_index = config.active_paint_layer as usize;
    let color = [config.paint_color_r, config.paint_color_g, config.paint_color_b, config.paint_color_a];
    for layer in &object.paint_layers { layer.validate_pixels().map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?; }
    Ok(match config.paint_utility.as_str() {
        "eyedropper" => {
            let sampled = sample_pixel_from(&composite_layer_pixels(&object.paint_layers, object.texture_side()).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?, unit(u), unit(v)).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?;
            LowpolyPaintTick::Sample(LowpolyConfigMutation::SetPaintColor(SetPaintColorEdit { r: sampled[0], g: sampled[1], b: sampled[2], a: sampled[3] }))
        }
        "fill" => {
            let Some(layer) = object.paint_layers.get(layer_index) else { return Ok(LowpolyPaintTick::Nothing) };
            let base = layer.materialized_pixels(object.texture_side()).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?;
            let mut filled = base.clone();
            fill_layer(&mut filled, object, config, [unit(u), unit(v)], color)?;
            fill_leaf(object_id, layer_index, &layer.id, &base, &filled).map_or(LowpolyPaintTick::Nothing, LowpolyPaintTick::Leaf)
        }
        utility => {
            if layer_index >= object.paint_layers.len() {
                return Ok(LowpolyPaintTick::Nothing);
            }
            let params = utility_params_value(config);
            let stroke = ApplyPaintStroke {
                object_id: object_id.to_string(),
                layer_index,
                layer_id: object.paint_layers.get(layer_index).map(|layer| layer.id.clone()),
                eraser: utility == "eraser",
                color: [color[0], color[1], color[2]].map(|channel| f32::from(channel) / 255.0),
                radius: utility_param_f32(&params, "brushSize", 16.0).clamp(0.5, 128.0),
                hardness: utility_param_f32(&params, "brushHardness", 0.5).clamp(0.0, 1.0),
                opacity: utility_param_f32(&params, "brushOpacity", 1.0).clamp(0.0, 1.0),
                spacing: utility_param_f32(&params, "brushSpacing", 0.1).clamp(0.02, 1.0),
                square: utility_param_bool(&params, "brushSquare", false),
                surface: false,
                points: points.iter().map(|(u, v)| [unit(*u), unit(*v)]).collect(),
            };
            if stroke.invariant_violation().is_some() {
                LowpolyPaintTick::Nothing
            } else {
                LowpolyPaintTick::Leaf(LowpolyMutation::ApplyPaintStroke(stroke))
            }
        }
    })
}

/// 🎨️ The UV point a paint command's fields name (`u`/`v`, else canvas `x`/`y`), and every canvas sample after it.
fn paint_points(u: Option<f32>, v: Option<f32>, x: Option<f32>, y: Option<f32>, samples: &[[f32; 2]]) -> Vec<(f32, f32)> {
    let sampled: Vec<(f32, f32)> = samples.iter().filter_map(|sample| paint_uv_from_command(None, None, Some(sample[0]), Some(sample[1]))).collect();
    if sampled.is_empty() {
        paint_uv_from_command(u, v, x, y).into_iter().collect()
    } else {
        sampled
    }
}

/// 🛠️ The unmounted route of a paint verb (no retained context, so no persisted gesture): a one-shot or a commit at
/// rest is ONE tool transaction of its tick; a streamed phase needs the retained route's transient.
fn paint_once(verb: &str, phase: Option<&str>, reason: Option<&str>, object_id: Option<&str>, points: &[(f32, f32)], doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    if !matches!(GesturePhase::parse(phase, reason), Some(GesturePhase::Once | GesturePhase::Commit)) {
        return Err(Fault::from("lowpoly.paint.transient-context-required"));
    }
    let object_id = object_id.map_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot), str::to_string);
    let mut tick = lowpoly_paint_tick(doc.snapshot, cfg.snapshot, &object_id, points)?;
    if let LowpolyPaintTick::Leaf(LowpolyMutation::ApplyPaintStroke(stroke)) = &mut tick {
        stroke.surface = matches!(verb, "paintAt" | "paintStroke");
    }
    Ok(match tick {
        LowpolyPaintTick::Leaf(leaf) => lowpoly_tool_emit(verb, doc, vec![leaf])?,
        LowpolyPaintTick::Sample(mutation) => Emit::config(vec![mutation]),
        LowpolyPaintTick::Nothing => Emit::default(),
    })
}


//#endregion 🖌️PaintTick

//#region 🔖️PaintAt
pub mod paint_at {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-at")]
    pub struct PaintAt {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
        pub samples: Option<Vec<[f32; 2]>>,
        pub phase: Option<String>,
        pub reason: Option<String>,
    }

    impl PaintAt {
        /// 🎨️ The dabs this dispatch names: every texture point of `samples`, else its one point.
        pub fn points(&self) -> Vec<(f32, f32)> {
            let sampled: Vec<(f32, f32)> = self.samples.iter().flatten().filter(|point| point.iter().all(|value| value.is_finite())).map(|point| (point[0], point[1])).collect();
            if sampled.is_empty() { paint_points(self.u, self.v, self.x, self.y, &[]) } else { sampled }
        }
    }

    pub fn handle(payload: &PaintAt, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        paint_once("paintAt", payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), &payload.points(), doc, cfg)
    }
}
//#endregion 🔖️PaintAt

//#region 🔖️PaintStroke
pub mod paint_stroke {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-stroke")]
    pub struct PaintStroke {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
        pub phase: Option<String>,
        pub reason: Option<String>,
    }

    impl PaintStroke {
        /// 🎨️ The dabs this dispatch names.
        pub fn points(&self) -> Vec<(f32, f32)> {
            paint_points(self.u, self.v, self.x, self.y, &[])
        }
    }

    pub fn handle(payload: &PaintStroke, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        paint_once("paintStroke", payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), &payload.points(), doc, cfg)
    }
}
//#endregion 🔖️PaintStroke

//#region 🔖️CanvasPointerDown
pub mod canvas_pointer_down {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "canvas-pointer-down")]
    pub struct CanvasPointerDown {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
        /// 📏️ Draws a straight line from where the last stroke ended.
        pub shift: Option<bool>,
    }

    impl CanvasPointerDown {
        /// 🎨️ The press dab.
        pub fn points(&self) -> Vec<(f32, f32)> {
            paint_points(self.u, self.v, self.x, self.y, &[])
        }

        /// 📏️ The press dab, or with Shift the line to it from the anchor of the object the press paints.
        pub fn line_points(&self, snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> Vec<(f32, f32)> {
            let points = self.points();
            let drawing = self.shift == Some(true) && matches!(config.paint_utility.as_str(), "brush" | "eraser");
            let object_id = self.object_id.clone().unwrap_or_else(|| resolve_active_object_id(snapshot, config));
            match (points.first(), brush_anchor(config, &object_id).filter(|_| drawing)) {
                (Some(to), Some(from)) => straight_line(from, *to),
                _ => points,
            }
        }
    }

    pub fn handle(payload: &CanvasPointerDown, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        paint_once("canvasPointerDown", None, None, payload.object_id.as_deref(), &payload.points(), doc, cfg)
    }
}
//#endregion 🔖️CanvasPointerDown

//#region 🔖️CanvasPointerMove
pub mod canvas_pointer_move {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "canvas-pointer-move")]
    pub struct CanvasPointerMove {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
        pub samples: Option<Vec<[f32; 2]>>,
    }

    impl CanvasPointerMove {
        /// 🎨️ Every dab the move's samples (else its last point) name.
        pub fn points(&self) -> Vec<(f32, f32)> {
            paint_points(self.u, self.v, self.x, self.y, self.samples.as_deref().unwrap_or_default())
        }
    }

    pub fn handle(_payload: &CanvasPointerMove, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️CanvasPointerMove

//#region 🔖️CanvasPointerUp
pub mod canvas_pointer_up {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "canvas-pointer-up")]
    pub struct CanvasPointerUp {
        pub cancelled: Option<bool>,
        pub shift: Option<bool>,
        pub ctrl: Option<bool>,
    }

    impl CanvasPointerUp {
        /// 🎚️ The release commits the open gesture; a cancelled one (capture lost, pointer left) aborts it.
        pub fn phase(&self) -> (&'static str, Option<&'static str>) {
            if self.cancelled == Some(true) { ("abort", Some("captureLost")) } else { ("commit", None) }
        }
    }

    pub fn handle(_payload: &CanvasPointerUp, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️CanvasPointerUp

//#region 🔖️PaintFill
pub mod paint_fill {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-fill")]
    pub struct PaintFill {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
    }

    pub fn handle(payload: &PaintFill, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        fill_once("paintFill", payload.object_id.as_deref().or(ctx.selection_object_id()), paint_uv_from_command(payload.u, payload.v, payload.x, payload.y), doc, cfg)
    }
}
//#endregion 🔖️PaintFill

//#region 🔖️FillBucket
pub mod fill_bucket {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "fill-bucket")]
    pub struct FillBucket {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
    }

    pub fn handle(payload: &FillBucket, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        fill_once("fillBucket", payload.object_id.as_deref().or(ctx.selection_object_id()), paint_uv_from_command(payload.u, payload.v, payload.x, payload.y), doc, cfg)
    }
}

/// 🪣️ A one-shot flood fill as ONE tool transaction of its `edit-paint-layer`: the stepped [`FillSteps`] a staged command
/// runs, taken to its end. Without a canvas point (the Actions pane row) the fill floods the region under the layer's centre.
fn fill_once(verb: &str, object_id: Option<&str>, point: Option<(f32, f32)>, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let Some(mut steps) = FillSteps::new(object_id, point, doc.snapshot, cfg.snapshot)? else { return Ok(Emit::default()) };
    while !steps.done() && steps.step(steps.extent()) > 0 {}
    steps.publish(verb, doc)
}
//#endregion 🔖️FillBucket

//#region 🔖️PaintSample
pub mod paint_sample {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-sample")]
    pub struct PaintSample {
        pub object_id: Option<String>,
        pub u: Option<f32>,
        pub v: Option<f32>,
        pub x: Option<f32>,
        pub y: Option<f32>,
    }

    pub fn handle(payload: &PaintSample, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some((uu, vv)) = paint_uv_from_command(payload.u, payload.v, payload.x, payload.y) else { return Ok(Emit::default()) };
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let Some(object) = doc.snapshot.objects.iter().find(|object| object.id == object_id) else { return Ok(Emit::default()) };
        let composite = composite_layer_pixels(&object.paint_layers, object.texture_side()).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?;
        let color = sample_pixel_from(&composite, uu, vv).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("lowpoly.paint.invalid-texture"),error.to_string()))?;
        Ok(Emit::config(vec![LowpolyConfigMutation::SetPaintColor(SetPaintColorEdit { r: color[0], g: color[1], b: color[2], a: color[3] })]))
    }
}
//#endregion 🔖️PaintSample

//#region 🔖️AddPaintLayer
pub mod add_paint_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-paint-layer")]
    pub struct AddPaintLayer {
        pub object_id: Option<String>,
        pub name: Option<String>,
    }

    pub fn handle(payload: &AddPaintLayer, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let name = payload.name.as_deref().unwrap_or("Layer");
        let index = doc.snapshot.objects.iter().find(|object| object.id == object_id).map_or(0, |object| object.paint_layers.len());
        let seed = doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
        let layer_id = doc.snapshot.objects.iter().find(|object| object.id == object_id).map_or_else(String::new, |object| object.new_layer_id(seed));
        Ok(Emit::mutations(vec![LowpolyMutation::InsertPaintLayer(semio_s_artifact_lowpoly_lowpoly_mut_paint::insert_paint_layer::InsertPaintLayer { object_id, index, layer: LowpolyPaintLayer { id: layer_id, ..LowpolyPaintLayer::new(name) } })]))
    }
}
//#endregion 🔖️AddPaintLayer

//#region 🎨️PaintColor
pub mod paint_color {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
    use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::parse_hex_color;

    /// 🎨️ Chooses the paint colour from its hex text (the picker, the hex field or a swatch).
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-color")]
    pub struct PaintColor {
        pub value: String,
    }

    pub fn handle(payload: &PaintColor, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let [r, g, b, a] = parse_hex_color(payload.value.trim()).ok_or_else(|| LowpolyFaultKind::ColorInvalid.fault("lowpoly.paint.color-value"))?;
        Ok(Emit::config(vec![LowpolyConfigMutation::SetPaintColor(SetPaintColorEdit { r, g, b, a })]))
    }
}
//#endregion 🎨️PaintColor

//#region 🔲️ResizePaintTexture
pub mod resize_paint_texture {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
    use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_PAINT_TEXTURE_CHOICES;
    use semio_s_artifact_lowpoly_lowpoly_mut_paint::resize_paint_texture::ResizePaintTexture as ResizeLeaf;

    /// 🔲️ Gives the paint texture of an object (the active one when absent) the side `value`, resampling its layers,
    /// smoothly unless `smooth` is `false`.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "resize-paint-texture")]
    pub struct ResizePaintTexture {
        pub object_id: Option<String>,
        pub value: String,
        pub smooth: Option<bool>,
    }

    pub fn handle(payload: &ResizePaintTexture, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let size: u32 = payload.value.trim().parse().ok().filter(|size| LOWPOLY_PAINT_TEXTURE_CHOICES.contains(size)).ok_or_else(|| LowpolyFaultKind::TextureSizeInvalid.fault("lowpoly.paint.texture-size"))?;
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let object = doc.snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("lowpoly.paint.no-object"))?;
        if object.texture_side() == size as usize {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![LowpolyMutation::ResizePaintTexture(ResizeLeaf { object_id, size, smooth: payload.smooth.unwrap_or(true) })]))
    }
}
//#endregion 🔲️ResizePaintTexture

//#region 🖼️PaintTexturePicture
/// 📦️ The file-open request id the shell echoes back on `importPaintTexture`.
pub const LOWPOLY_PICTURE_FILE_OPEN_REQUEST: u64 = 1_306;

pub mod export_paint_texture {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_commands_media::download_effect;
    use semio_s_artifact_lowpoly_lowpoly_io::exchange::ExportedFile;
    use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;

    /// 📤️ Downloads the composed paint texture of an object (the active one when absent) as a PNG.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-paint-texture")]
    pub struct ExportPaintTexture {
        pub object_id: Option<String>,
    }

    pub fn handle(payload: &ExportPaintTexture, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let object = doc.snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("lowpoly.paint.no-object"))?;
        Ok(Emit::effect(download_effect(texture_file(object)?)))
    }

    /// 📄️ The composed paint texture of `object` as a PNG named after it.
    pub fn texture_file(object: &LowpolyObject) -> Result<ExportedFile, Fault> {
        let side = object.texture_side();
        let composite = composite_layer_pixels(&object.paint_layers, side).map_err(|_| LowpolyFaultKind::InvalidTexture.fault("lowpoly.paint.invalid-texture"))?;
        let bytes = semio_framework_pixels::encode_png_rgba8(side as u32, side as u32, &composite).map_err(|error| LowpolyFaultKind::ExportFailed.fault(error.to_string()))?;
        let stem: String = object.name.chars().map(|letter| if letter == '/' || letter == '\\' || letter.is_control() { '-' } else { letter }).take(64).collect();
        Ok(ExportedFile { name: format!("{}.png", if stem.trim().is_empty() { "texture" } else { stem.trim() }), mime: "image/png", bytes, losses: Vec::new() })
    }
}

pub mod load_paint_texture_request {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_commands_media::LOWPOLY_MESH_FILE_RAW_BYTES;

    /// 📁️ Asks the shell for a PNG to import as a paint layer.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-paint-texture-request")]
    pub struct LoadPaintTextureRequest {}

    pub fn handle(_payload: &LoadPaintTextureRequest, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::effect(semio_framework::kernel::Effect::RequestFileOpen {
            max_file_bytes: Some(LOWPOLY_MESH_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(LOWPOLY_PICTURE_FILE_OPEN_REQUEST),
            accept: ".png".into(),
            read_as: Some("dataUrl".into()),
            import_action: "importPaintTexture".into(),
            multiple: false,
            args: None,
        }))
    }
}

pub mod import_paint_texture {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_commands_media::opened_file_bytes;
    use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
    use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PictureFit;
    use semio_s_artifact_lowpoly_lowpoly_mut_paint::insert_paint_layer::InsertPaintLayer;

    /// 📥️ Adds the opened PNG as a new top layer of an object (the active one when absent), fitted into its texture.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-paint-texture")]
    pub struct ImportPaintTexture {
        pub name: String,
        pub payload: String,
        #[value(default)]
        pub object_id: Option<String>,
    }

    fn place_png_picture(bytes: Vec<u8>, side: usize) -> Result<Vec<u8>, semio_framework_pixels::RasterError> {
        use semio_framework_pixels::{PngScanlineDecoder, RasterError};
        if bytes.len() > 67108864 { return Err(RasterError::Codec("PNG byte limit exceeded".into())); }
        let mut source = PngScanlineDecoder::from_vec(bytes)?;
        let (width, height) = (source.width() as usize, source.height() as usize);
        width.checked_mul(height).filter(|pixels| *pixels <= 16777216).and_then(|pixels| pixels.checked_mul(4)).ok_or_else(|| RasterError::Codec("PNG pixel limit exceeded".into()))?;
        let fit = PictureFit::new(width, height, side);
        let mut pixels = vec![0; side * side * 4];
        let (mut row_index, mut target_y) = (0, 0);
        while let Some(row) = source.next_row()? {
            if row.len() != width * 4 { return Err(RasterError::Codec("PNG decoded extent mismatch".into())); }
            while target_y < fit.rows() && fit.source_y(target_y) == row_index {
                fit.place_row(target_y, &row, &mut pixels);
                target_y += 1;
            }
            row_index += 1;
        }
        if row_index != height || target_y != fit.rows() { return Err(RasterError::Codec("PNG decoded extent mismatch".into())); }
        Ok(pixels)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn scanline_picture_matches_nearest_centre_and_checks_the_end() {
            let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/🎨️texture/🧪️tests/📏️resample/🔣️.json")).unwrap();
            for case in fixture["place"].as_array().unwrap() {
                let decode = |key: &str| opened_file_bytes(&format!("data:application/octet-stream;base64,{}", case[key].as_str().unwrap())).unwrap();
                let png = decode("png");
                let side = case["side"].as_u64().unwrap() as usize;
                assert_eq!(place_png_picture(png.clone(), side).unwrap(), decode("expected"), "{}", case["id"]);
                let mut damaged = png;
                let last = damaged.len() - 1;
                damaged[last] ^= 1;
                assert!(place_png_picture(damaged, side).is_err(), "{}", case["id"]);
            }
        }
    }

    pub fn handle(payload: &ImportPaintTexture, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(doc.snapshot, cfg.snapshot));
        let object = doc.snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("lowpoly.paint.no-object"))?;
        let pixels = place_png_picture(opened_file_bytes(&payload.payload)?, object.texture_side()).map_err(|error| LowpolyFaultKind::MediaUnreadable.fault(error.to_string()))?;
        let index = object.paint_layers.len();
        let layer_id = object.new_layer_id(doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()));
        let stem: String = payload.name.rsplit_once('.').map_or(payload.name.as_str(), |(stem, _)| stem).chars().take(32).collect();
        let layer = LowpolyPaintLayer { id: layer_id.clone(), ..LowpolyPaintLayer::new(if stem.trim().is_empty() { "PNG" } else { stem.trim() }) };
        let mut mutations = vec![LowpolyMutation::InsertPaintLayer(InsertPaintLayer { object_id: object_id.clone(), index, layer })];
        let runs: Vec<PixelRun> = pixel_runs_from_diff(&vec![0; pixels.len()], &pixels).into_iter().map(|(offset, bytes)| PixelRun { offset, bytes }).collect();
        if !runs.is_empty() {
            mutations.push(LowpolyMutation::EditPaintLayer(EditPaintLayer { object_id, layer_index: index, runs, layer_id: Some(layer_id) }));
        }
        Ok(Emit::mutations(lowpoly_fit_leaves(doc.snapshot, mutations)))
    }
}
//#endregion 🖼️PaintTexturePicture

//#region 🗂️PaintLayer
pub mod paint_layer {
    use super::*;
    use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
    use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{merge_paint_sheet, PaintBlend, PAINT_BLEND_MODE_IDS};
    use semio_s_artifact_lowpoly_lowpoly_mut_paint::{change_paint_layer_blend_mode::ChangePaintLayerBlendMode, change_paint_layer_opacity::ChangePaintLayerOpacity, change_paint_layer_visible::ChangePaintLayerVisible, duplicate_paint_layer::DuplicatePaintLayer, reorder_paint_layer::ReorderPaintLayer, remove_paint_layer::RemovePaintLayer, rename_paint_layer::RenamePaintLayer};

    /// 🗂️ One layer-stack edit: `op` is `delete`, `duplicate`, `rename`, `move`, `mergeDown`, `visible`, `opacity`, `blend` or
    /// `clear` on layer `index` (the active layer when absent); `value_json` carries the op's argument.
    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "paint-layer")]
    pub struct PaintLayer {
        pub object_id: Option<String>,
        pub op: String,
        pub index: Option<u32>,
        pub value_json: Option<String>,
    }

    /// 🔤️ The argument as text: a JSON string decoded, anything else verbatim.
    fn argument(value_json: Option<&str>) -> String {
        let raw = value_json.unwrap_or_default();
        match semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(raw, semio_framework_pack_json::JsonMemberPolicy::Reject) {
            Ok(semio_framework_value::DslValue::String(text)) => text,
            _ => raw.to_string(),
        }
    }

    /// 🧮️ The one edit a layer op amounts to, its config follow-up (the active layer) included.
    pub fn plan(payload: &PaintLayer, snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> Result<(Vec<LowpolyMutation>, Option<u32>), Fault> {
        let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(snapshot, config));
        let object = snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("lowpoly.paint.no-object"))?;
        let index = payload.index.unwrap_or(config.active_paint_layer) as usize;
        let layer = object.paint_layers.get(index).ok_or_else(|| LowpolyFaultKind::LayerMissing.fault("lowpoly.paint.no-layer"))?;
        let count = object.paint_layers.len();
        let value = argument(payload.value_json.as_deref());
        let remove = |index: usize| LowpolyMutation::RemovePaintLayer(RemovePaintLayer { object_id: object_id.clone(), index, layer_id: object.paint_layers.get(index).map(|layer| layer.id.clone()) });
        let repaint = |index: usize, before: &[u8], after: &[u8]| {
            let runs: Vec<PixelRun> = pixel_runs_from_diff(before, after).into_iter().map(|(offset, bytes)| PixelRun { offset, bytes }).collect();
            (!runs.is_empty()).then(|| LowpolyMutation::EditPaintLayer(EditPaintLayer { object_id: object_id.clone(), layer_index: index, runs, layer_id: object.paint_layers.get(index).map(|layer| layer.id.clone()) }))
        };
        let materialized = |layer: &LowpolyPaintLayer| layer.materialized_pixels(object.texture_side()).map_err(|_| LowpolyFaultKind::InvalidTexture.fault("lowpoly.paint.invalid-texture"));
        Ok(match payload.op.as_str() {
            "delete" => {
                (count > 1).then_some(()).ok_or_else(|| LowpolyFaultKind::LayerLast.fault("lowpoly.paint.last-layer"))?;
                (vec![remove(index)], Some(index.min(count - 2) as u32))
            }
            "duplicate" => {
(vec![LowpolyMutation::DuplicatePaintLayer(DuplicatePaintLayer { object_id: object_id.clone(), index, new_name: format!("{} 2", layer.name), layer_id: Some(layer.id.clone()), new_id: None })], Some(index as u32 + 1))
            }
            "move" => {
                let to: usize = value.parse().map_err(|_| LowpolyFaultKind::LayerValueInvalid.fault("lowpoly.paint.layer-position"))?;
                if to >= count || to == index { (Vec::new(), None) } else { (vec![LowpolyMutation::ReorderPaintLayer(ReorderPaintLayer { object_id: object_id.clone(), index, new_index: to, layer_id: Some(layer.id.clone()) })], Some(to as u32)) }
            }
            "mergeDown" => {
                (index > 0).then_some(()).ok_or_else(|| LowpolyFaultKind::LayerNoneBelow.fault("lowpoly.paint.no-layer-below"))?;
                let below = &object.paint_layers[index - 1];
                let base = materialized(below)?;
                let merged = if layer.visible { merge_paint_sheet(&base, &materialized(layer)?, layer.opacity, PaintBlend::from_id(&layer.blend_mode)) } else { base.clone() };
                (repaint(index - 1, &base, &merged).into_iter().chain([remove(index)]).collect(), Some(index as u32 - 1))
            }
            "clear" => {
                let base = materialized(layer)?;
                (repaint(index, &base, &vec![0; base.len()]).into_iter().collect(), None)
            }
            "rename" => {
                let name = value.trim();
                (!name.is_empty() && name.len() <= 128).then_some(()).ok_or_else(|| LowpolyFaultKind::LayerValueInvalid.fault("lowpoly.paint.layer-name"))?;
                (if name == layer.name { Vec::new() } else { vec![LowpolyMutation::RenamePaintLayer(RenamePaintLayer { object_id: object_id.clone(), index, new_name: name.to_string(), layer_id: Some(layer.id.clone()) })] }, None)
            }
            "visible" => (vec![LowpolyMutation::ChangePaintLayerVisible(ChangePaintLayerVisible { object_id: object_id.clone(), index, new_visible: value.parse().unwrap_or(!layer.visible), layer_id: Some(layer.id.clone()) })], None),
            "opacity" => {
                let opacity: f32 = value.parse().ok().filter(|opacity: &f32| (0.0..=1.0).contains(opacity)).ok_or_else(|| LowpolyFaultKind::LayerValueInvalid.fault("lowpoly.paint.layer-opacity"))?;
                (if opacity == layer.opacity { Vec::new() } else { vec![LowpolyMutation::ChangePaintLayerOpacity(ChangePaintLayerOpacity { object_id: object_id.clone(), index, new_opacity: opacity, layer_id: Some(layer.id.clone()) })] }, None)
            }
            "blend" => {
                PAINT_BLEND_MODE_IDS.contains(&value.as_str()).then_some(()).ok_or_else(|| LowpolyFaultKind::LayerValueInvalid.fault("lowpoly.paint.blend-mode"))?;
                (if value == layer.blend_mode { Vec::new() } else { vec![LowpolyMutation::ChangePaintLayerBlendMode(ChangePaintLayerBlendMode { object_id: object_id.clone(), index, new_blend_mode: value.clone(), layer_id: Some(layer.id.clone()) })] }, None)
            }
            _ => return Err(LowpolyFaultKind::LayerValueInvalid.fault("lowpoly.paint.layer-op")),
        })
    }

    pub fn handle(payload: &PaintLayer, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let (mut mutations, active) = plan(payload, doc.snapshot, cfg.snapshot)?;
        let seed = doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
        for mutation in &mut mutations {
            if let LowpolyMutation::DuplicatePaintLayer(copy) = mutation {
                copy.new_id = doc.snapshot.objects.iter().find(|object| object.id == copy.object_id).map(|object| object.new_layer_id(seed));
            }
        }
        let mut emit = Emit::mutations(lowpoly_fit_leaves(doc.snapshot, mutations));
        if let Some(value) = active {
            emit.config_mutations.push(LowpolyConfigMutation::SetActivePaintLayer(SetActivePaintLayerEdit { value }));
        }
        Ok(emit)
    }
}
//#endregion 🗂️PaintLayer

//#region 🧪️Tests
//#endregion 🧪️Tests

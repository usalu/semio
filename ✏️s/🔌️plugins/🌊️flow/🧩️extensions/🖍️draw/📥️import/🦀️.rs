//! 📥️ The operator that paints a drawing read from a file: its `scene` input holds the nodes the importing editor wrote. It runs as a staged job, one node per step.
//!
//! @see 🧬️schema/🔣️.json

use super::staged::{staged_operator, Tick, Work};
use super::geometry;
use super::values::*;
use flow_extension_sdk::authoring::read_text;
use neural_engine::{Dictionary, EvalError};
use flow_extension_sdk::{Affine2D, DrawingFontFamily, DrawingHandle, DrawingKernel, DrawingStore, FillRule, FillStyle, GradientStop, LineCap, LineJoin, StrokeStyle};
use semio_framework_pack_json::{JsonMemberPolicy, Value as Json};

/// 🪆️ Deepest group nesting a scene may hold.
const MAXIMUM_DEPTH: usize = 64;
/// 👣️ Nodes one turn paints.
const STRIDE: usize = 8;

fn invalid() -> EvalError {
    refuse("this is no imported drawing", "dies ist keine importierte Zeichnung")
}

fn numbers_of<const N: usize>(value: Option<&Json>) -> Result<[f64; N], EvalError> {
    let items = value.and_then(Json::as_array).filter(|items| items.len() == N).ok_or_else(invalid)?;
    let mut out = [0.0; N];
    for (slot, item) in out.iter_mut().zip(items.iter()) {
        *slot = item.as_f64().filter(|number| number.is_finite()).ok_or_else(invalid)?;
    }
    Ok(out)
}

fn stops_of(paint: &Json) -> Result<Vec<GradientStop>, EvalError> {
    paint.get("stops").and_then(Json::as_array).ok_or_else(invalid)?.iter().map(|stop| numbers_of::<5>(Some(stop)).map(|[offset, r, g, b, a]| GradientStop { offset, color: [r, g, b, a] })).collect()
}

/// ❓️ An optional member; one that is present must read.
fn member<T>(node: &Json, key: &str, read: impl FnOnce(&Json) -> Option<T>) -> Result<Option<T>, EvalError> {
    node.get(key).map(|value| read(value).ok_or_else(invalid)).transpose()
}

fn fill_of(paint: &Json) -> Result<FillStyle, EvalError> {
    if paint.get("color").is_some() {
        return Ok(FillStyle::Solid { color: numbers_of(paint.get("color"))? });
    }
    if paint.get("linear").is_some() {
        let [x1, y1, x2, y2] = numbers_of(paint.get("linear"))?;
        return Ok(FillStyle::LinearGradient { x1, y1, x2, y2, stops: stops_of(paint)? });
    }
    let [cx, cy, r] = numbers_of(paint.get("radial"))?;
    Ok(FillStyle::RadialGradient { cx, cy, r, stops: stops_of(paint)? })
}

fn stroke_of(stroke: &Json) -> Result<StrokeStyle, EvalError> {
    let length = |value: &Json| value.as_f64().filter(|length| length.is_finite() && *length >= 0.0);
    Ok(StrokeStyle {
        color: numbers_of(stroke.get("color"))?,
        width: stroke.get("width").and_then(length).ok_or_else(invalid)?,
        cap: member(stroke, "cap", |word| match word.as_str()? { "butt" => Some(LineCap::Butt), "round" => Some(LineCap::Round), "square" => Some(LineCap::Square), _ => None })?.unwrap_or(LineCap::Butt),
        join: member(stroke, "join", |word| match word.as_str()? { "miter" => Some(LineJoin::Miter), "round" => Some(LineJoin::Round), "bevel" => Some(LineJoin::Bevel), _ => None })?.unwrap_or(LineJoin::Miter),
        dash: member(stroke, "dash", |dash| dash.as_array()?.iter().map(length).collect::<Option<Vec<_>>>())?.unwrap_or_default(),
    })
}

fn outline(store: &mut DrawingStore, data: &str) -> Result<DrawingHandle, EvalError> {
    let segments = geometry::parse_svg_path(data).map_err(EvalError::InvalidInput)?;
    store.path(&segments).map_err(kernel)
}

fn styled(store: &mut DrawingStore, mut handle: DrawingHandle, node: &Json) -> Result<DrawingHandle, EvalError> {
    if let Some(paint) = node.get("fill") {
        handle = store.set_fill(&handle, fill_of(paint)?).map_err(kernel)?;
    }
    if let Some(rule) = member(node, "rule", |word| match word.as_str()? { "evenodd" => Some(FillRule::Evenodd), "nonzero" => Some(FillRule::Nonzero), _ => None })? {
        handle = store.set_fill_rule(&handle, rule).map_err(kernel)?;
    }
    if let Some(stroke) = node.get("stroke") {
        handle = store.set_stroke(&handle, stroke_of(stroke)?).map_err(kernel)?;
        if let Some(miter) = member(stroke, "miter", Json::as_f64)? {
            handle = store.set_miter_limit(&handle, Some(miter.max(1.0))).map_err(kernel)?;
        }
    }
    if let Some(opacity) = member(node, "opacity", Json::as_f64)? {
        handle = store.set_opacity(&handle, opacity.clamp(0.0, 1.0)).map_err(kernel)?;
    }
    if let Some(data) = member(node, "clip", |data| data.as_str().map(str::to_string))? {
        let clip = outline(store, &data)?;
        handle = store.apply_clip(&handle, &clip).map_err(kernel)?;
    }
    Ok(handle)
}

fn placed(store: &mut DrawingStore, handle: DrawingHandle, node: &Json) -> Result<DrawingHandle, EvalError> {
    match node.get("matrix") {
        Some(matrix) => store.transform(&handle, Affine2D(numbers_of(Some(matrix))?)).map_err(kernel),
        None => Ok(handle),
    }
}

/// 🟦️ The drawing of a path or text node.
fn leaf(store: &mut DrawingStore, node: &Json) -> Result<DrawingHandle, EvalError> {
    let handle = if let Some(data) = node.get("path").and_then(Json::as_str) {
        outline(store, data)?
    } else {
        let content = node.get("text").and_then(Json::as_str).ok_or_else(invalid)?;
        let [x, y] = numbers_of(node.get("at"))?;
        let size = node.get("size").and_then(Json::as_f64).ok_or_else(invalid)?;
        let family = node.get("family").and_then(Json::as_str).and_then(DrawingFontFamily::parse).ok_or_else(invalid)?;
        store.text(x, y, content, size, family).map_err(kernel)?
    };
    let handle = styled(store, handle, node)?;
    placed(store, handle, node)
}

/// 🪜️ One pending step of the walk through the node tree: paint a node, or group what was painted since a mark.
enum Step<'a> {
    Enter(&'a Json, usize),
    Leave(&'a Json, usize),
}

/// 🌳️ Paints every node, children before their group, without recursion.
async fn painted(nodes: Vec<&Json>, tick: &Tick) -> Result<Vec<DrawingHandle>, EvalError> {
    tick.plan(nodes.len().div_ceil(STRIDE));
    let mut steps: Vec<Step> = nodes.into_iter().rev().map(|node| Step::Enter(node, 0)).collect();
    let mut handles: Vec<DrawingHandle> = Vec::new();
    let mut since = 0;
    while let Some(step) = steps.pop() {
        match step {
            Step::Enter(node, depth) => match node.get("group").and_then(Json::as_array) {
                Some(children) => {
                    if depth >= MAXIMUM_DEPTH {
                        return Err(invalid());
                    }
                    tick.plan(children.len().div_ceil(STRIDE));
                    steps.push(Step::Leave(node, handles.len()));
                    steps.extend(children.iter().collect::<Vec<_>>().into_iter().rev().map(|child| Step::Enter(child, depth + 1)));
                }
                None => handles.push(with_kernel(|store| leaf(store, node))?),
            },
            Step::Leave(node, mark) => {
                let children = handles.split_off(mark);
                if !children.is_empty() {
                    handles.push(with_kernel(|store| {
                        let group = store.group(&children).map_err(kernel)?;
                        placed(store, group, node)
                    })?);
                }
            }
        }
        since += 1;
        if since == STRIDE {
            since = 0;
            tick.turn().await;
        }
    }
    Ok(handles)
}

fn imported(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let source = read_text(input, "scene")?.to_string();
    Ok(Box::pin(async move {
        let scene = semio_framework_pack_json::parse(&source, JsonMemberPolicy::Reject).map_err(|_| invalid())?;
        if scene.get("drawing").and_then(Json::as_f64) != Some(1.0) {
            return Err(invalid());
        }
        let nodes = scene.get("nodes").and_then(Json::as_array).ok_or_else(invalid)?;
        tick.turn().await;
        let handles = painted(nodes.iter().collect(), &tick).await?;
        with_kernel(|store| {
            let handle = match handles.as_slice() {
                [] => return Err(refuse("the imported drawing is empty", "die importierte Zeichnung ist leer")),
                [only] => only.clone(),
                _ => store.group(&handles).map_err(kernel)?,
            };
            emit(store, &handle, None)
        })
    }))
}

staged_operator!(
    /// 📥️ Drawing read from an imported file.
    ImportScene, imported
);

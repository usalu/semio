//! 🎨️ Style operators: fill, stroke, opacity and gradients.

use super::values::*;
use flow_extension_sdk::authoring::{read_items, read_number};
use flow_extension_sdk::{immediate_operator, DrawingHandle, DrawingKernel, DrawingStore, FillStyle, GradientStop, LineCap, LineJoin, StrokeStyle};
use neural_engine::{Dictionary, EvalError};

fn restyle(input: &Dictionary, apply: impl FnOnce(&mut DrawingStore, &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError>) -> Result<Dictionary, EvalError> {
    let source = drawing(input, "drawing")?;
    with_kernel(|store| {
        let handle = apply(store, &source.handle).map_err(kernel)?;
        emit(store, &handle, source.name.as_deref())
    })
}

immediate_operator!(
    /// 🪣️ Solid fill.
    StyleFill, |input| {
        let color = color(input, "color", "color", [1.0, 1.0, 1.0, 1.0])?;
        restyle(input, |store, handle| store.set_fill(handle, FillStyle::Solid { color }))
    }
);

immediate_operator!(
    /// 🖌️ Outline with width, cap, join and dash pattern.
    StyleStroke, |input| {
        let color = color(input, "color", "color", [0.0, 0.0, 0.0, 1.0])?;
        let width = if optional(input, "width").is_some() { size(input, "width")? } else { 1.0 };
        let cap = if optional(input, "cap").is_some() { choice(input, "cap", &[("butt", LineCap::Butt), ("round", LineCap::Round), ("square", LineCap::Square)])? } else { LineCap::Butt };
        let join = if optional(input, "join").is_some() { choice(input, "join", &[("miter", LineJoin::Miter), ("round", LineJoin::Round), ("bevel", LineJoin::Bevel)])? } else { LineJoin::Miter };
        let mut dash = Vec::new();
        if optional(input, "dash").is_some() {
            for (index, value) in read_items(input, "dash")?.into_iter().enumerate() {
                let length = flow_extension_sdk::authoring::atom_of(value).and_then(neural_engine::Atom::as_f64).filter(|length| length.is_finite() && *length >= 0.0);
                dash.push(length.ok_or_else(|| refuse(format!("dash[{index}] must be a length")))?);
            }
        }
        if dash.len() > 64 || (!dash.is_empty() && dash.iter().all(|length| *length == 0.0)) {
            return Err(refuse("dash needs at most 64 lengths with at least one above zero"));
        }
        restyle(input, |store, handle| store.set_stroke(handle, StrokeStyle { color, width, cap, join, dash }))
    }
);

immediate_operator!(
    /// 🫥️ Opacity of the whole drawing.
    StyleOpacity, |input| {
        let opacity = read_number(input, "opacity")?;
        if !(0.0..=1.0).contains(&opacity) {
            return Err(refuse("opacity must be between 0 and 1"));
        }
        restyle(input, |store, handle| store.set_opacity(handle, opacity))
    }
);

fn stops(input: &Dictionary) -> Result<Vec<GradientStop>, EvalError> {
    let start = color(input, "startColor", "start", [1.0, 0.0, 0.0, 1.0])?;
    let end = color(input, "endColor", "end", [0.0, 0.0, 1.0, 1.0])?;
    Ok(vec![GradientStop { offset: 0.0, color: start }, GradientStop { offset: 1.0, color: end }])
}

immediate_operator!(
    /// 🌈️ Linear gradient fill.
    GradientLinear, |input| {
        let [x1, y1, x2, y2] = numbers(input, ["x1", "y1", "x2", "y2"])?;
        let stops = stops(input)?;
        restyle(input, |store, handle| store.linear_gradient_fill(handle, x1, y1, x2, y2, &stops))
    }
);

immediate_operator!(
    /// 🎯️ Radial gradient fill.
    GradientRadial, |input| {
        let [cx, cy] = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        let stops = stops(input)?;
        restyle(input, |store, handle| store.set_fill(handle, FillStyle::RadialGradient { cx, cy, r, stops }))
    }
);

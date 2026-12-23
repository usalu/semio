//! 🔺️ Diff for `ReplaceFill`.

use semio_s_artifact_stdio_semio_base::schema::triples::NamedModified;
use semio_s_artifact_stdio_semio_base::schema::triples::NamedTripleDiff;
use crate::schema::diff::{DrawStyleDiff, SemioDrawingDiff};
use crate::schema::snapshot::{DrawGradient, DrawPaint, SemioDrawingSnapshot};

//#region 🔖️Diff
/// 🔢️ Whether every number of `gradient` is finite.
fn finite(gradient: &DrawGradient) -> bool {
    [gradient.start.x, gradient.start.y, gradient.end.x, gradient.end.y, gradient.radius].iter().all(|value| value.is_finite())
        && gradient.transform.is_none_or(|matrix| matrix.as_array().iter().all(|value| value.is_finite()))
        && gradient.stops.iter().all(|stop| stop.offset.is_finite() && [stop.color.r, stop.color.g, stop.color.b, stop.color.a].iter().all(|value| value.is_finite()))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn diff(payload: &super::ReplaceFill, base: &SemioDrawingSnapshot) -> protocol::MutationOutcome<SemioDrawingDiff> {
    let Some(old) = base.styles.iter().find(|s| s.name == payload.style_name) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Style \"{}\" does not exist.", payload.style_name), [payload.style_name.clone()]);
    };
    let solid = payload.new_fill.is_none_or(|c| c.r.is_finite() && c.g.is_finite() && c.b.is_finite() && c.a.is_finite());
    if !solid || !payload.new_gradient.as_ref().is_none_or(finite) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Style \"{}\" new fill has a non-finite component.", payload.style_name), [payload.style_name.clone()]);
    }
    let repainted = old.paint.as_ref().and_then(|paint| paint.gradient.as_ref()) != payload.new_gradient.as_ref();
    if old.fill == payload.new_fill && !repainted {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Style \"{}\" already has that fill.", payload.style_name));
    }
    let paint = repainted.then(|| {
        let paint = DrawPaint { gradient: payload.new_gradient.clone(), ..old.paint.clone().unwrap_or_default() };
        (!paint.is_plain()).then_some(paint)
    });
    protocol::MutationOutcome::new(SemioDrawingDiff {
        canvas: None,
        styles: Some(NamedTripleDiff {
            removed: Vec::new(),
            modified: vec![NamedModified { key: payload.style_name.clone(), diff: DrawStyleDiff { fill: Some(payload.new_fill), stroke: None, stroke_width: None, opacity: None, paint } }],
            added: Vec::new(),
        }),
        layers: None,
    })
}
//#endregion 🔖️Diff

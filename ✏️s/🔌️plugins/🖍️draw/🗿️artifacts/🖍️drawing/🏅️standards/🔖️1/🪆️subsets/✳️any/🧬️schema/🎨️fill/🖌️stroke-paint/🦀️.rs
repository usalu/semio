//! 🖌️ Fill edits applied to a stroke: a solid stroke is its colour, gradients and patterns are its paint; twin of `🟦️.ts`.
use super::{edit_fill, FillEdit, FillType};
use crate::{FillStyle, StrokeStyle};

/// 👁️ What the stroke is painted with, read as a fill.
pub fn stroke_fill(stroke: &StrokeStyle) -> FillStyle {
    stroke.paint.clone().unwrap_or(FillStyle::Solid { color: stroke.color })
}

/// ✍️ `stroke` after `edit`. A stroke is never unpainted (that is the stroke switch); leaving a pattern for a solid colour restores the stroke's own colour.
pub fn edit_stroke_paint(stroke: &StrokeStyle, edit: &FillEdit) -> Result<StrokeStyle, &'static str> {
    if matches!(edit, FillEdit::Type { value: FillType::None }) {
        return Err("drawing.fill.stroke-needs-paint");
    }
    let source = stroke_fill(stroke);
    let kept = matches!(source, FillStyle::Pattern { .. });
    let mut next = stroke.clone();
    match edit_fill(Some(&source), edit)?.ok_or("drawing.fill.stroke-needs-paint")? {
        FillStyle::Solid { color, .. } => {
            if !kept {
                next.color = color;
            }
            next.paint = None;
        }
        paint => next.paint = Some(paint),
    }
    Ok(next)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//! 🔤️ Text operators.

use super::direct::direct_operator;
use super::geometry::text_box;
use super::values::*;
use flow_extension_sdk::authoring::{number, outputs, read_number, read_text};
use flow_extension_sdk::{Affine2D, DrawingFontFamily, DrawingKernel};

direct_operator!(
    /// 🔤️ Text at a baseline point, aligned and rotated around that point; line breaks start new lines.
    DrawText, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let content = read_text(input, "text")?;
        let height = if optional(input, "size").is_some() { read_number(input, "size")? } else { 16.0 };
        let family = optional(input, "family").map(|_| read_text(input, "family")).transpose()?.and_then(DrawingFontFamily::parse).ok_or_else(|| refuse("Missing or unsupported authored font family", "Fehlende oder nicht unterstützte Schriftfamilie"))?;
        let anchor = if optional(input, "align").is_some() { choice(input, "align", &[("left", 0.0), ("center", 0.5), ("right", 1.0)])? } else { 0.0 };
        let angle = if optional(input, "angle").is_some() { radians(input, "angle")? } else { 0.0 };
        if content.len() > 4096 || content.split('\n').count() > 256 {
            return Err(refuse("the text is too long", "der Text ist zu lang"));
        }
        let turn = Affine2D::translate(x, y).multiply(Affine2D::rotate(angle)).multiply(Affine2D::translate(-x, -y));
        finite(&turn.0)?;
        with_kernel(|store| {
            let mut handle = if anchor == 0.0 || !content.contains(['\n', '\r']) {
                let width = text_box(0.0, 0.0, content, height)[2];
                store.text(x - width * anchor, y, content, height, family).map_err(kernel)?
            } else {
                let lines = semio_framework_2d::text::drawing_text_lines(content)
                    .enumerate()
                    .map(|(index, line)| {
                        let width = text_box(0.0, 0.0, line, height)[2];
                        store.text(x - width * anchor, y + index as f64 * height * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT, line, height, family).map_err(kernel)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                store.group(&lines).map_err(kernel)?
            };
            if angle != 0.0 {
                handle = store.transform(&handle, turn).map_err(kernel)?;
            }
            emit(store, &handle, None)
        })
    }
);

direct_operator!(
    /// 📐️ Measured size of a text, independent of the font.
    TextSize, |input| {
        let content = read_text(input, "text")?;
        let height = size(input, "size")?;
        let [_, _, width, total] = text_box(0.0, 0.0, content, height);
        let lines = semio_framework_2d::text::drawing_text_lines(content).count();
        finite(&[width, total])?;
        Ok(outputs([("width", number(width)?), ("height", number(total)?), ("lines", tally(lines)?)]))
    }
);

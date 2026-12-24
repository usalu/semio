//! 📄️ The paged drawing the document and presentation imports lay out: one layer `page-N` per page, stacked top to
//! bottom on one white canvas, each page `width` x `height` canvas units.

use semio_framework_2d::text::{DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DRAWING_TEXT_LINE_HEIGHT};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};

/// 📏️ Mean glyph advance per character as a share of the text size, the estimate lines are wrapped with.
pub const ADVANCE: f64 = 0.6;
pub const INK: &str = "page-ink";
pub const RULE: &str = "page-rule";

/// 📐️ The height one line of `size` takes.
pub fn line_height(size: f64) -> f64 {
    size * DRAWING_TEXT_LINE_HEIGHT
}

/// ✂️ `text` broken at spaces and hard breaks into lines no wider than `width`; a longer word is cut.
pub fn wrap(text: &str, size: f64, width: f64) -> Vec<String> {
    let columns = ((width / (size * ADVANCE)).floor() as usize).max(1);
    let mut lines = Vec::new();
    for hard in text.split('\n') {
        let mut line = String::new();
        let mut used = 0;
        for word in hard.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            if used > 0 && used + 1 + word.len() > columns {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            while word.len() > columns {
                lines.push(word.drain(..columns).collect());
            }
            if used > 0 {
                line.push(' ');
                used += 1;
            }
            used += word.len();
            line.extend(word);
        }
        lines.push(line);
    }
    lines
}

/// 🔤️ One line of text whose baseline is `y`.
pub fn text(value: &str, x: f64, y: f64, size: f64, family: Option<&str>) -> DrawNode {
    let metadata = DrawingSourceTextMetadata { family: family.and_then(|name| DrawingNamedFamily::new(name.into()).ok()), size: DrawingSourceTextSize::unitless(size).ok(), transform: None };
    DrawNode::Text { value: value.into(), at: SemioPoint2 { x, y }, style: Some(INK.into()), metadata: Some(metadata) }
}

/// 🔲️ The outline of an axis-aligned rectangle.
pub fn frame(x: f64, y: f64, width: f64, height: f64) -> DrawNode {
    let at = |x, y| SemioPoint2 { x, y };
    DrawNode::Path { segments: vec![PathSegment::MoveTo { to: at(x, y) }, PathSegment::LineTo { to: at(x + width, y) }, PathSegment::LineTo { to: at(x + width, y + height) }, PathSegment::LineTo { to: at(x, y + height) }, PathSegment::Close], style: Some(RULE.into()) }
}

/// 📚️ The drawing of `pages`, each a list of nodes in page coordinates.
pub fn paged_drawing(width: f64, height: f64, pages: Vec<Vec<DrawNode>>) -> SemioDrawingSnapshot {
    let colour = |v| Some(SemioRgba { r: v, g: v, b: v, a: 1.0 });
    let count = pages.len().max(1);
    let layers = pages.into_iter().enumerate().map(|(index, children)| {
        let id = format!("page-{}", index + 1);
        let transform = SemioTransform { translation: SemioPoint3 { x: 0.0, y: index as f64 * height, z: 0.0 }, ..SemioTransform::identity() };
        DrawLayer { id: id.clone(), name: id, visible: true, root: DrawNode::Group { transform, children } }
    }).collect();
    SemioDrawingSnapshot {
        canvas: DrawCanvas { width, height: height * count as f64, background: colour(1.0) },
        styles: vec![
            DrawStyle { name: INK.into(), fill: colour(0.0), stroke: None, stroke_width: None, opacity: None, paint: None },
            DrawStyle { name: RULE.into(), fill: None, stroke: colour(0.6), stroke_width: Some(1.0), opacity: None, paint: None },
        ],
        layers,
        ..SemioDrawingSnapshot::default()
    }
}

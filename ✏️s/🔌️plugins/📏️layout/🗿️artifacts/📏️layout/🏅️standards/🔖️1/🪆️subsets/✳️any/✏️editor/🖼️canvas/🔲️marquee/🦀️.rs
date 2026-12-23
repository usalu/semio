//! 🔲️ Marquee selection: which frames of a page a dragged rectangle touches. Rotated frames are tested against their real
//! outline; locked and hidden frames and layers are never taken.

use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{frame_edits_blocked, Frame, LayoutBounds, Page};

const GRACE: f64 = 1e-6;

/// 👁️ Whether `frame` is drawn: visible itself and on no hidden layer of the page or its parent.
pub fn visible(document: &LayoutSnapshot, page: &Page, frame: &Frame) -> bool {
    let parent = page.parent_page_id.as_ref().and_then(|id| document.parent_pages.iter().find(|parent| &parent.id == id));
    frame.visible() && page.layers.iter().chain(parent.into_iter().flat_map(|parent| &parent.layers)).find(|layer| layer.id == frame.layer_id()).is_none_or(|layer| layer.visible)
}

/// 🎯️ Whether a gesture may take `frame`: drawn and neither locked nor on a locked layer.
pub fn selectable(document: &LayoutSnapshot, page: &Page, frame: &Frame) -> bool {
    visible(document, page, frame) && !frame_edits_blocked(document, page, frame)
}

/// 🔷️ The four corners of `bounds` turned by its rotation about its centre, clockwise from the top left.
pub fn corners(bounds: &LayoutBounds) -> [[f64; 2]; 4] {
    let (sin, cos) = bounds.rotation.sin_cos();
    let (cx, cy) = (bounds.x + bounds.width * 0.5, bounds.y + bounds.height * 0.5);
    [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|[u, v]: [f64; 2]| {
        let (dx, dy) = (u * bounds.width, v * bounds.height);
        [cx + dx * cos - dy * sin, cy + dx * sin + dy * cos]
    })
}

/// 📐️ The rectangle `[x0, y0, x1, y1]` with ordered corners.
pub fn ordered([ax, ay, bx, by]: [f64; 4]) -> [f64; 4] {
    [ax.min(bx), ay.min(by), ax.max(bx), ay.max(by)]
}

/// ✂️ Whether the turned frame outline and the ordered rectangle touch: no axis of either separates them.
pub fn intersects(bounds: &LayoutBounds, [x0, y0, x1, y1]: [f64; 4]) -> bool {
    let frame = corners(bounds);
    let rect = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let (sin, cos) = bounds.rotation.sin_cos();
    [[1.0, 0.0], [0.0, 1.0], [cos, sin], [-sin, cos]].into_iter().all(|[nx, ny]: [f64; 2]| {
        let span = |points: &[[f64; 2]; 4]| points.iter().map(|point| point[0] * nx + point[1] * ny).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(value), high.max(value)));
        let ((low, high), (from, to)) = (span(&frame), span(&rect));
        low <= to + GRACE && from <= high + GRACE
    })
}

/// 🗂️ The selectable frames of one page sorted by their left edge, built once per gesture.
#[derive(Clone, Debug, Default)]
pub struct MarqueeIndex {
    rows: Vec<(f64, f64, usize, LayoutBounds)>,
    reach: Vec<f64>,
}

impl MarqueeIndex {
    /// 🏗️ Indexes the selectable local frames of `page`.
    pub fn new(document: &LayoutSnapshot, page: &Page) -> Self {
        let mut rows: Vec<_> = page.frames.iter().enumerate().filter(|(_, frame)| selectable(document, page, frame)).map(|(index, frame)| {
            let xs = corners(frame.bounds()).map(|point| point[0]);
            (xs.into_iter().fold(f64::INFINITY, f64::min), xs.into_iter().fold(f64::NEG_INFINITY, f64::max), index, frame.bounds().clone())
        }).collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        let reach = rows.iter().scan(f64::NEG_INFINITY, |high, row| { *high = high.max(row.1); Some(*high) }).collect();
        Self { rows, reach }
    }

    /// 🔎️ The indices into `page.frames` the rectangle touches, in page order.
    pub fn query(&self, rect: [f64; 4]) -> Vec<usize> {
        let rect = ordered(rect);
        let end = self.rows.partition_point(|row| row.0 <= rect[2] + GRACE);
        let mut hits: Vec<usize> = (0..end).rev().take_while(|at| self.reach[*at] >= rect[0] - GRACE).filter(|at| intersects(&self.rows[*at].3, rect)).map(|at| self.rows[at].2).collect();
        hits.sort_unstable();
        hits
    }
}

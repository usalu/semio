//! 🧲️ Snapping candidates of one page: page edges and centre, margins, columns, guides, the baseline grid and the edges,
//! centres and spacing of the other frames. Indexed once per gesture by the framework of the drawing geometry's
//! [`SnapIndex`], so a pointer move is a logarithmic lookup.

use super::marquee::{corners, visible};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;

pub use semio_s_artifact_draw_drawing_geometry_base::snapping::{Snap, SnapIndex, SNAP_TOLERANCE_PX};

/// 🧲️ The delta that moves the box `[x, y, width, height]` by `delta` onto the candidates, and the lines it snapped to.
pub fn snap_move(index: &SnapIndex, [x, y, width, height]: [f64; 4], delta: [f64; 2], zoom: f64) -> ([f64; 2], Vec<Vec<f64>>) {
    let [x, y] = [x + delta[0], y + delta[1]];
    let snapped = index.snap_moving([&[x, x + width * 0.5, x + width], &[y, y + height * 0.5, y + height]], Some([x, y, width, height]), None, SNAP_TOLERANCE_PX, zoom);
    ([delta[0] + snapped.delta[0], delta[1] + snapped.delta[1]], snapped.guides.iter().map(|line| line.to_vec()).collect())
}

/// 📏️ The most baseline lines a page offers.
pub const BASELINE_LINE_LIMIT: usize = 4_096;

/// 📦️ The box `[x, y, width, height]` around the turned outlines of `bounds`.
pub fn extent<'a>(bounds: impl IntoIterator<Item = &'a semio_s_artifact_layout_layout_model::LayoutBounds>) -> Option<[f64; 4]> {
    let mut union = None::<[f64; 4]>;
    for point in bounds.into_iter().flat_map(|bounds| corners(bounds)) {
        let [x0, y0, x1, y1] = union.unwrap_or([point[0], point[1], point[0], point[1]]);
        union = Some([x0.min(point[0]), y0.min(point[1]), x1.max(point[0]), y1.max(point[1])]);
    }
    union.map(|[x0, y0, x1, y1]| [x0, y0, x1 - x0, y1 - y0])
}

/// 📐️ The authored candidate lines `[at, low, high]` per axis of `page`, leaving out the guide `without_guide`.
pub fn lines(document: &LayoutSnapshot, page: &Page, without_guide: Option<usize>) -> [Vec<[f64; 3]>; 2] {
    let mut lines = [Vec::new(), Vec::new()];
    let mut area = |x: f64, y: f64, width: f64, height: f64, centre: bool| {
        let xs = [Some(x), centre.then_some(x + width * 0.5), Some(x + width)];
        let ys = [Some(y), centre.then_some(y + height * 0.5), Some(y + height)];
        lines[0].extend(xs.into_iter().flatten().map(|at| [at, y, y + height]));
        lines[1].extend(ys.into_iter().flatten().map(|at| [at, x, x + width]));
    };
    area(0.0, 0.0, page.width, page.height, true);
    let (width, height) = (page.width - page.margins.left - page.margins.right, page.height - page.margins.top - page.margins.bottom);
    area(page.margins.left, page.margins.top, width, height, true);
    let count = page.columns.count as usize;
    if count > 1 {
        let column = (width - page.columns.gutter * (count - 1) as f64) / count as f64;
        for index in 0..count.min(64) {
            area(page.margins.left + index as f64 * (column + page.columns.gutter), page.margins.top, column, height, false);
        }
    }
    for (_, guide) in page.guides.iter().enumerate().filter(|(index, _)| Some(*index) != without_guide) {
        if guide.height == 0.0 {
            lines[1].push([guide.y, guide.x, guide.x + guide.width.max(page.width)]);
        } else if guide.width == 0.0 {
            lines[0].push([guide.x, guide.y, guide.y + guide.height]);
        } else {
            lines[0].extend([guide.x, guide.x + guide.width].map(|at| [at, guide.y, guide.y + guide.height]));
            lines[1].extend([guide.y, guide.y + guide.height].map(|at| [at, guide.x, guide.x + guide.width]));
        }
    }
    let grid = &document.grid;
    if grid.snap_to_baseline && grid.baseline_grid > 0.0 && grid.baseline_offset.is_finite() {
        let first = grid.baseline_offset.rem_euclid(grid.baseline_grid);
        lines[1].extend((0..BASELINE_LINE_LIMIT).map(|index| first + index as f64 * grid.baseline_grid).take_while(|at| *at <= page.height).map(|at| [at, 0.0, page.width]));
    }
    lines
}

/// 🗂️ The candidate index of one gesture: every visible frame of `page` but `excluded`, and the authored lines.
pub fn candidates(document: &LayoutSnapshot, page: &Page, excluded: &[String], without_guide: Option<usize>) -> SnapIndex {
    let excluded: std::collections::HashSet<&str> = excluded.iter().map(String::as_str).collect();
    let boxes: Vec<[f64; 4]> = page.frames.iter().filter(|frame| !excluded.contains(frame.id()) && visible(document, page, frame)).filter_map(|frame| extent([frame.bounds()])).collect();
    let mut index = SnapIndex::new(&boxes, &[]);
    index.extend_lines(lines(document, page, without_guide));
    index
}

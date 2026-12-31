//! 🪡️ Bounded authored stock-contour handle projection.

use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::Nest2dContour;

#[path = "📈️neighbors/🦀️.rs"]
mod neighbors;
pub use neighbors::draft_neighbors;

/// 🔢️ Interior handles on one page, in addition to the endpoints.
pub const INTERIOR_PAGE_SIZE: usize = 30;

/// 📍️ One authored anchor in layout coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourHandle { pub anchor: u32, pub position: [f64; 2] }

/// 📄️ Bounded visible anchors and their zero-based page.
#[derive(Clone, Debug, PartialEq)]
pub struct ContourHandlePage { pub handles: Vec<ContourHandle>, pub page: usize, pub pages: usize }

/// 🔖️ Encodes a stock kind and authored anchor independently of copy number.
pub fn target_id(stock_id: &str, anchor: u32) -> String { format!("stock-contour:{stock_id}:{anchor}") }

/// 🔍️ Decodes the stock id and authored anchor from a handle target.
pub fn parse_target_id(target: &str) -> Option<(&str, u32)> {
    let (stock, anchor) = target.strip_prefix("stock-contour:")?.rsplit_once(':')?;
    if stock.is_empty() { return None; }
    Some((stock, anchor.parse().ok()?))
}

/// 🔢️ Counts authored anchors without duplicating an explicit closing endpoint.
pub fn anchor_count(contour: &Nest2dContour) -> usize {
    let Some(last) = contour.segments.last() else { return 0 };
    contour.segments.len().saturating_add(usize::from(last.to() != contour.start))
}

/// 📍️ Retrieves one authored point by stable contour index.
pub fn anchor_point(contour: &Nest2dContour, anchor: u32) -> Option<[f64; 2]> {
    let anchor = usize::try_from(anchor).ok()?;
    if anchor >= anchor_count(contour) { return None; }
    if anchor == 0 { Some(contour.start) } else { contour.segments.get(anchor - 1).map(|segment| segment.to()) }
}

/// 📄️ Projects one page around the selected anchor, keeping both endpoints available.
pub fn page(contour: &Nest2dContour, offset: [f64; 2], selected: Option<u32>) -> Option<ContourHandlePage> {
    if !offset.into_iter().all(f64::is_finite) { return None; }
    let count = anchor_count(contour);
    if count == 0 || count > u32::MAX as usize { return None; }
    let interior = count.saturating_sub(2);
    let pages = interior.div_ceil(INTERIOR_PAGE_SIZE).max(1);
    let selected = selected.and_then(|anchor| usize::try_from(anchor).ok()).filter(|&anchor| anchor < count).unwrap_or(0);
    let page = selected.saturating_sub(1).checked_div(INTERIOR_PAGE_SIZE)?.min(pages - 1);
    let start = 1 + page * INTERIOR_PAGE_SIZE;
    let end = (start + INTERIOR_PAGE_SIZE).min(count.saturating_sub(1));
    let mut handles = Vec::with_capacity(INTERIOR_PAGE_SIZE + 2);
    let mut push = |index: usize| -> Option<()> {
        let anchor = u32::try_from(index).ok()?;
        let point = anchor_point(contour, anchor)?;
        let position = [point[0] + offset[0], point[1] + offset[1]];
        if !position.into_iter().all(f64::is_finite) { return None; }
        handles.push(ContourHandle { anchor, position });
        Some(())
    };
    push(0)?;
    for index in start..end { push(index)?; }
    if count > 1 { push(count - 1)?; }
    Some(ContourHandlePage { handles, page, pages })
}

/// 🎯️ Picks the nearest projected handle from the same slice used to draw it.
pub fn hit(handles: &[ContourHandle], point: [f64; 2], radius: f64) -> Option<ContourHandle> {
    if !radius.is_finite() || radius < 0.0 || !point.into_iter().all(f64::is_finite) { return None; }
    handles.iter().copied().filter_map(|handle| {
        let distance = (handle.position[0] - point[0]).hypot(handle.position[1] - point[1]);
        (distance <= radius).then_some((distance, handle))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, handle)| handle)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//! 🖱️ Resolve a pointer against fixed and scrolling tracks and enumerate a drag in row order.

pub(super) fn column_at(x: f32, width: f32, scroll: f32, fixed: u32, pitch: f32, rtl: bool) -> Option<u32> {
    if !(0.0..width).contains(&x) || !width.is_finite() || !scroll.is_finite() || !pitch.is_finite() || pitch <= 0. { return None; }
    let distance = if rtl { width - x } else { x };
    let fixed_width = fixed as f32 * pitch;
    let pinned = if rtl { distance <= fixed_width } else { distance < fixed_width };
    let offset = if pinned { distance } else { distance + scroll };
    Some(if rtl { ((offset / pitch).ceil() as u32).saturating_sub(1) } else { (offset / pitch).floor() as u32 })
}

pub(super) fn pick_rectangle<'a>(anchor: (u32, u32), focus: (u32, u32), cells: impl IntoIterator<Item = ((u32, u32), &'a str)>) -> Vec<&'a str> {
    let rows = anchor.0.min(focus.0)..=anchor.0.max(focus.0);
    let columns = anchor.1.min(focus.1)..=anchor.1.max(focus.1);
    let mut seen = std::collections::BTreeSet::new();
    cells.into_iter().filter_map(|((row, column), id)| {
        (rows.contains(&row) && columns.contains(&column) && !id.is_empty() && seen.insert(id)).then_some(id)
    }).collect()
}

//! 🪟 A selected cell moves only the scrolling part of its viewport.

pub(super) fn reveal(index: u32, total: u32, pitch: f32, size: f32, fixed: u32, before: f32) -> Option<f32> {
    if index >= total || fixed > total || !pitch.is_finite() || pitch <= 0. || !size.is_finite() || size <= 0. || !before.is_finite() { return None; }
    let pinned = fixed as f32 * pitch;
    let before = before.clamp(0., (total as f32 * pitch - size).max(0.));
    if index < fixed { return Some(before); }
    if pinned >= size { return None; }
    let start = index as f32 * pitch;
    let end = start + pitch;
    Some(if start < before + pinned { start - pinned } else if end > before + size { end - size } else { before })
}

#[test]
fn shared_viewport_cases() {
    for line in include_str!("../../../🧪️tests/🧫️fixtures/📊️table-picks/viewport.tsv").lines().skip(1) {
        let v: Vec<u32> = line.split_whitespace().map(|n| n.parse().unwrap()).collect();
        assert_eq!(reveal(v[0], v[1], v[2] as f32, v[3] as f32, v[4], v[5] as f32), Some(v[6] as f32), "{line}");
    }
    assert_eq!(reveal(10, 10, 24., 120., 0, 0.), None);
    assert_eq!(reveal(1, 10, 24., 24., 1, 0.), None);
}

/// 🪟 Requests a scrolling slice containing the selected logical column.
pub(super) fn column_slice(index: u32, total: u32, fixed: u32, visible: u32, current: u32, count: u32) -> Option<(u32, u32)> {
    if index < fixed || index >= total || visible <= fixed { return None; }
    let columns = (visible - fixed).min(total - fixed);
    let offset = if (current..current.saturating_add(count)).contains(&index) && count <= columns {
        current.min(total - columns)
    } else {
        index.saturating_sub(columns - 1).max(fixed).min(total - columns)
    };
    Some((offset, columns))
}

#[test]
fn distant_columns_stay_inside_the_requested_slice() {
    assert_eq!(column_slice(0, 100, 1, 4, 20, 3), None);
    assert_eq!(column_slice(21, 100, 1, 4, 20, 3), Some((20, 3)));
    assert_eq!(column_slice(99, 100, 1, 4, 20, 3), Some((97, 3)));
    assert_eq!(column_slice(1, 100, 1, 4, 20, 3), Some((1, 3)));
}

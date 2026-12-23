//! 🪟️ Keeping what a user works on clear of floating controls and keeping text readable on any fill: pure geometry and colour rules. See [`super`].

use super::*;

/// 🫧️ Least free space in screen px between the protected rect and a floating control.
pub const DAG_CLEAR_VIEW_MARGIN_PX: f64 = 8.0;
/// ⏱️ How long the view takes to move out from under a control.
pub const DAG_VIEW_SHIFT_MS: f64 = 180.0;
/// 🔆️ Least contrast of node text against its fill.
pub const DAG_TEXT_CONTRAST: f64 = 4.5;
/// 🌫️ Least contrast of dimmed node text against its fill.
pub const DAG_DIMMED_CONTRAST: f64 = 3.0;

fn overlaps(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// 🧭️ The shortest screen offset that moves `target` out from under every obscured rect and keeps it inside the viewport; rects are `[x0, y0, x1, y1]`. `None` when no offset is needed or none exists.
pub fn dag_clearing_shift(viewport: (f64, f64), target: [f64; 4], obscured: &[[f64; 4]]) -> Option<(f64, f64)> {
    let margin = DAG_CLEAR_VIEW_MARGIN_PX;
    if !obscured.iter().any(|&control| overlaps(target, control)) {
        return None;
    }
    let axis = |low: usize, high: usize, extent: f64| {
        let mut found = vec![0.0, -target[low], extent - target[high]];
        for control in obscured {
            found.push(control[low] - margin - target[high]);
            found.push(control[high] + margin - target[low]);
        }
        found.retain(|offset| target[low] + offset >= -1e-9 && target[high] + offset <= extent + 1e-9);
        found
    };
    let (across, down) = (axis(0, 2, viewport.0), axis(1, 3, viewport.1));
    let mut best: Option<(f64, f64)> = None;
    for &dx in &across {
        for &dy in &down {
            let moved = [target[0] + dx, target[1] + dy, target[2] + dx, target[3] + dy];
            if obscured.iter().any(|&control| overlaps(moved, control)) {
                continue;
            }
            if best.is_none_or(|(x, y)| dx * dx + dy * dy < x * x + y * y) {
                best = Some((dx, dy));
            }
        }
    }
    best
}

fn luminance(color: canvas::Color) -> f64 {
    let rgba = color.to_rgba8();
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgba.r) + 0.7152 * linear(rgba.g) + 0.0722 * linear(rgba.b)
}

/// 🥪️ `over` as it looks on the opaque `under`.
pub fn dag_composite(over: canvas::Color, under: canvas::Color) -> canvas::Color {
    let (top, base) = (over.to_rgba8(), under.to_rgba8());
    let alpha = f64::from(top.a) / 255.0;
    let mix = |a: u8, b: u8| (f64::from(a) * alpha + f64::from(b) * (1.0 - alpha)).round() as u8;
    canvas::Color::from_rgba8(mix(top.r, base.r), mix(top.g, base.g), mix(top.b, base.b), 255)
}

/// 🔆️ WCAG contrast ratio of two opaque colours.
pub fn dag_contrast(a: canvas::Color, b: canvas::Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// 👓️ The first of the preferred inks that reaches `minimum` on `ground`, else black or white.
pub fn dag_readable_on(preferred: &[canvas::Color], ground: canvas::Color, minimum: f64) -> canvas::Color {
    if let Some(found) = preferred.iter().copied().find(|&ink| dag_contrast(dag_composite(ink, ground), ground) >= minimum) {
        return found;
    }
    let (black, white) = (canvas::Color::from_rgba8(0, 0, 0, 255), canvas::Color::from_rgba8(255, 255, 255, 255));
    if dag_contrast(black, ground) >= dag_contrast(white, ground) {
        black
    } else {
        white
    }
}

/// 🧹️ Drops every Minimap title whose box touches one that is wider or, among equals, earlier.
pub fn dag_declutter_titles(rows: &mut Vec<DagTextRow>, zoom: f64) {
    let mut order: Vec<usize> = (0..rows.len()).filter(|&idx| rows[idx].level == DagDrawLod::Minimap && rows[idx].role == DagRowRole::Title).collect();
    order.sort_by(|&a, &b| rows[b].width.total_cmp(&rows[a].width).then(a.cmp(&b)));
    let mut taken: Vec<[f64; 4]> = Vec::new();
    let mut hidden = vec![false; rows.len()];
    for idx in order {
        let found = rows[idx].zoomed_box(zoom);
        if taken.iter().any(|&other| overlaps(found, other)) {
            hidden[idx] = true;
        } else {
            taken.push(found);
        }
    }
    let mut kept = hidden.into_iter().map(|gone| !gone);
    rows.retain(|_| kept.next().unwrap_or(true));
}

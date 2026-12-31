//! 📏️ Bounded, stable canvas positions for linear copies awaiting placement.

use super::{bounds, interaction};
use crate::schema::snapshot::{Nest2dLinearResult, Nest2dLinearSnapshot};
use std::collections::BTreeSet;

const WINDOW: usize = 16;
const REVEAL: usize = 8;

/// 🏷️ Status of a staged copy in the current solver frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Pending, Unplaced, Pinned }

/// 📦️ A selectable staged-copy marker in layout coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker { pub id: String, pub center: [f64; 2], pub half: f64, pub status: Status }

fn extent(curve: &[[f64; 2]]) -> ([f64; 4], f64) {
    let b = bounds(curve);
    (b, (b[2] - b[0]).max(b[3] - b[1]).max(1.0))
}

/// 🖼️ Stable target and staging bounds independent of solver progress.
pub fn frame(curve: &[[f64; 2]]) -> [f64; 4] {
    let (b, e) = extent(curve);
    [b[0] - e * 0.06, b[1] - e * 0.76, b[2].max(b[0] + e * 0.9), b[3] + e * 0.06]
}

/// 📋️ The first authored slots and a bounded reveal for selected off-window copies.
pub fn markers(plan: &Nest2dLinearSnapshot, result: Option<&Nest2dLinearResult>, selected: &BTreeSet<String>, held: Option<&str>) -> Vec<Marker> {
    let (b, e) = extent(&plan.curve);
    let selected: BTreeSet<_> = selected.iter().filter_map(|id| interaction::parse_linear(id)).collect();
    let held = held.and_then(interaction::parse_linear);
    let window: BTreeSet<_> = plan.elements.iter().take(WINDOW).map(|p| (p.part_id.as_str(), p.copy)).collect();
    let relevant = |key| window.contains(&key) || selected.contains(&key) || held == Some(key);
    let placed: BTreeSet<_> = result.into_iter().flat_map(|r| &r.placements).map(|p| (p.instance.part_id.as_str(), p.instance.copy)).filter(|&key| relevant(key)).collect();
    let unplaced: BTreeSet<_> = result.into_iter().flat_map(|r| &r.unplaced).map(|p| (p.part_id.as_str(), p.copy)).filter(|&key| relevant(key)).collect();
    let mut reveal = 0;
    plan.elements.iter().enumerate().filter_map(|(index, element)| {
        let key = (element.part_id.as_str(), element.copy);
        let is_held = held == Some(key);
        if placed.contains(&key) && !is_held { return None; }
        let slot = if index < WINDOW { index } else if is_held { WINDOW + REVEAL } else if selected.contains(&key) && reveal < REVEAL { let slot = WINDOW + reveal; reveal += 1; slot } else { return None };
        let status = if element.pinned_distance.is_some() { Status::Pinned } else if unplaced.contains(&key) { Status::Unplaced } else { Status::Pending };
        Some(Marker { id: interaction::linear_id(&element.part_id, element.copy), center: [b[0] + e * (0.1 + (slot % 4) as f64 * 0.2), b[1] - e * (0.09 + (slot / 4) as f64 * 0.1)], half: e * 0.035, status })
    }).collect()
}

/// 🎯️ The staged marker at a layout point, using the same geometry as painting.
pub fn hit(markers: &[Marker], point: [f64; 2], tolerance: f64) -> Option<String> {
    markers.iter().find(|m| (point[0] - m.center[0]).abs() <= m.half + tolerance && (point[1] - m.center[1]).abs() <= m.half + tolerance).map(|m| m.id.clone())
}

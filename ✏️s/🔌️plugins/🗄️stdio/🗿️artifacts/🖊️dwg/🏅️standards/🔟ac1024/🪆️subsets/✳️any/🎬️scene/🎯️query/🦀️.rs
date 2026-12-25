//! 🎯️ Picking, region selection, object snapping, grips and measures over the indexed items.
//! [Object snaps](https://help.autodesk.com/view/ACD/2024/ENU/?guid=GUID-D9A4E4B5-B0C1-4F3B-9B0E-6D5C9D6E9B1A)

use std::collections::HashSet;

use crate::scene::curves::{intersections, Curve};
use crate::scene::math::*;
use crate::scene::{DwgGrip, DwgScene, DwgSceneItem, DwgSnap, DwgSnapKind, DwgSnapKinds};

fn within(loops: &[Vec<P>], point: P) -> bool {
    loops
        .iter()
        .flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
        .filter(|(a, b)| (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
        .count()
        % 2
        == 1
}

fn reaches(curve: &Curve, point: P, tolerance: f64) -> Option<(f64, f64)> {
    if !inside(grow(curve.bounds(), tolerance), point) {
        return None;
    }
    Some(curve.nearest(point)).filter(|nearest| nearest.0 <= tolerance)
}

fn crosses(item: &DwgSceneItem, rect: Rect) -> bool {
    let corners = [[rect[0], rect[1]], [rect[2], rect[1]], [rect[2], rect[3]], [rect[0], rect[3]]];
    let edges: [Curve; 4] = std::array::from_fn(|i| Curve::Segment(corners[i], corners[(i + 1) % 4]));
    let touches = |curve: &Curve| {
        let bounds = curve.bounds();
        overlaps(bounds, rect) && (contains(rect, bounds) || inside(rect, curve.start()) || inside(rect, curve.end()) || edges.iter().any(|edge| !intersections(edge, curve, lerp(corners[0], corners[2], 0.5), distance(corners[0], corners[2])).is_empty()))
    };
    item.curves.iter().any(touches)
        || item.texts.iter().any(|text| {
            let box_ = [text.corners.to_vec()];
            text.corners.iter().any(|corner| inside(rect, *corner)) || corners.iter().any(|corner| within(&box_, *corner)) || (0..4).any(|i| touches(&Curve::Segment(text.corners[i], text.corners[(i + 1) % 4])))
        })
        || item.fill.is_some() && corners.iter().any(|corner| within(&item.loops, *corner))
        || item.curves.is_empty() && item.texts.is_empty() && item.loops.iter().flatten().any(|point| inside(rect, *point))
        || item.marks.iter().any(|mark| mark.0 == DwgSnapKind::Node && inside(rect, mark.1))
}

impl DwgScene {
    fn candidates(&self, window: Rect) -> Vec<usize> {
        let mut found = Vec::new();
        self.index.query(window, |key| found.push(self.position(key)));
        found.sort_unstable();
        found
    }

    /// 📦️ Extents of everything drawn.
    pub fn bounds(&self) -> Option<[f64; 4]> {
        Some(self.items.iter().filter(|item| !item.unbounded).fold(EMPTY, |bounds, item| union(bounds, item.bounds))).filter(|bounds| !is_empty(*bounds))
    }

    pub fn bounds_of(&self, handles: &[u64]) -> Option<[f64; 4]> {
        let bounds = handles.iter().flat_map(|handle| self.items_of(*handle)).fold(EMPTY, |bounds, item| union(bounds, item.bounds));
        Some(bounds).filter(|bounds| !is_empty(*bounds))
    }

    /// 🔎️ Indices into [`DwgScene::items`] of what is worth drawing in `rect` when one pixel spans `pixel_size`.
    pub fn visible(&self, rect: [f64; 4], pixel_size: f64) -> Vec<usize> {
        let mut found = self.candidates(rect);
        found.retain(|&i| {
            let bounds = self.items[i].bounds;
            overlaps(bounds, rect) && self.items[i].drawable(pixel_size)
        });
        found
    }

    /// 🎯️ The entity under `point`: nearest curve, else a text box, else a filled interior; topmost wins ties.
    pub fn pick(&self, point: [f64; 2], tolerance: f64) -> Option<u64> {
        let window = grow([point[0], point[1], point[0], point[1]], tolerance);
        let mut best: Option<(u8, f64, u64)> = None;
        for i in self.candidates(window) {
            let item = &self.items[i];
            if item.handle == 0 {
                continue;
            }
            let curve = item
                .curves
                .iter()
                .filter_map(|curve| reaches(curve, point, tolerance))
                .map(|nearest| nearest.0)
                .chain(item.marks.iter().filter(|mark| mark.0 == DwgSnapKind::Node).map(|mark| distance(mark.1, point)).filter(|d| *d <= tolerance))
                .min_by(f64::total_cmp);
            let hit = curve.map(|d| (0, d)).or_else(|| {
                let text = item.texts.iter().any(|text| within(&[text.corners.to_vec()], point) || (0..4).any(|k| Curve::Segment(text.corners[k], text.corners[(k + 1) % 4]).nearest(point).0 <= tolerance));
                if text { Some((1, 0.0)) } else { (item.fill.is_some() && within(&item.loops, point)).then_some((2, 0.0)) }
            });
            if let Some((rank, d)) = hit {
                if best.is_none_or(|best| (rank, d) <= (best.0, best.1 + 1e-9 * tolerance)) {
                    best = Some((rank, d, item.handle));
                }
            }
        }
        best.map(|best| best.2)
    }

    /// 🔲️ Entities selected by a rectangle: `crossing` takes everything it touches, otherwise only what lies inside.
    pub fn region(&self, rect: [f64; 4], crossing: bool) -> Vec<u64> {
        let rect = [rect[0].min(rect[2]), rect[1].min(rect[3]), rect[0].max(rect[2]), rect[1].max(rect[3])];
        let mut seen = HashSet::new();
        let mut selected = Vec::new();
        for i in self.candidates(rect) {
            let item = &self.items[i];
            if item.handle == 0 || seen.contains(&item.handle) {
                continue;
            }
            if crossing {
                if crosses(item, rect) {
                    seen.insert(item.handle);
                    selected.push(item.handle);
                }
            } else {
                seen.insert(item.handle);
                if self.bounds_of(&[item.handle]).is_some_and(|bounds| contains(rect, bounds)) {
                    selected.push(item.handle);
                }
            }
        }
        selected
    }

    /// 🧲️ The best enabled snap point within `tolerance`. The centre of a curve also catches a pointer on its rim, and the grid
    /// applies, only when no other object snap does.
    pub fn snap(&self, point: [f64; 2], tolerance: f64, kinds: DwgSnapKinds, from: Option<[f64; 2]>) -> Option<DwgSnap> {
        const MAXIMUM_CROSSING_CURVES: usize = 64;
        let window = grow([point[0], point[1], point[0], point[1]], tolerance);
        let mut best: Option<(u8, f64, DwgSnap)> = None;
        let mut offer = |kind: DwgSnapKind, at: P, handle: u64, ranked: f64| {
            let rank = match kind {
                DwgSnapKind::Endpoint => 0,
                DwgSnapKind::Intersection => 1,
                DwgSnapKind::Midpoint => 2,
                DwgSnapKind::Center => 3,
                DwgSnapKind::Node => 4,
                DwgSnapKind::Insertion => 5,
                DwgSnapKind::Quadrant => 6,
                DwgSnapKind::Perpendicular => 7,
                DwgSnapKind::Tangent => 8,
                DwgSnapKind::Nearest => 9,
                DwgSnapKind::Grid => 10,
            };
            if ranked <= tolerance && best.as_ref().is_none_or(|best| (rank, ranked) < (best.0, best.1)) {
                best = Some((rank, ranked, DwgSnap { point: at, kind, handle: Some(handle) }));
            }
        };
        let mut near: Vec<(u64, Curve)> = Vec::new();
        let mut rim: Option<(f64, DwgSnap)> = None;
        for i in self.candidates(window) {
            let item = &self.items[i];
            for &(kind, at) in &item.marks {
                let enabled = match kind {
                    DwgSnapKind::Node => kinds.node,
                    DwgSnapKind::Insertion => kinds.insertion,
                    _ => kinds.endpoint,
                };
                if enabled {
                    offer(kind, at, item.handle, distance(at, point));
                }
            }
            for curve in &item.curves {
                let hit = reaches(curve, point, tolerance);
                if let Curve::Conic { center, .. } = *curve {
                    let away = distance(center, point);
                    if kinds.center && away <= tolerance {
                        offer(DwgSnapKind::Center, center, item.handle, away);
                    } else if let Some((off, _)) = hit.filter(|hit| kinds.center && rim.as_ref().is_none_or(|rim| hit.0 < rim.0)) {
                        rim = Some((off, DwgSnap { point: center, kind: DwgSnapKind::Center, handle: Some(item.handle) }));
                    }
                }
                if let Some((away, t)) = hit {
                    if near.len() < MAXIMUM_CROSSING_CURVES {
                        near.push((item.handle, *curve));
                    }
                    if kinds.nearest {
                        offer(DwgSnapKind::Nearest, curve.point(t), item.handle, away);
                    }
                }
                if !inside(grow(curve.bounds(), tolerance), point) {
                    continue;
                }
                let bounded = !matches!(curve, Curve::Cubic(_)) && !curve.is_full();
                let mut at = |enabled: bool, kind: DwgSnapKind, position: P| {
                    if enabled {
                        offer(kind, position, item.handle, distance(position, point));
                    }
                };
                if bounded && (curve.start() != curve.end()) {
                    at(kinds.endpoint, DwgSnapKind::Endpoint, curve.start());
                    at(kinds.endpoint, DwgSnapKind::Endpoint, curve.end());
                    at(kinds.midpoint, DwgSnapKind::Midpoint, curve.point(0.5));
                }
                if kinds.quadrant && matches!(curve, Curve::Conic { .. }) {
                    for quarter in 0..4 {
                        if let Some(t) = curve.parameter_of(f64::from(quarter) * std::f64::consts::FRAC_PI_2) {
                            at(true, DwgSnapKind::Quadrant, curve.point(t));
                        }
                    }
                }
                if let Some(from) = from {
                    if kinds.perpendicular {
                        curve.feet(from, false).into_iter().for_each(|t| at(true, DwgSnapKind::Perpendicular, curve.point(t)));
                    }
                    if kinds.tangent {
                        curve.feet(from, true).into_iter().for_each(|t| at(true, DwgSnapKind::Tangent, curve.point(t)));
                    }
                }
            }
        }
        if kinds.intersection {
            for (i, (handle, curve)) in near.iter().enumerate() {
                for (_, other) in &near[i + 1..] {
                    for at in intersections(curve, other, point, tolerance) {
                        let joint = |curve: &Curve| distance(curve.start(), at) <= 1e-9 * (1.0 + length(at)) || distance(curve.end(), at) <= 1e-9 * (1.0 + length(at));
                        if !(joint(curve) && joint(other)) {
                            offer(DwgSnapKind::Intersection, at, *handle, distance(at, point));
                        }
                    }
                }
            }
        }
        best.map(|best| best.2).or_else(|| rim.map(|rim| rim.1)).or_else(|| {
            let spacing = kinds.grid.filter(|spacing| *spacing > 0.0)?;
            Some(DwgSnap { point: point.map(|value| (value / spacing).round() * spacing), kind: DwgSnapKind::Grid, handle: None })
        })
    }

    pub fn grips(&self, handle: u64) -> Vec<DwgGrip> {
        self.slots.get(&handle).map_or_else(Vec::new, |&slot| self.entries[slot as usize].grips.clone())
    }

    /// 📏️ Total curve length of an entity; `None` for what has no curves.
    pub fn length(&self, handle: u64) -> Option<f64> {
        let curves: Vec<&Curve> = self.items_of(handle).iter().flat_map(|item| &item.curves).collect();
        (!curves.is_empty()).then(|| curves.iter().map(|curve| curve.length()).sum())
    }

    /// 📐️ Enclosed area of a closed entity.
    pub fn area(&self, handle: u64) -> Option<f64> {
        let entry = &self.entries[*self.slots.get(&handle)? as usize];
        if entry.area.is_some() {
            return entry.area;
        }
        if !entry.closed {
            return None;
        }
        let curves = || self.items_of(handle).iter().flat_map(|item| &item.curves);
        let about = curves().next()?.start();
        Some(curves().map(|curve| curve.area(about)).sum::<f64>().abs())
    }
}

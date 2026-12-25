//! ✂️ Clipping of display items to a viewport rectangle; surviving curve pieces stay analytic.

use crate::scene::curves::Curve;
use crate::scene::math::*;
use crate::scene::{segments_of, DwgSceneItem};

/// ✂️ The parameter ranges of `curve` inside `rect`.
pub fn ranges(curve: &Curve, rect: Rect) -> Vec<(f64, f64)> {
    let samples = if matches!(curve, Curve::Segment(..)) { 1 } else { 128 };
    let mut breaks: Vec<f64> = (0..=samples).map(|i| i as f64 / samples as f64).collect();
    if let Curve::Segment(a, b) = *curve {
        let d = sub(b, a);
        for (axis, bound) in [(0, rect[0]), (0, rect[2]), (1, rect[1]), (1, rect[3])] {
            let t = (bound - a[axis]) / d[axis];
            if t > 0.0 && t < 1.0 {
                breaks.push(t);
            }
        }
    } else {
        let found: Vec<f64> = breaks
            .windows(2)
            .filter(|pair| inside(rect, curve.point(pair[0])) != inside(rect, curve.point(pair[1])))
            .map(|pair| {
                let (mut low, mut high) = (pair[0], pair[1]);
                let state = inside(rect, curve.point(low));
                for _ in 0..40 {
                    let middle = 0.5 * (low + high);
                    if inside(rect, curve.point(middle)) == state {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                0.5 * (low + high)
            })
            .collect();
        breaks.extend(found);
    }
    breaks.sort_by(f64::total_cmp);
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for pair in breaks.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if to > from && inside(grow(rect, 1e-9), curve.point(0.5 * (from + to))) {
            match kept.last_mut() {
                Some(last) if (last.1 - from).abs() < 1e-12 => last.1 = to,
                _ => kept.push((from, to)),
            }
        }
    }
    kept
}

/// ✂️ Sutherland–Hodgman clipping of a closed ring.
pub fn ring(points: &[P], rect: Rect) -> Vec<P> {
    let mut ring = points.to_vec();
    for (axis, bound, sign) in [(0, rect[0], 1.0), (1, rect[1], 1.0), (0, rect[2], -1.0), (1, rect[3], -1.0)] {
        let source = std::mem::take(&mut ring);
        for i in 0..source.len() {
            let (a, b) = (source[i], source[(i + 1) % source.len()]);
            let (da, db) = ((a[axis] - bound) * sign, (b[axis] - bound) * sign);
            if da >= 0.0 {
                ring.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                ring.push(lerp(a, b, da / (da - db)));
            }
        }
    }
    ring
}

/// ✂️ The part of `item` inside `rect`, or nothing.
pub fn item(mut item: DwgSceneItem, rect: Rect) -> Option<DwgSceneItem> {
    item.marks.retain(|mark| inside(rect, mark.1));
    if !contains(rect, item.bounds) {
        if !overlaps(rect, item.bounds) {
            return None;
        }
        let mut curves = Vec::new();
        for curve in &item.curves {
            if contains(rect, curve.bounds()) {
                curves.push(*curve);
            } else {
                curves.extend(ranges(curve, rect).into_iter().map(|(from, to)| curve.slice(from, to)));
            }
        }
        item.curves = curves;
        if item.loops.is_empty() {
            item.segments = segments_of(&item.curves, false);
        } else {
            item.loops = item.loops.iter().map(|points| ring(points, rect)).filter(|points| points.len() > 2).collect();
            item.segments = item.loops.iter().flat_map(|points| segments_of(&(0..points.len()).map(|i| Curve::Segment(points[i], points[(i + 1) % points.len()])).collect::<Vec<_>>(), true)).collect();
        }
        item.texts.retain(|text| {
            let mut bounds = EMPTY;
            text.corners.iter().for_each(|corner| include(&mut bounds, *corner));
            overlaps(rect, bounds)
        });
        item.clip = Some(rect);
    }
    item.measure();
    (!is_empty(item.bounds) && (!item.curves.is_empty() || !item.loops.is_empty() || !item.texts.is_empty())).then_some(item)
}

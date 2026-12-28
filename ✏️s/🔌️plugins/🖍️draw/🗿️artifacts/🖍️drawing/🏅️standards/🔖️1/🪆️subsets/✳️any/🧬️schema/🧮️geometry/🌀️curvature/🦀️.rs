//! 🌀️ The curvature tool: a smooth cubic path through every clicked point by Hobby's method (METAFONT, tension 1, curl 1);
//! corner points split it into independent runs. Twin of `🟦️.ts`.
//!
//! See <https://doi.org/10.1007/BF02187690> (Hobby, "Smooth, easy to compute interpolating splines").

use semio_s_artifact_draw_drawing_model::PathSegment;
use std::f64::consts::PI;

#[path = "✏️draft/🦀️.rs"]
mod draft;
pub use draft::*;

/// 🔢️ Most points of one draft; further ones are ignored, so one pointer event stays bounded.
pub const CURVATURE_CAPACITY: usize = 256;
const COINCIDENT: f64 = 1e-9;
const STRAIGHT: f64 = 1e-9;
const MAXIMUM_VELOCITY: f64 = 4.0;

/// 📍️ One clicked point; a corner lets the curve break there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurvaturePoint {
    pub point: [f64; 2],
    pub corner: bool,
}

/// 👻️ The path of a draft and the index of the segment that ends at the pointer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvatureDraft {
    pub segments: Vec<PathSegment>,
    pub pointer: Option<usize>,
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn difference(to: [f64; 2], from: [f64; 2]) -> [f64; 2] {
    [to[0] - from[0], to[1] - from[1]]
}

fn turned([x, y]: [f64; 2], angle: f64) -> [f64; 2] {
    let (sin, cos) = angle.sin_cos();
    [x * cos - y * sin, x * sin + y * cos]
}

fn turn(before: [f64; 2], here: [f64; 2], after: [f64; 2]) -> f64 {
    let (a, b) = (difference(here, before), difference(after, here));
    let (cross, dot) = (a[0] * b[1] - a[1] * b[0], a[0] * b[0] + a[1] * b[1]);
    if cross == 0.0 && dot < 0.0 { PI } else { cross.atan2(dot) }
}

fn cleaned(points: &[CurvaturePoint], closed: bool) -> Vec<CurvaturePoint> {
    let mut kept: Vec<CurvaturePoint> = Vec::new();
    for next in points.iter().take(CURVATURE_CAPACITY).filter(|next| next.point.iter().all(|value| value.is_finite())) {
        match kept.last_mut() {
            Some(last) if distance(last.point, next.point) <= COINCIDENT => last.corner |= next.corner,
            _ => kept.push(*next),
        }
    }
    while closed && kept.len() > 1 && distance(kept[0].point, kept[kept.len() - 1].point) <= COINCIDENT {
        let corner = kept.pop().is_some_and(|last| last.corner);
        kept[0].corner |= corner;
    }
    kept
}

/// 🧮️ Rows `[below, diagonal, above, right]` solved by elimination; the systems here are diagonally dominant.
fn tridiagonal(rows: &[[f64; 4]]) -> Vec<f64> {
    let mut upper = vec![0.0; rows.len()];
    let mut solution = vec![0.0; rows.len()];
    let (mut carried_upper, mut carried) = (0.0, 0.0);
    for (at, [below, diagonal, above, right]) in rows.iter().copied().enumerate() {
        let below = if at == 0 { 0.0 } else { below };
        let pivot = diagonal - below * carried_upper;
        carried_upper = above / pivot;
        carried = (right - below * carried) / pivot;
        upper[at] = carried_upper;
        solution[at] = carried;
    }
    for at in (0..rows.len().saturating_sub(1)).rev() {
        solution[at] -= upper[at] * solution[at + 1];
    }
    solution
}

/// 📐️ Departure and arrival angle of every chord of an open run, both relative to the chord.
fn open_angles(run: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let chords = run.len() - 1;
    if chords == 1 {
        return vec![[0.0, 0.0]];
    }
    let length: Vec<f64> = run.windows(2).map(|pair| distance(pair[0], pair[1])).collect();
    let psi: Vec<f64> = (0..=chords).map(|at| if at == 0 || at == chords { 0.0 } else { turn(run[at - 1], run[at], run[at + 1]) }).collect();
    let mut rows = vec![[0.0, 1.0, 1.0, -psi[1]]];
    for at in 1..chords {
        let (below, above) = (1.0 / length[at - 1], 1.0 / length[at]);
        let right = -2.0 * psi[at] * below - psi[at + 1] * above;
        rows.push(if at == chords - 1 { [below, 2.0 * below + above, 0.0, right] } else { [below, 2.0 * (below + above), above, right] });
    }
    let theta = tridiagonal(&rows);
    (0..chords).map(|at| [theta[at], if at == chords - 1 { theta[at] } else { -psi[at + 1] - theta[at + 1] }]).collect()
}

/// 🔁️ As [`open_angles`] for a loop without corners; the cyclic system is solved by the Sherman–Morrison formula.
fn closed_angles(run: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let count = run.len();
    if count == 2 {
        return vec![[-PI / 2.0, -PI / 2.0]; 2];
    }
    let length: Vec<f64> = (0..count).map(|at| distance(run[at], run[(at + 1) % count])).collect();
    let psi: Vec<f64> = (0..count).map(|at| turn(run[(at + count - 1) % count], run[at], run[(at + 1) % count])).collect();
    let mut rows: Vec<[f64; 4]> = (0..count)
        .map(|at| {
            let (below, above) = (1.0 / length[(at + count - 1) % count], 1.0 / length[at]);
            [below, 2.0 * (below + above), above, -2.0 * psi[at] * below - psi[(at + 1) % count] * above]
        })
        .collect();
    let (top, bottom) = (rows[0][0], rows[count - 1][2]);
    let gamma = -rows[0][1];
    rows[0][1] -= gamma;
    rows[count - 1][1] -= bottom * top / gamma;
    rows[count - 1][2] = 0.0;
    let plain = tridiagonal(&rows);
    for (at, row) in rows.iter_mut().enumerate() {
        row[3] = if at == 0 { gamma } else if at == count - 1 { bottom } else { 0.0 };
    }
    let correction = tridiagonal(&rows);
    let factor = (plain[0] + top * plain[count - 1] / gamma) / (1.0 + correction[0] + top * correction[count - 1] / gamma);
    let theta: Vec<f64> = plain.iter().zip(&correction).map(|(plain, correction)| plain - factor * correction).collect();
    (0..count).map(|at| [theta[at], -psi[(at + 1) % count] - theta[(at + 1) % count]]).collect()
}

/// 🚀️ Hobby's velocity: the handle length of one end as a fraction of the chord.
fn velocity(theta: f64, phi: f64) -> f64 {
    let (st, ct) = theta.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let root = 5.0_f64.sqrt();
    let numerator = 2.0 + 2.0_f64.sqrt() * (st - sp / 16.0) * (sp - st / 16.0) * (ct - cp);
    let denominator = 3.0 * (1.0 + 0.5 * (root - 1.0) * ct + 0.5 * (3.0 - root) * cp);
    if denominator <= 1e-9 { MAXIMUM_VELOCITY } else { (numerator / denominator).clamp(0.0, MAXIMUM_VELOCITY) }
}

fn segment(from: [f64; 2], to: [f64; 2], [theta, phi]: [f64; 2]) -> PathSegment {
    if theta.abs() <= STRAIGHT && phi.abs() <= STRAIGHT {
        return PathSegment::Line { to };
    }
    let chord = difference(to, from);
    let (out, back) = (turned(chord, theta), turned(chord, -phi));
    let (first, second) = (velocity(theta, phi), velocity(phi, theta));
    PathSegment::Cubic { ctrl1: [from[0] + out[0] * first, from[1] + out[1] * first], ctrl2: [to[0] - back[0] * second, to[1] - back[1] * second], to }
}

fn path(points: &[CurvaturePoint], closed: bool) -> Vec<PathSegment> {
    let count = points.len();
    let Some(first) = points.first() else { return Vec::new() };
    let mut segments = vec![PathSegment::Move { to: first.point }];
    if count < 2 {
        return segments;
    }
    let chords = if closed { count } else { count - 1 };
    let mut angles = vec![[0.0; 2]; chords];
    let breaks: Vec<usize> = (0..count).filter(|&at| points[at].corner || !closed && (at == 0 || at == count - 1)).collect();
    if breaks.is_empty() {
        angles = closed_angles(&points.iter().map(|point| point.point).collect::<Vec<_>>());
    } else {
        let runs = if closed { breaks.len() } else { breaks.len() - 1 };
        for at in 0..runs {
            let (start, end) = (breaks[at], breaks[(at + 1) % breaks.len()]);
            let span = (end + count - start - 1) % count + 1;
            let run: Vec<[f64; 2]> = (0..=span).map(|step| points[(start + step) % count].point).collect();
            for (step, pair) in open_angles(&run).into_iter().enumerate() {
                angles[(start + step) % count] = pair;
            }
        }
    }
    segments.extend((0..chords).map(|at| segment(points[at].point, points[(at + 1) % count].point, angles[at])));
    if closed {
        segments.push(PathSegment::Close);
    }
    segments
}

/// 🌀️ The path through `points`: empty without a point, a `move` alone for one, lines where a run is straight.
pub fn curvature_path(points: &[CurvaturePoint], closed: bool) -> Vec<PathSegment> {
    path(&cleaned(points, closed), closed)
}

/// 👻️ The path as it would be with a smooth point at `pointer`; no pointer segment when it adds nothing.
pub fn curvature_preview(points: &[CurvaturePoint], pointer: Option<[f64; 2]>, closed: bool) -> CurvatureDraft {
    let before = cleaned(points, closed).len();
    let mut all = points.to_vec();
    all.extend(pointer.map(|point| CurvaturePoint { point, corner: false }));
    let kept = cleaned(&all, closed);
    let pointer = (before > 0 && kept.len() > before).then(|| kept.len() - 1);
    CurvatureDraft { segments: path(&kept, closed), pointer }
}

/// 🎯️ The nearest draft point within `tolerance`, the later one on a tie.
pub fn curvature_hit(points: &[CurvaturePoint], at: [f64; 2], tolerance: f64) -> Option<usize> {
    let mut best = None;
    let mut nearest = tolerance;
    for (index, next) in points.iter().take(CURVATURE_CAPACITY).enumerate() {
        let away = distance(next.point, at);
        if away <= nearest {
            nearest = away;
            best = Some(index);
        }
    }
    best
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

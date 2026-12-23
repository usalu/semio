//! 🧭️ The analytic carrier a spline piece lies on, so that the piece can run on along it: ellipses and helices.

use super::{Piece, JOIN_TOLERANCE};
use semio_framework_3d_brep_curve::helix::helix_nurbs;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use std::f64::consts::{PI, TAU};

const PIVOT: f64 = 1e-10;
const HELIX_FIT: f64 = 1e-5;

/// 🌀️ The angles of points in a frame, followed continuously from the first one.
fn unwrapped(angles: impl Iterator<Item = f64>) -> Vec<f64> {
    angles.fold(Vec::new(), |mut all, angle| {
        let next = all.last().map_or(angle, |last| last + (angle - last + PI).rem_euclid(TAU) - PI);
        all.push(next);
        all
    })
}

/// 🧮️ The conic `a x² + b xy + c y² + d x + e y + f = 0` through five points, `None` when they do not determine one.
fn conic(points: [(f64, f64); 5]) -> Option<[f64; 6]> {
    let mut rows = points.map(|(x, y)| [x * x, x * y, y * y, x, y, 1.0]);
    let mut order = [0, 1, 2, 3, 4, 5];
    for k in 0..5 {
        let (row, column) = (k..5).flat_map(|row| (k..6).map(move |column| (row, column))).max_by(|a, b| rows[a.0][order[a.1]].abs().total_cmp(&rows[b.0][order[b.1]].abs()))?;
        if rows[row][order[column]].abs() < PIVOT {
            return None;
        }
        rows.swap(k, row);
        order.swap(k, column);
        let pivot = rows[k];
        for (index, other) in rows.iter_mut().enumerate() {
            if index != k {
                let factor = other[order[k]] / pivot[order[k]];
                other.iter_mut().zip(pivot).for_each(|(value, from)| *value -= factor * from);
            }
        }
    }
    let mut solution = [0.0; 6];
    solution[order[5]] = 1.0;
    for k in 0..5 {
        solution[order[k]] = -rows[k][order[5]] / rows[k][order[k]];
    }
    Some(solution)
}

/// 🥚️ The piece on its ellipse, when it is an elliptic arc.
pub fn elliptic(piece: &Piece) -> Option<Piece> {
    let points: Vec<Pnt3> = piece.samples(32).map(|parameter| piece.curve.eval(parameter)).collect();
    let origin = points[0] + points.iter().fold(Vec3::ZERO, |sum, point| sum + (*point - points[0])) * (1.0 / points.len() as f64);
    let u = (points[10] - points[0]).normalized()?;
    let normal = u.cross(points[21] - points[0]).normalized()?;
    let v = normal.cross(u);
    let extent = points.iter().fold(0.0_f64, |most, point| most.max(point.distance(origin)));
    if extent <= JOIN_TOLERANCE || points.iter().any(|point| (*point - origin).dot(normal).abs() > JOIN_TOLERANCE) {
        return None;
    }
    let [a, b, c, d, e, f] = conic([1, 7, 14, 21, 27].map(|index| ((points[index] - origin).dot(u) / extent, (points[index] - origin).dot(v) / extent)))?;
    let determinant = 4.0 * a * c - b * b;
    if determinant <= PIVOT {
        return None;
    }
    let (x, y) = ((b * e - 2.0 * c * d) / determinant, (b * d - 2.0 * a * e) / determinant);
    let level = f + (d * x + e * y) / 2.0;
    let (sin, cos) = (0.5 * b.atan2(a - c)).sin_cos();
    let first = a * cos * cos + b * cos * sin + c * sin * sin;
    let squares = [-level / first, -level / (a + c - first)];
    if squares.iter().any(|square| !(square.is_finite() && *square > 0.0)) {
        return None;
    }
    let [one, two] = squares.map(|square| square.sqrt() * extent);
    let (major, major_radius, minor_radius) = if one >= two { (u * cos + v * sin, one, two) } else { (v * cos - u * sin, two, one) };
    let center = origin + (u * x + v * y) * extent;
    let angles = |frame: &Frame3| unwrapped(points.iter().map(|point| ((*point - center).dot(frame.y) / minor_radius).atan2((*point - center).dot(frame.x) / major_radius)));
    let mut frame = Frame3::from_x_z(center, major, normal)?;
    let mut turned = angles(&frame);
    if turned[turned.len() - 1] < turned[0] {
        frame = Frame3::from_x_z(center, major, -normal)?;
        turned = angles(&frame);
    }
    let curve = Curve3::Ellipse { frame, major_radius, minor_radius };
    let fits = points.iter().zip(&turned).all(|(point, angle)| curve.eval(*angle).distance(*point) <= JOIN_TOLERANCE);
    fits.then(|| Piece { from: turned[0], to: turned[turned.len() - 1], curve })
}

/// 🧬️ The helix a spline piece follows, run on by `amount` of length, when it follows one. It starts exactly where the
/// piece did, so that a wire stays joined there although the fit is approximate.
pub fn helical(piece: &Piece, amount: f64) -> Option<Piece> {
    let Curve3::Nurbs { knots, .. } = &piece.curve else { return None };
    let (low, high) = piece.range();
    let sign = if piece.from <= piece.to { 1.0 } else { -1.0 };
    let mut stations: Vec<f64> = knots.knots.iter().copied().filter(|knot| *knot > low && *knot < high).collect();
    stations.dedup();
    if stations.len() < 2 {
        stations = [0.0, 0.3, 0.7, 1.0].map(|share| low + (high - low) * share).to_vec();
    }
    let jets: Vec<(Pnt3, Vec3, Vec3, f64)> = stations
        .iter()
        .map(|&at| {
            let derivatives = piece.curve.derivatives(at, 2);
            let tangent = (derivatives[1] * sign).normalized()?;
            let bend = (derivatives[2] - tangent * derivatives[2].dot(tangent)) * (1.0 / derivatives[1].dot(derivatives[1]));
            Some((piece.curve.eval(at), tangent, bend.normalized()?, bend.norm()))
        })
        .collect::<Option<_>>()?;
    let across = jets.iter().flat_map(|first| jets.iter().map(move |second| first.2.cross(second.2))).max_by(|a, b| a.norm().total_cmp(&b.norm()))?;
    let mut axis = across.normalized()?;
    let (point, tangent, inward, bend) = jets[0];
    if axis.cross(-inward).dot(tangent) < 0.0 {
        axis = -axis;
    }
    let climb = tangent.dot(axis);
    let radius = (1.0 - climb * climb) / bend;
    let rise = radius * climb / (1.0 - climb * climb).sqrt();
    let center = point + inward * radius;
    let start = piece.start();
    let foot = center + axis * (start - center).dot(axis);
    let frame = Frame3::from_x_z(foot, start - foot, axis)?;
    let samples: Vec<Pnt3> = piece.samples(64.max(stations.len() * 8)).map(|parameter| piece.curve.eval(parameter)).collect();
    let angles = unwrapped(samples.iter().map(|sample| (*sample - foot).dot(frame.y).atan2((*sample - foot).dot(frame.x))));
    let tolerance = HELIX_FIT * radius.max(1.0);
    let fits = samples.iter().zip(&angles).all(|(sample, angle)| {
        let spoke = *sample - foot;
        let height = spoke.dot(axis);
        ((spoke - axis * height).norm() - radius).abs() <= tolerance && (height - rise * angle).abs() <= tolerance
    });
    let total = angles[angles.len() - 1] + amount / radius.hypot(rise);
    if !(fits && total > 0.0) {
        return None;
    }
    let mut spline = helix_nurbs(&frame, radius, rise * TAU, total / TAU)?;
    *spline.controls.first_mut()? = start;
    Some(Piece { curve: Curve3::Nurbs { knots: spline.knots, controls: spline.controls, weights: spline.weights }, from: 0.0, to: total })
}

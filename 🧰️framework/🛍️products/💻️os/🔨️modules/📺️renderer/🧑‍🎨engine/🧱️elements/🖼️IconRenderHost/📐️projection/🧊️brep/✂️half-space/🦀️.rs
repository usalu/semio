//! ✂️ Intersects a rational Bézier hull with the kept half-space before sampling chords.

use super::hull::{split, HomogeneousPoint};

pub(super) enum Trim { Keep(Vec<HomogeneousPoint>), Split(Vec<HomogeneousPoint>), Drop, Fault }

pub(super) fn trim(control: Vec<HomogeneousPoint>, distance: &dyn Fn(HomogeneousPoint) -> f64, tolerance: f64) -> Trim {
    if !(tolerance.is_finite() && tolerance >= 0.0) || control.iter().any(|point| !(point[3] > 0.0)) { return Trim::Fault; }
    let values: Vec<_> = control.iter().copied().map(distance).collect();
    if values.iter().any(|value| !value.is_finite()) { return Trim::Fault; }
    if values.iter().zip(&control).all(|(value, point)| *value <= tolerance * point[3]) { return Trim::Keep(control); }
    let mut first = 0i8;
    let mut previous = 0i8;
    let mut changes = 0;
    for value in &values {
        let sign = if *value > 0.0 { 1 } else if *value < 0.0 { -1 } else { 0 };
        if sign == 0 { continue; }
        if first == 0 { first = sign; }
        if previous != 0 && previous != sign { changes += 1; }
        previous = sign;
    }
    if changes == 0 { return Trim::Drop; }
    if changes > 1 { return Trim::Split(control); }
    let t = if values.len() == 2 {
        let scale = values[0].abs().max(values[1].abs());
        let a = values[0] / scale;
        let b = values[1] / scale;
        a / (a - b)
    } else {
        let mut lower = 0.0;
        let mut upper = 1.0;
        let mut work = values.clone();
        for _ in 0..48 {
            let at = (lower + upper) / 2.0;
            work.copy_from_slice(&values);
            for length in (1..work.len()).rev() {
                for index in 0..length { work[index] = work[index] * (1.0 - at) + work[index + 1] * at; }
            }
            let sign = if work[0] > 0.0 { 1 } else if work[0] < 0.0 { -1 } else { 0 };
            if sign == 0 { lower = at; upper = at; break; }
            if sign == first { lower = at; } else { upper = at; }
        }
        (lower + upper) / 2.0
    };
    match split(&control, t) {
        Some((before, after)) => Trim::Keep(if first < 0 { before } else { after }),
        None => Trim::Fault,
    }
}

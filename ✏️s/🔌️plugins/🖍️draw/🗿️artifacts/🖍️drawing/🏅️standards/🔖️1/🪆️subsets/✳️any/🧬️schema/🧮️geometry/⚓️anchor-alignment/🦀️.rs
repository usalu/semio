//! ⚓️ Averaging, aligning and distributing selected anchors: how far each one moves, its handles with it; twin of `🟦️.ts`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axes {
    X,
    Y,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Average,
    Lowest,
    Highest,
    Spread,
}

/// ↔️ Each value's place when all of them are spaced evenly between the lowest and the highest, in their present order.
fn spread(values: &[f64]) -> Vec<f64> {
    let mut order = (0..values.len()).collect::<Vec<_>>();
    order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
    let step = (values[order[values.len() - 1]] - values[order[0]]) / (values.len() - 1) as f64;
    let mut places = values.to_vec();
    for (rank, index) in order.iter().enumerate() {
        places[*index] = values[order[0]] + rank as f64 * step;
    }
    places
}

/// ⚓️ The move of every anchor so that the chosen coordinates agree at the target, or are spaced evenly; nothing moves with fewer than two anchors, and spreading needs three.
pub fn anchor_moves(anchors: &[[f64; 2]], axes: Axes, target: Target) -> Vec<[f64; 2]> {
    let goal = |axis: usize| {
        let values = anchors.iter().map(|anchor| anchor[axis]);
        match target {
            Target::Lowest => values.fold(f64::INFINITY, f64::min),
            Target::Highest => values.fold(f64::NEG_INFINITY, f64::max),
            Target::Average => values.sum::<f64>() / anchors.len() as f64,
            Target::Spread => f64::NAN,
        }
    };
    if target == Target::Spread {
        if anchors.len() < 3 { return vec![[0.0, 0.0]; anchors.len()]; }
        let along = |axis: usize| spread(&anchors.iter().map(|anchor| anchor[axis]).collect::<Vec<_>>());
        let x = (axes != Axes::Y).then(|| along(0));
        let y = (axes != Axes::X).then(|| along(1));
        return anchors.iter().enumerate().map(|(index, anchor)| [x.as_ref().map_or(0.0, |x| x[index] - anchor[0]), y.as_ref().map_or(0.0, |y| y[index] - anchor[1])]).collect();
    }
    let enough = anchors.len() >= 2;
    let x = (enough && axes != Axes::Y).then(|| goal(0));
    let y = (enough && axes != Axes::X).then(|| goal(1));
    anchors.iter().map(|anchor| [x.map_or(0.0, |x| x - anchor[0]), y.map_or(0.0, |y| y - anchor[1])]).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

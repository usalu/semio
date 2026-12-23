//! ⚓️ Averaging and aligning selected anchors: how far each one moves, its handles with it; twin of `🟦️.ts`.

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
}

/// ⚓️ The move of every anchor so that the chosen coordinates agree at the target; nothing moves with fewer than two anchors.
pub fn anchor_moves(anchors: &[[f64; 2]], axes: Axes, target: Target) -> Vec<[f64; 2]> {
    let goal = |axis: usize| {
        let values = anchors.iter().map(|anchor| anchor[axis]);
        match target {
            Target::Lowest => values.fold(f64::INFINITY, f64::min),
            Target::Highest => values.fold(f64::NEG_INFINITY, f64::max),
            Target::Average => values.sum::<f64>() / anchors.len() as f64,
        }
    };
    let enough = anchors.len() >= 2;
    let x = (enough && axes != Axes::Y).then(|| goal(0));
    let y = (enough && axes != Axes::X).then(|| goal(1));
    anchors.iter().map(|anchor| [x.map_or(0.0, |x| x - anchor[0]), y.map_or(0.0, |y| y - anchor[1])]).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

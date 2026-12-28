//! 🤲️ A similarity as a scale and a turn about the origin followed by a move, the order of the relative layer leaves;
//! twin of `🟦️.ts`.

/// 🧩️ `matrix` equals the move by `offset` after the turn by `angle` after the scale by `scale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimilarityParts {
    pub scale: f64,
    pub angle: f64,
    pub offset: [f64; 2],
}

/// 🔍️ The parts of `[a, b, c, d, e, f]`; `None` when it is not finite, mirrors, shears or collapses.
pub fn similarity_parts(matrix: [f64; 6]) -> Option<SimilarityParts> {
    let [a, b, c, d, e, f] = matrix;
    let scale = a.hypot(b);
    let slack = 1e-9 * scale;
    let similar = matrix.iter().all(|value| value.is_finite()) && scale > 0.0 && scale.is_finite() && (a - d).abs() <= slack && (b + c).abs() <= slack;
    similar.then(|| SimilarityParts { scale, angle: b.atan2(a), offset: [e, f] })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

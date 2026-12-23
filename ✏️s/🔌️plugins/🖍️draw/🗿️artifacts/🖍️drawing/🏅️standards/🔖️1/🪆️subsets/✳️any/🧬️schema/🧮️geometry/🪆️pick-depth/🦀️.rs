//! 🪆️ Which layer a canvas pick means in a nested document. A chain lists a hit leaf's ancestors from the top level down
//! to the leaf itself; the context is the group the current selection lives in.

/// 🎯️ The layer a click on `chain` selects: the leaf itself when `deep`, else the child of `context` when the hit lies
/// inside it, else the top-level layer.
pub fn picked<'a>(chain: &[&'a str], context: Option<&str>, deep: bool) -> Option<&'a str> {
    if deep { return chain.last().copied(); }
    let inside = context.and_then(|context| chain.iter().position(|id| *id == context)).and_then(|at| chain.get(at + 1));
    inside.or_else(|| chain.first()).copied()
}

/// 🫥️ The candidate under `current` in `candidates` (topmost first, repeats ignored), wrapping to the top.
pub fn below<'a>(candidates: &[&'a str], current: Option<&str>) -> Option<&'a str> {
    let mut unique: Vec<&'a str> = Vec::with_capacity(candidates.len());
    for candidate in candidates { if !unique.contains(candidate) { unique.push(candidate); } }
    let next = current.and_then(|current| unique.iter().position(|id| *id == current)).map_or(0, |at| (at + 1) % unique.len());
    unique.get(next).copied()
}

/// 🔁️ The sibling after `current` (before it when `backwards`), wrapping; the first or last without a current one.
pub fn step<'a>(siblings: &[&'a str], current: Option<&str>, backwards: bool) -> Option<&'a str> {
    let length = siblings.len();
    if length == 0 { return None; }
    let next = match current.and_then(|current| siblings.iter().position(|id| *id == current)) {
        Some(at) => (at + if backwards { length - 1 } else { 1 }) % length,
        None => if backwards { length - 1 } else { 0 },
    };
    siblings.get(next).copied()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

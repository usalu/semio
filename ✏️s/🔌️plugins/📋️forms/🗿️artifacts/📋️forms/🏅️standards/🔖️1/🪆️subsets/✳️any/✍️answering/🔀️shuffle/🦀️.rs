//! 🔀️ The order one respondent session sees choices and questions in. The TypeScript twin `🟦️.ts` runs the same vectors.

use crate::playbook::playbook_expr_references;
use crate::schema::response::report::piping::placeholders;
use crate::FormQuestion;

/// 🧂️ MurmurHash3 (x86, 32 bit) of `bytes`.
pub fn hash(bytes: &[u8], seed: u32) -> u32 {
    let mix = |block: u32| block.wrapping_mul(0xcc9e_2d51).rotate_left(15).wrapping_mul(0x1b87_3593);
    let mut state = seed;
    let chunks = bytes.chunks_exact(4);
    let tail = chunks.remainder();
    for chunk in chunks {
        state ^= mix(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        state = state.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    if !tail.is_empty() { state ^= mix(tail.iter().rev().fold(0, |block, byte| (block << 8) | u32::from(*byte))); }
    state ^= bytes.len() as u32;
    state = (state ^ (state >> 16)).wrapping_mul(0x85eb_ca6b);
    state = (state ^ (state >> 13)).wrapping_mul(0xc2b2_ae35);
    state ^ (state >> 16)
}

/// 🃏️ The indices `0..count` in the order `seed` gives the items of `key`.
pub fn order(seed: u32, key: &str, count: usize) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..count).collect();
    indices.sort_by_cached_key(|index| (hash(format!("{key}:{index}").as_bytes(), seed), *index));
    indices
}

/// 🧷️ The ids `question` reads: those of its condition, its formula and its piped texts.
fn reads(question: &FormQuestion) -> Vec<&str> {
    let mut ids: Vec<&str> = [Some(question.label.as_str()), question.description.as_deref()].into_iter().flatten().flat_map(placeholders).collect();
    for expression in [&question.condition, &question.expression].into_iter().flatten() { playbook_expr_references(expression, &mut ids); }
    ids
}

/// 🎲️ The `shown` questions of the page `key` in the order `seed` gives them. Notes, pictures, calculated values, questions that
/// read an answer and the answers read by any of `blocks` keep their place, so nothing is asked before what it depends on.
pub fn questions<'a>(seed: u32, key: &str, blocks: &[FormQuestion], mut shown: Vec<&'a FormQuestion>) -> Vec<&'a FormQuestion> {
    let read: std::collections::HashSet<&str> = blocks.iter().flat_map(reads).collect();
    let movable = |question: &FormQuestion| !matches!(question.kind.as_str(), "note" | "image" | "calculated") && question.condition.is_none() && reads(question).is_empty() && !read.contains(question.id.as_str());
    let slots: Vec<usize> = shown.iter().enumerate().filter(|(_, question)| movable(question)).map(|(index, _)| index).collect();
    let taken: Vec<&'a FormQuestion> = slots.iter().map(|&slot| shown[slot]).collect();
    for (&slot, index) in slots.iter().zip(order(seed, key, taken.len())) { shown[slot] = taken[index]; }
    shown
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

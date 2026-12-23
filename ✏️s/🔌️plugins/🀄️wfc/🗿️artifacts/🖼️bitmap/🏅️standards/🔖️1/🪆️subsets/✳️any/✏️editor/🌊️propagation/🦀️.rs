//! 🌊️ What the windows and the inspector show before anything is solved or between runs: the shown assignment and its propagated candidates, computed once per document state.

use crate::editor::bitmap::transient::BitmapTransient;
use crate::inferences::{bitmap_pattern_sources, bitmap_propagation, BitmapPropagation};
use crate::schema::snapshot::BitmapPixel;
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_base64, encode_base64};
use crate::BitmapSnapshot;
use std::rc::Rc;

/// 🖼️ The assignment a current solve preview shows, row-major; `None` without a current preview.
pub fn shown_assignment(snapshot: &BitmapSnapshot, transient: &BitmapTransient, revision: Option<[u8; 32]>) -> Option<Vec<Option<u32>>> {
    let fresh = revision.is_some_and(|revision| transient.source_revision == encode_base64(&revision)) && transient.output_width == snapshot.output.width && transient.output_height == snapshot.output.height;
    let pixels = transient.output_pixels.as_deref().filter(|_| fresh).and_then(decode_base64)?;
    let decided = transient.output_decided.as_deref().and_then(decode_base64);
    let cells = (snapshot.output.width as usize) * (snapshot.output.height as usize);
    (pixels.len() == cells).then(|| pixels.iter().enumerate().map(|(index, color)| decided.as_ref().is_none_or(|mask| mask.get(index) == Some(&1)).then_some(u32::from(*color))).collect())
}

thread_local! {
    static MEMO: std::cell::RefCell<Option<([u8; 32], Vec<Option<u32>>, Rc<BitmapPropagation>)>> = const { std::cell::RefCell::new(None) };
}

/// 🧠️ The candidates of every pixel given the document and the shown assignment; `None` when the input cannot be learned from.
pub fn candidates(snapshot: &BitmapSnapshot, assigned: Option<&[Option<u32>]>, revision: Option<[u8; 32]>) -> Option<Rc<BitmapPropagation>> {
    let key = assigned.map(<[_]>::to_vec).unwrap_or_default();
    if let Some(found) = revision.and_then(|revision| MEMO.with(|memo| memo.borrow().as_ref().filter(|(known, shown, _)| *known == revision && *shown == key).map(|(.., found)| found.clone()))) {
        return Some(found);
    }
    let found = Rc::new(bitmap_propagation(snapshot, assigned).ok()?);
    if let Some(revision) = revision {
        MEMO.with(|memo| *memo.borrow_mut() = Some((revision, key, found.clone())));
    }
    Some(found)
}

/// 🔗️ The output pixels whose remaining weight mostly comes from the selected sample pixels, or mostly is a selected colour; row-major.
pub fn linked_pixels(snapshot: &BitmapSnapshot, found: &BitmapPropagation, samples: &[(u32, u32)], colors: &[u32]) -> Vec<u32> {
    if samples.is_empty() && colors.is_empty() {
        return Vec::new();
    }
    let sources = if samples.is_empty() { Vec::new() } else { bitmap_pattern_sources(snapshot, &found.model, &found.decoder) };
    let samples: std::collections::BTreeSet<(u32, u32)> = samples.iter().copied().collect();
    let linked: Vec<bool> = (0..found.model.pattern_count())
        .map(|pattern| {
            let id = semio_s_plugin_wfc_engine::ids::PatternId::from_index(pattern);
            colors.contains(&found.decoder.anchor_tile(id).get()) || sources.get(pattern).is_some_and(|rows| !rows.is_disjoint(&samples))
        })
        .collect();
    let weights = found.model.weights();
    found
        .domains
        .iter()
        .enumerate()
        .filter(|(_, domain)| {
            let (mut inside, mut total) = (0.0, 0.0);
            for pattern in domain.iter_ones() {
                total += weights.w(pattern);
                if linked[pattern.index()] {
                    inside += weights.w(pattern);
                }
            }
            total > 0.0 && inside * 2.0 >= total
        })
        .map(|(index, _)| index as u32)
        .collect()
}

/// 📍️ The sample pixels the remaining patterns of the addressed output pixels come from.
pub fn linked_samples(snapshot: &BitmapSnapshot, found: &BitmapPropagation, pixels: &[BitmapPixel]) -> std::collections::BTreeSet<(u32, u32)> {
    if pixels.is_empty() {
        return Default::default();
    }
    let sources = bitmap_pattern_sources(snapshot, &found.model, &found.decoder);
    pixels
        .iter()
        .filter_map(|pixel| found.domains.get((pixel.y * snapshot.output.width + pixel.x) as usize))
        .flat_map(|domain| domain.iter_ones())
        .filter_map(|pattern| sources.get(pattern.index()))
        .flatten()
        .copied()
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//! 👻️ Ephemeral, local-only previews of path operations, one per app instance: never history, hidden by another
//! selection or document revision and dropped by Escape.
use semio_s_artifact_draw_drawing_model::PathSegment;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ The most outline points one preview paints, which bounds the work of every frame.
pub const PREVIEW_POINT_LIMIT: usize = 16_384;

/// 🧾️ What a preview shows: `offset` with its distance and corners, or a Boolean operation name, over `ids`.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewRequest {
    pub operation: String,
    pub ids: Vec<String>,
    pub distance: f64,
    pub join: String,
}

struct Entry {
    ticket: u64,
    revision: [u8; 32],
    request: PreviewRequest,
    outlines: Vec<Vec<PathSegment>>,
}

#[derive(Default)]
struct Store {
    tickets: u64,
    entries: BTreeMap<u32, Entry>,
}

thread_local! {
    static PREVIEWS: RefCell<Store> = RefCell::default();
}

/// 🚦️ Replaces the preview of `instance`; the returned ticket is the only one that may still fill it.
pub fn begin(instance: u32, revision: [u8; 32], request: PreviewRequest) -> u64 {
    PREVIEWS.with_borrow_mut(|store| {
        store.tickets += 1;
        let ticket = store.tickets;
        let outlines = store.entries.remove(&instance).filter(|entry| entry.revision == revision && entry.request.ids == request.ids).map(|entry| entry.outlines).unwrap_or_default();
        store.entries.insert(instance, Entry { ticket, revision, request, outlines });
        ticket
    })
}

/// 🛑️ Whether nothing newer replaced or cancelled the preview of `ticket`.
pub fn is_current(instance: u32, ticket: u64) -> bool {
    PREVIEWS.with_borrow(|store| store.entries.get(&instance).is_some_and(|entry| entry.ticket == ticket))
}

/// 🏁️ Stores the computed contours of `ticket` as closed outlines of at most [`PREVIEW_POINT_LIMIT`] points; a
/// superseded ticket changes nothing.
pub fn finish(instance: u32, ticket: u64, rings: &[Vec<[f64; 2]>]) -> bool {
    PREVIEWS.with_borrow_mut(|store| {
        let Some(entry) = store.entries.get_mut(&instance).filter(|entry| entry.ticket == ticket) else { return false; };
        entry.outlines = outline_segments(rings, PREVIEW_POINT_LIMIT);
        true
    })
}

/// 🏁️ Stores authored outlines, open or closed, as the result of `ticket`, within [`PREVIEW_POINT_LIMIT`] segments.
pub fn finish_paths(instance: u32, ticket: u64, outlines: Vec<Vec<PathSegment>>) -> bool {
    PREVIEWS.with_borrow_mut(|store| {
        let Some(entry) = store.entries.get_mut(&instance).filter(|entry| entry.ticket == ticket) else { return false; };
        let mut budget = PREVIEW_POINT_LIMIT;
        entry.outlines = outlines.into_iter().map(|mut outline| { outline.truncate(budget); budget -= outline.len(); outline }).filter(|outline| !outline.is_empty()).collect();
        true
    })
}

/// 🖊️ Samples closed polylines within one point budget, retaining at least two points per painted ring.
pub fn outline_segments(rings: &[Vec<[f64; 2]>], limit: usize) -> Vec<Vec<PathSegment>> {
    let stride = rings.iter().map(Vec::len).sum::<usize>().div_ceil(limit.max(1)).max(1);
    let mut budget = limit;
    let mut outlines = Vec::new();
    for ring in rings {
        if budget < 2 { break; }
        if ring.len() < 2 { continue; }
        let ring_stride = stride.min(((ring.len() - 1) / 2).max(1));
        let mut segments = vec![PathSegment::Move { to: ring[0] }];
        segments.extend(ring.iter().step_by(ring_stride).skip(1).take(budget - 1).map(|point| PathSegment::Line { to: *point }));
        budget -= segments.len();
        segments.push(PathSegment::Close);
        outlines.push(segments);
    }
    outlines
}

/// 🧭️ The preview that still belongs to this document revision.
pub fn request(instance: u32, revision: [u8; 32]) -> Option<PreviewRequest> {
    PREVIEWS.with_borrow(|store| store.entries.get(&instance).filter(|entry| entry.revision == revision).map(|entry| entry.request.clone()))
}

/// 🎨️ The outlines to paint over the canvas while the previewed layers stay selected.
pub fn outlines(instance: u32, revision: [u8; 32], selection: &[String]) -> Vec<Vec<PathSegment>> {
    PREVIEWS.with_borrow(|store| {
        store.entries.get(&instance).filter(|entry| entry.revision == revision && entry.request.ids.iter().collect::<BTreeSet<_>>() == selection.iter().collect()).map(|entry| entry.outlines.clone()).unwrap_or_default()
    })
}

/// 🚪️ Drops the preview of `instance`; `false` when there was none.
pub fn cancel(instance: u32) -> bool {
    PREVIEWS.with_borrow_mut(|store| store.entries.remove(&instance).is_some())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

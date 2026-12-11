//! 🧷️ Index request-owned path point references for one canvas render.
use semio_s_artifact_draw_drawing_editor_interaction::points::parse_point_id;
use semio_s_artifact_draw_drawing_geometry::editing::PathPointRef;
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::DrawingPathPointTarget;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

type PointKeys<'a> = BTreeSet<(&'a str, usize, u8)>;

pub(super) struct SelectedPoints<'a>(BTreeMap<&'a str, PointKeys<'a>>);

impl<'a> SelectedPoints<'a> {
    pub(super) fn new(ids: &'a [String]) -> Self {
        let mut layers = BTreeMap::<_, PointKeys>::new();
        for reference in ids.iter().filter_map(|id| parse_point_id(id)) {
            layers.entry(reference.layer_id).or_default().insert((reference.geometry, reference.index, reference.point as u8));
        }
        Self(layers)
    }

    pub(super) fn for_layer(&self, id: &str) -> Option<&PointKeys<'_>> {
        self.0.get(id)
    }
}

pub(super) fn index_moved_points(targets: &[DrawingPathPointTarget]) -> HashMap<Cow<'_, str>, Vec<PathPointRef>> {
    let mut layers = HashMap::<_, Vec<_>>::new();
    for target in targets {
        let mut chunks = target.layer_id.chunks();
        let layer = if chunks.len() <= 1 {
            Cow::Borrowed(chunks.next().unwrap_or_default())
        } else {
            Cow::Owned(target.layer_id.to_string_owner())
        };
        layers.entry(layer).or_default().push(PathPointRef { index: target.index, point: target.point });
    }
    layers
}

#[cfg(test)]
#[path = "../🧪️tests/🎯️point-preview/🦀️.rs"]
mod tests;

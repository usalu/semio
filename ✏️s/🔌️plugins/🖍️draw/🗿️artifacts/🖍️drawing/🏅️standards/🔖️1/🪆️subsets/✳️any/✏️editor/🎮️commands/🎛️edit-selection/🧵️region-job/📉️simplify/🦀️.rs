//! 📉️ Simplifies path layers with the curve fitting kernel, one corner-free run per turn, for the edit and its preview.

use super::*;
use semio_s_artifact_draw_drawing_geometry::fitting::{path_runs, simplify_run, PathRun};

/// 🧵️ One path being refitted in its own coordinates.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Simplify {
    runs: Vec<PathRun>,
    at: usize,
    tolerance: f64,
    world: [f64; 6],
    authored: usize,
    pub(super) segments: Vec<PathSegment>,
}

impl Simplify {
    /// ▶️ Refits one run; `true` once every run is done.
    pub(super) fn advance(&mut self) -> bool {
        if let Some(run) = self.runs.get(self.at) {
            self.segments.extend(simplify_run(run, self.tolerance));
            self.at += 1;
        }
        self.at >= self.runs.len()
    }

    /// ✂️ Whether the refit saves segments.
    pub(super) fn changed(&self) -> bool {
        self.segments.len() < self.authored
    }

    /// 🌍️ The result in drawing coordinates.
    pub(super) fn outline(&self) -> Vec<PathSegment> {
        transform_path_by_matrix(&self.segments, self.world)
    }
}

/// 🎯️ One job per shown, unlocked path layer among `selected`.
pub(super) fn gather(document: &DrawingSnapshot, selected: &[String], tolerance: f64) -> Result<Vec<(String, Step)>, Fault> {
    if !tolerance.is_finite() || !(1e-6..=1e6).contains(&tolerance) { return Err(Fault::from("drawing.input.tolerance")); }
    let (mut targets, mut total) = (Vec::new(), 0);
    for layer in selected_drawing_layers(document, selected) {
        let id = layer_base(layer).id.to_string_owner();
        let Ok(source) = placed(document, &id) else { continue };
        let DrawingLayerNode::Path(_) = source.layer else { continue };
        let segments = transform_path_by_matrix(&layer_to_path_segments(source.layer), IDENTITY);
        total += segments.len();
        if targets.len() >= MAX_TARGETS || total > MAX_SEGMENTS { return Err(Fault::from("drawing.selection.the-selected-geometry-is-too-large")); }
        targets.push((id, Step::Simplify(Simplify { runs: path_runs(&segments), at: 0, tolerance: tolerance / scale_of(source.world), world: source.world, authored: segments.len(), segments: Vec::new() })));
    }
    if targets.is_empty() { return Err(Fault::from("drawing.path.simplify-selection")); }
    Ok(targets)
}

/// 🧾️ Writes each refitted path back in place.
pub(super) fn publish(document: &DrawingSnapshot, ids: &[String], results: &[Vec<PathSegment>]) -> Result<Vec<DrawingMutation>, Fault> {
    let mut order = Order { document, siblings: BTreeMap::new() };
    let mut mutations = Vec::new();
    for (id, segments) in ids.iter().zip(results) {
        let source = placed(document, id)?;
        let index = order.remove(&source.parent_id, id, &mut mutations);
        order.insert(&source.parent_id, index, path_layer(layer_base(source.layer).clone(), segments.clone()), &mut mutations);
    }
    Ok(mutations)
}

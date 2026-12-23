//! 🧽️ Plans one eraser trail over paths and shapes: filled closed ones lose the trail's outline through the Boolean region job,
//! every other contour is cut by the eraser kernel, one contour per turn. A changed shape becomes a path in the same edit, text
//! stays untouched and is named to the user.

use super::*;
use semio_s_artifact_draw_drawing_editor_commands::erase_paths::ErasePaths;
use semio_s_artifact_draw_drawing_geometry::eraser::{bounds, control_points, encloses, erase_contours};
use semio_s_artifact_draw_drawing_geometry::{drawing_layer_bounds_measured, split_path_segments_by_contour};
use semio_plugin::Effect;

const MAX_TRAIL: usize = 16_384;

/// ✂️ One path whose contours the trail cuts, in world coordinates.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct Split {
    contours: Vec<Vec<PathSegment>>,
    at: usize,
    trail: Vec<[f64; 2]>,
    radius: f64,
    pub(super) segments: Vec<PathSegment>,
    pub(super) touched: bool,
}

impl Split {
    /// ▶️ Cuts one contour; `true` once every contour is done.
    pub(super) fn advance(&mut self) -> bool {
        if let Some(contour) = self.contours.get(self.at) {
            match erase_contours(contour, &self.trail, self.radius) {
                Some(cut) => { self.touched = true; self.segments.extend(cut); }
                None => self.segments.extend(contour.iter().cloned()),
            }
            self.at += 1;
        }
        self.at >= self.contours.len()
    }
}

/// 🧺️ The layers the trail may change: `selected`, or every layer when nothing is selected.
fn candidates(document: &DrawingSnapshot, selected: &[String]) -> Vec<String> {
    if selected.is_empty() {
        flatten_drawing_layers(&document.layers).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect()
    } else {
        selected_drawing_layers(document, selected).into_iter().map(|layer| layer_base(layer).id.to_string_owner()).collect()
    }
}

/// 🔤️ The shown, unlocked text layers among the candidates, whose laid-out rectangles the trail is tested against.
pub(super) fn text_layers(document: &DrawingSnapshot, selected: &[String]) -> Vec<String> {
    candidates(document, selected).into_iter().filter(|id| placed(document, id).is_ok_and(|source| matches!(source.layer, DrawingLayerNode::Text(_)))).collect()
}

/// 🔤️ Whether the trail runs over the laid-out rectangle of one of those text layers.
fn crosses_text(document: &DrawingSnapshot, command: &ErasePaths, selected: &[String], texts: &BTreeMap<String, [f64; 4]>) -> bool {
    text_layers(document, selected).into_iter().any(|id| {
        let Ok(source) = placed(document, &id) else { return false };
        let Ok((parent, _)) = matrices(document, &id) else { return false };
        let Some((left, top, width, height)) = drawing_layer_bounds_measured(source.layer, parent, texts) else { return false };
        let frame = [PathSegment::Move { to: [left, top] }, PathSegment::Line { to: [left + width, top] }, PathSegment::Line { to: [left + width, top + height] }, PathSegment::Line { to: [left, top + height] }, PathSegment::Close];
        encloses(&frame, command.trail[0]) || erase_contours(&frame, &command.trail, command.radius).is_some()
    })
}

/// 🧺️ The planned erase: one job per touched layer, and whether the trail also ran over text.
pub(super) struct Erasure {
    pub(super) targets: Vec<(String, Step)>,
    pub(super) crossed_text: bool,
}

/// 🎯️ The paths and shapes the trail touches among the candidates and the job each one needs.
pub(super) fn gather(document: &DrawingSnapshot, command: &ErasePaths, selected: &[String], texts: &BTreeMap<String, [f64; 4]>) -> Result<Erasure, Fault> {
    let ErasePaths { trail, radius, .. } = command;
    if trail.is_empty() || trail.len() > MAX_TRAIL || !(*radius > 0.0) || !radius.is_finite() || trail.iter().flatten().any(|value| !value.is_finite()) {
        return Err(Fault::from("drawing.eraser.trail"));
    }
    let swept = bounds(trail);
    let (mut targets, mut total) = (Vec::new(), 0);
    for id in candidates(document, selected) {
        let Ok(source) = placed(document, &id) else { continue };
        if !matches!(source.layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)) { continue; }
        let local = layer_to_path_segments(source.layer);
        let world = transform_path_by_matrix(&local, source.world);
        let hull = bounds(&control_points(&world));
        if hull[0] > swept[2] + radius || hull[2] < swept[0] - radius || hull[1] > swept[3] + radius || hull[3] < swept[1] - radius { continue; }
        let attributes = &layer_base(source.layer).attributes;
        let filled = attributes.fill.is_some() && contours::closedness(&world).map_err(Fault::from)? == Some(true);
        let step = if filled {
            if erase_contours(&world, trail, *radius).is_none() && !encloses(&world, trail[0]) { continue; }
            let request = RegionRequest::erase(local, source.world, attributes.fill_rule.clone(), trail, *radius, FLATTEN_TOLERANCE);
            total += segment_count(&request);
            Step::Region(Region { job: RegionJob::new(request), tolerance: FIT_TOLERANCE, prepared: false, spans: Vec::new(), curves: Vec::new() })
        } else {
            total += world.len();
            Step::Split(Split { contours: split_path_segments_by_contour(&world), at: 0, trail: trail.clone(), radius: *radius, segments: Vec::new(), touched: false })
        };
        targets.push((id, step));
        if targets.len() > MAX_TARGETS || total > MAX_SEGMENTS { return Err(Fault::from("drawing.eraser.too-much")); }
    }
    let crossed_text = crosses_text(document, command, selected, texts);
    if targets.is_empty() && crossed_text { return Err(Fault::from("drawing.eraser.text-unchanged")); }
    Ok(Erasure { targets, crossed_text })
}

/// 🧾️ Writes each erased layer back in place as a path, or removes it when nothing is left.
pub(super) fn publish(document: &DrawingSnapshot, crossed_text: bool, labels: &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels, ids: &[String], results: &[Vec<PathSegment>]) -> Result<Emit<DrawingMutation>, Fault> {
    let mut order = Order { document, siblings: BTreeMap::new() };
    let mut mutations = Vec::new();
    for (id, world) in ids.iter().zip(results) {
        let source = placed(document, id)?;
        let into = inverse(source.world).ok_or_else(|| Fault::from("drawing.transform.the-layer-has-a-singular-transform"))?;
        let index = order.remove(&source.parent_id, id, &mut mutations);
        if !world.is_empty() {
            order.insert(&source.parent_id, index, path_layer(layer_base(source.layer).clone(), transform_path_by_matrix(world, into)), &mut mutations);
        }
    }
    let mut emit = Emit::mutations(mutations);
    if crossed_text { emit.effects.push(Effect::Notify { message: labels.eraser_text_unchanged.as_str().to_owned() }); }
    Ok(emit)
}

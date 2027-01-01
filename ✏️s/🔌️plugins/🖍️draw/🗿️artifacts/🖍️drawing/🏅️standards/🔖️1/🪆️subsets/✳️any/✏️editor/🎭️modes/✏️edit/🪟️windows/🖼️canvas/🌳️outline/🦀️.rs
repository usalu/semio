//! 🌳️ The accessible outline of the canvas: a bounded, viewer-localized window of the layers, or of the edited path's points.
use std::collections::BTreeMap;
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_editor_interaction::terminology::{layer_display_name, layer_kind_name, DrawingPlayLabels};
use semio_s_artifact_draw_drawing_editor_interaction::{points, DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, DRAWING_OPTION_DOMAIN, DRAWING_OPTION_GRANULARITY, DRAWING_POINT_DOMAIN, DRAWING_POINT_GRANULARITY};
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, DrawingLayerNode, PathSegment};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_scene::view::PreparedSceneNode;

/// 🔢️ The most rows one outline materialises; the rest is reached by moving past either end.
pub const OUTLINE_ROW_LIMIT: usize = 100;

fn text(value: impl Into<String>) -> DslValue { DslValue::String(value.into()) }

fn row(id: String, label: String, selected: bool) -> DslValue {
    DslValue::object([("id".to_string(), text(id)), ("label".to_string(), text(label)), ("selected".to_string(), DslValue::Bool(selected))])
}

fn flatten<'a>(layer: &'a DrawingLayerNode, out: &mut Vec<&'a DrawingLayerNode>) {
    out.push(layer);
    if let DrawingLayerNode::Group(group) = layer {
        for child in &group.children { flatten(child, out); }
    }
}

/// 🏷️ The setting of the ephemeral `options` store that holds a paged window: `outline:<offset>:<first selected id>`.
const OUTLINE_PAGE_PREFIX: &str = "outline:";

/// 🪟️ The first row of the shown window: the `paged` one while there is one, else the window that keeps `anchor` in view.
pub fn outline_offset(total: usize, anchor: usize, paged: Option<usize>) -> usize {
    paged.unwrap_or_else(|| anchor.saturating_sub(OUTLINE_ROW_LIMIT / 2)).min(total.saturating_sub(OUTLINE_ROW_LIMIT))
}

/// 📄️ The offset `options` paged to, which lasts while the first selected id stays `first`.
pub fn outline_paged(options: &[String], first: &str) -> Option<usize> {
    options.iter().find_map(|option| option.strip_prefix(OUTLINE_PAGE_PREFIX)?.split_once(':').filter(|(_, held)| *held == first)?.0.parse().ok())
}

/// 📨️ What a reader needs to page the outline without touching the selection: the settings to keep and the labels of both ways.
fn page(labels: &DrawingPlayLabels, options: &[String], first: &str) -> DslValue {
    DslValue::object([
        ("domainId".to_string(), text(DRAWING_OPTION_DOMAIN)),
        ("granularity".to_string(), text(DRAWING_OPTION_GRANULARITY)),
        ("keep".to_string(), DslValue::Array(options.iter().filter(|option| !option.starts_with(OUTLINE_PAGE_PREFIX)).map(|option| text(option.as_str())).collect())),
        ("anchor".to_string(), text(first)),
        ("step".to_string(), DslValue::float((OUTLINE_ROW_LIMIT / 2) as f64)),
        ("earlier".to_string(), text(labels.outline_earlier.as_str())),
        ("later".to_string(), text(labels.outline_later.as_str())),
    ])
}

fn framed(label: String, labels: &DrawingPlayLabels, domain: &str, granularity: &str, total: usize, offset: usize, rows: Vec<DslValue>, ids: (Option<String>, Option<String>), summary: String, page: DslValue) -> DslValue {
    let edge = |id: Option<String>| id.map_or(DslValue::Null, text);
    DslValue::object([
        ("label".to_string(), text(label)),
        ("hint".to_string(), text(labels.outline_hint.as_str())),
        ("domainId".to_string(), text(domain)),
        ("granularity".to_string(), text(granularity)),
        ("total".to_string(), DslValue::float(total as f64)),
        ("offset".to_string(), DslValue::float(offset as f64)),
        ("rows".to_string(), DslValue::Array(rows)),
        ("before".to_string(), edge(ids.0)),
        ("after".to_string(), edge(ids.1)),
        ("summary".to_string(), text(summary)),
        ("page".to_string(), page),
    ])
}

fn position(labels: &DrawingPlayLabels, index: usize, total: usize) -> String {
    labels.outline_of.as_str().replace("{index}", &(index + 1).to_string()).replace("{total}", &total.to_string())
}

/// 🗂️ The layer ids in outline order, kept per root layer so a document change walks only the changed roots.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct OutlineIndex {
    roots: Vec<Vec<String>>,
    /// 🧮️ Root layers walked so far.
    pub walked: u64,
}

fn root_ids(layer: &DrawingLayerNode) -> Vec<String> {
    let mut layers = Vec::new();
    flatten(layer, &mut layers);
    layers.iter().map(|layer| layer_base(layer).id.to_string()).collect()
}

impl OutlineIndex {
    pub fn of(document: &DrawingSnapshot) -> Self {
        let mut index = Self::default();
        index.rebuild(document);
        index
    }

    pub fn rebuild(&mut self, document: &DrawingSnapshot) {
        self.roots = document.layers.iter().map(root_ids).collect();
        self.walked += self.roots.len() as u64;
    }

    /// 🩹️ Walks the roots a change replaced.
    pub fn patch(&mut self, document: &DrawingSnapshot, changed: &[usize]) {
        for &root in changed {
            if let (Some(held), Some(layer)) = (self.roots.get_mut(root), document.layers.get(root)) {
                *held = root_ids(layer);
                self.walked += 1;
            }
        }
    }

    pub fn roots(&self) -> usize { self.roots.len() }

    fn total(&self) -> usize { self.roots.iter().map(Vec::len).sum() }

    fn id(&self, at: usize) -> Option<&String> { self.roots.iter().flatten().nth(at) }

    fn window(&self, selection: &[String], options: &[String]) -> (usize, usize, usize) {
        let chosen = selection.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
        let anchor = if chosen.is_empty() { 0 } else { self.roots.iter().flatten().position(|id| chosen.contains(id.as_str())).unwrap_or(0) };
        let total = self.total();
        let offset = outline_offset(total, anchor, outline_paged(options, selection.first().map_or("", String::as_str)));
        (total, offset, (offset + OUTLINE_ROW_LIMIT).min(total))
    }
}

/// 📄️ The layer ids of the outline page the canvas shows.
pub fn outline_page(index: &OutlineIndex, selection: &[String], options: &[String]) -> Vec<String> {
    let (_, offset, end) = index.window(selection, options);
    index.roots.iter().flatten().skip(offset).take(end - offset).cloned().collect()
}

fn layer_rows(document: &DrawingSnapshot, labels: &DrawingPlayLabels, selection: &[String], options: &[String], nodes: &[PreparedSceneNode<'_>], index: &OutlineIndex) -> DslValue {
    let chosen = selection.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
    let (total, offset, end) = index.window(selection, options);
    let first = selection.first().map_or("", String::as_str);
    let ids = index.roots.iter().flatten().skip(offset).take(end - offset).collect::<Vec<_>>();
    let mut layers = Vec::new();
    let mut before = 0;
    let mut start = None;
    for (root, held) in index.roots.iter().enumerate() {
        if before + held.len() > offset && before < end {
            start.get_or_insert(before);
            if let Some(layer) = document.layers.get(root) { flatten(layer, &mut layers); }
        }
        before += held.len();
    }
    let skipped = offset - start.unwrap_or(offset);
    let mut bounds = ids.iter().map(|id| (id.as_str(), None::<[f64; 4]>)).collect::<BTreeMap<_, _>>();
    for node in nodes {
        if let Some(slot) = bounds.get_mut(node.id) {
            if let Some(own) = node.bounds() { *slot = Some(semio_s_artifact_draw_drawing_scene::view::union(*slot, own)); }
        }
    }
    let rows = ids.iter().zip(layers.iter().skip(skipped)).enumerate().map(|(row_at, (&id, &layer))| {
        let base = layer_base(layer);
        let mut parts = vec![layer_display_name(layer, labels)];
        let kind = layer_kind_name(layer, labels);
        if kind != parts[0] { parts.push(kind); }
        if let Some(Some([x, y, _, _])) = bounds.get(id.as_str()) { parts.push(format!("x {}, y {}", x.round(), y.round())); }
        parts.push(position(labels, offset + row_at, total));
        if base.locked { parts.push(labels.outline_locked.as_str().to_string()); }
        if !base.visible { parts.push(labels.outline_hidden.as_str().to_string()); }
        row(id.clone(), parts.join(", "), chosen.contains(id.as_str()))
    }).collect();
    let summary = match selection {
        [] => labels.outline_nothing.as_str().to_string(),
        [id] => find_drawing_layer(document, id.as_str()).map_or_else(|| labels.outline_nothing.as_str().to_string(), |layer| labels.outline_selected.as_str().replace("{name}", &layer_display_name(layer, labels))),
        many => labels.outline_layers_selected.as_str().replace("{count}", &many.len().to_string()),
    };
    let edges = (offset.checked_sub(1).and_then(|at| index.id(at).cloned()), index.id(end).cloned());
    framed(labels.outline_label.as_str().to_string(), labels, DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, total, offset, rows, edges, summary, page(labels, options, first))
}

fn slot_position(segment: &PathSegment, slot: PathPoint) -> Option<[f64; 2]> {
    match (segment, slot) {
        (PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. }, PathPoint::Anchor) => Some(*to),
        (PathSegment::Quad { ctrl, .. }, PathPoint::Control1) => Some(*ctrl),
        (PathSegment::Cubic { ctrl1, .. }, PathPoint::Control1) => Some(*ctrl1),
        (PathSegment::Cubic { ctrl2, .. }, PathPoint::Control2) => Some(*ctrl2),
        _ => None,
    }
}

fn point_rows(document: &DrawingSnapshot, labels: &DrawingPlayLabels, layer_id: &str, point_selection: &[String], options: &[String], nodes: &[PreparedSceneNode<'_>]) -> Option<DslValue> {
    let layer = find_drawing_layer(document, layer_id)?;
    let DrawingLayerNode::Path(path) = layer else { return None };
    if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document, layer_id) { return None; }
    let geometry = points::geometry_id(&path.segments)?;
    let transform = nodes.iter().find(|node| node.id == layer_id).map_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], |node| node.transform);
    let slots = path.segments.iter().enumerate().flat_map(|(index, segment)| points::point_slots(segment).iter().map(move |slot| (index, *slot, segment))).collect::<Vec<_>>();
    let ids = slots.iter().map(|(index, slot, _)| points::point_id(&path.base.id, &geometry, *index, *slot)).collect::<Option<Vec<_>>>()?;
    let chosen = point_selection.iter().map(String::as_str).collect::<std::collections::HashSet<_>>();
    let anchor = ids.iter().position(|id| chosen.contains(id.as_str())).unwrap_or(0);
    let first = point_selection.first().map_or("", String::as_str);
    let offset = outline_offset(ids.len(), anchor, outline_paged(options, first));
    let end = (offset + OUTLINE_ROW_LIMIT).min(ids.len());
    let [a, b, c, d, e, f] = transform;
    let rows = (offset..end).map(|at| {
        let (_, slot, segment) = slots[at];
        let kind = if slot == PathPoint::Anchor { labels.anchor.as_str() } else { labels.outline_handle.as_str() };
        let mut parts = vec![kind.to_string(), position(labels, at, ids.len())];
        if let Some([x, y]) = slot_position(segment, slot) { parts.push(format!("x {}, y {}", (a * x + c * y + e).round(), (b * x + d * y + f).round())); }
        row(ids[at].clone(), parts.join(", "), chosen.contains(ids[at].as_str()))
    }).collect();
    let count = ids.iter().filter(|id| chosen.contains(id.as_str())).count();
    let summary = if count == 0 { labels.outline_nothing.as_str().to_string() } else { labels.outline_points_selected.as_str().replace("{count}", &count.to_string()) };
    let edges = (offset.checked_sub(1).map(|at| ids[at].clone()), ids.get(end).cloned());
    let label = labels.outline_points.as_str().replace("{name}", &layer_display_name(layer, labels));
    Some(framed(label, labels, DRAWING_POINT_DOMAIN, DRAWING_POINT_GRANULARITY, ids.len(), offset, rows, edges, summary, page(labels, options, first)))
}

/// ♿️ The `outline` of the canvas meta layer: the points of the one edited path under `editNodes`, else the layers.
pub fn canvas_outline(document: &DrawingSnapshot, labels: &DrawingPlayLabels, utility: &str, selection: &[String], point_selection: &[String], options: &[String], nodes: &[PreparedSceneNode<'_>]) -> DslValue {
    canvas_outline_indexed(document, labels, utility, selection, point_selection, options, nodes, &OutlineIndex::of(document))
}

/// ♿️ [`canvas_outline`] over an index kept between renders.
#[allow(clippy::too_many_arguments)]
pub fn canvas_outline_indexed(document: &DrawingSnapshot, labels: &DrawingPlayLabels, utility: &str, selection: &[String], point_selection: &[String], options: &[String], nodes: &[PreparedSceneNode<'_>], index: &OutlineIndex) -> DslValue {
    if utility == "editNodes" {
        if let [layer_id] = selection {
            if let Some(outline) = point_rows(document, labels, layer_id, point_selection, options, nodes) { return outline; }
        }
    }
    layer_rows(document, labels, selection, options, nodes, index)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

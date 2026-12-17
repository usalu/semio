"""🎯 Index transient Editor point selections against the prepared scene."""
import hashlib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source = generated / "draw-editor-mounted-peer-dec13.zip"
assert hashlib.sha256(source.read_bytes()).hexdigest() == "b1ab0ea3d130de2ca0bc57abc6380e2238f6c933ec47309e8ac548564260dba4"
with ZipFile(source) as archive:
    entries = {name: archive.read(name) for name in archive.namelist()}
canvas, = (name for name in entries if "/✏️editor/" in name and name.endswith("/🖼️canvas/🦀️.rs"))
body = entries[canvas].decode()

def replace(old, updated):
    global body
    assert body.count(old) == 1, old[:150]
    body = body.replace(old, updated)

imports = "use crate::{draft_preview_segments, shape_preview_segments, DrawingGesturePreview, DrawingGesturePreviewPhase};"
replace(imports, imports + """
use std::collections::{BTreeMap, BTreeSet};
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_geometry::editing::{PathPoint, PathPointRef};
use semio_s_artifact_draw_drawing_editor_interaction::points::{geometry_id, parse_point_id, point_name};""")

anchor = "pub fn render("
replace(anchor, """type PointSlots<'a> = BTreeSet<(&'a str, usize, &'static str)>;

fn point_selection_by_layer(ids: &[String]) -> BTreeMap<&str, PointSlots<'_>> {
    let mut layers = BTreeMap::<_, PointSlots<'_>>::new();
    for reference in ids.iter().filter_map(|id| parse_point_id(id)) {
        layers.entry(reference.layer_id).or_default().insert((
            reference.geometry, reference.index, point_name(reference.point),
        ));
    }
    layers
}

fn editable_path<'a>(
    document: &'a DrawingSnapshot,
    mut address: &[u16],
    expected_id: &str,
) -> Option<&'a semio_s_artifact_draw_drawing_model::DrawingPathBody> {
    use semio_s_artifact_draw_drawing_model::{layer_base, DrawingLayerNode};

    let mut layers = &document.layers;
    while let Some((index, rest)) = address.split_first() {
        let node = layers.get(usize::from(*index))?;
        let base = layer_base(node);
        if base.locked { return None; }
        match node {
            DrawingLayerNode::Path(path) if rest.is_empty() && base.id.eq_text(expected_id) => return Some(path),
            DrawingLayerNode::Group(group) => layers = &group.children,
            _ => return None,
        }
        address = rest;
    }
    None
}

""" + anchor)

start = body.index("    let selected_bounds=")
end = body.index("    let dimensions = ", start)
replace(body[start:end], """    if let Some(movement) = &preview.node_translation {
        let mut points_by_layer = BTreeMap::<&str, Vec<PathPointRef>>::new();
        for target in &movement.targets {
            points_by_layer.entry(&target.layer_id).or_default().push(PathPointRef {
                index: target.index, point: target.point,
            });
        }
        for node in &mut scene_nodes {
            let Some(points) = points_by_layer.get(node.id) else { continue; };
            if let Ok(segments) = semio_s_artifact_draw_drawing_geometry::editing::translate_world_path_points(
                node.segments.iter(), points, node.transform, movement.delta,
            ) {
                node.segments = std::borrow::Cow::Owned(segments);
            }
        }
    }
""")

start = body.index('    if active_utility=="editNodes"')
end = body.index("            let mut anchors=", start)
replace(body[start:end], """    if let Some(plan) = plan.filter(|_| active_utility == "editNodes" && !selection.is_empty()) {
        let selected_ids = selection.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let source_addresses = plan.nodes.iter()
            .filter(|node| selected_ids.contains(node.id.as_str()))
            .map(|node| (node.id.as_str(), node.source_path.as_slice()))
            .collect::<BTreeMap<_, _>>();
        let point_selection = point_selection_by_layer(point_selection);
        let zoom=config.viewport.zoom.max(1e-6);
        for node in &scene_nodes {
            let Some(address) = source_addresses.get(node.id) else { continue; };
            let Some(path) = editable_path(document, address, node.id) else { continue; };
            let [a,b,c,d,e,f]=node.transform;
            let world=|point:[f64;2]|[a*point[0]+c*point[1]+e,b*point[0]+d*point[1]+f];
            let selected = point_selection.get(node.id)
                .and_then(|slots| geometry_id(&path.segments).map(|geometry| (geometry, slots)));
            let selected_point = |index, point: PathPoint| selected.as_ref().is_some_and(|(geometry, slots)|
                slots.contains(&(geometry.as_str(), index, point_name(point))));
""")
replace('    if active_utility=="selectDirect" {\n        if let Some(bounds)=selected_bounds {',
'''    if let Some(scene) = prepared.filter(|_| active_utility == "selectDirect" && !selection.is_empty()) {
        let selected_bounds = semio_s_artifact_draw_drawing_scene_paint::scene::query::prepared_selection_bounds(scene, selection)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("drawing.geometry.selection", error))?
            .map(|[x, y, r, b]| [x, y, r - x, b - y]);
        if let Some(bounds)=selected_bounds {''')

entries[canvas] = body.encode()
metadata = json.loads(entries["stage.json"])
metadata["id"] = "draw-editor-point-selection-dec13"
metadata["title"] = "Index Editor Gesture Point Selection by Authored Scene Address"
entries["stage.json"] = json.dumps(metadata, ensure_ascii=False).encode()
output = generated / (metadata["id"] + ".zip")
with ZipFile(output, "w", ZIP_DEFLATED) as result:
    for name in sorted(entries):
        result.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
print(json.dumps({"archive": hashlib.sha256(output.read_bytes()).hexdigest(),
                  "canvas": hashlib.sha256(entries[canvas]).hexdigest(), "guard": metadata["bases"][canvas[5:]]}))

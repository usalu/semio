"""🧮 Stage ordered point-drag grouping and a mutation-free preview offset."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-editor-source-address-fusion-dec13.zip"
capture=root/"draw-drag-gesture-performance-peer-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="ea0d82b36468c5919ac90a18f593c38c48aa30a1410da5b7a9046ffa2bd4628e"
assert sha256(capture.read_bytes()).hexdigest()=="e2090f83be82f067e49eeb4818c4449f15c4a11e96bee38258eb14b986c5f619"
with ZipFile(source) as archive:
    entries={name:archive.read(name) for name in archive.namelist()}
stage=json.loads(entries["stage.json"])
guards=json.loads((root/"draw-editor-verified-frame-sparse-guards-dec13.json").read_text())

def replace(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)

with ZipFile(capture) as archive:
    data=json.loads(archive.read("manifest.json"))
    assert not data["matches"]
    for path, state in data["entries"].items():
        peer=state["sha256"]
        assert state["operation"]=="put" and data["live"][path]==peer and path not in stage["bases"] and path not in guards
        body=archive.read("peer/"+peer)
        assert sha256(body).hexdigest()==peer
        text=body.decode()
        owner=Path(path).parent.name

        if owner=="🦠️mutation":
            text=replace(text,"use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;",
                """use semio_s_artifact_draw_drawing_geometry::editing::{PathPoint, PathPointRef};
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;
use std::collections::{BTreeMap, BTreeSet};""")
            start=text.index("pub fn drag_path_points_layers(")
            end=text.index("//#endregion",start)
            text=text[:start]+'''pub fn drag_path_points_layers(targets: &PagedList<DrawingPathPointTarget, {usize::MAX}>) -> PagedList<PagedUtf8<{usize::MAX}>, {usize::MAX}> {
    let mut seen = BTreeSet::new();
    targets.iter().filter_map(|target| seen.insert(&target.layer_id).then(|| target.layer_id.clone())).collect::<Vec<_>>().into()
}

pub(super) struct DragPathGroup<'a> {
    pub id: &'a PagedUtf8<{usize::MAX}>,
    pub points: Vec<PathPointRef>,
}

pub(super) fn group_drag_path_points(targets: &PagedList<DrawingPathPointTarget, {usize::MAX}>) -> (Vec<DragPathGroup<'_>>, bool) {
    let mut groups = Vec::new();
    let mut by_layer = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut duplicate = false;
    for target in targets {
        let group = *by_layer.entry(&target.layer_id).or_insert_with(|| {
            let at = groups.len();
            groups.push(DragPathGroup { id: &target.layer_id, points: Vec::new() });
            at
        });
        if seen.insert((group, target.index, target.point as u8)) {
            groups[group].points.push(PathPointRef { index: target.index, point: target.point });
        } else {
            duplicate = true;
        }
    }
    (groups, duplicate)
}
'''+text[end:]
        elif owner=="🔺️diff":
            text=replace(text,"{translate_world_path_points, PathPointRef}","translate_world_path_points")
            text=replace(text,'''    let layers = super::mutation::drag_path_points_layers(&payload.targets);
    if !(payload.dx.is_finite() && payload.dy.is_finite()) {''','''    if !(payload.dx.is_finite() && payload.dy.is_finite()) {
        let layers = super::mutation::drag_path_points_layers(&payload.targets);''')
            text=replace(text,'''    if payload.targets.is_empty() || payload.targets.iter().enumerate().any(|(index, target)| payload.targets.iter().take(index).any(|previous| previous == target)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "a path point drag addresses at least one point, every point once", layers.iter().map(|id| id.to_string_owner()));
    }
    let ids: Vec<_> = layers.iter().collect();
    let placed = drawing_placed_layers(base, &ids);''','''    let (layers, duplicate) = super::mutation::group_drag_path_points(&payload.targets);
    let ids: Vec<_> = layers.iter().map(|group| group.id).collect();
    if ids.is_empty() || duplicate {
        return protocol::MutationOutcome::fatal("mutation.invariant", "a path point drag addresses at least one point, every point once", ids.iter().map(|id| id.to_string_owner()));
    }
    let placed = drawing_placed_layers(base, &ids);
    let mut by_id = std::collections::BTreeMap::new();
    for entry in &placed { by_id.entry(&layer_base(entry.layer).id).or_insert(entry); }''')
            text=replace(text,'''    for id in &layers {
        let points: Vec<PathPointRef> = payload.targets.iter().filter(|target| &target.layer_id == id).map(|target| PathPointRef { index: target.index, point: target.point }).collect();
        match placed.iter().find(|entry| &layer_base(entry.layer).id == id) {''','''    for group in &layers {
        let id = group.id;
        match by_id.get(id) {''')
            text=replace(text,"translate_world_path_points(&path.segments, &points,", "translate_world_path_points(&path.segments, &group.points,")
            start=text.index("    if !applies")
            text=text[:start]+text[start:].replace("layers.iter().map(|id| id.to_string_owner())","ids.iter().map(|id| id.to_string_owner())")
        elif owner=="↩️inverse":
            text=replace(text,"{translate_world_path_points, PathPointRef}","translate_world_path_points")
            text=replace(text,'''    let layers = super::mutation::drag_path_points_layers(&payload.targets);
    let duplicated = payload.targets.iter().enumerate().any(|(index, target)| payload.targets.iter().take(index).any(|previous| previous == target));
    if !(payload.dx.is_finite() && payload.dy.is_finite()) || payload.targets.is_empty() || duplicated {
        return Ok(Vec::new());
    }
    let ids: Vec<_> = layers.iter().collect();
    let placed = drawing_placed_layers(base, &ids);
    let mut restore = Vec::new();
    for id in &layers {
        let Some(entry) = placed.iter().find(|entry| &semio_s_artifact_draw_drawing_model::layer_base(entry.layer).id == id) else { continue };''','''    if !(payload.dx.is_finite() && payload.dy.is_finite()) {
        return Ok(Vec::new());
    }
    let (layers, duplicate) = super::mutation::group_drag_path_points(&payload.targets);
    if layers.is_empty() || duplicate {
        return Ok(Vec::new());
    }
    let ids: Vec<_> = layers.iter().map(|group| group.id).collect();
    let placed = drawing_placed_layers(base, &ids);
    let mut by_id = std::collections::BTreeMap::new();
    for entry in &placed { by_id.entry(&semio_s_artifact_draw_drawing_model::layer_base(entry.layer).id).or_insert(entry); }
    let mut restore = Vec::new();
    for group in layers {
        let Some(entry) = by_id.get(group.id) else { continue };''')
            text=replace(text,'''        let points: Vec<PathPointRef> = payload.targets.iter().filter(|target| &target.layer_id == id).map(|target| PathPointRef { index: target.index, point: target.point }).collect();
''',"")
            text=replace(text,"translate_world_path_points(&path.segments, &points,", "translate_world_path_points(&path.segments, &group.points,")
        elif owner=="🎯️tool-context":
            marker='/// 🎚️ The world-space motion a drag grabbed so far'
            assert text.count(marker)==1
            text=text.replace(marker,'''pub(super) fn drawing_point_drag_delta(start: [f64; 2], cursor: [f64; 2], constrained: bool) -> Option<[f64; 2]> {
    let mut delta = [cursor[0] - start[0], cursor[1] - start[1]];
    if constrained {
        if delta[0].abs() >= delta[1].abs() { delta[1] = 0.0; } else { delta[0] = 0.0; }
    }
    (delta.iter().all(|value| value.is_finite()) && delta != [0.0, 0.0]).then_some(delta)
}

'''+marker)
            text=replace(text,'''        DrawingGrab::Points { targets } => {
            let mut delta = [cursor[0] - start[0], cursor[1] - start[1]];
            if constrained {
                if delta[0].abs() >= delta[1].abs() { delta[1] = 0.0; } else { delta[0] = 0.0; }
            }
            (delta.iter().all(|value| value.is_finite()) && delta != [0.0, 0.0]).then(|| drag_path_points(targets.clone().into(), delta[0], delta[1]))
        }''','''        DrawingGrab::Points { targets } => drawing_point_drag_delta(start, cursor, constrained)
            .map(|[dx, dy]| drag_path_points(targets.clone().into(), dx, dy)),''')
        else:
            assert owner=="🖌️drawing-session"
            text=replace(text,'''            Some(grab @ DrawingGrab::Points { targets }) => match drawing_grab_leaf(grab, context.start, context.cursor, context.constrained, context.centered) {
                Some(DrawingMutation::DragPathPoints(drag)) => (None, Some(DrawingNodeTranslation { targets: targets.clone(), delta: [drag.dx, drag.dy] })),
                _ => (None, None),
            },''','''            Some(DrawingGrab::Points { targets }) => (None, crate::tool_context::drawing_point_drag_delta(context.start, context.cursor, context.constrained)
                .map(|delta| DrawingNodeTranslation { targets: targets.clone(), delta })),''')
        entries["tree/"+path]=text.encode()
        stage["bases"][path]=guards[path]=peer

stage["id"]="draw-point-drag-performance-dec13"
stage["title"]="Group Path Drag Targets Once and Avoid Preview Mutation Allocation"
entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name),entries[name],compress_type=ZIP_DEFLATED)
assert len(stage["bases"])==45 and len(guards)==64
(root/"draw-point-drag-performance-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
(root/"draw-point-drag-performance-scope-dec13.json").write_text(json.dumps({"snapshot":"1797043018788-000000-g1-server","paths":sorted(guards)},ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"paths":len(stage["bases"]),"guards":len(guards)}))

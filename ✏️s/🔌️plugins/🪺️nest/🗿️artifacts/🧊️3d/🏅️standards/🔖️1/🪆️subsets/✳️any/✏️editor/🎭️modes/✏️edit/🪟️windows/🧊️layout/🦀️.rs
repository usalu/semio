//! 🧊️ The 3D layout: containers, copies, markers, the gizmo, the section and the loading step.

use crate::editor::nest3d::{config::Nest3dConfig, orbit_for_extent, tools};
use crate::editor::nest3d::panels::artifact::DOMAIN;
use crate::scene::paint::{world_with_projection, Marks, UNIT};
use crate::scene::{Bin, Body, V3};
use std::collections::BTreeSet;
use crate::Nest3dSnapshot;
use semio_framework_pack_json::json;
use semio_plugin::{BuiltNode, SurfaceKind, UiAssemblyResult, WindowKindDefinition, WindowOptions};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🪪️ The window kind id.
pub const WINDOW: &str = "nest3d-layout";
/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.layout";

/// 🧱️ The window kind.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW.into(),
        label: LocalizedLabel::native("Layout", "Anordnung"),
        body_key: BODY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}

/// 🕹️ The selection lane: the picked copies and, while the transform tool is armed, a gizmo that moves and rotates them.
pub fn selection_json(document: &Nest3dSnapshot, config: &Nest3dConfig, selection: &[String]) -> String {
    let bins = crate::scene::bins(document);
    let bodies = crate::scene::bodies_selected(document, &document.placements, selection);
    selection_for_projection(document, config, selection, PointerHover::default(), &bins, &bodies)
}

#[derive(Clone, Copy, Default)]
pub(crate) struct PointerHover<'a> {
    pub ids: &'a [String],
    pub source: Option<Option<&'a str>>,
}

fn projected_pivot(bodies: &[Body], selection: &[String]) -> Option<V3> {
    let ids: BTreeSet<&str> = selection.iter().map(String::as_str).collect();
    let mut centres = [([0.0; 3], 0_u32); 2];
    for body in bodies.iter().filter(|body| ids.contains(body.id.as_str())) {
        let (sum, count) = &mut centres[usize::from(body.staged)];
        let centre = body.centre();
        for axis in 0..3 {
            sum[axis] += centre[axis];
        }
        *count += 1;
    }
    let visible: usize = centres.iter().map(|(_, count)| *count as usize).sum();
    let selected = ids.iter().filter(|id| crate::scene::parse_key(id).is_some()).count();
    if selected != visible { return None; }
    centres.into_iter().find(|(_, count)| *count != 0).map(|(sum, count)| sum.map(|coordinate| coordinate / f64::from(count)))
}

fn selection_for_projection(document: &Nest3dSnapshot, config: &Nest3dConfig, selection: &[String], hover: PointerHover<'_>, bins: &[Bin], bodies: &[Body]) -> String {
    let container = if let [id] = selection { id.strip_prefix("container:").and_then(|id| document.container(id)) } else { None };
    let target = if config.active_tool == tools::transform::TOOL_ID && !selection.is_empty() {
        let point = match container {
            Some(container) => bins.iter().find(|bin| bin.container_id == container.id).map(|bin| bin.max),
            None => projected_pivot(bodies, selection),
        };
        point.map(|point| point.map(|coordinate| coordinate * UNIT).to_vec())
    } else {
        None
    };
    let mut lane = json!({
        "method": "rectangle",
        "mode": "replace",
        "ids": selection.to_vec(),
        "transformMode": "transform",
        "gumballActive": target.is_some(),
        "gumballLiveDispatch": true,
        "gumballCumulative": true,
        "gumballHoldOnGrab": true,
        "gumballTarget": target,
        "gumballConfig": { "moveAxes": true, "movePlanes": true, "rotate": container.is_none(), "scaleAxes": false, "scalePlanes": false, "scaleUniform": false }
    });
    if let Some(fields) = lane.as_object_mut() {
        if !hover.ids.is_empty() {
            fields.insert("hoveredId", json!(hover.ids.first().map(String::as_str)));
            fields.insert("hoveredIds", json!(hover.ids.to_vec()));
        }
        if let Some(source) = hover.source { fields.insert("hoverSourceWindowId", json!(source)); }
    }
    semio_framework_pack_json::to_string(&lane)
}

/// 🖼️ The scene of the document, or of the running preview, under this pane's camera.
pub fn render(document: &Nest3dSnapshot, config: &Nest3dConfig, marks: &Marks<'_>, selection: &[String], locale: Locale) -> UiAssemblyResult<BuiltNode> {
    render_with_hover(document, config, marks, selection, locale, PointerHover::default())
}

pub(crate) fn render_with_hover(document: &Nest3dSnapshot, config: &Nest3dConfig, marks: &Marks<'_>, selection: &[String], locale: Locale, hover: PointerHover<'_>) -> UiAssemblyResult<BuiltNode> {
    render_with_child_capture(document, config, marks, selection, locale, hover, None)
}

pub(crate) fn render_with_child_capture(document: &Nest3dSnapshot, config: &Nest3dConfig, marks: &Marks<'_>, selection: &[String], locale: Locale, hover: PointerHover<'_>, children: Option<&crate::scene::ViewerChildMeshes>) -> UiAssemblyResult<BuiltNode> {
    let mut scene = world_with_projection(document, marks, children, |bounds, bins, bodies| (
        orbit_for_extent(config, || bounds),
        selection_for_projection(document, config, selection, hover, bins, bodies),
    ));
    scene.domain_id = Some(DOMAIN.into());
    scene.domain_granularity_id = Some("instance".into());
    scene.interaction_json = Some(semio_framework_pack_json::to_string(&json!({ "activeUtility": "transform" })));
    let missing = children.is_some_and(|children| document.parts.iter().any(|part| matches!(&part.shape, crate::schema::snapshot::Shape3d::MeshChild { .. }) && !children.parts.contains_key(&part.id)) || document.containers.iter().any(|container| matches!(&container.shape, crate::schema::snapshot::ContainerShape3d::MeshChild { .. }) && !children.containers.contains_key(&container.id)));
    let title = if missing { semio_plugin::surface_name(locale, "Packing layout — linked geometry unavailable", "Packanordnung — verknüpfte Geometrie nicht verfügbar") } else { semio_plugin::surface_name(locale, "Packing layout", "Packanordnung") };
    semio_plugin::scene_surface(WINDOW, semio_ui_contract::SurfaceKind::World3d, &scene, title, None)
}

#[cfg(test)]
mod hover_tests {
    use super::*;

    #[test]
    fn selection_lane_echoes_the_semantic_pointer_and_source() {
        let document = Nest3dSnapshot::default();
        let config = Nest3dConfig::default();
        let ids = ["container:target".to_owned()];
        let hover = PointerHover { ids: &ids, source: Some(Some("layout-a")) };
        let read = |hover| {
            let json = selection_for_projection(&document, &config, &[], hover, &[], &[]);
            semio_framework_pack_json::from_json_str::<semio_framework_pack_json::Value>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
        };
        let echo = read(hover);
        assert_eq!(echo["hoveredId"].as_str(), Some("container:target"));
        assert_eq!(echo["hoveredIds"], json!(["container:target"]));
        assert_eq!(echo["hoverSourceWindowId"].as_str(), Some("layout-a"));
        assert_eq!(read(PointerHover::default())["hoveredId"].as_str(), None);
    }
    #[test]
    fn gizmo_follows_the_rendered_waiting_drag_and_is_hidden_in_load_playback() {
        use crate::schema::snapshot::{Part3d, PlacementKey, Shape3d};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/live-gizmo.json")).unwrap();
        let kind = fixture["stockKind"].as_str().unwrap();
        let copy = fixture["copy"].as_u64().unwrap() as u32;
        let [width, depth, height]: [f64; 3] = serde_json::from_value(fixture["boxSize"].clone()).unwrap();
        let held: [f64; 3] = serde_json::from_value(fixture["heldAt"].clone()).unwrap();
        let centre: [f64; 3] = serde_json::from_value(fixture["visibleCentre"].clone()).unwrap();
        let key = PlacementKey { part_id: kind.into(), copy };
        let ids = [crate::scene::key_id(&key)];
        let document = Nest3dSnapshot { parts: vec![Part3d { id: kind.into(), quantity: 1, shape: Shape3d::Box { width, depth, height }, ..Default::default() }], ..Default::default() };
        let config = Nest3dConfig { active_tool: tools::transform::TOOL_ID.into(), ..Default::default() };
        let mut marks = Marks { selected: ids.iter().cloned().collect(), waiting_drag: [(key, held)].into_iter().collect(), ..Default::default() };
    let check = |marks: &Marks<'_>, expected| {
            world_with_projection(&document, marks, None, |_, bins, bodies| {
                let text = selection_for_projection(&document, &config, &ids, PointerHover::default(), bins, bodies);
                let lane: semio_framework_pack_json::Value = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
                assert_eq!(lane["gumballTarget"], expected);
                (Default::default(), text)
            });
        };
        check(&marks, json!(centre.map(|coordinate| coordinate * UNIT).to_vec()));
        marks.waiting_drag.values_mut().for_each(|point| point[0] += 1500.0);
        let (_, far) = crate::scene::paint::frame_extent(&document, &[], &marks, None);
        assert_eq!(far[0], held[0] + width + 1500.0);
        marks.load_step = 1;
        check(&marks, json!(null));
        assert_eq!(crate::scene::paint::frame_extent(&document, &[], &marks, None).1[0], 1000.0);
    }

    #[test]
    fn linked_target_without_child_capture_hides_the_handle() {
        use crate::schema::snapshot::{Container3d, ContainerShape3d};
        let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let document = Nest3dSnapshot {
            containers: vec![
                Container3d { id: "linked".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child, scale: [1.0; 3] }, ..Default::default() },
                Container3d { id: "primitive".into(), quantity: 1, ..Default::default() },
            ],
            ..Default::default()
        };
        let config = Nest3dConfig { active_tool: tools::transform::TOOL_ID.into(), ..Default::default() };
        let bins = crate::scene::bins(&document);
        let read = |ids: &[String]| {
            let data = selection_for_projection(&document, &config, ids, PointerHover::default(), &bins, &[]);
            semio_framework_pack_json::from_json_str::<semio_framework_pack_json::Value>(&data, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
        };
        let linked = read(&["container:linked".into()]);
        assert_eq!(linked["ids"], json!(["container:linked"]));
        assert_eq!(linked["gumballActive"], json!(false));
        assert_eq!(read(&["container:primitive".into()])["gumballActive"], json!(true));
    }

}

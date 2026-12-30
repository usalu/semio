
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityCommon, DwgEntityMode, DwgLineEntity};

fn held_style() -> DwgCanvasStyle {
    DwgCanvasStyle { dark: Some(false), lineweights: false, zoom: 1.0, detail: false }
}

fn held_snapshot(count: u64) -> super::super::DwgSnapshot {
    let mut snapshot = super::super::DwgSnapshot::default();
    for handle in 1..=count {
        let common = DwgEntityCommon { mode: DwgEntityMode::ModelSpace, ..Default::default() };
        let line = DwgLineEntity { common, start: vec![handle as f64, 0.0, 0.0], end: vec![handle as f64, 4.0, 0.0], thickness: 0.0, extrusion: vec![0.0, 0.0, 1.0] };
        snapshot.drawing.objects.push(DwgLogicalObject { handle, body: Some(DwgLogicalObjectBody::Entity(DwgEntityBody::Line(line))), ..Default::default() });
    }
    snapshot
}

fn held_scene(count: u64) -> Rc<DwgScene> {
    let snapshot = held_snapshot(count);
    super::super::pinned(Some([42; 32]), || super::super::scene(&snapshot, 0))
}

fn held_content_pushed(picture: &DwgPicture) -> Option<String> {
    fn text(node: &BuiltNode, out: &mut String) {
        if let semio_plugin::Component::Text(leaf) = &node.component { out.push_str(&leaf.packed_payload()); }
        for child in node.children.iter() { text(child, out); }
    }
    let support = semio_plugin::TreeWindowRequest { body_key: "body".into(), node_key: "framework.resource.scene.v1".into(), open: None, offset: 1, rows: 0 };
    let asks = [support];
    let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: "body", requests: &asks };
    let scene = Canvas2dScene::base(0.0, 0.0, 1.0, String::new());
    let surface = semio_plugin::canvas_manifest_surface("scene", scene, picture.manifest(), "Drawing", Some(&requests)).unwrap();
    let result = surface.children.iter().find(|node| node.key.as_str() == "framework.scene.content").map(|node| { let mut out = String::new(); text(node, &mut out); out });
    result
}

#[test]
fn held_picture_retires_fresh_content_when_unchanged() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = held_scene(512);
    let mut picture = DwgPicture::default();
    let head = "{\"id\":\"meta\",\"role\":\"meta\"}".to_string();
    picture.update(&scene, held_style(), &[], head.clone(), &[]).unwrap();
    assert!(picture.groups.len() > 1);
    assert!(!scene.items_of(7).is_empty());
    assert!(held_content_pushed(&picture).is_some_and(|body| body.contains("meta")));
    let lane = picture.manifest().lane().to_owned();
    let inline = picture.manifest().inline();
    let census = picture.manifest().census();
    let scans = picture.order_scans;
    picture.update(&scene, held_style(), &[], head.clone(), &[]).unwrap();
    assert_eq!(picture.order_scans, scans);
    assert_eq!(picture.manifest().census(), census);
    assert_eq!(picture.manifest().lane(), lane);
    assert_eq!(picture.manifest().inline(), inline);
    assert!(held_content_pushed(&picture).is_none());

    picture.update(&scene, held_style(), &[], head.clone(), &[7]).unwrap();
    assert_eq!(picture.order_scans, scans);
    assert!(picture.manifest().inline().contains("\"selectionIds\":[\"7\"]"));
    assert!(held_content_pushed(&picture).is_some_and(|body| body.contains("selectionIds")));
    picture.update(&scene, held_style(), &[], head, &[7]).unwrap();
    assert_eq!(picture.order_scans, scans);
    assert!(held_content_pushed(&picture).is_none());

    let painted = picture.painted();
    let style = DwgCanvasStyle { dark: Some(true), ..held_style() };
    picture.update(&scene, style, &[], "{\"id\":\"meta\",\"role\":\"meta\"}".into(), &[7]).unwrap();
    assert!(picture.order_scans > scans);
    assert!(picture.painted() > painted);
    assert!(held_content_pushed(&picture).is_some());
}

#[test]
fn held_initial_empty_picture_is_not_perpetually_fresh() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = held_scene(0);
    let mut picture = DwgPicture::default();
    let head = "{\"id\":\"meta\",\"role\":\"meta\"}".to_string();
    picture.update(&scene, held_style(), &[], head.clone(), &[]).unwrap();
    assert_eq!(picture.manifest().groups(), 3);
    assert!(held_content_pushed(&picture).is_some());
    let census = picture.manifest().census();
    picture.update(&scene, held_style(), &[], head, &[]).unwrap();
    assert_eq!(picture.manifest().groups(), 3);
    assert_eq!(picture.manifest().census(), census);
    assert!(held_content_pushed(&picture).is_none());
}

#[test]
fn held_hidden_layers_repaint_and_match_fresh_manifest() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let scene = held_scene(512);
    assert!(super::super::changes(&scene).is_some());
    assert!(scene.items().iter().all(|item| item.layer_handle == 0));
    let mut picture = DwgPicture::default();
    let head = "{\"id\":\"meta\",\"role\":\"meta\"}".to_string();
    picture.update(&scene, held_style(), &[], head.clone(), &[]).unwrap();
    assert!(picture.manifest().inline().contains("pickId"));
    let before = picture.order_scans;
    picture.update(&scene, held_style(), &[0], head.clone(), &[]).unwrap();
    assert!(picture.order_scans > before);
    assert!(!picture.manifest().inline().contains("pickId"));
    let mut fresh = DwgPicture::default();
    fresh.update(&scene, held_style(), &[0], head, &[]).unwrap();
    assert_eq!(picture.manifest().inline(), fresh.manifest().inline());
}

#[test]
fn held_unknown_and_reordered_scenes_regroup_and_match_fresh_manifest() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let initial = held_scene(512);
    assert!(super::super::changes(&initial).is_some());
    let mut snapshot = held_snapshot(512);
    snapshot.drawing.objects.reverse();
    let reversed = Rc::new(DwgScene::build(&snapshot.drawing, &snapshot.header, semio_s_artifact_stdio_dwg_scene::DwgSpace::Model));
    assert!(super::super::changes(&reversed).is_none());
    let head = "{\"id\":\"meta\",\"role\":\"meta\"}".to_string();
    let mut picture = DwgPicture::default();
    picture.update(&initial, held_style(), &[], head.clone(), &[]).unwrap();
    let first: Vec<_> = picture.groups.iter().map(|group| group.first).collect();
    let before = picture.order_scans;
    picture.update(&reversed, held_style(), &[], head.clone(), &[]).unwrap();
    assert!(picture.order_scans > before);
    let reordered: Vec<_> = picture.groups.iter().map(|group| group.first).collect();
    assert_ne!(first, reordered);
    let mut fresh = DwgPicture::default();
    fresh.update(&reversed, held_style(), &[], head.clone(), &[]).unwrap();
    assert_eq!(picture.manifest().inline(), fresh.manifest().inline());
    assert_eq!(picture.manifest().lane(), fresh.manifest().lane());
    let scans = picture.order_scans;
    let census = picture.manifest().census();
    picture.update(&reversed, held_style(), &[], head, &[]).unwrap();
    assert!(picture.order_scans > scans);
    assert_eq!(picture.manifest().inline(), fresh.manifest().inline());
    assert_eq!(picture.manifest().lane(), fresh.manifest().lane());
    assert_eq!(picture.manifest().census(), census);
}

//! ⚓️ Unit tests of shell-dock; the work package moves the tests of its sources here.

#[test]
fn native_scene_support_respects_window_and_active_pages() {
    use semio_framework::{TreeWindowRequest, ViewModel, VIEW_CONTEXT_TREE_WINDOWS};
    use ui_contract::window_resource::{WindowResource, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️scene-support.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let window = case["window"].as_str().unwrap();
        let selected = case["selected"].as_str().unwrap();
        let body = "bim.world";
        let fill = case["fill"].as_str().unwrap();
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = Some(window.into());
        let resource = WindowResource::new(window, "surface/meshes/0", "scene").unwrap().request_key();
        if fill != "none" {
            for i in 0..VIEW_CONTEXT_TREE_WINDOWS {
                view.tree_windows.push(TreeWindowRequest { body_key: body.into(), node_key: if fill == "resources" { resource.clone() } else { format!("row-{i}") }, open: None, offset: 1, rows: 0 });
            }
        }
        let before = view.tree_windows.clone();
        let kind = match case["kind"].as_str().unwrap() { "world-3d" => semio_ui_declaration::ui::SurfaceKind::World3d, "canvas-2d" => semio_ui_declaration::ui::SurfaceKind::Canvas2d, _ => panic!("unknown scene kind") };
        let enabled = super::advertise_native_scene_resources(&mut view, selected, body, kind, false);
        assert_eq!(enabled, case["enabled"].as_bool().unwrap(), "{}", case["name"]);
        assert!(view.tree_windows.len() <= VIEW_CONTEXT_TREE_WINDOWS);
        let markers: Vec<_> = view.tree_windows.iter().filter(|row| row.node_key == WINDOW_RESOURCE_SCENE_SUPPORT_KEY).collect();
        assert_eq!(markers.len(), usize::from(enabled));
        if enabled { assert_eq!((&*markers[0].body_key, markers[0].open, markers[0].offset, markers[0].rows), (body, None, 0, 0)); }
        if fill == "resources" || window != selected || kind != semio_ui_declaration::ui::SurfaceKind::World3d { assert_eq!(view.tree_windows, before); }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_paint_body_advertises_that_it_receives_content() {
    use semio_framework::ViewModel;
    use ui_contract::window_resource::{WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("paint".into());
    assert!(super::advertise_native_scene_resources(&mut view, "paint", "raster.composite", semio_ui_declaration::ui::SurfaceKind::Paint2d, false));
    assert!(view.tree_windows.iter().any(|row| row.node_key == WINDOW_RESOURCE_SCENE_SUPPORT_KEY && row.offset == WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn denied_canvas_removes_an_existing_resource_advertisement() {
    use semio_framework::{TreeWindowRequest, ViewModel};
    use ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY;
    let mut view=ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id=Some("canvas".into());
    view.tree_windows.push(TreeWindowRequest { body_key:"drawing.play.composite".into(), node_key:WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open:None, offset:0, rows:0 });
    assert!(!super::advertise_native_scene_resources(&mut view,"canvas","drawing.play.composite",semio_ui_declaration::ui::SurfaceKind::Canvas2d,false));
    assert!(view.tree_windows.is_empty());
}

use super::*;

fn mesh_page(surface: &BuiltNode, prefix: &str) -> String {
    let lane = surface.children.iter().find(|child| child.key.as_str() == "framework.scene.world3d.meshes").unwrap();
    let page = lane.children.iter().find(|child| child.key.as_str().starts_with(prefix) && child.children.iter().next().is_some()).unwrap();
    page.key.as_str().into()
}

#[test]
fn ifc_viewport_publishes_the_requested_geometry_page() {
    let case: serde_json::Value = serde_json::from_str(include_str!("scene-resource-case.json")).unwrap();
    let body = case["body"].as_str().unwrap();
    let prefix = case["resourcePrefix"].as_str().unwrap();
    assert_eq!(MeshWindowKit::KIND_ID, body);
    let mut view = ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native);
    view.window_id = Some(case["window"].as_str().unwrap().into());
    assert!(WindowResourceRequests::scene(&view, body).is_none());
    view.tree_windows.push(semio_plugin::TreeWindowRequest { body_key: body.into(), node_key: case["support"].as_str().unwrap().into(), open: None, offset: 0, rows: 0 });
    let count = case["triangles"].as_u64().unwrap() as u32;
    let seed: [[f64; 3]; 3] = serde_json::from_value(case["vertices"].clone()).unwrap();
    let mesh = geometry::GeometryMesh {
        product: 16,
        representation: 14,
        label: "Paged wall".into(),
        vertices: (0..count).flat_map(|index| seed.map(|[x, y, z]| [x + 2. * f64::from(index), y, z])).collect(),
        triangles: (0..count).map(|index| [3 * index, 3 * index + 1, 3 * index + 2]).collect(),
        ..Default::default()
    };
    let scene = geometry::GeometryScene { meshes: vec![mesh], ..Default::default() };
    let first = render_scene(scene.clone(), None, view.locale, WindowResourceRequests::scene(&view, body).as_ref()).unwrap();
    let first_key = mesh_page(&first, prefix);
    let (resource, page) = first_key.rsplit_once('.').unwrap();
    assert_eq!(page, "1");
    let extent = resource.rsplit_once('.').unwrap().1.parse::<u64>().unwrap();
    assert!(extent > case["pageBytes"].as_u64().unwrap());
    view.tree_windows.push(semio_plugin::TreeWindowRequest { body_key: body.into(), node_key: resource.into(), open: None, offset: 2, rows: 1 });
    let second = render_scene(scene, None, view.locale, WindowResourceRequests::scene(&view, body).as_ref()).unwrap();
    assert_eq!(mesh_page(&second, prefix), format!("{resource}.2"));
}

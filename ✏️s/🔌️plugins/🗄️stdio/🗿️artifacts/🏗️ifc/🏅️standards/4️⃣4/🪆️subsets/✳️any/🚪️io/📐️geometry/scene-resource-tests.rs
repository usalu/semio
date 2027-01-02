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
    let first = render_scene(scene.clone(), None, view.locale, WindowResourceRequests::scene(&view, body).as_ref(), None, None).unwrap();
    let first_key = mesh_page(&first, prefix);
    let (resource, page) = first_key.rsplit_once('.').unwrap();
    assert_eq!(page, "1");
    let extent = resource.rsplit_once('.').unwrap().1.parse::<u64>().unwrap();
    assert!(extent > case["pageBytes"].as_u64().unwrap());
    view.tree_windows.push(semio_plugin::TreeWindowRequest { body_key: body.into(), node_key: resource.into(), open: None, offset: 2, rows: 1 });
    let second = render_scene(scene, None, view.locale, WindowResourceRequests::scene(&view, body).as_ref(), None, None).unwrap();
    assert_eq!(mesh_page(&second, prefix), format!("{resource}.2"));
}

#[test]
fn mounted_scene_origin_requires_committed_snapshot_and_original_source(){
 use semio_plugin::{AppRenderOperationContext,ArtifactView,ChildContentView,HistoryView};
 use semio_plugin::artifact_app_laws::OriginalWorkFixture;
 use semio_framework_value::RetainedCloneGrant;
 let snapshot=IfcSnapshot::default();let foreign=IfcSnapshot::default();let history=HistoryView::empty();let operation=AppRenderOperationContext{app_instance_id:17,base_revision:semio_framework_job::RevisionId(4),generation:semio_framework_job::Generation(3),canonical_base_revision:[7;32],mounted_policy:semio_plugin::artifact_app_laws::fixture_mounted_policy()};
 let view=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(&snapshot,&history,ChildContentView::EMPTY,operation,"source",None)).with_committed_render_snapshot(Some(9));
 let uncommitted=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(&snapshot,&history,ChildContentView::EMPTY,operation,"source",None));let changed=semio_framework_async::poll::resolve_ready(ArtifactView::with_render_context(&snapshot,&history,ChildContentView::EMPTY,AppRenderOperationContext{canonical_base_revision:[8;32],..operation},"source",None)).with_committed_render_snapshot(Some(9));
 let grant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut caller=OriginalWorkFixture::new();let mut other=OriginalWorkFixture::new();
 let proof=caller.work_turn(grant,8192,|cx|{assert!(IfcSceneRenderProvenance::capture(&uncommitted,cx).is_none());Ok(IfcSceneRenderProvenance::capture(&view,cx))}).unwrap().expect("actual committed render source");
 caller.work_turn(grant,8192,|cx|{assert!(proof.valid(&snapshot,&view,cx));assert!(!proof.valid(&foreign,&view,cx));assert!(!proof.valid(&snapshot,&changed,cx));Ok(())}).unwrap();
 other.work_turn(grant,8192,|cx|{assert!(!proof.valid(&snapshot,&view,cx));Ok(())}).unwrap();drop(proof);caller.finish();other.finish();
}

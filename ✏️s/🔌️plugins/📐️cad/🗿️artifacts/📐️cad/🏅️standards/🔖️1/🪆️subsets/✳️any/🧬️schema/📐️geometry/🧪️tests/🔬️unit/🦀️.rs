use super::*;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_test_fixtures::fixture_path;

fn mesh_triangle_area(mesh: &MeshData, triangle_index: usize) -> f32 {
    let i0 = mesh.indices[triangle_index * 3] as usize;
    let i1 = mesh.indices[triangle_index * 3 + 1] as usize;
    let i2 = mesh.indices[triangle_index * 3 + 2] as usize;
    let p0 = [mesh.positions[i0 * 3], mesh.positions[i0 * 3 + 1], mesh.positions[i0 * 3 + 2]];
    let p1 = [mesh.positions[i1 * 3], mesh.positions[i1 * 3 + 1], mesh.positions[i1 * 3 + 2]];
    let p2 = [mesh.positions[i2 * 3], mesh.positions[i2 * 3 + 1], mesh.positions[i2 * 3 + 2]];
    let e0 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e1 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let cross = [e0[1] * e1[2] - e0[2] * e1[1], e0[2] * e1[0] - e0[0] * e1[2], e0[0] * e1[1] - e0[1] * e1[0]];
    0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
}

#[semio_framework_async_macros::async_test]
async fn forest_wire_chains_reversed_edges_by_vertex_id() {
    let source = std::fs::read_to_string(fixture_path!("../../../📚️examples/🖼️assets/🎮️play/🔣️.json")).expect("../../../📚️examples/🖼️assets/🎮️play/🔣️.json").leak();
    let root: semio_framework_pack_json::Value = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let geometry_value = root.pointer("/models/0/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let edges = edge_map(&geometry);
    let wire = geometry.wires.iter().find(|wire| wire.id == "hexagonal-cut-concrete-forest-left-wire-103").expect("wire");
    let chain = wire_vertex_chain(wire, &edges);
    assert_eq!(
        chain,
        vec![
            "hexagonal-cut-concrete-forest-left-vertex-84".to_string(),
            "hexagonal-cut-concrete-forest-left-vertex-96".to_string(),
            "hexagonal-cut-concrete-forest-left-vertex-94".to_string(),
            "hexagonal-cut-concrete-forest-left-vertex-83".to_string(),
            "hexagonal-cut-concrete-forest-left-vertex-84".to_string(),
        ]
    );
}

#[semio_framework_async_macros::async_test]
async fn forest_shape_geometry_imports_solid_handle() {
    let source = std::fs::read_to_string(fixture_path!("../../../📚️examples/🖼️assets/🎮️play/🔣️.json")).expect("../../../📚️examples/🖼️assets/🎮️play/🔣️.json").leak();
    let root: semio_framework_pack_json::Value = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let geometry_value = root.pointer("/models/0/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let objects: Vec<DslValue> = root.pointer("/models/0/model/objects").and_then(|value| value.as_array()).map(|entries| entries.iter().map(semio_framework_pack_json::to_dsl_value).collect()).unwrap_or_default();
    let mut kernel = Brep::new();
    let imported = objects_from_host_snapshot_model(&mut kernel, &objects, &geometry);
    assert_eq!(imported.len(), 1);
    assert!(imported[0].solid_handle.is_some());
    let mesh = tessellate_geometry_handle(&mut kernel, imported[0].solid_handle.as_ref().expect("handle"), "solid").expect("mesh");
    assert!(mesh.positions.len() > 12);
    assert!(mesh.edge_positions.len() >= 6);
    assert_eq!(mesh.edge_positions.len() % 6, 0);
    for triangle_index in 0..mesh.triangle_count() {
        assert!(mesh_triangle_area(&mesh, triangle_index) > 1e-10, "triangle {triangle_index} is degenerate");
    }

    let transfer = kernel.tessellate(&GeometryHandle(imported[0].solid_handle.clone().expect("handle")), 0.1).expect("export mesh");
    let positions = transfer.position.as_chunks::<3>().0;
    let point = |index: u32| positions[index as usize].map(|coordinate| if coordinate == 0.0 { 0 } else { coordinate.to_bits() });
    let mut shared_edges = HashMap::<_, (usize, i32)>::new();
    for &[a, b, c] in transfer.index.as_chunks::<3>().0 {
        for (start, end) in [(point(a), point(b)), (point(b), point(c)), (point(c), point(a))] {
            assert_ne!(start, end);
            let uses = shared_edges.entry((start.min(end), start.max(end))).or_default();
            uses.0 += 1;
            uses.1 += if start < end { 1 } else { -1 };
        }
    }
    assert_eq!(transfer.index.len() / 3, 138);
    assert_eq!(shared_edges.len(), 207);
    assert!(shared_edges.values().all(|uses| *uses == (2, 0)), "every shared edge must have two opposite uses");
}

#[semio_framework_async_macros::async_test]
async fn forest_energy_surface_tessellates_at_authored_height() {
    let source = std::fs::read_to_string(fixture_path!("../../../📚️examples/🖼️assets/🎮️play/🔣️.json")).expect("../../../📚️examples/🖼️assets/🎮️play/🔣️.json").leak();
    let root: semio_framework_pack_json::Value = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let geometry_value = root.pointer("/models/2/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let objects: Vec<DslValue> = root.pointer("/models/2/model/objects").and_then(|value| value.as_array()).map(|entries| entries.iter().map(semio_framework_pack_json::to_dsl_value).collect()).unwrap_or_default();
    let mut kernel = Brep::new();
    let imported = objects_from_host_snapshot_model(&mut kernel, &objects, &geometry);
    assert_eq!(imported.len(), 1);
    assert!(imported[0].solid_handle.is_some(), "energy face handle");
    let handle_id = imported[0].solid_handle.as_ref().expect("handle");
    let mesh = tessellate_geometry_handle(&mut kernel, handle_id, "surface").expect("surface mesh");
    let min_z = mesh.positions.as_chunks::<3>().0.iter().map(|vertex| vertex[2]).fold(f32::INFINITY, f32::min);
    let max_z = mesh.positions.as_chunks::<3>().0.iter().map(|vertex| vertex[2]).fold(f32::NEG_INFINITY, f32::max);
    assert!(min_z > 2.5, "energy surface min z {min_z}");
    assert!(max_z < 3.5, "energy surface max z {max_z}");
}

#[semio_framework_async_macros::async_test]
async fn forest_structure_surface_tessellates_at_authored_height() {
    let source = std::fs::read_to_string(fixture_path!("../../../📚️examples/🖼️assets/🎮️play/🔣️.json")).expect("../../../📚️examples/🖼️assets/🎮️play/🔣️.json").leak();
    let root: semio_framework_pack_json::Value = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let geometry_value = root.pointer("/models/3/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let objects: Vec<DslValue> = root.pointer("/models/3/model/objects").and_then(|value| value.as_array()).map(|entries| entries.iter().map(semio_framework_pack_json::to_dsl_value).collect()).unwrap_or_default();
    let mut kernel = Brep::new();
    let imported = objects_from_host_snapshot_model(&mut kernel, &objects, &geometry);
    let slab = imported.iter().find(|object| object.primitives.iter().any(|primitive| primitive.kind == "surface")).expect("surface object");
    let mesh = tessellate_geometry_handle(&mut kernel, slab.solid_handle.as_ref().expect("handle"), "surface").expect("surface mesh");
    let min_z = mesh.positions.as_chunks::<3>().0.iter().map(|vertex| vertex[2]).fold(f32::INFINITY, f32::min);
    assert!(min_z > 2.5, "structure slab min z {min_z}");
}

#[semio_framework_async_macros::async_test]
async fn forest_structure_curve_wires_tessellate_as_centerlines() {
    let source = std::fs::read_to_string(fixture_path!("../../../📚️examples/🖼️assets/🎮️play/🔣️.json")).expect("../../../📚️examples/🖼️assets/🎮️play/🔣️.json").leak();
    let root: semio_framework_pack_json::Value = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let geometry_value = root.pointer("/models/3/model/geometry").map(semio_framework_pack_json::to_dsl_value);
    let geometry = parse_geometry(geometry_value.as_ref());
    let objects: Vec<DslValue> = root.pointer("/models/3/model/objects").and_then(|value| value.as_array()).map(|entries| entries.iter().map(semio_framework_pack_json::to_dsl_value).collect()).unwrap_or_default();
    let mut kernel = Brep::new();
    let imported = objects_from_host_snapshot_model(&mut kernel, &objects, &geometry);
    assert!(!imported.is_empty());
    let curve_object = imported.iter().find(|object| object.primitives.iter().any(|primitive| primitive.kind == "curve")).expect("curve object");
    let handle = curve_object.solid_handle.as_ref().expect("curve handle");
    let mesh = tessellate_geometry_handle(&mut kernel, handle, "curve").expect("curve mesh");
    assert!(mesh.edge_positions.len() >= 6);
    assert_eq!(mesh.edge_positions.len() % 6, 0);
    assert!(mesh.indices.is_empty());
}

//#region 🧪️ModelBridgeLaws
#[semio_framework_async_macros::async_test]
async fn cad_object_model_element_round_trip_preserves_identity_placement_and_geometry() {
    let object = CadObject {
        id: "object-7".into(),
        label: CadObjectName::literal("U7"),
        typology: "building.building.column".into(),
        visible: false,
        locked: true,
        origin: [1.5, -2.25, 3.0],
        orientation: Some([0.0, 0.707, 0.0, 0.707]),
        scale: Some([1.0, 2.0, 1.0]),
        mesh_url: None,
        extent: Some([0.5, 0.5, 3.0]),
        solid_handle: Some("brep-handle-42".into()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: "brep-handle-42".into(), kind: "solid".into() }],
        styling: Default::default(),
    };
    let element = model_element_from_cad_object(&object);
    assert_eq!(element.id, object.id);
    assert_eq!(element.geometry, GeometryRef::Brep { brep_id: "brep-handle-42".into() });
    let restored = cad_object_from_model_element(&element);
    assert_eq!(restored.id, object.id);
    assert_eq!(restored.typology, object.typology, "typology round-trips through ElementClass::Other");
    assert_eq!(restored.origin, object.origin);
    assert_eq!(restored.orientation, object.orientation);
    assert_eq!(restored.scale, object.scale);
    assert_eq!(restored.solid_handle, object.solid_handle);
}

#[semio_framework_async_macros::async_test]
async fn cad_object_names_round_trip_language_neutrally() {
    let names = [
        CadObjectName::literal("U2"),
        CadObjectName::Interaction { interaction_id: "building.building.placeBeam".into(), ordinal: 3, part: Some(2) },
        CadObjectName::Interaction { interaction_id: "primitive.box".into(), ordinal: 1, part: None },
        CadObjectName::Typology { ordinal: Some(4) },
        CadObjectName::Typology { ordinal: None },
    ];
    for name in names {
        let object = CadObject { id: "object-n".into(), label: name.clone(), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, extent: None, solid_handle: None, primitives: Vec::new(), styling: Default::default() };
        let element = model_element_from_cad_object(&object);
        let typed = matches!(name, CadObjectName::Literal { .. });
        assert_eq!(element.psets[0].properties.iter().any(|property| property.key == "label"), typed, "only a typed name is stored as text: {name:?}");
        assert_eq!(cad_object_from_model_element(&element).label, name);
    }
}

#[semio_framework_async_macros::async_test]
async fn semio_model_snapshot_from_objects_round_trips_via_objects_from_model_snapshot() {
    let objects = vec![
        CadObject {
            id: "object-a".into(),
            label: CadObjectName::literal("A"),
            typology: "spatial.shape.primitive.box".into(),
            visible: true,
            locked: false,
            origin: [0.0, 0.0, 0.0],
            orientation: None,
            scale: None,
            mesh_url: None,
            extent: None,
            solid_handle: Some("h1".into()),
            primitives: Vec::new(),
            styling: Default::default(),
        },
        CadObject {
            id: "object-b".into(),
            label: CadObjectName::literal("B"),
            typology: "building.building.slab".into(),
            visible: true,
            locked: false,
            origin: [1.0, 2.0, 3.0],
            orientation: None,
            scale: None,
            mesh_url: None,
            extent: None,
            solid_handle: None,
            primitives: Vec::new(),
            styling: Default::default(),
        },
    ];
    let model = semio_model_snapshot_from_objects(&objects);
    assert_eq!(model.elements.len(), 2);
    let restored = objects_from_model_snapshot(&model);
    assert_eq!(restored.len(), 2);
    assert_eq!(restored[0].id, "object-a");
    assert_eq!(restored[0].typology, "spatial.shape.primitive.box");
    assert_eq!(restored[0].solid_handle, Some("h1".into()));
    assert_eq!(restored[1].id, "object-b");
    assert_eq!(restored[1].solid_handle, None);
}
//#endregion 🧪️ModelBridgeLaws

use super::*;
use semio_framework_3d_brep_engine::Brep;

//#region 🔖️SemioMeshBridge
#[semio_framework_async_macros::async_test]
async fn export_solids_as_obj_uses_real_stdio_mesh_codec_not_hand_rolled_bytes() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_OBJ, "box").expect("obj export");
    let DslValue::String(text) = export.data else { panic!("expected text data") };
    let vertex_lines = text.lines().filter(|l| l.starts_with("v ")).count();
    let face_lines = text.lines().filter(|l| l.starts_with("f ")).count();
    assert!(vertex_lines >= 8, "expected real OBJ vertices, got {vertex_lines} in {text:?}");
    assert!(face_lines >= 12, "expected real OBJ faces, got {face_lines}");
    assert_eq!(export.mime_type, cad_solid_export_mime_type(CAD_SOLID_EXPORT_DIALECT_OBJ).unwrap());
    assert!(export.encoding.is_none());
}

#[semio_framework_async_macros::async_test]
async fn export_solids_as_stl_uses_real_stdio_mesh_codec() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_STL, "box").expect("stl export");
    let DslValue::String(encoded) = export.data else { panic!("expected base64 text data") };
    assert_eq!(export.encoding.as_deref(), Some("base64"));
    let bytes = base64_codec::base64_standard_decode(&encoded).expect("valid base64");
    assert!(bytes.len() > 84, "expected a real binary STL body, got {} bytes", bytes.len());
    let triangle_count = u32::from_le_bytes(bytes[80..84].try_into().unwrap());
    assert!(triangle_count >= 12, "expected a real box's 12+ triangles, got {triangle_count}");
    assert_eq!(bytes.len(), 84 + (triangle_count as usize) * 50);
}

#[semio_framework_async_macros::async_test]
async fn export_solids_as_obj_none_for_a_solid_that_fails_to_tessellate() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let _ = kernel.dispose(&solid);
    assert!(export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_OBJ, "gone").is_none());
}
//#endregion 🔖️SemioMeshBridge

//#region 🔖️SemioBrepBridge
#[semio_framework_async_macros::async_test]
async fn export_solids_as_step_round_trips_through_real_semio_brep_bridge() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
    let original_volume = kernel.volume(&solid).expect("volume");
    assert!((original_volume - 24.0).abs() < 1e-6, "box volume sanity: {original_volume}");

    let kernel_text = semio_s_artifact_stdio_step::geometry::export_step(&kernel, std::slice::from_ref(&solid)).expect("kernel step export");
    let original_brep = semio_brep_snapshot_from_step_text(&kernel_text).expect("semio/brep from kernel step");

    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_STEP, "box").expect("step export");
    let DslValue::String(step_text) = export.data else { panic!("expected text data") };
    assert!(step_text.starts_with("ISO-10303-21;"), "real Part-21 header expected, got {step_text:?}");
    assert!(step_text.contains("MANIFOLD_SOLID_BREP") || step_text.contains("ADVANCED_BREP_SHAPE_REPRESENTATION"), "expected real AP214 brep entities");

    let reimported_brep = semio_brep_snapshot_from_step_text(&step_text).expect("reimport via semio/brep bridge");
    assert_eq!(reimported_brep.solids.len(), original_brep.solids.len(), "solid count geometry-equivalence");
    assert_eq!(reimported_brep.faces.len(), original_brep.faces.len(), "face count geometry-equivalence");
    assert_eq!(reimported_brep.vertices.len(), original_brep.vertices.len(), "vertex count geometry-equivalence");

    fn vertex_bounds(points: impl Iterator<Item = [f64; 3]>) -> ([f64; 3], [f64; 3]) {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for p in points {
            for axis in 0..3 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
        (min, max)
    }
    let (brep_min, brep_max) = vertex_bounds(reimported_brep.vertices.iter().map(|v| [v.point.x, v.point.y, v.point.z]));
    for axis in 0..3 {
        assert!(brep_max[axis] > brep_min[axis], "reimported brep must carry real spatial extent on axis {axis}, got min {:?} max {:?}", brep_min, brep_max);
    }

    let mesh_snapshot = semio_mesh_snapshot_from_solids(&mut kernel, std::slice::from_ref(&solid), 0.1).expect("tessellate the same solid the reimported brep describes into a real semio/mesh snapshot");
    let mesh_positions: Vec<[f64; 3]> = mesh_snapshot.meshes.iter().flat_map(|m| m.primitives.iter()).flat_map(|p| p.positions.iter()).map(|p| [p.x, p.y, p.z]).collect();
    assert!(!mesh_positions.is_empty(), "expected real tessellated mesh positions, not an empty semio/mesh snapshot");
    let (mesh_min, mesh_max) = vertex_bounds(mesh_positions.iter().copied());
    for axis in 0..3 {
        assert!((mesh_min[axis] - brep_min[axis]).abs() < 1e-6, "semio/mesh vs reimported semio/brep bounding-box MIN mismatch on axis {axis}: mesh {} vs brep {}", mesh_min[axis], brep_min[axis]);
        assert!((mesh_max[axis] - brep_max[axis]).abs() < 1e-6, "semio/mesh vs reimported semio/brep bounding-box MAX mismatch on axis {axis}: mesh {} vs brep {}", mesh_max[axis], brep_max[axis]);
    }

    let gltf = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&mesh_snapshot)).expect("real semio/mesh -> gltf codec must succeed on a real tessellated box");
    assert_eq!(gltf.document.meshes.len(), 1, "expected exactly one gltf mesh for one solid");
    assert_eq!(gltf.buffers.len(), 1, "expected one packed geometry buffer");
    let position_accessor = gltf.document.accessors.first().expect("POSITION accessor must exist");
    assert_eq!(position_accessor.count, mesh_positions.len(), "gltf POSITION accessor count must match the semio/mesh vertex count");
    let buffer_view = &gltf.document.buffer_views[position_accessor.buffer_view.expect("POSITION accessor must reference a bufferView")];
    let raw = &gltf.buffers[0][buffer_view.byte_offset..buffer_view.byte_offset + buffer_view.byte_length];
    let decoded_positions: Vec<[f64; 3]> =
        raw.chunks_exact(12).map(|triple| [f32::from_le_bytes(triple[0..4].try_into().unwrap()) as f64, f32::from_le_bytes(triple[4..8].try_into().unwrap()) as f64, f32::from_le_bytes(triple[8..12].try_into().unwrap()) as f64]).collect();
    assert_eq!(decoded_positions.len(), mesh_positions.len(), "decoded gltf buffer must carry exactly the semio/mesh vertex count");
    let (gltf_min, gltf_max) = vertex_bounds(decoded_positions.into_iter());
    for axis in 0..3 {
        assert!((gltf_min[axis] - brep_min[axis]).abs() < 1e-4, "final .gltf bytes vs reimported semio/brep bounding-box MIN mismatch on axis {axis}: gltf {} vs brep {}", gltf_min[axis], brep_min[axis]);
        assert!((gltf_max[axis] - brep_max[axis]).abs() < 1e-4, "final .gltf bytes vs reimported semio/brep bounding-box MAX mismatch on axis {axis}: gltf {} vs brep {}", gltf_max[axis], brep_max[axis]);
    }
}

#[semio_framework_async_macros::async_test]
async fn semio_brep_snapshot_from_step_text_carries_real_topology() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
    let step_text = semio_s_artifact_stdio_step::geometry::export_step(&kernel, std::slice::from_ref(&solid)).expect("kernel step export");
    let brep = semio_brep_snapshot_from_step_text(&step_text).expect("semio/brep from step");
    assert!(!brep.solids.is_empty(), "expected at least one real BrepSolid");
    assert!(!brep.faces.is_empty(), "expected real BrepFaces, not an empty shell");
    assert!(!brep.vertices.is_empty(), "expected real BrepVertexes");
    let round_tripped = step_text_from_semio_brep_snapshot(&brep).expect("semio/brep to step");
    assert!(round_tripped.starts_with("ISO-10303-21;"));
}

#[semio_framework_async_macros::async_test]
async fn repair_step_trailing_comma_before_close_paren_is_quote_aware() {
    assert_eq!(repair_step_trailing_comma_before_close_paren("(#1,)"), "(#1)");
    assert_eq!(repair_step_trailing_comma_before_close_paren("(#1, #2,)"), "(#1, #2)");
    assert_eq!(repair_step_trailing_comma_before_close_paren("()"), "()");
    assert_eq!(repair_step_trailing_comma_before_close_paren("('weird,)name', #1)"), "('weird,)name', #1)");
}
//#endregion 🔖️SemioBrepBridge

//#region 🔖️MeshToDocument
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
const MESH_IMPORT_FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🚪️io/📥️mesh-import/🔣️.json");

fn fixture_numbers(value: &semio_framework_pack_json::Value, key: &str) -> Vec<f64> {
    value.get(key).and_then(semio_framework_pack_json::Value::as_array).expect(key).iter().map(|number| number.as_f64().expect("number")).collect()
}

fn fixture_mesh(case: &semio_framework_pack_json::Value) -> semio_plugin::MeshData {
    semio_plugin::MeshData { positions: fixture_numbers(case, "positions").into_iter().map(|value| value as f32).collect(), indices: fixture_numbers(case, "indices").into_iter().map(|value| value as u32).collect(), ..Default::default() }
}

/// 🔄️ Every fixture mesh converts into one object whose extent and kernel volume equal the independently computed values, and is minted as a shape-model child; every malformed mesh is refused with its named code.
#[semio_framework_async_macros::async_test]
async fn cad_document_from_mesh_really_converts_the_mesh_fixture_cases() {
    let fixture = semio_framework_pack_json::parse(MESH_IMPORT_FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mesh import fixture");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    assert!(cases.len() >= 7);
    let empty_shape = semio_s_artifact_cad_cad_model::snapshot::cad_empty_pane_child(semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape);
    for case in cases {
        let name = case.get("name").and_then(semio_framework_pack_json::Value::as_str).expect("name");
        let expect = case.get("expect").expect("expect");
        let mesh = fixture_mesh(case);
        if let Some(code) = expect.get("refusal").and_then(semio_framework_pack_json::Value::as_str) {
            let refused = cad_document_from_mesh(&mesh).expect_err(name);
            assert!(refused.starts_with(code), "{name}: {refused}");
            assert!(cad_working_scene_from_mesh(&mesh).is_err(), "{name}");
            continue;
        }
        let scene = cad_working_scene_from_mesh(&mesh).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(scene.objects.len() as u64, expect.get("objectCount").and_then(semio_framework_pack_json::Value::as_u64).expect("objectCount"), "{name}");
        let object = &scene.objects[0];
        let extent = object.extent.expect("extent");
        for (axis, expected) in fixture_numbers(expect, "extent").into_iter().enumerate() {
            assert!((extent[axis] - expected).abs() < 1e-6, "{name}: extent axis {axis} is {}, expected {expected}", extent[axis]);
        }
        let mut kernel = semio_s_artifact_cad_cad_inferences::cad_brep_kernel();
        let solid = semio_s_artifact_cad_cad_play::cad_object_from_mesh(&mut kernel, "volume-probe", "probe", "spatial.shape.imported", &mesh).solid_handle.expect("kernel solid");
        let volume = kernel.volume(&GeometryHandle(solid)).expect("volume");
        let expected_volume = expect.get("volume").and_then(semio_framework_pack_json::Value::as_f64).expect("volume");
        assert!((volume - expected_volume).abs() < 1e-6, "{name}: kernel volume {volume}, independent signed volume {expected_volume}");
        let document = cad_document_from_mesh(&mesh).unwrap_or_else(|error| panic!("{name}: {error}"));
        let scene_document: semio_s_artifact_cad_cad_model::snapshot::CadSnapshot = semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&document)).expect("valid cad document");
        let shape = scene_document.shape_model.expect("a converted mesh mints a shape-model child");
        assert_ne!(shape, empty_shape, "{name}: the document must not be the canonical empty one");
    }
}

/// 🔁️ Two different meshes mint different shape children, and the same mesh mints the same one.
#[semio_framework_async_macros::async_test]
async fn cad_document_from_mesh_addresses_its_content() {
    let fixture = semio_framework_pack_json::parse(MESH_IMPORT_FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mesh import fixture");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    let unit = fixture_mesh(&cases[0]);
    let box_mesh = fixture_mesh(&cases[1]);
    let handle = |mesh: &semio_plugin::MeshData| semio_framework_pack_json::to_json_string(&cad_document_from_mesh(mesh).expect("document"));
    assert_ne!(handle(&unit), handle(&box_mesh));
    let model = |mesh: &semio_plugin::MeshData| semio_framework_pack_json::to_json_string(&semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects(&cad_working_scene_from_mesh(mesh).expect("scene").objects));
    assert_eq!(model(&unit), model(&unit));
}
//#endregion 🔖️MeshToDocument

//#region 🔖️DeclaredFormats
const DECLARED_FORMATS_FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🚪️io/🧾️declared-formats/🔣️.json");

fn declared(direction: &str) -> Vec<String> {
    let fixture = semio_framework_pack_json::parse(DECLARED_FORMATS_FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("declared formats fixture");
    fixture.get(direction).and_then(semio_framework_pack_json::Value::as_array).expect(direction).iter().map(|kind| kind.as_str().expect("kind").to_string()).collect()
}

/// 📜️ The artifact kind declares exactly the formats the language-agnostic fixture lists.
#[semio_framework_async_macros::async_test]
async fn artifact_kind_declares_exactly_the_routed_formats() {
    let kind = semio_s_artifact_cad_cad_model::snapshot::artifact_kind();
    assert_eq!(kind.export_stdio_kinds, declared("export"));
    assert_eq!(kind.import_stdio_kinds, declared("import"));
    for undeclared in ["ifc", "png"] {
        assert!(!kind.export_stdio_kinds.iter().chain(kind.import_stdio_kinds.iter()).any(|declared| declared == undeclared), "{undeclared} has no CAD route and must not be declared");
    }
}

fn two_by_three_by_four_box() -> (Brep, GeometryHandle) {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
    (kernel, solid)
}

fn data_url(encoded: &str) -> DslValue {
    DslValue::String(format!("data:application/octet-stream;base64,{encoded}"))
}

/// 📤️ Every declared export kind except the scene document has a solid-export route that yields a non-empty file named after its extension.
#[semio_framework_async_macros::async_test]
async fn every_declared_export_kind_has_a_solid_export_route() {
    for kind in declared("export").into_iter().filter(|kind| kind != "json") {
        let (mut kernel, solid) = two_by_three_by_four_box();
        let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), &format!("s.stdio.{kind}"), "part").unwrap_or_else(|| panic!("declared export kind {kind} has no route"));
        assert_eq!(export.filename, format!("part.{}", if kind == "step" { "step" } else { kind.as_str() }));
        let DslValue::String(data) = export.data else { panic!("{kind}: expected string data") };
        assert!(!data.is_empty(), "{kind}");
    }
}

/// 🌐️ The glTF export is a glTF 2.0 document whose POSITION accessor, decoded by hand from its embedded buffer, spans the box the kernel tessellates.
#[semio_framework_async_macros::async_test]
async fn gltf_export_embeds_the_tessellated_box_positions() {
    let (mut kernel, solid) = two_by_three_by_four_box();
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_GLTF, "box").expect("gltf export");
    assert_eq!(export.mime_type, "model/gltf+json");
    assert!(export.encoding.is_none());
    let DslValue::String(text) = export.data else { panic!("expected text data") };
    let document = semio_framework_pack_json::parse(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("valid glTF json");
    assert_eq!(document.pointer("/asset/version").and_then(semio_framework_pack_json::Value::as_str), Some("2.0"));
    assert_eq!(document.get("meshes").and_then(semio_framework_pack_json::Value::as_array).map(Vec::len), Some(1));
    let uri = document.pointer("/buffers/0/uri").and_then(semio_framework_pack_json::Value::as_str).expect("embedded buffer uri");
    let bytes = base64_codec::base64_standard_decode(uri.split_once("base64,").expect("data uri").1).expect("base64 buffer");
    let position_accessor = document.pointer("/meshes/0/primitives/0/attributes/POSITION").and_then(semio_framework_pack_json::Value::as_u64).expect("POSITION accessor index") as usize;
    let accessor = &document.get("accessors").and_then(semio_framework_pack_json::Value::as_array).expect("accessors")[position_accessor];
    assert_eq!(accessor.get("componentType").and_then(semio_framework_pack_json::Value::as_u64), Some(5126));
    assert_eq!(accessor.get("type").and_then(semio_framework_pack_json::Value::as_str), Some("VEC3"));
    let view = &document.get("bufferViews").and_then(semio_framework_pack_json::Value::as_array).expect("bufferViews")[accessor.get("bufferView").and_then(semio_framework_pack_json::Value::as_u64).expect("bufferView") as usize];
    let offset = view.get("byteOffset").and_then(semio_framework_pack_json::Value::as_u64).unwrap_or(0) as usize;
    let count = accessor.get("count").and_then(semio_framework_pack_json::Value::as_u64).expect("count") as usize;
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for vertex in 0..count {
        for axis in 0..3 {
            let at = offset + (vertex * 3 + axis) * 4;
            let value = f32::from_le_bytes(bytes[at..at + 4].try_into().expect("f32"));
            min[axis] = min[axis].min(value);
            max[axis] = max[axis].max(value);
        }
    }
    let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    for (axis, expected) in [2.0f32, 3.0, 4.0].into_iter().enumerate() {
        assert!((size[axis] - expected).abs() < 1e-4, "glTF POSITION extent on axis {axis} is {}, the box is {expected}", size[axis]);
    }
}

/// 🖊️ The DWG export is a real drawing: stdio's DWG reader reads it back and the CAD DWG route turns it into a document whose shape pane holds the layer's object.
#[semio_framework_async_macros::async_test]
async fn dwg_export_round_trips_through_the_dwg_import_route() {
    let (mut kernel, solid) = two_by_three_by_four_box();
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), CAD_SOLID_EXPORT_DIALECT_DWG, "box").expect("dwg export");
    assert_eq!(export.encoding.as_deref(), Some("base64"));
    let DslValue::String(encoded) = export.data else { panic!("expected base64 text data") };
    let payload = data_url(&encoded);
    let drawing = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::dwg_from_bytes(&base64_codec::base64_standard_decode(&encoded).expect("base64")).expect("stdio reads the exported drawing");
    assert!(!drawing.entities.is_empty(), "the exported drawing carries the tessellated box");
    let routed = import_cad_document_by_extension("Part.DWG", &payload).expect("a .dwg name routes").expect("document from the drawing");
    let scene: CadSnapshot = semio_framework_value::FromValue::from_value(routed).expect("valid cad document");
    assert_ne!(scene.shape_model, Some(semio_s_artifact_cad_cad_model::snapshot::cad_empty_pane_child(semio_s_artifact_cad_cad_model::snapshot::CadPaneId::Shape)), "the drawing's layer object becomes the shape pane's child");
}

/// 🚫️ A name that is not a drawing does not route, and a drawing name with unreadable bytes answers a typed error rather than an empty document.
#[semio_framework_async_macros::async_test]
async fn dwg_import_route_refuses_foreign_names_and_unreadable_bytes() {
    assert!(import_cad_document_by_extension("part.step", &DslValue::String("x".into())).is_none());
    assert!(import_cad_document_by_extension("part.dwg", &DslValue::Null).is_none());
    let unreadable = import_cad_document_by_extension("part.dwg", &data_url("AAAA")).expect("a .dwg name routes");
    assert!(unreadable.is_err());
}

/// 📥️ The other declared object import kinds route through the same exports they read back.
#[semio_framework_async_macros::async_test]
async fn exported_obj_step_and_stl_files_import_back_by_extension() {
    let (mut kernel, solid) = two_by_three_by_four_box();
    for (dialect, name) in [(CAD_SOLID_EXPORT_DIALECT_OBJ, "part.obj"), (CAD_SOLID_EXPORT_DIALECT_STEP, "part.step"), (CAD_SOLID_EXPORT_DIALECT_STL, "part.stl")] {
        let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), dialect, "part").expect(dialect);
        let DslValue::String(data) = export.data else { panic!("expected string data") };
        let payload = if export.encoding.is_some() { data_url(&data) } else { DslValue::String(data) };
        assert!(import_cad_object_by_extension(name, &payload).is_some(), "{name} must import back");
    }
}
//#endregion 🔖️DeclaredFormats

//#region 🔖️AnalyzerSniff
const SNIFF_FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🚪️io/🔍️analyzer-sniff/🔣️.json");

fn hex_bytes(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex")).collect()
}

fn confidence_named(name: &str) -> semio_plugin::io::Confidence {
    match name {
        "high" => semio_plugin::io::Confidence::High,
        "medium" => semio_plugin::io::Confidence::Medium,
        "low" => semio_plugin::io::Confidence::Low,
        other => panic!("unknown confidence {other}"),
    }
}

/// 👃️ `sniff` answers each fixture case's confidence from the container identity alone.
#[semio_framework_async_macros::async_test]
async fn analyzer_sniff_reports_a_real_confidence_per_content() {
    use semio_plugin::ArtifactAnalysis;
    let fixture = semio_framework_pack_json::parse(SNIFF_FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("sniff fixture");
    let cases = fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases");
    assert!(cases.len() >= 16);
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        let name = case.get("name").and_then(semio_framework_pack_json::Value::as_str).expect("name");
        let expected = confidence_named(case.get("confidence").and_then(semio_framework_pack_json::Value::as_str).expect("confidence"));
        let got = match case.get("kind").and_then(semio_framework_pack_json::Value::as_str).expect("kind") {
            "text" => CadAnalyzerAnalysis::sniff(&semio_plugin::io::AnalyzeSource::Text(case.get("text").and_then(semio_framework_pack_json::Value::as_str).expect("text"))),
            "binary" => CadAnalyzerAnalysis::sniff(&semio_plugin::io::AnalyzeSource::Binary(&hex_bytes(case.get("hex").and_then(semio_framework_pack_json::Value::as_str).expect("hex")))),
            other => panic!("unknown source kind {other}"),
        };
        assert_eq!(got, expected, "{name}");
        seen.insert(format!("{got:?}"));
    }
    assert_eq!(seen.len(), 3, "the fixture exercises high, medium and low");
}

/// 🧬️ The real codecs' own output sniffs high, so the fixture's envelope model is the production one.
#[semio_framework_async_macros::async_test]
async fn analyzer_sniff_recognises_the_production_text_and_pack_encodings() {
    use semio_plugin::ArtifactAnalysis;
    let document = semio_s_artifact_cad_cad_inferences::default_document();
    let text = <CadSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&document);
    assert_eq!(CadAnalyzerAnalysis::sniff(&semio_plugin::io::AnalyzeSource::Text(&text)), semio_plugin::io::Confidence::High);
    let bytes = <CadSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&document);
    assert_eq!(CadAnalyzerAnalysis::sniff(&semio_plugin::io::AnalyzeSource::Binary(&bytes)), semio_plugin::io::Confidence::High);
    assert_eq!(CadAnalyzerAnalysis::sniff(&semio_plugin::io::AnalyzeSource::Binary(text.as_bytes())), semio_plugin::io::Confidence::Low);
}
//#endregion 🔖️AnalyzerSniff

/// 🛡️ A binary-STL size check never overflows: a huge 32-bit triangle count is no STL (typed `None`), an exact size is one.
#[test]
fn sniff_never_overflows_on_a_huge_triangle_count() {
    use crate::import_admission::CadImportFormat;
    let mut head = vec![0u8; 84];
    head[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(CadImportFormat::sniff(&head, usize::MAX), None);
    assert_eq!(CadImportFormat::sniff(&head, 84 + 50 * (u32::MAX as usize % 1000)), None);
    head[80..84].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(CadImportFormat::sniff(&head, 84 + 100), Some(CadImportFormat::Stl));
}

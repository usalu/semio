//! 🧪️ The shared view commands: marks per document, view options, the camera and isolation.

use super::*;

fn plan(tool: &str, args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String]) -> Option<Result<Vec<GltfViewConfigMutation>, Fault>> {
    super::plan(tool, args, snapshot, config, selected, "test-document", true)
}

fn mark(config: &GltfViewConfig, entries: &[String], document: &str, count: usize, indices: &[u32]) -> Vec<String> {
    Lineage::of(config, document, count).marked(config, entries, document, indices)
}

fn args(entries: &[(&str, DslValue)]) -> DslValue {
    DslValue::object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())))
}

#[test]
fn variants_are_named_chosen_and_traced_to_their_materials() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/👗️.json")).expect("fixture");
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    assert_eq!(serde_json::json!(variant_names(&snapshot.document)), fixture["names"]);
    assert_eq!(serde_json::json!([variants_of_material(&snapshot.document, 0), variants_of_material(&snapshot.document, 1)]), fixture["usedBy"]);
    let choose = |value: &str| plan("gltfSetViewOption", &args(&[("option", DslValue::String("variant".into())), ("value", DslValue::String(value.into()))]), &snapshot, &GltfViewConfig::default(), &[]).expect("a view command");
    let [GltfViewConfigMutation::Variant(key)] = &choose("variant-0").expect("chosen")[..] else { panic!("variant selection"); };
    assert_eq!(selected_variant(&snapshot.document, key), Some(0));
    assert_eq!(selected_variant(&GltfDocument::default(), key), None);
    assert!(choose("variant-2").is_err());
    assert!(choose("red").is_err());
    let page = |value: &str| plan("gltfSetViewOption", &args(&[("option", DslValue::String("variantPage".into())), ("value", DslValue::String(value.into()))]), &snapshot, &GltfViewConfig::default(), &[]).expect("a view command");
    assert_eq!(page("1").expect("first page"), vec![GltfViewConfigMutation::VariantPage(1)]);
    for invalid in ["0", "2", "1.5"] {
        assert!(page(invalid).is_err());
    }
}

#[test]
fn every_picture_request_has_a_new_id_and_bounded_sides() {
    let snapshot = GltfSnapshot::default();
    let ask = |config: &GltfViewConfig, width: &str| plan("gltfExportPicture", &args(&[("width", DslValue::String(width.into()))]), &snapshot, config, &[]).expect("a view command");
    let mut config = GltfViewConfig::default();
    for id in 1..=2 {
        let Some(GltfViewConfigMutation::Picture(request)) = ask(&config, "640").expect("plans").pop() else { panic!("a picture request") };
        let shown: serde_json::Value = serde_json::from_str(&request).expect("json");
        assert_eq!((shown["id"].as_f64(), shown["width"].as_f64()), (Some(f64::from(id)), Some(640.0)));
        config.picture = request;
    }
    assert!(ask(&config, "9000").is_err());
}

#[test]
fn palette_choices_and_slider_gestures_reach_the_view_options() {
    let snapshot = GltfSnapshot::default();
    let ask = |entries: &[(&str, DslValue)]| plan("gltfSetViewOption", &args(entries), &snapshot, &GltfViewConfig::default(), &[]).expect("a view command").expect("plans");
    assert_eq!(ask(&[("choice", DslValue::String("shading:clay".into()))]), vec![GltfViewConfigMutation::Shading("clay".into())]);
    let nested = args(&[("value", DslValue::float(2.0)), ("gesture", DslValue::String("g".into())), ("commit", DslValue::Bool(false))]);
    assert_eq!(ask(&[("option", DslValue::String("exposure".into())), ("value", nested)]), vec![GltfViewConfigMutation::Exposure(2.0)]);
    assert!(ask(&[("gesture", DslValue::String("g".into())), ("abort", DslValue::String("blur".into()))]).is_empty());
}

#[test]
fn normalized_positions_frame_in_model_units() {
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"componentType":5123,"type":"VEC3","count":3,"normalized":true,"min":[0,0,0],"max":[65535,65535,65535]}]}"#).expect("opens");
    let (lower, upper) = selection_bounds(&snapshot, &["node-0".to_string()], &BTreeSet::new()).expect("bounds");
    assert!((0..3).all(|axis| upper[axis] - lower[axis] <= 1.0 + 1e-9), "{lower:?} {upper:?}");
}

#[test]
fn framing_decodes_missing_position_bounds_and_excludes_hidden_descendants() {
    let mut snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"children":[1,2]},{"mesh":0},{"mesh":0,"translation":[100,0,0]}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"buffers":[{"byteLength":24}],"bufferViews":[{"buffer":0,"byteLength":24}],"accessors":[{"bufferView":0,"componentType":5126,"type":"VEC3","count":2}]}"#).expect("opens");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📦️.json")).expect("fixture");
    snapshot.buffers = vec![fixture["positions"].as_array().expect("positions").iter().flat_map(|value| (value.as_f64().expect("number") as f32).to_le_bytes()).collect()];
    let hidden = BTreeSet::from([2]);
    let bounds = selection_bounds(&snapshot, &["node-0".into()], &hidden).expect("bounds");
    assert_eq!(bounds.0, serde_json::from_value::<[f64; 3]>(fixture["minimum"].clone()).expect("minimum"));
    assert_eq!(bounds.1, serde_json::from_value::<[f64; 3]>(fixture["maximum"].clone()).expect("maximum"));
}

#[test]
fn equal_node_counts_do_not_share_visibility_or_folding_between_documents() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪪️.json")).expect("fixture");
    let first = fixture["first"].as_str().expect("first");
    let second = fixture["second"].as_str().expect("second");
    let count = fixture["count"].as_u64().expect("count") as usize;
    let hidden: Vec<u32> = serde_json::from_value(fixture["hidden"].clone()).expect("hidden");
    let folded: Vec<u32> = serde_json::from_value(fixture["folded"].clone()).expect("folded");
    let mut config = GltfViewConfig::default();
    config.hidden = mark(&config, &config.hidden, first, count, &hidden);
    config.collapsed = mark(&config, &config.collapsed, first, count, &folded);
    assert_eq!(hidden_of(&config, first, count), hidden);
    assert_eq!(folded_of(&config, first, count), folded);
    assert!(hidden_of(&config, second, count).is_empty());
    assert!(folded_of(&config, second, count).is_empty());
    config.hidden = mark(&config, &config.hidden, second, count, &[0]);
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{},{}]}"#).expect("opens");
    let Some(Ok(changes)) = super::plan("gltfShowAll", &DslValue::Null, &snapshot, &config, &[], second, true) else { panic!("show all") };
    let GltfViewConfigMutation::Hidden(entries) = &changes[0] else { panic!("hidden") };
    config.hidden = entries.clone();
    assert_eq!(hidden_of(&config, first, count), hidden);
    assert!(hidden_of(&config, second, count).is_empty());
}

#[test]
fn forgetting_one_document_keeps_other_documents() {
    let config = GltfViewConfig::default();
    let mut entries = mark(&config, &[], "first:doc", 2, &[1]);
    entries = mark(&config, &entries, "second", 2, &[0]);
    let kept = forget_document(&entries, "first:doc");
    assert!(lineage::marks(&kept, "first:doc").is_empty());
    assert_eq!(lineage::marks(&kept, "second"), BTreeSet::from([0]));
}

#[test]
fn a_parallel_view_keeps_the_host_zoom_until_the_projection_changes() {
    let snapshot = GltfSnapshot::default();
    let pose = |zoom: f64| args(&[("camera", args(&[("position", DslValue::Array(vec![DslValue::float(0.0), DslValue::float(-5.0), DslValue::float(0.0)])), ("target", DslValue::Array(vec![DslValue::float(0.0); 3])), ("zoom", DslValue::float(zoom))]))]);
    let length = |config: &GltfViewConfig, zoom: f64| match plan("setCamera", &pose(zoom), &snapshot, config, &[]).expect("a view command").expect("planned").as_slice() {
        [GltfViewConfigMutation::Camera(camera)] => camera.len(),
        other => panic!("{other:?}"),
    };
    let parallel = GltfViewConfig { projection: "orthographic".to_string(), camera: vec![0.0, -5.0, 0.0, 0.0, 0.0, 0.0, 45.0, 90.0], ..GltfViewConfig::default() };
    assert_eq!([length(&parallel, 90.0), length(&parallel, 1.0), length(&GltfViewConfig::default(), 90.0)], [8, 7, 7]);
    let changed = plan("gltfSetViewOption", &args(&[("choice", DslValue::String("projection:perspective".to_string()))]), &snapshot, &parallel, &[]).expect("a view command").expect("planned");
    assert_eq!(changed, vec![GltfViewConfigMutation::Projection("perspective".to_string()), GltfViewConfigMutation::Camera(parallel.camera[..7].to_vec())]);
}

#[test]
fn isolating_hiding_and_showing_all_leave_the_nodes_of_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔍️isolation.json")).expect("fixture");
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    let mut config = GltfViewConfig::default();
    for step in fixture["steps"].as_array().expect("steps") {
        let tool = step["tool"].as_str().expect("tool");
        let selected: Vec<String> = serde_json::from_value(step["selected"].clone()).expect("selected");
        for change in super::plan(tool, &DslValue::Null, &snapshot, &config, &selected, "fixture", true).expect("a view command").expect("applies") {
            match change {
                GltfViewConfigMutation::Hidden(value) => config.hidden = value,
                GltfViewConfigMutation::Isolated(value) => config.isolated = value,
                GltfViewConfigMutation::Nodes(value) => config.nodes = value,
                other => panic!("unexpected change {other:?}"),
            }
        }
        assert_eq!(super::shown_node_ids(&config, &snapshot.document, "fixture"), serde_json::from_value::<Vec<String>>(step["shown"].clone()).expect("shown"), "{tool}");
    }
    assert!(super::plan("gltfToggleIsolate", &DslValue::Null, &snapshot, &config, &[], "fixture", true).expect("a view command").is_err());
    assert_eq!(super::topology(&snapshot.document).domains[super::super::DOMAIN].ordered.len(), snapshot.document.nodes.len());
}

#[test]
fn previewing_a_scene_is_local_to_its_document_and_never_changes_the_default() {
    use crate::viewer::gltf::surface::cache;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/shared-camera.json")).unwrap();
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    let default = snapshot.document.scene;
    let select = |value: &str, config: &GltfViewConfig, document_id: &str| {
        let options = args(&[("option", DslValue::String("scene".to_string())), ("value", DslValue::String(value.to_string()))]);
        super::plan("gltfSetViewOption", &options, &snapshot, config, &[], document_id, true).unwrap()
    };
    let mut config = GltfViewConfig::default();
    let mut changes = select("scene-1", &config, "doc:one").unwrap().into_iter();
    let Some(GltfViewConfigMutation::PreviewScenes(previews)) = changes.next() else { panic!("local preview selection") };
    config.preview_scenes = previews;
    assert_eq!(changes.collect::<Vec<_>>(), vec![GltfViewConfigMutation::Camera(Vec::new()), GltfViewConfigMutation::FrameEpoch(1.0)]);
    assert_eq!(preview_scene(&snapshot.document, &config, "doc:one"), Some(1));
    assert_eq!(preview_scene(&snapshot.document, &config, "doc:two"), None);
    assert!(select("scene-1", &config, "doc:one").unwrap().is_empty());
    assert!(select("scene-9", &config, "doc:one").is_err());

    let revision = Some((118, [72; 32], 0));
    let before = cache::assembly(&snapshot, revision, None);
    let alternative = cache::assembly(&snapshot, revision, Some(1));
    assert_eq!(before.rig.cameras.iter().map(|camera| camera.node).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(alternative.rig.cameras.iter().map(|camera| camera.node).collect::<Vec<_>>(), [3]);
    let lanes = |scene, lineage, marker: &str| cache::lanes(revision, Some(scene), &BTreeSet::new(), lineage, || {
        Ok::<_, ()>(cache::Lanes { meshes: marker.to_string(), instances: String::new(), rig: String::new(), content: Default::default() })
    }).unwrap();
    assert_eq!(lanes(0, (None, None), "default").meshes, "default");
    assert_eq!(lanes(1, (None, None), "preview").meshes, "preview");
    assert_eq!(lanes(1, (Some("camera"), None), "camera-view").meshes, "camera-view");
    assert_eq!(lanes(1, (Some("camera"), Some("clip")), "clip-view").meshes, "clip-view");

    let mut changes = select("", &config, "doc:one").unwrap().into_iter();
    let Some(GltfViewConfigMutation::PreviewScenes(previews)) = changes.next() else { panic!("clear local preview") };
    config.preview_scenes = previews;
    assert_eq!(preview_scene(&snapshot.document, &config, "doc:one"), None);
    assert_eq!(snapshot.document.scene, default);
}

#[test]
fn frame_selection_and_presets_use_the_scene_visible_in_that_role() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("scene-preview.json")).unwrap();
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).unwrap();
    let id = fixture["localPreview"]["documentId"].as_str().unwrap();
    let scene = fixture["localPreview"]["scene"].as_str().unwrap();
    let config = GltfViewConfig { preview_scenes: lineage::stored(&[], id, Some(scene.to_string())), ..Default::default() };
    for tool in fixture["commands"].as_array().unwrap().iter().map(|tool| tool.as_str().unwrap()) {
        for case in fixture["cases"].as_array().unwrap() {
            let selected = [case["offSceneSelection"].as_str().unwrap().to_string()];
            let preview = case["preview"].as_bool().unwrap();
            let center = case["centerX"].as_f64().unwrap();
            let frame = super::plan(tool, &DslValue::Null, &snapshot, &config, &selected, id, preview).unwrap().unwrap();
            assert!(matches!(frame.as_slice(), [GltfViewConfigMutation::Camera(camera)] if (camera[3] - center).abs() < 1e-9));
        }
    }
}

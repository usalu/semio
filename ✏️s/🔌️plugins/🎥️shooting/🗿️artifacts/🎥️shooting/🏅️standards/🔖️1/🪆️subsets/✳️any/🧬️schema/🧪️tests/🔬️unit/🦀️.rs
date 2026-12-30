#[allow(unused_imports)]
use crate::{ShootingEmblemChild, ShootingSnapshot};
#[allow(unused_imports)]
use schema::ArtifactSchema;
use crate::standards::v1::subsets::any::io::text::snapshot::{default_snapshot,shooting_scene_svg,shooting_document_json_to_svg,shooting_icon_render_request_json};
use crate::standards::v1::subsets::any::schema::*;
use crate::{active_asset, active_shot, is_transparent_shooting_background};
use crate::SHOOTING_DOCUMENT_SCHEMA;

#[semio_framework_async_macros::async_test]
async fn default_example_fixture_parses() {
    let snapshot = default_snapshot();
    assert_eq!(snapshot.schema, SHOOTING_DOCUMENT_SCHEMA);
    assert!(!snapshot.shots.is_empty());
    assert!(!snapshot.assets.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn scene_svg_embeds_active_asset_name_and_shot_shape() {
    let snapshot = default_snapshot();
    let (svg, width, height) = shooting_scene_svg(&snapshot).expect("scene svg via the semio/drawing stdio bridge");
    let shot = active_shot(&snapshot).expect("default fixture shot");
    let asset = active_asset(&snapshot).expect("default fixture asset");
    assert_eq!((width, height), (shot.width, shot.height));
    assert!(svg.contains(&asset.name), "svg emblem includes active asset name");
    assert!(svg.contains("<path"), "shape renders as a real <path> element, not a raw <rect>/<ellipse>");
    let has_arc_command = svg.contains(" A ");
    assert_eq!(has_arc_command, shot.shape == "ellipse", "ellipse shots draw an SVG arc command, rectangle shots never do");
}

/// 🌉️ Exercises the ellipse branch the default fixture (shape "rectangle") never hits —
/// confirms `shooting_shape_path_segments` really emits the two-arc ellipse technique.
#[semio_framework_async_macros::async_test]
async fn ellipse_shot_shape_renders_via_svg_arc_commands() {
    let mut snapshot = default_snapshot();
    let shot_id = snapshot.active_shot_id.clone();
    for shot in snapshot.shots.iter_mut() {
        if shot.id == shot_id {
            shot.shape = "ellipse".into();
        }
    }
    let (svg, _width, _height) = shooting_scene_svg(&snapshot).expect("ellipse scene svg");
    assert!(svg.contains(" A "), "ellipse shape draws via SVG arc commands: {svg}");
    assert!(!svg.contains("<rect") && !svg.contains("<ellipse"), "no raw <rect>/<ellipse> element, only <path>");
}

#[semio_framework_async_macros::async_test]
async fn export_svg_uses_scene_render_not_title_card() {
    let snapshot = default_snapshot();
    let document = semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&snapshot));
    let (svg, _width, _height) = shooting_document_json_to_svg(&document).expect("export svg");
    let asset = active_asset(&snapshot).expect("default fixture asset");
    assert!(svg.contains(&asset.name));
    assert!(!svg.contains("Shooting"), "export renders the real scene, not the generic title card");
}

/// 🎥️ The camera used to be reframed to the DWG extent here; now that it's session-only runtime
/// state (never a document field), the import hook has no channel back into it — this asserts the
/// surviving intent: import still succeeds and stays schema-valid for a non-trivial extent.

#[semio_framework_async_macros::async_test]
async fn transparent_background_predicate_covers_empty_and_literal_transparent() {
    assert!(is_transparent_shooting_background(""));
    assert!(is_transparent_shooting_background("transparent"));
    assert!(!is_transparent_shooting_background("#000000"));
}

#[semio_framework_async_macros::async_test]
async fn transparent_scene_svg_omits_filled_shot_background_path() {
    let snapshot = default_snapshot();
    let (svg, _width, _height) = shooting_scene_svg(&snapshot).expect("transparent default scene svg");
    assert!(!svg.contains("#0f172a"), "transparent scene must not fall back to the old opaque slate backdrop: {svg}");
}

#[semio_framework_async_macros::async_test]
async fn scene_svg_handles_invalid_utf8_hex_color_boundaries() {
    let mut snapshot = default_snapshot();
    snapshot.scene.background = "#0€ab".into();
    snapshot.scene.material.stroke = "#0€abcd".into();
    let (svg, _, _) = shooting_scene_svg(&snapshot).expect("invalid colors use defaults");
    assert!(svg.contains("<path"));
    assert!(!svg.contains('€'));
}

#[semio_framework_async_macros::async_test]
async fn icon_render_request_forwards_camera_projection() {
    let snapshot = default_snapshot();
    let shot = active_shot(&snapshot).expect("default fixture shot");
    let camera = crate::ShootingCamera {
        position: [12.0, -12.0, 9.0],
        target: [0.0, 0.0, 0.0],
        zoom: 18.0,
        fov: 50.0,
        up: None,
        projection: Some("orthographic".into()),
    };
    let request: semio_framework_pack_json::Value = semio_framework_pack_json::parse(&shooting_icon_render_request_json(&snapshot, shot, &camera, false).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("icon render request json");
    assert_eq!(request["camera"]["projection"], semio_framework_pack_json::Value::from("orthographic"));
    assert_eq!(request["camera"]["zoom"], semio_framework_pack_json::Value::from(18.0));
}

#[test]
fn icon_render_request_respects_sun_enabled_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/☀️sun/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("sun fixture");
    for case in fixture["cases"].as_array().expect("sun cases") {
        let mut snapshot = default_snapshot();
        snapshot.scene.sun.enabled = case["enabled"].as_bool().expect("enabled");
        snapshot.scene.sun.intensity = case["intensity"].as_f64().expect("intensity");
        let shot = active_shot(&snapshot).expect("shot");
        let request = semio_framework_pack_json::parse(&shooting_icon_render_request_json(&snapshot, shot, &crate::ShootingCamera::default(), false).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("render request");
        assert_eq!(request["lights"]["sunIntensity"].as_f64(), case["expected"].as_f64(), "{}", case["name"]);
    }
}

#[test]
fn icon_render_request_forwards_asset_transform_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-transform/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("transform fixture");
    for case in fixture["cases"].as_array().expect("transform cases") {
        let mut snapshot = default_snapshot();
        let asset = snapshot.assets.first_mut().expect("asset");
        asset.origin = std::array::from_fn(|axis| case["transform"]["position"][axis].as_f64().expect("position"));
        asset.orientation = Some(std::array::from_fn(|axis| case["transform"]["rotation"][axis].as_f64().expect("rotation")));
        asset.scale = Some(std::array::from_fn(|axis| case["transform"]["scale"][axis].as_f64().expect("scale")));
        let shot = active_shot(&snapshot).expect("shot");
        let request = semio_framework_pack_json::parse(&shooting_icon_render_request_json(&snapshot, shot, &crate::ShootingCamera::default(), false).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("request");
        for field in ["position", "rotation", "scale"] {
            for (actual, expected) in request["transform"][field].as_array().expect("request transform").iter().zip(case["transform"][field].as_array().expect("fixture transform")) {
                assert_eq!(actual.as_f64(), expected.as_f64(), "{}", case["id"]);
            }
        }
    }
}

#[test]
fn icon_render_request_projects_ordered_sources_and_empty_assemblies() {
    use semio_framework_pack_json::{parse, JsonMemberPolicy::Reject};
    let fixture = parse(include_str!("../🧫️fixtures/🧩️shot-request/🔣️.json"), Reject).expect("shot request fixture");
    let mut snapshot = default_snapshot();
    let seed = snapshot.assets[0].clone();
    snapshot.assets = ["first", "second"].iter().map(|name| {
        let source = &fixture[*name];
        crate::ShootingAsset {
            id: source["assetId"].as_str().unwrap().into(),
            url: source["url"].as_str().unwrap().into(),
            origin: std::array::from_fn(|axis| source["origin"][axis].as_f64().unwrap()),
            ..seed.clone()
        }
    }).collect();
    snapshot.active_asset_id = "base".into();
    let camera = crate::ShootingCamera::default();
    let mut shot = active_shot(&snapshot).unwrap().clone();
    let active = parse(&shooting_icon_render_request_json(&snapshot, &shot, &camera, false).unwrap(), Reject).unwrap();
    assert_eq!(active["assetUrl"].as_str(), Some("/mesh/first.glb"));
    assert!(active.get("sources").is_none());
    for case in fixture["cases"].as_array().unwrap() {
        shot.sources = Some(case["selection"].as_array().unwrap().iter().map(|row| crate::ShootingShotSource {
            asset_id: row["assetId"].as_str().unwrap().into(), opacity: row["opacity"].as_f64(), role: row["role"].as_str().map(str::to_owned),
        }).collect());
        let request = shooting_icon_render_request_json(&snapshot, &shot, &camera, false);
        if case["missing"].as_bool() == Some(true) {
            assert!(request.is_none());
            continue;
        }
        let request = parse(&request.unwrap(), Reject).unwrap();
        assert!(request.get("assetUrl").is_none());
        assert!(request.get("transform").is_none());
        let sources = request["sources"].as_array().unwrap();
        let expected = case["expected"].as_array().unwrap();
        assert_eq!(sources.len(), expected.len());
        for (actual, expected) in sources.iter().zip(expected) {
            assert_eq!(actual["id"], expected["id"]);
            assert_eq!(actual["assetUrl"], expected["assetUrl"]);
            assert_eq!(actual["role"].as_str(), expected["role"].as_str());
            assert_eq!(actual["opacity"].as_f64(), expected["opacity"].as_f64());
            for axis in 0..3 {
                assert_eq!(actual["transform"]["position"][axis].as_f64(), expected["position"][axis].as_f64());
            }
        }
    }
}

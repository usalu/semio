use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;

#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutWindowConfig;
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::{select, transform};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::transient::LayoutWindowTransient;
#[allow(unused_imports)] use serde_json::{json, Value};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::canvas::*;
use semio_s_artifact_layout_layout_engine::scene::canvas_layers::{base64_encode, decode_base64};
use semio_s_artifact_layout_layout_editor_commands::LayoutInteractionSnapshot;

#[semio_framework_async_macros::async_test]
async fn page_or_first_falls_back_to_first_page_when_the_id_is_unresolved() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page = page_or_first(&doc, "no-such-page").expect("falls back to first page");
    assert_eq!(page.id, doc.pages[0].id);
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_renders_story_text_not_glyph_bars() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig::default();
    let transient = LayoutWindowTransient::default();
    let interaction = LayoutInteractionSnapshot::default();
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), None, &interaction, select::TOOL_ID);
    assert!(json.contains("\"kind\":\"text\"") && json.contains("Hello layout"), "preview must emit readable story text: {json}");
    assert!(!json.contains(".glyphs"), "placeholder glyph bars must not be emitted: {json}");
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_splits_a_styled_story_into_spans() {
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.character_styles.push(semio_s_artifact_layout_layout_model::CharacterStyle { id: "character-1".into(), name: Some("Emphasis".into()), font_family: None, font_size: Some(24.0), font_weight: None, italic: None, color: Some([1.0, 0.0, 0.0, 1.0]), tracking: Some(10.0) });
    doc.stories[0].style_runs.push(semio_s_artifact_layout_layout_model::TextStyleRun { start: 0, end: 5, paragraph_style_id: None, character_style_id: Some("character-1".into()) });
    let json = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), None, &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(json.contains("frame-text-1.span.0.text"), "{json}");
    assert!(json.contains("frame-text-1.span.1.text"), "{json}");
    assert!(json.contains("Hello"), "{json}");
    assert!(json.contains(" layout"), "{json}");
    assert!(json.contains("\"size\":24.0"), "{json}");
    assert!(json.contains("\"size\":12.0"), "{json}");
    assert!(json.contains("[1.0,0.0,0.0,1.0]"), "{json}");
    let emphasis = json.find("frame-text-1.span.0.text").unwrap();
    let rest = json.find("frame-text-1.span.1.text").unwrap();
    assert!(emphasis < rest);
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_renders_the_page_background() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig::default();
    let transient = LayoutWindowTransient::default();
    let interaction = LayoutInteractionSnapshot::default();
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&transient), &interaction, select::TOOL_ID);
    assert!(json.contains("layout.page-bg"));
}

#[semio_framework_async_macros::async_test]
async fn selected_and_hovered_frames_get_chrome_strokes() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig::default();
    let transient = LayoutWindowTransient::default();
    let selected = LayoutInteractionSnapshot { ids: vec!["frame-1".into()], hovered_ids: vec!["frame-text-1".into()] };
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&transient), &selected, select::TOOL_ID);
    assert!(json.contains("frame-1") && json.contains("\"width\":2.0"), "selected frame gets a thicker stroke: {json}");
    assert!(json.contains("frame-text-1") && json.contains("\"width\":1.75"), "hovered frame gets a hover stroke: {json}");
}

#[semio_framework_async_macros::async_test]
async fn selection_hover_and_guide_strokes_are_screen_constant_while_document_strokes_keep_their_width() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutWindowConfig::default();
    let transient = LayoutWindowTransient::default();
    let layers = |ids: Vec<String>, hovered_ids: Vec<String>| -> Vec<Value> {
        let interaction = LayoutInteractionSnapshot { ids, hovered_ids };
        serde_json::from_str(&canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&transient), &interaction, select::TOOL_ID)).unwrap()
    };
    let screen_space = |layers: &[Value], id: &str| layers.iter().find(|layer| layer["id"] == id).unwrap_or_else(|| panic!("{id} missing"))["stroke"]["screenSpace"] == true;
    let emphasised = layers(vec!["frame-1".into()], vec!["frame-text-1".into()]);
    assert!(screen_space(&emphasised, "frame-1"), "the selection outline keeps its pixel width at any zoom");
    assert!(screen_space(&emphasised, "frame-text-1"), "the hover outline keeps its pixel width at any zoom");
    let idle = layers(Vec::new(), Vec::new());
    assert!(idle.iter().filter(|layer| layer["id"] != "meta:gumball").all(|layer| layer["stroke"]["screenSpace"] != true || layer["id"].as_str().is_some_and(|id| id.starts_with("layout.guide."))), "only editor chrome is screen-constant");
    assert!(idle.iter().any(|layer| layer["id"] == "frame-text-1" && layer["stroke"]["width"].is_number() && layer["stroke"]["screenSpace"].is_null()), "a document frame stroke keeps its document width");
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_draw_a_rotated_frame() {
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let frame = doc.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").expect("frame");
    let semio_s_artifact_layout_layout_model::Frame::Rect { bounds, .. } = frame else { panic!("rect") };
    *bounds = semio_s_artifact_layout_layout_model::LayoutBounds { x: 0.0, y: 0.0, width: 100.0, height: 20.0, rotation: std::f64::consts::FRAC_PI_2 };
    let json = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(json.contains("frame-1"), "the rotated frame is still painted: {json}");
    assert!(json.contains("\"to\":[40.0,60.0]") || json.contains("\"to\":[60.0,-40.0]") || json.contains("40.0"), "rotation moves a corner off the axis-aligned box: {json}");
}

#[semio_framework_async_macros::async_test]
async fn a_rotated_proxy_is_not_painted_as_an_upright_image() {
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.links[0].state = Some("ready".into());
    doc.links[0].proxy_data_url = Some("data:image/png;base64,AA==".into());
    let frame = doc.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-image-1").expect("image");
    let semio_s_artifact_layout_layout_model::Frame::Image { bounds, .. } = frame else { panic!("image") };
    bounds.rotation = std::f64::consts::FRAC_PI_2;
    let json = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(!json.contains("data:image/png;base64,AA=="), "a rotated proxy is not an upright bitmap: {json}");
    assert!(json.contains("frame-image-1"), "the rotated frame is still drawn: {json}");
}

#[test]
fn rotated_proxy_preserves_source_pixels_at_a_quarter_turn() {
    use semio_framework_pixels::{decode_png, encode_png, RasterImage};
    use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};

    let fixture: Value = serde_json::from_str(fixture_text!("../../../../../🖼️canvas/🧪️tests/🧫️fixtures/rotated-proxy.json")).unwrap();
    let source = &fixture["source"];
    let png = encode_png(&RasterImage {
        width: serde_json::from_value(source["width"].clone()).unwrap(),
        height: serde_json::from_value(source["height"].clone()).unwrap(),
        pixels: serde_json::from_value(source["rgba"].clone()).unwrap(),
    })
    .unwrap();
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.links[0].state = Some("ready".into());
    doc.links[0].proxy_data_url = Some(format!("data:image/png;base64,{}", base64_encode(&png)));
    let frame = doc.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-image-1").unwrap();
    let Frame::Image { bounds, .. } = frame else { panic!("image") };
    *bounds = serde_json::from_value::<LayoutBounds>(fixture["frameBounds"].clone()).unwrap();

    let layers: Value = serde_json::from_str(&canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID))
    .unwrap();
    let layer = layers.as_array().unwrap().iter().find(|layer| layer["id"] == "frame-image-1.image").unwrap();
    assert_eq!(layer["kind"], "image");
    for coordinate in ["x", "y", "width", "height"] {
        let expected = fixture["expectedBounds"][coordinate].as_f64().unwrap();
        let actual = layer[coordinate].as_f64().unwrap();
        assert!((actual - expected).abs() < 1.0e-5, "{coordinate}: {actual} != {expected}");
    }
    let encoded = layer["dataUrl"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap();
    let rendered = decode_png(&decode_base64(encoded).unwrap()).unwrap();
    assert_eq!(
        json!({ "width": rendered.width, "height": rendered.height, "rgba": rendered.pixels }),
        fixture["expected"]
    );
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_paints_a_ready_proxy_as_an_image() {
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.links[0].state = Some("ready".into());
    doc.links[0].proxy_data_url = Some("data:image/png;base64,AA==".into());
    let config = LayoutWindowConfig::default();
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(json.contains("\"kind\":\"image\"") && json.contains("data:image/png;base64,AA=="), "a ready proxy is a host image layer: {json}");
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_omits_story_text_when_zoomed_out() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut config = LayoutWindowConfig::default();
    config.camera.zoom = 0.1;
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), None, &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(!json.contains("Hello layout"), "zoomed-out preview keeps the page workable without story text: {json}");
}

/// 🧭️ Transform plus a selection arms the live gumball at the centroid the transform tool records; its `meta:gumball`
/// layer is exactly the host contract (`📐️Canvas2dHost/🧬️schema/🔣️gumball-meta`), validated by the framework's own
/// draft-07 validator; select, or an empty selection, arms none.
#[semio_framework_async_macros::async_test]
async fn canvas_layers_arms_a_world_gumball_for_the_selection() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let selected = LayoutInteractionSnapshot { ids: vec!["frame-1".into()], hovered_ids: Vec::new() };
    let config = LayoutWindowConfig::default();
    let json = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&LayoutWindowTransient::default()), &selected, transform::TOOL_ID);
    let layers: Value = serde_json::from_str(&json).expect("layer JSON");
    let gumball = layers.as_array().expect("layers").iter().find(|layer| layer["id"] == "meta:gumball").unwrap_or_else(|| panic!("transform plus a selection arms the gumball: {json}"));
    let schema = fixture_text!("../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧬️schema/🔣️gumball-meta/🔣️.json");
    let validator = semio_framework_schema::OwnedJsonSchemaValidator::compile(schema).expect("the gumball meta schema compiles");
    validator.validate_json(&gumball.to_string()).unwrap_or_else(|error| panic!("the layer is the host contract: {error:?}\n{gumball}"));
    assert_eq!((gumball["gumball"]["liveDispatch"].as_bool(), gumball["gumball"]["pivotLayer"].clone()), (Some(true), serde_json::json!([30.0, 30.0])), "a live gumball at frame-1's centre");
    let body: Vec<f64> = gumball["gumball"]["bodies"][0].as_array().expect("the selected frame's body").iter().map(|value| value.as_f64().expect("number")).collect();
    assert_eq!((gumball["gumball"]["bodies"].as_array().map(Vec::len), (body[0] + body[2] / 2.0, body[1] + body[3] / 2.0)), (Some(1), (30.0, 30.0)), "the body is the selected frame's rectangle, centred on the pivot");
    let selecting = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &selected, select::TOOL_ID);
    assert!(selecting.contains("meta:utility") && selecting.contains("select") && !selecting.contains("meta:gumball"), "select omits the gumball: {selecting}");
    let idle = canvas_layers(&doc, &LayoutConfig::default(), &config.canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), transform::TOOL_ID);
    assert!(!idle.contains("meta:gumball"), "transform with an empty selection omits the gumball: {idle}");
}

/// 🎛️ The shared transform-handle fixture drives the layer: the host gets exactly the armed handles in `config`, and a gumball with no armed handle is omitted.
#[semio_framework_async_macros::async_test]
async fn canvas_layers_draw_only_the_handles_the_app_config_arms() {
    use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfigMutation;
    use protocol::{ColdMutation as _, ColdMutationDiff as _};
    let fixture: Value = serde_json::from_str(include_str!("../../../🎚️config/🧪️tests/🧫️fixtures/transform-handles.json")).unwrap();
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let selected = LayoutInteractionSnapshot { ids: vec!["frame-1".into()], hovered_ids: Vec::new() };
    let schema = fixture_text!("../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧬️schema/🔣️gumball-meta/🔣️.json");
    let validator = semio_framework_schema::OwnedJsonSchemaValidator::compile(schema).expect("the gumball meta schema compiles");
    for row in fixture["cases"].as_array().unwrap() {
        let mut app = LayoutConfig::default();
        for step in row["toggles"].as_array().unwrap() {
            let operation = LayoutConfigMutation::SetTransformHandle { handle: step["handle"].as_str().unwrap().into(), enabled: step["enabled"].as_bool().unwrap() };
            app = protocol::apply_diff_cold(operation.diff(&app).diff(), &app).unwrap();
        }
        let layers: Value = serde_json::from_str(&canvas_layers(&doc, &app, &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &selected, transform::TOOL_ID)).unwrap();
        let gumball = layers.as_array().unwrap().iter().find(|layer| layer["id"] == "meta:gumball");
        assert_eq!(gumball.is_some(), row["gumball"].as_bool().unwrap(), "{}", row["name"]);
        if let Some(gumball) = gumball {
            assert_eq!(gumball["gumball"]["config"], row["handles"], "{}", row["name"]);
            validator.validate_json(&gumball.to_string()).unwrap_or_else(|error| panic!("{}: {error:?}", row["name"]));
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_labels_a_linked_pdf_when_it_has_no_proxy() {
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.links[0].artifact_kind = "s.stdio.pdf".into();
    doc.links[0].artifact_ref = "sheet".into();
    let json = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(json.contains("s.stdio.pdf") && json.contains(".preview"), "a linked pdf without a proxy shows its kind and a page mark: {json}");
    let mut far = LayoutWindowConfig::default();
    far.camera.zoom = 0.1;
    let overview = canvas_layers(&doc, &LayoutConfig::default(), &far.canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    assert!(!overview.contains(".preview") && !overview.contains("s.stdio.pdf"), "a zoomed-out sheet keeps the frame and drops the accurate mark: {overview}");
}

#[semio_framework_async_macros::async_test]
async fn canvas_layers_turns_a_rotated_proxy() {
    let image = semio_framework_pixels::RasterImage { width: 2, height: 1, pixels: vec![255, 0, 0, 255, 0, 0, 255, 255] };
    let png = semio_framework_pixels::encode_png(&image).expect("png");
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.links[0].state = Some("ready".into());
    doc.links[0].proxy_data_url = Some(format!("data:image/png;base64,{}", base64_encode(&png)));
    let frame = doc.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-image-1").expect("image");
    let semio_s_artifact_layout_layout_model::Frame::Image { bounds, .. } = frame else { panic!("image") };
    bounds.rotation = std::f64::consts::FRAC_PI_2;
    let json = canvas_layers(&doc, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    let layers: serde_json::Value = serde_json::from_str(&json).expect("layers");
    let layer = layers.as_array().expect("array").iter().find(|layer| layer["id"] == "frame-image-1.image").expect("rotated image");
    assert_eq!(layer["kind"], "image");
    let url = layer["dataUrl"].as_str().expect("data url");
    let payload = url.strip_prefix("data:image/png;base64,").expect("png url");
    let decoded = semio_framework_pixels::decode_png(&decode_base64(payload).expect("base64")).expect("png");
    assert_eq!((decoded.width, decoded.height), (1, 2));
    assert_eq!(&decoded.pixels[0..4], &[255, 0, 0, 255], "the left pixel turns to the top");
    assert_eq!(&decoded.pixels[4..8], &[0, 0, 255, 255], "the right pixel turns to the bottom");
}

#[test]
fn canvas_layers_preserves_an_authored_drawing_reference() {
    use semio_framework_value::{DslValue, FromValue};
    use semio_s_artifact_layout_layout_model::{drawing_member_at, DrawingSourceAddress, LayoutDrawingMember};

    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let reference = json!({"handle":{"childId":"dwg","target":{"artifactId":"rot","dialect":{"artifactKind":"s.draw.drawing","standard":"1","subset":"*"}}}});
    document.background_drawing = Some(LayoutDrawingMember::from_value(DslValue::from(reference)).expect("authored Drawing reference"));
    document.links[0].artifact_kind = "s.draw.drawing".into();
    document.links[0].artifact_ref = "rot".into();
    let original = document.background_drawing.as_ref().expect("document Drawing");
    let json = canvas_layers(&document, &LayoutConfig::default(), &LayoutWindowConfig::default().canvas(), None, &LayoutInteractionSnapshot::default(), select::TOOL_ID);
    let layers: Value = serde_json::from_str(&json).expect("Canvas layers");
    assert!(layers.as_array().expect("layer array").iter().any(|layer| layer["id"] == "layout.page-bg"));
    assert!(!json.contains("data:image/png;base64,"), "{json}");
    let member = drawing_member_at(&document, DrawingSourceAddress::Document).expect("document Drawing address").expect("authored member");
    assert!(std::ptr::eq(member, original));
}

#[test]
fn owning_layer_resolves_the_first_unlocked_layer_creates_one_on_a_layerless_page_and_refuses_all_locked() {
    use semio_s_artifact_layout_layout_mutations::LayoutMutation;
    let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page = &mut doc.pages[0];
    let mut mutations = Vec::new();
    if !page.layers.is_empty() {
        let first = page.layers[0].id.clone();
        assert_eq!(owning_layer(page, &mut mutations), Some(first));
        assert!(mutations.is_empty());
        for layer in &mut page.layers { layer.locked = true; }
        assert_eq!(owning_layer(page, &mut mutations), None);
        assert!(mutations.is_empty());
    }
    page.layers.clear();
    page.layer_ids.clear();
    assert_eq!(owning_layer(page, &mut mutations).as_deref(), Some("layer-1"));
    let [LayoutMutation::CreateLayer(created)] = mutations.as_slice() else { panic!("one CreateLayer") };
    assert_eq!((created.page_id.as_str(), created.id.as_str(), created.remove), (page.id.as_str(), "layer-1", false));
}

const FRAMING_STOCK: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
const FRAMING_TURN: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };

fn published_scene(doc: &semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, config: &LayoutWindowConfig) -> semio_plugin::Canvas2dScene {
    use semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork;
    let mut work = LayoutRenderWork::new();
    prepare_render_work(&mut work, doc, &LayoutConfig::default(), &config.canvas(), Some(&LayoutWindowTransient::default()), &LayoutInteractionSnapshot::default(), select::TOOL_ID).unwrap();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(472), semio_framework_job::Generation(2), FRAMING_STOCK, semio_framework_job::default_now_us, u64::MAX, u64::MAX);
    for _ in 0..2_000_000 {
        if caller.turn(FRAMING_TURN, |cx| work.advance(doc, None, cx)).unwrap() {
            caller.retire(FRAMING_STOCK);
            return work.take_scene();
        }
    }
    panic!("render did not terminate")
}

#[semio_framework_async_macros::async_test]
async fn window_framing_and_display_flags_reach_the_published_scene() {
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::zoom;
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut config = LayoutWindowConfig::default();
    let page = &doc.pages[0];
    let initial = published_scene(&doc, &config);
    let fitted = initial.framing.expect("a window frames its active page on first open");
    assert_eq!(fitted.bounds, [0.0, 0.0, page.width, page.height]);
    config.framing = zoom::zoom_to_page(&doc, &page.id, 9).unwrap();
    let zoomed = published_scene(&doc, &config);
    assert_eq!(zoomed.framing.map(|framing| (framing.revision, framing.bounds)), Some((9, [0.0, 0.0, page.width, page.height])));
    config.show_margins = false;
    assert_ne!(published_scene(&doc, &config).layers_json, zoomed.layers_json);
}

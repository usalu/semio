//! 🔑️ Every panel, for every kind of layer: no node may hold two children under one key, or the whole panel is refused.
use crate::config::RasterConfig;
use crate::panels::{catalogue, document, inspection, masks, style};
use crate::terminology::RasterPlayLabels;
use semio_plugin::{BuiltNode, TreeWindows, ViewModel};
use semio_s_artifact_raster_raster_content::RasterLayerContent;
use semio_s_artifact_raster_raster_model::{create_layer_of_kind, retire_raster_layer, RasterLayerMask, RasterLayerNode};

/// 🧹️ Returns the values of dropped trees to the arena, as the runtime's maintenance turns do between renders.
pub(super) fn drain() {
    while !semio_ui_contract::close_ui_value_page_with_grant(64, 4096).expect("value retirement queue stays valid").complete {}
}

fn duplicates(tree: BuiltNode, context: &str, found: &mut Vec<String>) {
    let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap_or_else(|error| panic!("{context}: {error:?}"));
    drain();
    let projection: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut pending = vec![&projection];
    while let Some(node) = pending.pop() {
        let Some(children) = node["children"].as_array() else { continue };
        let mut keys = std::collections::BTreeSet::new();
        for child in children {
            if let Some(key) = child["key"].as_str().filter(|key| !key.is_empty()) {
                if !keys.insert(key) {
                    found.push(format!("{context}: {key} twice under {}", node["key"]));
                }
            }
            pending.push(child);
        }
    }
}

pub(super) fn mask() -> RasterLayerMask {
    RasterLayerMask { enabled: true, linked: true, invert: false, width: None, height: None, image_key: None, transform: Default::default() }
}

/// 🧱️ Every layer the fixture names, each pixel and group layer also with a mask, plus one pixel layer per content kind.
pub(super) fn layers(fixture: &serde_json::Value) -> Vec<(String, RasterLayerNode)> {
    let mut layers = Vec::new();
    for kind in fixture["kinds"].as_array().unwrap() {
        let kind = kind.as_str().unwrap();
        let layer = create_layer_of_kind(kind).expect("a layer kind");
        let mut masked = layer.clone();
        match &mut masked {
            RasterLayerNode::Pixel { mask: held, .. } | RasterLayerNode::Group { mask: held, .. } => *held = Some(mask()),
            _ => {}
        }
        if masked != layer {
            layers.push((format!("masked {kind}"), masked));
        } else {
            retire_raster_layer(masked);
        }
        layers.push((kind.to_owned(), layer));
    }
    let renders: serde_json::Value = serde_json::from_str(include_str!("../../../../🖼️content-render/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for kind in fixture["contents"].as_array().unwrap() {
        let row = renders["renders"].as_array().unwrap().iter().find(|row| row["content"]["kind"] == *kind).expect("a content of each kind");
        let content: RasterLayerContent = semio_framework_pack_json::from_json_str(&row["content"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored content");
        let mut layer = create_layer_of_kind("pixel").expect("a layer kind");
        if let RasterLayerNode::Pixel { content: held, .. } = &mut layer {
            *held = Some(content);
        }
        layers.push((format!("{} content", kind.as_str().unwrap()), layer));
    }
    layers
}

#[test]
fn no_panel_holds_two_rows_under_one_key_for_any_layer_kind() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️layer-kinds.json")).unwrap();
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = &RasterPlayLabels::NATIVE_EN;
    let mut found = Vec::new();
    for (name, layer) in layers(&fixture) {
        let mut snapshot = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        let id = semio_s_artifact_raster_raster_model::layer_node_id(&layer).to_owned();
        snapshot.layers.push(layer);
        for target in fixture["paintTargets"].as_array().unwrap() {
            let config = RasterConfig { paint_target: target.as_str().unwrap().into(), ..Default::default() };
            let context = |panel: &str| format!("{panel} of a {name} layer, painting {target}");
            let selected = [id.clone()];
            duplicates(inspection::render(&snapshot, &config, &selected, labels).unwrap_or_else(|error| panic!("{}: {error:?}", context("inspection"))), &context("inspection"), &mut found);
            for (panel, tree) in [("arrange", inspection::render_arrange(&snapshot, &config, &selected, labels)), ("selection", inspection::render_selection(&snapshot, &config, &selected, labels)), ("filter", inspection::render_filter(&snapshot, &config, &selected, labels)), ("colors", inspection::render_colors(&config, &selected, labels))] {
                duplicates(tree.unwrap_or_else(|error| panic!("{}: {error:?}", context(panel))), &context(panel), &mut found);
            }
            duplicates(inspection::render_image(&snapshot, &config, labels).unwrap_or_else(|error| panic!("{}: {error:?}", context("image"))), &context("image"), &mut found);
            duplicates(style::render(&snapshot, &config, &selected, labels).unwrap_or_else(|error| panic!("{}: {error:?}", context("style"))), &context("style"), &mut found);
            duplicates(masks::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, masks::RASTER_PLAY_BODY_MASKS)).unwrap_or_else(|error| panic!("{}: {error:?}", context("masks"))), &context("masks"), &mut found);
            duplicates(document::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, document::RASTER_PLAY_BODY_LAYERS)).unwrap_or_else(|error| panic!("{}: {error:?}", context("layers"))), &context("layers"), &mut found);
            duplicates(catalogue::render(labels, &TreeWindows::for_body(&view, catalogue::RASTER_PLAY_BODY_CATALOGUE)).unwrap_or_else(|error| panic!("{}: {error:?}", context("catalogue"))), &context("catalogue"), &mut found);
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

//! 📏️ Every panel in every state keeps headroom under the fixed UI capacities: the rows of one list and the records of one
//! tree. Tools only change tool options, which are measures and take no UI records.
use super::sibling_key_laws::{drain, layers, mask};
use crate::config::RasterConfig;
use crate::panels::{catalogue, document, inspection, masks, style};
use crate::terminology::RasterPlayLabels;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, ViewModel};
use semio_s_artifact_raster_raster_model::{create_layer_of_kind, layer_node_id, RasterLayerNode};
use std::collections::BTreeMap;

/// 📊️ The fullest list and the fullest tree each panel reached.
#[derive(Default)]
struct Census {
    peaks: BTreeMap<&'static str, (usize, usize)>,
    over: Vec<String>,
}

impl Census {
    fn take(&mut self, panel: &'static str, state: &str, tree: UiAssemblyResult<BuiltNode>, rows: usize, records: usize) {
        let tree = tree.unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));
        let (mut widest, mut total, mut pending) = (0, 0, vec![&tree]);
        while let Some(node) = pending.pop() {
            total += 1;
            widest = widest.max(node.children.len());
            pending.extend(node.children.iter());
        }
        let peak = self.peaks.entry(panel).or_default();
        *peak = (peak.0.max(widest), peak.1.max(total));
        if widest > rows || total > records {
            self.over.push(format!("{panel}, {state}: {widest} of {rows} rows, {total} of {records} records"));
        }
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap_or_else(|error| panic!("{panel}, {state}: {error:?}"));
        drain();
    }
}

fn states(fixture: &serde_json::Value) -> Vec<(String, RasterLayerNode)> {
    let kinds: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️layer-kinds.json")).unwrap();
    let mut states = layers(&kinds);
    let mut curves = create_layer_of_kind("curves").expect("a layer kind");
    if let RasterLayerNode::Adjustment { params, .. } = &mut curves {
        let points = semio_framework_pack_json::from_json_str(&serde_json::json!({ "points": fixture["curvePoints"] }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored points");
        std::mem::replace(params, points).retire();
    }
    states.push(("sixteen-point curves".into(), curves));
    for kind in ["pixel", "group"] {
        let mut styled = create_layer_of_kind(kind).expect("a layer kind");
        if let RasterLayerNode::Pixel { style, mask: held, .. } | RasterLayerNode::Group { style, mask: held, .. } = &mut styled {
            *style = Some(semio_framework_pack_json::from_json_str(&fixture["style"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored style"));
            *held = Some(mask());
        }
        states.push((format!("styled masked {kind}"), styled));
    }
    states
}

#[test]
fn every_panel_state_keeps_headroom_under_the_fixed_capacities() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️capacity.json")).unwrap();
    let filters: serde_json::Value = serde_json::from_str(include_str!("../../../🎚️config/🧪️tests/🧫️fixtures/filter-options.json")).unwrap();
    let share = 100 - fixture["headroomPercent"].as_u64().unwrap() as usize;
    let rows = semio_ui_contract::UI_FIXED_LIST_ITEMS * share / 100;
    let records = semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET * share / 100;
    let ledger = semio_ui_contract::TREE_WINDOW_BODY_NODE_BUDGET;
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut filter_states: Vec<(String, semio_framework_value::DslValue)> = filters["cases"].as_array().unwrap().iter().map(|case| {
        let kind = case["filter"].as_str().unwrap();
        (kind.to_owned(), semio_s_artifact_raster_raster_editor_session::config::initial_filter_params(kind))
    }).collect();
    filter_states.push(("curves".into(), semio_framework_value::DslValue::from(serde_json::json!({ "points": fixture["curvePoints"] }))));
    let mut census = Census::default();
    for (name, layer) in states(&fixture) {
        let id = layer_node_id(&layer).to_owned();
        let mut snapshot = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        for _ in 0..fixture["moveIntoGroups"].as_u64().unwrap() {
            snapshot.layers.push(create_layer_of_kind("group").expect("a layer kind"));
        }
        snapshot.guides = (0..fixture["guides"].as_u64().unwrap()).map(|index| semio_s_artifact_raster_raster_model::RasterGuide { axis: Default::default(), position: index as f64 }).collect();
        let other = layer_node_id(&snapshot.layers[0]).to_owned();
        snapshot.layers.push(layer);
        for target in ["pixels", "mask"] {
            for selecting in [false, true] {
                let mut config = RasterConfig { paint_target: target.into(), recent_colors: fixture["recentColors"].as_str().unwrap().into(), ..Default::default() };
                if selecting {
                    let selection = serde_json::json!({ "layerId": id, "target": target, "width": 32, "height": 32, "spans": [{ "start": 0, "length": 4, "coverage": 255 }] });
                    config.pixel_selection = Some(semio_framework_pack_json::from_json_str(&selection.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("authored selection"));
                }
                for (language, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
                    for selected in [vec![], vec![id.clone()], vec![id.clone(), other.clone()]] {
                        let state = format!("{name}, {} selected, painting {target}, pixel selection {selecting}, {language}", selected.len());
                        census.take("inspection", &state, inspection::render(&snapshot, &config, &selected, labels), rows, records);
                        census.take("arrange", &state, inspection::render_arrange(&snapshot, &config, &selected, labels), rows, records);
                        census.take("selection", &state, inspection::render_selection(&snapshot, &config, &selected, labels), rows, records);
                        census.take("filter", &state, inspection::render_filter(&snapshot, &config, &selected, labels), rows, records);
                        census.take("colors", &state, inspection::render_colors(&config, &selected, labels), rows, records);
                        census.take("layer effects", &state, style::render(&snapshot, &config, &selected, labels), rows, records);
                        census.take("image", &state, inspection::render_image(&snapshot, &config, labels), rows, records);
                        census.take("layers", &state, document::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, document::RASTER_PLAY_BODY_LAYERS)), ledger, ledger);
                        census.take("masks", &state, masks::render(&snapshot, &config, labels, &TreeWindows::for_body(&view, masks::RASTER_PLAY_BODY_MASKS)), ledger, ledger);
                        census.take("catalogue", &state, catalogue::render(labels, &TreeWindows::for_body(&view, catalogue::RASTER_PLAY_BODY_CATALOGUE)), ledger, ledger);
                    }
                    if matches!(name.as_str(), "pixel" | "masked pixel") {
                        for (kind, params) in &filter_states {
                            let drafted = RasterConfig { filter_kind: kind.clone(), filter_params: Some(params.clone()), ..config.clone() };
                            let state = format!("{name}, filter {kind}, painting {target}, pixel selection {selecting}, {language}");
                            census.take("filter", &state, inspection::render_filter(&snapshot, &drafted, std::slice::from_ref(&id), labels), rows, records);
                        }
                    }
                }
            }
        }
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    }
    for (panel, (widest, total)) in &census.peaks {
        println!("{panel}: {widest} of {} rows, {total} of {ledger} records", semio_ui_contract::UI_FIXED_LIST_ITEMS);
    }
    assert!(census.over.is_empty(), "{}", census.over.join("\n"));
}

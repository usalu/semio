#[allow(unused_imports)]
use crate::editor::bim::kit::window_config;
use crate::editor::bim::modes::edit::windows::plan::config::*;
use protocol::{DiffAlgebra, ColdMutation, Mutation, OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

fn pinned() -> BimPlanWindowConfig {
    BimPlanWindowConfig { view: "v-first".into(), framed: true, isolated_elements: vec!["w-south".into()], hidden_elements: vec!["w-east".into()], selected_options: Vec::new(), workset_visibility: Vec::new(), cameras: vec![crate::editor::bim::kit::ViewPose { view: "v-other".into(), x: 1.0, y: 2.0, zoom: 25.0 }], viewport: store::Viewport2d { x: 3.0, y: -2.0, zoom: 55.0 } }
}

fn replace(config: BimPlanWindowConfig) -> BimPlanWindowConfigMutation {
    BimPlanWindowConfigMutation::Replace(Replace { config })
}

#[semio_framework_async_macros::async_test]
async fn the_default_shows_no_view_and_waits_to_be_framed() {
    let config = BimPlanWindowConfig::default();
    assert!(config.view.is_empty() && !config.framed);
}

#[semio_framework_async_macros::async_test]
async fn the_replace_mutation_diff_names_only_the_fields_that_differ() {
    let base = pinned();
    let outcome = replace(BimPlanWindowConfig { view: "v-other".into(), ..base.clone() }).diff(&base);
    assert_eq!(outcome.diff(), &BimPlanWindowConfigDiff { view: Some("v-other".into()), ..BimPlanWindowConfigDiff::default() });
    assert!(replace(base.clone()).diff(&base).diff().is_empty());
}

#[semio_framework_async_macros::async_test]
async fn the_config_round_trips_through_text_pack_and_the_op_codecs() {
    let config = pinned();
    assert_eq!(BimPlanWindowConfig::parse_dsl(&config.print_dsl()).expect("text"), config);
    assert_eq!(BimPlanWindowConfig::decode_pack(&config.encode_pack()).expect("pack"), config);
    let mutation = replace(config);
    assert_eq!(BimPlanWindowConfigMutation::parse_op(&mutation.print_op()).expect("op text"), mutation);
    assert_eq!(BimPlanWindowConfigMutation::decode_op(&mutation.encode_op().expect("encode")).expect("op binary"), mutation);
}

#[test]
fn every_view_keeps_its_camera_across_view_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️view-cameras.json")).expect("the fixture is JSON");
    let viewport = |row: &serde_json::Value| store::Viewport2d { x: row["x"].as_f64().unwrap(), y: row["y"].as_f64().unwrap(), zoom: row["zoom"].as_f64().unwrap() };
    let start = &fixture["start"];
    let mut config = BimPlanWindowConfig { view: start["view"].as_str().unwrap().into(), framed: start["framed"].as_bool().unwrap(), viewport: viewport(&start["viewport"]), ..BimPlanWindowConfig::default() };
    for step in fixture["steps"].as_array().expect("steps") {
        match step["show"].as_str() {
            Some(view) => {
                let shown = config.view.clone();
                config = config.showing(Some(&shown), view);
                assert_eq!((config.view.as_str(), config.framed, config.viewport), (view, step["framed"].as_bool().unwrap(), viewport(&step["viewport"])), "{step}");
            }
            None => (config.viewport, config.framed) = (viewport(&step["look"]), true),
        }
    }
}

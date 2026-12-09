//! 🗜️ LAW: controls in a tree row's value column degrade gracefully — buttons collapse to icon cells before an input shrinks below its minimum, and the input takes the remaining space.
//!
//! Oracle: `🖱️ui/🧪️tests/🧫️fixtures/🗜️tree-value-controls/🔣️.json`; its React twin is `🗜️tree-value-controls/🟦️.ts` beside this file, which pins the same cases against `resolveTreeValueControls`.

use semio_ui_wgpu_layout::tree_value_controls::{resolve_tree_value_controls, TreeValueControl, TREE_VALUE_INPUT_MIN};
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🗜️tree-value-controls/🔣️.json")).expect("tree value controls fixture")
}

fn control(value: &Value) -> TreeValueControl {
    match value["kind"].as_str().expect("control kind") {
        "input" => TreeValueControl::Input,
        "button" => TreeValueControl::Button { caption: value["captionPx"].as_f64().expect("captionPx") as f32, icon: value["iconPx"].as_f64().expect("iconPx") as f32 },
        other => panic!("unknown control kind {other}"),
    }
}

#[test]
fn the_input_minimum_is_the_one_the_fixture_was_pinned_against() {
    assert!((f64::from(TREE_VALUE_INPUT_MIN) - law()["inputMinPx"].as_f64().expect("inputMinPx")).abs() <= 1e-6);
}

#[test]
fn every_fixture_case_resolves_to_the_pinned_presentation() {
    let law = law();
    for entry in law["cases"].as_array().expect("cases") {
        let name = entry["name"].as_str().expect("case name");
        let controls: Vec<TreeValueControl> = entry["controls"].as_array().expect("controls").iter().map(control).collect();
        let presentation = resolve_tree_value_controls(entry["columnWidthPx"].as_f64().expect("columnWidthPx") as f32, controls.iter().copied(), entry["gapPx"].as_f64().expect("gapPx") as f32, entry["labels"] == "icons");
        assert_eq!(presentation.captions_visible, entry["expect"]["captionsVisible"].as_bool().expect("captionsVisible"), "{name} captions");
        match entry["expect"]["inputWidthPx"].as_f64() {
            Some(width) => assert!((f64::from(presentation.input_width.unwrap_or_else(|| panic!("{name} input width"))) - width).abs() <= 1e-3, "{name} input width {:?}", presentation.input_width),
            None => assert!(presentation.input_width.is_none(), "{name} has no input"),
        }
        println!("tree-value-controls case {name}: captions {} input {:?}", presentation.captions_visible, presentation.input_width);
    }
}

use super::classify::{class_of, equal_interval_thresholds, quantile_thresholds, ramp_color, CATEGORY_COLORS};
use super::table::{page, TableView};
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn document(fixture: &Value) -> GisMapSnapshot {
    let collection = |name: &str| fixture["features"][name].as_array().expect("collection").iter().map(|data| MapFeature { id: data["id"].as_str().expect("id").into(), data: DslValue::from(data) }).collect();
    GisMapSnapshot { positions: collection("positions"), routes: collection("routes"), regions: collection("regions"), ..Default::default() }
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().expect("list").iter().map(|item| item.as_str().expect("text").to_string()).collect()
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("list").iter().map(|item| item.as_f64().expect("number")).collect()
}

fn select(case: &Value) -> select_by_attribute::SelectByAttribute {
    let field = |key: &str| case[key].as_str().expect("field").to_string();
    select_by_attribute::SelectByAttribute { attribute: field("attribute"), operator: field("operator"), value: field("value") }
}

/// 🔤️ Names file like in a dictionary, whatever order they arrive in.
#[test]
fn names_sort_in_dictionary_order() {
    let expected = texts(&fixture()["dictionary"]);
    let mut names: Vec<Attribute> = expected.iter().rev().cloned().map(Attribute::Text).collect();
    names.sort_by(Attribute::order);
    assert_eq!(names.iter().map(Attribute::text).collect::<Vec<_>>(), expected);
}

#[test]
fn selection_by_attribute_follows_the_neutral_cases() {
    let fixture = fixture();
    let document = document(&fixture);
    for case in fixture["matches"].as_array().expect("matches") {
        assert_eq!(matches(&select(case), &document).expect("matches"), texts(&case["ids"]), "{case}");
    }
    for case in fixture["refusals"].as_array().expect("refusals") {
        assert_eq!(matches(&select(case), &document).expect_err("refused").code.as_str(), case["code"].as_str().expect("code"), "{case}");
    }
}

#[test]
fn classes_and_ramps_follow_the_neutral_cases() {
    let fixture = fixture();
    for case in fixture["classing"].as_array().expect("classing") {
        let (values, classes) = (numbers(&case["values"]), case["classes"].as_u64().expect("classes") as u32);
        for (mode, cuts) in [("equalInterval", equal_interval_thresholds(&values, classes)), ("quantile", quantile_thresholds(&values, classes))] {
            let expected = numbers(&case[mode]["thresholds"]);
            assert_eq!(cuts.len(), expected.len(), "{mode} {case}");
            assert!(cuts.iter().zip(&expected).all(|(left, right)| (left - right).abs() <= 1e-12 * right.abs().max(1.0)), "{mode} {cuts:?} {case}");
            assert_eq!(values.iter().map(|value| class_of(*value, &cuts)).collect::<Vec<_>>(), numbers(&case[mode]["classes"]).into_iter().map(|class| class as usize).collect::<Vec<_>>(), "{mode} {case}");
        }
    }
    for case in fixture["ramps"].as_array().expect("ramps") {
        let classes = case["classes"].as_u64().expect("classes") as u32;
        assert_eq!((0..classes as usize).map(|index| ramp_color(index, classes)).collect::<Vec<_>>(), texts(&case["colors"]));
    }
    assert_eq!(CATEGORY_COLORS.to_vec(), texts(&fixture["palette"]));
}

#[test]
fn colouring_by_attribute_follows_the_neutral_cases() {
    let fixture = fixture();
    let document = document(&fixture);
    for case in fixture["colourings"].as_array().expect("colourings") {
        let payload = colour_by_attribute::ColourByAttribute { attribute: case["attribute"].as_str().expect("attribute").into(), mode: case["mode"].as_str().expect("mode").into(), classes: case["classes"].as_u64().expect("classes") as u32 };
        let selected = texts(&case["selected"]);
        let coloured = colors(&payload, &document, &selected).expect("colours");
        let expected = case["colors"].as_object().expect("colors");
        assert_eq!(coloured.len(), expected.values().filter(|color| !color.is_null()).count(), "{case}");
        for (_, feature, color) in coloured {
            assert_eq!(Some(color.as_str()), expected[&feature.id].as_str(), "{case} {}", feature.id);
        }
        assert_eq!(colour_emit(&payload, &document, &selected).expect("emit").artifact_mutations.len(), expected.values().filter(|color| !color.is_null()).count());
    }
    assert_eq!(reset_emit(&document, &[]).err().expect("refused").code.as_str(), "gis.map.attribute-selection-empty");
    assert!(reset_emit(&document, &["a".into()]).expect("emit").artifact_mutations.is_empty());
}

#[test]
fn the_table_sorts_filters_and_pages_like_the_neutral_cases() {
    let fixture = fixture();
    let document = document(&fixture);
    for case in fixture["table"].as_array().expect("table") {
        let view = TableView::parse(&case["view"].to_string());
        let shown = page(&document, &view);
        assert_eq!(shown.columns, texts(&case["columns"]), "{case}");
        assert_eq!(shown.rows.iter().map(|row| row.id.to_string()).collect::<Vec<_>>(), texts(&case["ids"]), "{case}");
        assert_eq!((shown.matching, shown.page), (case["matching"].as_u64().expect("matching") as usize, case["page"].as_u64().expect("page") as usize), "{case}");
    }
    let view = TableView::default().changed("sort", "a:floors").changed("direction", "").changed("page", "2");
    assert_eq!(TableView::parse(&view.stored()), view);
    assert!(TableView::default().stored().is_empty());
    assert_eq!(view.changed("filter", "x").page, 0);
}

#[test]
fn the_context_menu_offers_the_neutral_cases() {
    let fixture = fixture();
    let document = document(&fixture);
    for case in fixture["quickColourings"].as_array().expect("quick colourings") {
        let offered: Vec<Value> = quick_colourings(&document, &texts(&case["selected"])).into_iter().map(|(name, mode)| serde_json::json!([name, mode])).collect();
        assert_eq!(Value::Array(offered), case["offered"], "{case}");
    }
    let offered: Vec<Value> = quick_selections(&document).into_iter().map(|(name, values)| serde_json::json!([name, values.iter().map(classify::Attribute::text).collect::<Vec<_>>()])).collect();
    assert_eq!(Value::Array(offered), fixture["quickSelections"]);
}

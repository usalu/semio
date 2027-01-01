//! 🧪️ "Select same" against the shared cases.
use super::*;

fn color(value: &serde_json::Value) -> [f64; 4] {
    std::array::from_fn(|at| value[at].as_f64().unwrap())
}

fn paint(value: &serde_json::Value) -> Option<Paint> {
    Some(match value["kind"].as_str()? {
        "solid" => Paint::Solid(color(&value["color"])),
        "pattern" => Paint::Pattern { key: value["key"].as_str().unwrap().to_string(), opacity: value["opacity"].as_f64().unwrap() },
        kind => {
            let kind = ["linearGradient", "radialGradient", "conicGradient"].into_iter().find(|name| *name == kind).unwrap();
            Paint::Gradient { kind, stops: value["stops"].as_array().unwrap().iter().map(|stop| (stop["offset"].as_f64().unwrap(), color(&stop["color"]))).collect() }
        }
    })
}

#[test]
fn similar_layers_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    for group in [&fixture, &fixture["paintedStroke"], &fixture["patternOpacity"]] {
    let items: Vec<Item> = group["items"].as_array().unwrap().iter().map(|item| Item { id: text(&item["id"]), kind: text(&item["type"]), fill: paint(&item["fill"]), stroke: item["stroke"].as_object().map(|stroke| (paint(&stroke["paint"]).unwrap(), stroke["width"].as_f64().unwrap())), opacity: item["opacity"].as_f64().unwrap(), font: item["font"].as_str().map(str::to_string) }).collect();
    for case in group["cases"].as_array().unwrap() {
        let criterion = match case["criterion"].as_str().unwrap() {
            "fill" => Criterion::Fill,
            "stroke" => Criterion::Stroke,
            "strokeWidth" => Criterion::StrokeWidth,
            "type" => Criterion::Kind,
            "opacity" => Criterion::Opacity,
            "font" => Criterion::Font,
            _ => Criterion::Appearance,
        };
        let selected: Vec<String> = case["selected"].as_array().unwrap().iter().map(text).collect();
        assert_eq!(serde_json::json!(similar(&items, &selected, criterion, SIMILARITY_TOLERANCE)), case["expected"], "{case}");
    }
    }
}

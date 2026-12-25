use super::super::ChartSeries;
use super::*;

fn law() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("readout fixture")
}

fn view(input: &Value) -> ChartView {
    let series = input["series"]
        .as_array()
        .expect("series")
        .iter()
        .map(|row| ChartSeries { label: row["name"].as_str().expect("name").to_string(), values: row["values"].as_array().expect("values").iter().map(|value| value.as_f64().expect("value")).collect() })
        .collect();
    let kind = if input["kind"] == "columns" { ChartKind::StackedColumns } else { ChartKind::Lines };
    ChartView {
        kind,
        x_title: "x".into(),
        y_title: input["yTitle"].as_str().expect("title").into(),
        x_ticks: Vec::new(),
        series,
        width: input["width"].as_f64().expect("width"),
        height: input["height"].as_f64().expect("height"),
        decimal_comma: input["locale"] == "de",
    }
}

#[test]
fn the_records_match_the_language_neutral_fixture() {
    for case in law()["charts"].as_array().expect("charts") {
        let input = &case["input"];
        let view = view(input);
        let at: Vec<String> = input["at"].as_array().expect("at").iter().map(|label| label.as_str().expect("label").to_string()).collect();
        let readout = ChartReadout { unit: chart_unit(&view.y_title), at: &|index| at[index].clone(), locale: if input["locale"] == "de" { Locale::De } else { Locale::En } };
        let name = input["name"].as_str().expect("name");
        assert_eq!(Value::Array(chart_readout_records(&view, name, &readout)), case["records"], "{}", case["case"]);
        let layers: Value = serde_json::from_str(&chart_readout_layers_json(&view, name, &readout)).expect("layer json");
        assert!(layers.as_array().expect("layers").ends_with(case["records"].as_array().expect("records")));
    }
}

#[test]
fn a_year_of_hours_ships_only_the_drawn_points_and_keeps_its_extreme() {
    let mut values = vec![1.0; 8760];
    values[4321] = 500.0;
    let view = ChartView { kind: ChartKind::Lines, x_title: "x".into(), y_title: "Load [kW]".into(), x_ticks: Vec::new(), series: vec![ChartSeries { label: "s".into(), values }], width: 640.0, height: 320.0, decimal_comma: false };
    let records = chart_readout_records(&view, "n", &ChartReadout { unit: "kW", at: &|index| index.to_string(), locale: Locale::En });
    let points = records[1]["chartSeries"]["points"].as_array().expect("points");
    assert!(points.len() <= 1024);
    assert!(points.iter().any(|point| point[3] == "4321" && point[4] == "500 kW"));
}

#[test]
fn an_empty_chart_carries_no_readout() {
    let view = ChartView { kind: ChartKind::Lines, x_title: "x".into(), y_title: "y".into(), x_ticks: Vec::new(), series: Vec::new(), width: 640.0, height: 320.0, decimal_comma: false };
    let readout = ChartReadout { unit: "", at: &|index| index.to_string(), locale: Locale::En };
    assert_eq!(chart_readout_layers_json(&view, "n", &readout), chart_quiet_layers_json(&view));
}

#[test]
fn a_plain_chart_tells_the_host_to_keep_idle_pointer_moves() {
    let view = view(&law()["charts"][0]["input"]);
    let layers: Value = serde_json::from_str(&chart_quiet_layers_json(&view)).expect("layer json");
    assert_eq!(layers.as_array().expect("layers").last(), Some(&law()["quiet"]));
    assert_eq!(chart_quiet_record(), law()["quiet"]);
}

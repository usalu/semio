use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("chart fixture")
}

fn view(kind: ChartKind, series: Vec<Vec<f64>>) -> ChartView {
    ChartView { kind, x_title: "x".into(), y_title: "y \"kWh\"".into(), x_ticks: vec![(0, "Jan".into())], series: series.into_iter().enumerate().map(|(index, values)| ChartSeries { label: format!("s{index}"), values }).collect(), width: 640.0, height: 320.0, decimal_comma: false }
}

#[test]
fn the_axis_spans_nice_bounds_around_the_data() {
    for case in law()["ranges"].as_array().expect("ranges") {
        let series = case["series"].as_array().expect("series").iter().map(|row| row.as_array().expect("row").iter().map(|value| value.as_f64().expect("value")).collect()).collect();
        let kind = if case["kind"] == "columns" { ChartKind::StackedColumns } else { ChartKind::Lines };
        let (low, high) = view(kind, series).value_range();
        assert!((low - case["range"][0].as_f64().expect("low")).abs() < 1e-9 && (high - case["range"][1].as_f64().expect("high")).abs() < 1e-9, "{case}: {low} {high}");
    }
}

#[test]
fn a_year_of_hours_is_reduced_without_losing_its_extremes() {
    let mut values: Vec<f64> = (0..8760).map(|index| (f64::from(index) / 7.0).sin() * 10.0).collect();
    values[4321] += 100.0;
    values[77] -= 90.0;
    let points = chart_envelope(&values, 300);
    assert!(points.len() <= 600);
    let law = law();
    for (key, found) in [("maximum", points.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))), ("minimum", points.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1)))] {
        let (position, value) = found.expect("points");
        assert_eq!(position, law["envelope"][key][0].as_f64().expect("position"));
        assert!((value - law["envelope"][key][1].as_f64().expect("value")).abs() < 1e-5);
    }
    assert!(points.windows(2).all(|pair| pair[0].0 <= pair[1].0));
}

#[test]
fn layers_are_valid_json_with_one_mark_per_series_and_a_legend_only_for_two_or_more() {
    let layers = |kind, series| serde_json::from_str::<serde_json::Value>(&chart_layers_json(&view(kind, series))).expect("layer json");
    let ids = |value: &serde_json::Value| value.as_array().expect("layers").iter().map(|layer| layer["id"].as_str().expect("id").to_string()).collect::<Vec<_>>();
    let single = ids(&layers(ChartKind::Lines, vec![vec![1.0, 2.0]]));
    assert!(single.contains(&"series-0".to_string()) && !single.iter().any(|id| id.starts_with("legend-")));
    let stacked = ids(&layers(ChartKind::StackedColumns, vec![vec![1.0, 2.0], vec![3.0, 0.0]]));
    assert!(stacked.contains(&"column-0-1".to_string()) && !stacked.contains(&"column-1-1".to_string()) && stacked.contains(&"legend-1".to_string()));
    let mut unique = stacked.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), stacked.len());
    assert!(ids(&layers(ChartKind::Lines, Vec::new())).contains(&"card".to_string()));
}

#[test]
fn lines_keep_missing_samples_as_gaps_even_when_decimated() {
    let mut chart = view(ChartKind::Lines, vec![vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, f64::NAN, 4.0, f64::INFINITY, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0]]);
    chart.width = 84.0;
    let layers: serde_json::Value = serde_json::from_str(&chart_layers_json(&chart)).expect("layer json");
    let runs: Vec<_> = layers.as_array().unwrap().iter().filter(|layer| layer["id"].as_str().unwrap().starts_with("series-0")).collect();
    assert_eq!(runs.len(), 3);
    let xs = |layer: &serde_json::Value| layer["segments"].as_array().unwrap().iter().filter_map(|segment| segment["to"][0].as_f64()).collect::<Vec<_>>();
    assert_eq!(xs(runs[0]).len(), 2);
    assert!(xs(runs[0]).iter().all(|x| *x <= 65.6));
    assert_eq!(runs[1]["fill"]["kind"], "solid");
    assert_eq!(xs(runs[1]), vec![65.0, 67.0, 67.0, 65.0]);
    assert_eq!(xs(runs[2]).len(), 2);
    assert!(xs(runs[2]).iter().all(|x| *x >= 66.4));
}

#[test]
fn flat_decimated_runs_remain_visible_without_crossing_gaps() {
    let mut chart = view(ChartKind::Lines, vec![vec![2.0, 2.0, 2.0, 2.0, f64::NAN, 3.0, 3.0, 3.0, 3.0]]);
    chart.width = 84.0;
    let layers: serde_json::Value = serde_json::from_str(&chart_layers_json(&chart)).expect("layer json");
    let runs: Vec<_> = layers.as_array().unwrap().iter().filter(|layer| layer["id"].as_str().unwrap().starts_with("series-0")).collect();
    assert_eq!(runs.len(), 2);
    let xs = |layer: &serde_json::Value| layer["segments"].as_array().unwrap().iter().filter_map(|segment| segment["to"][0].as_f64()).collect::<Vec<_>>();
    assert_eq!(xs(runs[0]), vec![64.0, 65.5]);
    assert_eq!(xs(runs[1]), vec![66.5, 68.0]);
}

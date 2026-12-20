//! 🧪️ Fleet overview totals must materialize only the series shown by the selected preset.

use super::{Freshness, Point, Preset, Row, total_row};
use std::collections::BTreeMap;

const INPUT: &str = include_str!("../../../🧪️tests/🧫️fixtures/📊️fleet/overview-history-input.csv");
const OUTPUT: &str = include_str!("../../../🧪️tests/🧫️fixtures/📊️fleet/overview-history-output.csv");

fn point(fields: impl Iterator<Item = f64>) -> Point {
    <Point>::try_from(fields.collect::<Vec<_>>()).unwrap()
}

fn displayed_series(cells: &str) -> Vec<Point> {
    cells.split('|').filter(|cell| !cell.is_empty())
        .map(|cell| point(cell.split(':').map(|value| value.parse().unwrap())))
        .collect()
}

#[test]
fn totals_materialize_only_the_histories_in_the_overview_preset() {
    let mut workers = BTreeMap::new();
    for line in INPUT.lines().skip(1) {
        let mut fields = line.split(',');
        let origin = fields.next().unwrap();
        let row = workers.entry(origin).or_insert_with(|| Row::empty(origin));
        row.freshness = match fields.next().unwrap() {
            "live" => Freshness::Live,
            "stale" => Freshness::Stale,
            status => panic!("unexpected freshness {status}"),
        };
        let series = match fields.next().unwrap() {
            "cpu" => &mut row.cpu_series,
            "units" => &mut row.units_series,
            field => panic!("unexpected series {field}"),
        };
        series.push(point(fields.map(|value| value.parse().unwrap())));
    }
    let workers = workers.into_values().collect::<Vec<_>>();
    for (line, preset) in OUTPUT.lines().skip(1).zip(Preset::ALL) {
        let mut fields = line.split(',');
        assert_eq!(format!("{preset:?}").to_ascii_lowercase(), fields.next().unwrap());
        let expected = (displayed_series(fields.next().unwrap()), displayed_series(fields.next().unwrap()));
        let actual = total_row(&workers, preset.columns());
        assert_eq!((actual.cpu_series, actual.units_series), expected, "{preset:?}");
    }
    assert_eq!(OUTPUT.lines().count() - 1, Preset::ALL.len());
}

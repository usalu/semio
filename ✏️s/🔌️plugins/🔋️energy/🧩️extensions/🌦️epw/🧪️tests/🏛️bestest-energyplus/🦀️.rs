//! 🏛️ Every bundled ANSI/ASHRAE 140 §5.2 case over a whole Denver year through the production EPW reader and job, judged per metric against the committed EnergyPlus 25.2.0 runs.
//!
//! Runs in optimized builds only. `SEMIO_ENERGY_BESTEST_RESULTS=<absolute directory>` also writes each case's native result document for an independent second comparison.

use semio_s_plugin_energy_engine_bestest as bestest;
use semio_s_plugin_energy_engine_sim as sim;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

const ACCEPTANCE: &str = include_str!("../../../../🔨️modules/⚡️simulation/⚙️engine/🏛️bestest/🧪️tests/🧫️fixtures/acceptance.json");

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures")
}

struct Row {
    case: &'static str,
    metric: &'static str,
    native: f64,
    reference: f64,
    difference: f64,
    tolerance: Option<f64>,
}

impl Row {
    fn passed(&self) -> bool {
        self.tolerance.is_none_or(|tolerance| self.difference.abs() <= tolerance)
    }
}

fn number(value: &Value, path: &str) -> f64 {
    value.pointer(path).and_then(Value::as_f64).unwrap_or_else(|| panic!("reference has no number at {path}"))
}

fn compare(case: &'static str, native: &Value, reference: &Value, acceptance: &Value) -> Vec<Row> {
    let mut rows = Vec::new();
    let series = |value: &Value| value.pointer("/hourly/zoneAirTemperatureC").and_then(Value::as_array).expect("hourly zone temperature").iter().map(|hour| hour.as_f64().expect("temperature")).collect::<Vec<_>>();
    let (ours, theirs) = (series(native), series(reference));
    assert_eq!((ours.len(), theirs.len()), (8760, 8760), "case {case} needs a whole year from both producers");
    let rmse = (ours.iter().zip(&theirs).map(|(a, b)| (a - b) * (a - b)).sum::<f64>() / 8760.0).sqrt();
    rows.push(Row { case, metric: "hourly temperature RMSE K", native: rmse, reference: 0.0, difference: rmse, tolerance: Some(number(acceptance, "/zoneTemperatureRmseK")) });
    if bestest::is_free_float(case) {
        for (metric, path, tolerance) in [("minimum temperature C", "/freeFloat/minC", Some("/freeFloatK")), ("maximum temperature C", "/freeFloat/maxC", Some("/freeFloatK")), ("mean temperature C", "/freeFloat/meanC", None)] {
            let (value, expected) = (number(native, path), number(reference, path));
            rows.push(Row { case, metric, native: value, reference: expected, difference: value - expected, tolerance: tolerance.map(|key| number(acceptance, key)) });
        }
    } else {
        for (metric, path, tolerance) in [("annual heating kWh", "/annual/heatingKwh", "/annualHeatingRelative"), ("annual cooling kWh", "/annual/coolingKwh", "/annualCoolingRelative"), ("peak heating kW", "/peak/heatingKw", "/peakRelative"), ("peak cooling kW", "/peak/coolingKw", "/peakRelative")] {
            let (value, expected) = (number(native, path), number(reference, path));
            rows.push(Row { case, metric, native: value, reference: expected, difference: (value - expected) / expected, tolerance: Some(number(acceptance, tolerance)) });
        }
    }
    rows
}

#[test]
#[cfg_attr(debug_assertions, ignore = "whole-year runs need an optimized build")]
fn every_bestest_case_agrees_with_energyplus() {
    let acceptance: Value = serde_json::from_str(ACCEPTANCE).expect("acceptance fixture");
    let epw = std::fs::read_to_string(fixtures().join("🌦️denver-tmy/🌦️.epw")).expect("committed Denver weather year");
    let weather = semio_s_plugin_energy_epw::parse(&epw).expect("Denver weather decodes");
    let warmup_days = acceptance["warmupDays"].as_u64().expect("warmup days") as u32;
    let output = std::env::var_os("SEMIO_ENERGY_BESTEST_RESULTS").map(PathBuf::from);
    if let Some(directory) = &output {
        std::fs::create_dir_all(directory).expect("results directory");
    }
    let next = AtomicUsize::new(0);
    let documents = Mutex::new(vec![None; bestest::CASES.len()]);
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(4);
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(case) = bestest::CASES.get(index).copied() else { break };
                let case_started = Instant::now();
                let results = sim::testing::run_preborn_factory(|operation| bestest::simulation_job(operation, case, weather.clone(), warmup_days).unwrap_or_else(|failure| panic!("case {case} must admit: {failure:?}"))).unwrap_or_else(|error| panic!("case {case} must run: {error:?}"));
                let document = bestest::results_report_json(case, &results, "🌦️.epw", "");
                println!("case {case} finished in {:.1} s", case_started.elapsed().as_secs_f64());
                documents.lock().expect("results")[index] = Some(document);
            });
        }
    });
    println!("{} cases on {workers} workers in {:.1} s", bestest::CASES.len(), started.elapsed().as_secs_f64());
    let mut rows = Vec::new();
    let mut unreferenced = Vec::new();
    for (case, document) in bestest::CASES.iter().copied().zip(documents.into_inner().expect("results")) {
        let document = document.unwrap_or_else(|| panic!("case {case} produced no result"));
        if let Some(directory) = &output {
            std::fs::write(directory.join(format!("{case}.json")), &document).expect("result document");
        }
        match std::fs::read_to_string(fixtures().join(format!("🏛️bestest-{case}/🔮️energyplus.json"))) {
            Ok(reference) => rows.extend(compare(case, &serde_json::from_str(&document).expect("native result"), &serde_json::from_str(&reference).expect("EnergyPlus result"), &acceptance)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => unreferenced.push(case),
            Err(error) => panic!("case {case} reference is unreadable: {error}"),
        }
    }
    println!("case | metric | semio | EnergyPlus | difference | tolerance | result");
    for row in &rows {
        println!("{} | {} | {:.3} | {:.3} | {:+.4} | {} | {}", row.case, row.metric, row.native, row.reference, row.difference, row.tolerance.map_or("-".into(), |tolerance| tolerance.to_string()), if row.passed() { "pass" } else { "FAIL" });
    }
    let failed: Vec<String> = rows.iter().filter(|row| !row.passed()).map(|row| format!("{} {}: {:.3} against {:.3}", row.case, row.metric, row.native, row.reference)).collect();
    let expected: Vec<&str> = acceptance["unreferencedCases"].as_array().expect("unreferenced cases").iter().map(|case| case.as_str().expect("case id")).collect();
    assert_eq!(unreferenced, expected, "the set of cases without an EnergyPlus reference changed");
    assert!(failed.is_empty(), "{} metrics outside tolerance:\n{}", failed.len(), failed.join("\n"));
}

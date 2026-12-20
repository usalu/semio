use super::*;

#[test]
fn the_fixed_sample_and_pressure_projection_follow_the_neutral_vectors() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("tree-observations.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let peer = row["peer"].as_bool().unwrap();
        let supported = !row["unsupported"].as_bool().unwrap();
        let child = row["childMatches"].as_bool().unwrap();
        let mut state = Measurement::default();
        let mut at = 0;
        for attempt in row["attempts"].as_array().unwrap() {
            if !peer { continue; }
            if attempt["gap"].as_bool().unwrap() { at += 2500; }
            let pressure = || match attempt["quality"].as_str().unwrap() {
                "guard" => Pressure::PressureObserved,
                "normal" => Pressure::NormalObserved,
                "unknown" => Pressure::Unavailable,
                other => panic!("unexpected pressure quality {other}"),
            };
            state.observe(at, pressure, supported, || {
                child.then_some(())?;
                attempt["bytes"].as_array()?.iter().try_fold(0u64, |sum, value| sum.checked_add(value.as_u64()?))
            });
            at += 1000;
        }
        let tree = state.finish(at);
        let observed = serde_json::to_value(Record { version: 1, key: "p@c|host|release|lib", at_ms: 100, tree: &tree }).unwrap();
        assert_eq!(observed["tree"]["peakRssBytes"], row["peak"], "{}", row["name"]);
        for key in ["samples", "missed", "coverage", "pressure"] {
            assert_eq!(observed["tree"][key], row[key], "{} {key}", row["name"]);
        }
    }
}

#[test]
fn cadence_limits_work_and_unknown_tail_does_not_extrapolate_the_peak() {
    let mut state = Measurement::default();
    state.observe(0, || Pressure::Unavailable, true, || Some(90));
    state.observe(500, || panic!("would add work"), true, || panic!("would add work"));
    state.observe(1000, || Pressure::NormalObserved, true, || Some(95));
    let observation = state.finish(4000);
    assert_eq!(observation.coverage, Coverage::Partial);
    assert_eq!(observation.peak_rss_bytes, Some(95));
    assert_eq!(observation.samples, 2);
}

#[test]
fn non_current_host_pressure_does_not_qualify_the_unit() {
    let sample = super::super::warden::Pressure {
        at_ms: 40, level: "calm", trigger: None, shedding: false,
        swap_out_bytes_per_second: None, host_pressure: Some("normal"),
    };
    let classify = super::super::classify_unit_pressure;
    assert_eq!(classify(Some(sample), 30, 50), Pressure::NormalObserved);
    assert_eq!(classify(Some(sample), 41, 50), Pressure::Unavailable);
    assert_eq!(classify(Some(sample), 30, 39), Pressure::Unavailable);
    assert_eq!(classify(Some(sample), 30, 40_000), Pressure::Unavailable);
    assert_eq!(classify(Some(super::super::warden::Pressure { host_pressure: None, ..sample }), 30, 50), Pressure::Unavailable);
    assert_eq!(classify(Some(super::super::warden::Pressure { level: "guard", ..sample }), 30, 50), Pressure::PressureObserved);
}

#[test]
fn diagnostic_slots_publish_separately_and_leave_forecast_bytes_alone() {
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("semio-tree-observation-{}-{now}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("units.jsonl");
    let direct = b"{\"v\":1,\"key\":\"p@c|host|release|lib\",\"peakRssBytes\":500,\"outputBytes\":5,\"wallMs\":10,\"cpuMs\":5,\"remainingMs\":10,\"atMs\":100,\"lines\":1}\n";
    fs::write(&path, direct).unwrap();
    let key = "p@c|host|release|lib";
    for peak in [1, 200] {
        let mut state = Measurement::default();
        state.observe(0, || Pressure::PressureObserved, true, || Some(peak));
        publish(&path, key, 100, &state.finish(0));
    }
    assert_eq!(fs::read(&path).unwrap(), direct);
    assert_eq!(super::super::read_history(&path)[key][0].peak_rss_bytes, 500);
    let diagnostics: Vec<_> = fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().path())
        .filter(|file| file.extension().is_some_and(|ext| ext == "json")).collect();
    assert_eq!(diagnostics.len(), 1);
    let record: serde_json::Value = serde_json::from_slice(&fs::read(&diagnostics[0]).unwrap()).unwrap();
    assert_eq!(record["key"], key);
    assert_eq!(record["tree"]["peakRssBytes"], 200);
    assert_eq!(record["tree"]["pressure"], "pressure-observed");
    fs::remove_dir_all(&dir).unwrap();
}

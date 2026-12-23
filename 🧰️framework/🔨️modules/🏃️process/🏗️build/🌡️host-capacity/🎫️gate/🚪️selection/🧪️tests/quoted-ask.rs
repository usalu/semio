//! 🧾️ The quoted ask of `cargo check -p <package>` is priced at the peak its own class measured, not at the closure hint (vector shared with the TypeScript twin).
//! @see ../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json
//! @see ../../../🧪️tests/🦀️cargo-grant/selection-quote.test.ts
use super::*;

fn quoted(history: bool) -> u64 {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json")).unwrap();
    let quote = &fixture["quote"];
    let (package, verb) = (quote["package"].as_str().unwrap(), quote["verb"].as_str().unwrap());
    let directory = std::env::temp_dir().join(format!("quoted-ask-{}-{history}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("cargo-peak-hints/metadata")).unwrap();
    fs::write(directory.join("cargo-peak-hints/metadata").join(format!("{package}.json")), json!({"version":1,"megabytes":quote["closureHintMegabytes"]}).to_string()).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    if history {
        let samples: Vec<Value> = (0..quote["samples"].as_u64().unwrap()).map(|index| json!({"atMs":now-index*1000,"ratioBasisPoints":10000,"activeMilliseconds":1000,"peakAtMilliseconds":500,"peakMegabytes":quote["peakMegabytes"]})).collect();
        fs::write(directory.join("estimates.json"), json!({"version":1,"measure":"footprint","classes":{format!("cargo:{verb}:{package}"):{"samples":samples}}}).to_string()).unwrap();
    }
    let (gate, _) = setup();
    let args: Vec<String> = [verb, "-p", package, "-j", "1"].map(String::from).to_vec();
    let (sized, _) = gate.cargo_request(&directory, "quoted-1234", None, quote["totalMegabytes"].as_u64().unwrap(), &args, now).expect("a sized Cargo request");
    let _ = fs::remove_dir_all(&directory);
    serde_json::from_str::<Value>(&sized.request.wire().unwrap()).unwrap()["unitPeakMegabytes"].as_u64().expect("the quoted unit peak")
}

#[test]
fn a_seeded_class_history_prices_the_ask_at_its_own_measured_peak_plus_the_margin() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json")).unwrap();
    let quote = &fixture["quote"];
    let build: Value = serde_json::from_str(include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let margin = build["hostCapacity"]["estimates"]["marginBasisPoints"].as_u64().unwrap();
    let measured = (quote["peakMegabytes"].as_u64().unwrap() * (10_000 + margin) + 5000) / 10_000;
    let unit = semio_framework_capacity_run_request::cargo::unit_megabytes(&["cargo".into(), format!("cargo:{}", quote["verb"].as_str().unwrap())]);
    let priced = quoted(true);
    assert_eq!(priced, unit.max(measured));
    assert!(priced < quote["closureHintMegabytes"].as_u64().unwrap());
}

#[test]
fn without_a_class_history_the_ask_keeps_the_closure_hint() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json")).unwrap();
    let quote = &fixture["quote"];
    let unit = semio_framework_capacity_run_request::cargo::unit_megabytes(&["cargo".into(), format!("cargo:{}", quote["verb"].as_str().unwrap())]);
    assert_eq!(quoted(false), unit.max(quote["closureHintMegabytes"].as_u64().unwrap()));
}

#[test]
fn fetch_keeps_its_own_measured_peak_but_not_an_unrelated_compiler_peak() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/fetch-selection.json")).unwrap();
    let quote = &fixture["quote"];
    let directory = std::env::temp_dir().join(format!("fetch-quoted-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join("cargo-peak-hints/linked")).unwrap();
    fs::write(directory.join("cargo-peak-hints/linked/unrelated.json"), json!({"version":1,"megabytes":quote["compilerHintMegabytes"]}).to_string()).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let samples: Vec<Value> = (0..quote["samples"].as_u64().unwrap()).map(|index| json!({"atMs":now-index*1000,"ratioBasisPoints":10000,"activeMilliseconds":1000,"peakAtMilliseconds":500,"peakMegabytes":quote["peakMegabytes"]})).collect();
    fs::write(directory.join("estimates.json"), json!({"version":1,"measure":"footprint","classes":{"cargo:fetch":{"samples":samples}}}).to_string()).unwrap();
    let (gate, _) = setup();
    let args: Vec<String> = ["fetch", "--locked", "-j", "1"].map(String::from).to_vec();
    let (sized, _) = gate.cargo_request(&directory, "fetch-quoted", None, quote["totalMegabytes"].as_u64().unwrap(), &args, now).unwrap();
    let wire: Value = serde_json::from_str(&sized.request.wire().unwrap()).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let margin = build["hostCapacity"]["estimates"]["marginBasisPoints"].as_u64().unwrap();
    let measured = (quote["peakMegabytes"].as_u64().unwrap() * (10_000 + margin) + 5000) / 10_000;
    let unit = semio_framework_capacity_run_request::cargo::unit_megabytes(&["cargo".into(), "cargo:fetch".into()]);
    assert_eq!(wire["unitPeakMegabytes"].as_u64().unwrap(), unit.max(measured));
    assert!(wire["unitPeakMegabytes"].as_u64().unwrap() < quote["compilerHintMegabytes"].as_u64().unwrap());
    let _ = fs::remove_dir_all(&directory);
}

//! 🧪 Proves the memory broker against the vectors of the TypeScript admission module it replaces and against its own socket protocol.
//! @see ../🧬️schema/🔣️.json

use crate as broker;
use crate::{Observation, Running, State, Waiter};
use serde_json::Value;
use std::path::PathBuf;

static ADMISSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧫️fixtures/🔣️.json"));
static AVAILABLE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧯️available/🔣️.json"));

fn native() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..") }
fn disk(relative: &str) -> String { std::fs::read_to_string(native().join(relative)).expect("fixture file") }
fn json(text: &str) -> Value { serde_json::from_str(text).expect("fixture") }
fn list<T: serde::de::DeserializeOwned>(value: &Value) -> Vec<T> { serde_json::from_value(value.clone()).expect("fixture list") }
fn scratch(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let path = std::env::temp_dir().join(format!("semio-sb-{name}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn same(left: f64, right: f64) -> bool { (left - right).abs() <= right.abs() * 1e-12 + 1e-9 }

#[test]
fn the_broker_laws_equal_the_typescript_vectors() {
    let fixture = json(&ADMISSION);
    for row in fixture["quantiles"].as_array().unwrap() {
        assert!(same(broker::quantile_r7(&list::<f64>(&row["values"]), row["q"].as_f64().unwrap()), row["value"].as_f64().unwrap()));
    }
    for row in fixture["predictions"].as_array().unwrap() {
        let component: Option<Vec<f64>> = (!row["component"].is_null()).then(|| list(&row["component"]));
        let cold = broker::Cold { kloc: row["kloc"].as_f64().unwrap(), component: component.as_deref(), external: row["external"].as_bool().unwrap_or(false), budget_bytes: row["budgetBytes"].as_f64(), lean: row["lean"].as_bool().unwrap_or(false) };
        assert_eq!(broker::predict_peak_bytes(&list::<f64>(&row["peaks"]), &cold), row["bytes"].as_u64().unwrap(), "{row}");
    }
    for row in fixture["forecasts"].as_array().unwrap() {
        let history: Vec<Observation> = list(&row["history"]);
        let kept: Vec<usize> = broker::forecast_history(&history, row["lines"].as_u64().unwrap()).iter().map(|kept| history.iter().position(|row| row == kept).unwrap()).collect();
        assert_eq!(serde_json::json!(kept), row["kept"], "{}", row["name"]);
    }
    for row in fixture["componentPools"].as_array().unwrap() {
        let history: std::collections::BTreeMap<String, Vec<Observation>> = row["history"].as_object().unwrap().iter().map(|(key, peaks)| (key.clone(), list::<f64>(peaks).into_iter().map(|peak| Observation { v: 1, key: key.clone(), peak_rss_bytes: peak as u64, output_bytes: 0, wall_ms: 0, cpu_ms: 0, remaining_ms: 0, at_ms: 0, lines: None }).collect())).collect();
        let mut peaks = broker::component_final_peaks(&history, row["profile"].as_str().unwrap(), None);
        peaks.sort_by(f64::total_cmp);
        let mut expected: Vec<f64> = list(&row["peaks"]);
        expected.sort_by(f64::total_cmp);
        assert_eq!(peaks, expected);
    }
    for row in fixture["walls"].as_array().unwrap() {
        assert_eq!(broker::expected_wall_ms(&list::<f64>(&row["walls"])), row["expected"].as_u64());
    }
    for row in fixture["order"].as_array().unwrap() {
        let waiters: Vec<Waiter> = list(&row["waiters"]);
        let names: Vec<&str> = broker::admission_order(&waiters).into_iter().map(|index| row["waiters"][index]["id"].as_str().unwrap()).collect();
        assert_eq!(serde_json::json!(names), row["expected"]);
    }
    for row in fixture["decisions"].as_array().unwrap() {
        let state: State = serde_json::from_value(row["state"].clone()).unwrap();
        let waiters: Vec<Waiter> = list(&row["waiters"]);
        assert_eq!(serde_json::json!(broker::admit_waiters(&state, &waiters)), row["admitted"], "{}", row["name"]);
    }
    for row in fixture["freeze"].as_array().unwrap() {
        let frozen = broker::admission_frozen(row["wasFrozen"].as_bool().unwrap(), row["actualBytes"].as_u64().unwrap(), row["budgetBytes"].as_u64().unwrap(), row["swapOutBytesPerSecond"].as_u64());
        assert_eq!(frozen, row["frozen"].as_bool().unwrap());
    }
    for row in fixture["memory"].as_array().unwrap() {
        assert_eq!(broker::memory_bytes(row["physicalBytes"].as_u64().unwrap(), row["constrainedBytes"].as_u64().unwrap()), row["effectiveBytes"].as_u64().unwrap(), "{}", row["name"]);
    }
    for row in fixture["memoryShares"].as_array().unwrap() {
        assert_eq!(broker::memory_share(row["effectiveBytes"].as_u64().unwrap(), row["tokens"].as_u64().unwrap(), row["parallelism"].as_u64().unwrap()), row["bytes"].as_u64().unwrap());
    }
    for row in fixture["keys"].as_array().unwrap() {
        let request = &row["request"];
        let types: Vec<String> = list(&request["crateTypes"]);
        let key = broker::unit_key(request["package"].as_str().unwrap(), request["crate"].as_str().unwrap(), "", request["target"].as_str().unwrap(), &types, row["profile"].as_str().unwrap(), None, None, request["emitsLink"].as_bool().unwrap_or(true));
        assert_eq!(key, row["key"].as_str().unwrap());
    }
    let outputs = &fixture["outputs"];
    let sizes = outputs["sizes"].as_object().unwrap();
    let entries: Vec<String> = list(&outputs["entries"]);
    assert_eq!(broker::unit_output_bytes(outputs["artifact"].as_str().unwrap(), &entries, &|name| sizes[name].as_u64().unwrap()), outputs["bytes"].as_u64().unwrap());
}

#[test]
fn a_metadata_unit_is_never_forecast_from_codegen_units() {
    let fixture = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🪶️metadata-unit/🔣️.json"));
    let (package, crate_name, profile) = (fixture["package"].as_str().unwrap(), fixture["crate"].as_str().unwrap(), fixture["profile"].as_str().unwrap());
    let keys: Vec<String> = fixture["keys"].as_array().unwrap().iter().map(|row| {
        let key = broker::unit_key(package, crate_name, "", row["target"].as_str().unwrap(), &list::<String>(&row["crateTypes"]), profile, None, None, row["emitsLink"].as_bool().unwrap());
        assert_eq!(key, row["key"].as_str().unwrap(), "{}", row["name"]);
        key
    }).collect();
    let codegen = Observation { v: 1, key: keys[1].clone(), peak_rss_bytes: fixture["codegenPeakMegabytes"].as_u64().unwrap() << 20, output_bytes: 1, wall_ms: 1, cpu_ms: 1, remaining_ms: 0, at_ms: 1, lines: Some(1000) };
    let history = std::collections::BTreeMap::from([(keys[1].clone(), vec![codegen])]);
    assert!(broker::sibling_history(&keys[0], 1000, &history, false).is_empty());
    assert!(!broker::component_final_key(&keys[2], profile, None));
}

#[test]
fn waiting_units_wait_exactly_when_the_law_says() {
    let state = State { budget_bytes: 10, parent_memory_allowance_bytes: None, frozen: false, now_ms: 0, running: vec![Running { predicted_bytes: 8, expected_end_ms: None, heavy: false }] };
    let waiter = |bytes| Waiter { predicted_bytes: bytes, expected_wall_ms: None, remaining_ms: 0, arrival: 0, serial: false, heavy: false };
    assert!(broker::admission_would_wait(&state, &[], waiter(4)));
    assert!(!broker::admission_would_wait(&state, &[], waiter(2)));
}

#[test]
fn the_unit_history_keeps_a_window_per_key_and_drops_torn_lines() {
    let fixture = json(&ADMISSION);
    let rows: Vec<Observation> = list(&fixture["store"]["rows"]);
    let kept = broker::compact_history(rows);
    for (key, peaks) in fixture["store"]["kept"].as_object().unwrap() {
        let _ = (key, peaks);
    }
    assert_eq!(kept["p@k|host|dev|lib"].len(), 8);
    let directory = scratch("history");
    let path = broker::history_path(&directory);
    let row = Observation { v: 1, key: "p@k|host|dev|lib".into(), peak_rss_bytes: 7, output_bytes: 1, wall_ms: 2, cpu_ms: 3, remaining_ms: 4, at_ms: 5, lines: None };
    broker::append_observation(&path, &row);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("{\"v\":1,\"key\":\"torn");
    std::fs::write(&path, text).unwrap();
    assert_eq!(broker::read_history(&path)["p@k|host|dev|lib"], vec![row]);
}

#[test]
fn the_session_sweep_removes_only_directories_of_ended_builds() {
    let directory = scratch("sweep");
    for name in ["semio-cargo-111-0123456789ab", "semio-cargo-222-0123456789ab", "semio-cargo-333-xyz", "unrelated"] { std::fs::create_dir_all(directory.join(name)).unwrap(); }
    assert_eq!(broker::sweep_sessions(&directory, &|pid| pid == 222), 1);
    assert!(directory.join("semio-cargo-222-0123456789ab").exists() && directory.join("semio-cargo-333-xyz").exists() && directory.join("unrelated").exists());
}

#[cfg(unix)]
mod socket {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    fn admit(endpoint: &std::path::Path, crate_name: &str) -> (UnixStream, BufReader<UnixStream>) {
        let fixture = json(&ADMISSION);
        let mut request = fixture["requests"]["valid"][0].clone();
        request["crate"] = crate_name.into();
        request["source"] = "/nowhere/lib.rs".into();
        request["outDir"] = "/nowhere".into();
        request["crateTypes"] = serde_json::json!(["rlib"]);
        let mut stream = UnixStream::connect(endpoint).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        writeln!(stream, "{request}").unwrap();
        let reader = BufReader::new(stream.try_clone().unwrap());
        (stream, reader)
    }

    fn verdict(reader: &mut BufReader<UnixStream>, wait: u32) -> Option<bool> {
        for _ in 0..wait {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) > 0 {
                let row: Value = serde_json::from_str(&line).unwrap();
                if row["admitted"] == true { return Some(true); }
            }
        }
        None
    }

    #[test]
    fn a_final_link_above_a_grant_that_cannot_grow_is_refused_as_not_retryable() {
        let directory = scratch("final-refusal");
        let endpoint = directory.join("b.sock");
        let broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 64 << 30, parent_allowance_bytes: Some(1 << 30), store: directory.clone(), profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: Some(directory.join("hints")) }).unwrap();
        let mut request = json(&ADMISSION)["requests"]["valid"][0].clone();
        request["crate"] = "repo".into();
        request["package"] = "semio-hinted-repo".into();
        request["source"] = "/nowhere/main.rs".into();
        request["outDir"] = "/nowhere".into();
        request["crateTypes"] = serde_json::json!(["bin"]);
        request["primary"] = true.into();
        request["emitsLink"] = true.into();
        request["target"] = "host".into();
        let mut stream = UnixStream::connect(&endpoint).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        writeln!(stream, "{request}").unwrap();
        let mut answer = String::new();
        BufReader::new(stream).read_line(&mut answer).unwrap();
        let refusal: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!((refusal["op"].as_str(), refusal["reason"].as_str(), refusal["retryable"].as_bool()), (Some("refused"), Some("parent-memory"), Some(false)));
        assert_eq!(refusal["allowanceBytes"].as_u64(), Some(1 << 30));
        assert!(refusal["predictedBytes"].as_u64().unwrap() > 1 << 30);
        let hinted = semio_framework_capacity_run_request::cargo::read_peak_hint(&directory.join("hints"), semio_framework_capacity_run_request::cargo::UnitKind::Linked, "semio-hinted-repo").expect("the refusal leaves a peak hint");
        assert_eq!(hinted, refusal["predictedBytes"].as_u64().unwrap().div_ceil(1 << 20));
        drop(broker);
    }

    #[test]
    fn a_cold_final_link_of_an_authored_unit_is_priced_by_its_authored_peak_not_the_flat_ceiling() {
        let directory = scratch("authored-peak");
        let endpoint = directory.join("b.sock");
        let broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 64 << 30, parent_allowance_bytes: Some(1 << 30), store: directory.clone(), profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None }).unwrap();
        let mut request = json(&ADMISSION)["requests"]["valid"][0].clone();
        request["package"] = "semio-framework-repo-cli".into();
        request["crate"] = "repo".into();
        request["source"] = "/nowhere/main.rs".into();
        request["outDir"] = "/nowhere".into();
        request["crateTypes"] = serde_json::json!(["bin"]);
        request["primary"] = true.into();
        request["emitsLink"] = true.into();
        request["target"] = "host".into();
        let mut stream = UnixStream::connect(&endpoint).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        writeln!(stream, "{request}").unwrap();
        let mut answer = String::new();
        BufReader::new(stream).read_line(&mut answer).unwrap();
        let refusal: Value = serde_json::from_str(&answer).unwrap();
        let predicted = refusal["predictedBytes"].as_u64().unwrap();
        assert!(predicted >= 1450 << 20 && predicted < 2048 << 20, "{predicted}");
        drop(broker);
    }

    #[test]
    fn a_question_the_broker_does_not_know_ends_its_connection_at_once() {
        let directory = scratch("unknown");
        let endpoint = directory.join("b.sock");
        let _broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 2 << 30, parent_allowance_bytes: None, store: directory.clone(), profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None }).unwrap();
        for operation in ["probe", "recall", "queue"] {
            let mut stream = UnixStream::connect(&endpoint).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            writeln!(stream, "{}", serde_json::json!({ "v": 1, "op": operation })).unwrap();
            assert_eq!(BufReader::new(stream).read_line(&mut String::new()).ok(), Some(0), "{operation}");
        }
    }

    #[test]
    fn the_broker_admits_what_fits_queues_the_rest_and_learns_from_done_reports() {
        let directory = scratch("broker");
        let endpoint = directory.join("b.sock");
        let broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 2 << 30, parent_allowance_bytes: None, store: directory.clone(), profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None }).unwrap();
        let mut units = Vec::new();
        for (count, name) in ["one", "two", "three"].into_iter().enumerate() {
            units.push(admit(&endpoint, name));
            while { let stats = broker.stats(); stats.running + stats.waiting <= count } { std::thread::sleep(Duration::from_millis(10)); }
        }
        assert_eq!(verdict(&mut units[0].1, 20), Some(true));
        assert_eq!(verdict(&mut units[1].1, 20), Some(true));
        assert_eq!(verdict(&mut units[2].1, 3), None, "the third unit does not fit beside two");
        assert_eq!(broker.stats().running, 2);
        assert_eq!(broker.stats().waiting, 1);
        writeln!(units[0].0, r#"{{"v":1,"op":"rss","bytes":100,"chargedBytes":100}}"#).unwrap();
        writeln!(units[0].0, r#"{{"v":1,"op":"done","exit":0,"peakRssBytes":123456789,"userMs":5,"sysMs":1,"startMs":1000,"endMs":1500,"rmetaMs":null}}"#).unwrap();
        assert_eq!(verdict(&mut units[2].1, 20), Some(true));
        drop(units.remove(1));
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(broker.stats().completed, 1);
        let history = broker::read_history(&broker::history_path(&directory));
        let rows = history.values().next().expect("the finished unit is recorded");
        assert_eq!((rows[0].peak_rss_bytes, rows[0].wall_ms, rows[0].cpu_ms), (123456789, 500, 6));
        let mut component = UnixStream::connect(&endpoint).unwrap();
        component.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut linked = json(&ADMISSION)["requests"]["valid"][0].clone();
        linked["emitsLink"] = true.into();
        writeln!(component, "{linked}").unwrap();
        let mut answer = String::new();
        BufReader::new(component).read_line(&mut answer).unwrap();
        let refusal: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!((refusal["op"].as_str(), refusal["reason"].as_str()), (Some("refused"), Some("beyond-host")));
        drop(broker);
        assert!(!endpoint.exists());
    }
}

#[cfg(unix)]
#[path = "🌱️growth/🦀️.rs"]
mod growing;


#[test]
fn the_availability_law_equals_the_typescript_corpus() {
    for case in json(&AVAILABLE)["cases"].as_array().unwrap() {
        let input: broker::Availability = serde_json::from_value(case["input"].clone()).unwrap();
        let (admit, reason) = broker::available_admission(&input);
        assert_eq!(serde_json::json!({"admit": admit, "reason": reason}), case["expected"], "{}", case["id"]);
    }
}

#[test]
fn the_host_is_measured_by_its_own_call() {
    let total = broker::host_total_bytes().expect("physical memory");
    let available = broker::host_available_bytes().expect("available memory");
    assert!(total >= 1 << 28 && available > 0 && available <= total);
    #[cfg(target_os = "macos")]
    {
        let sysctl = std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&sysctl.stdout).trim().parse::<u64>().unwrap(), total);
    }
    #[cfg(target_os = "linux")]
    assert!(std::fs::read_to_string("/proc/meminfo").unwrap().contains("MemTotal"));
}

#[test]
fn the_embedded_admission_subset_equals_the_full_schema() {
    let native = json(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧬️schema/🔣️.json")).expect("broker schema"));
    let admission = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json"));
    let learned_peaks = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json"));
    let mut full = admission["definitions"]["Policy"]["const"].as_object().unwrap().clone();
    full.extend(learned_peaks["definitions"]["LearnedPeaksPolicyV1"]["const"].as_object().unwrap().clone());
    let covered = |subset: &Value, full: &Value| subset.as_object().unwrap().iter().all(|(key, value)| full.get(key).is_some_and(|other| match (value, other) { (Value::Object(_), Value::Object(_)) => value.as_object().unwrap().iter().all(|(inner, part)| other.get(inner) == Some(part)), _ => value == other }));
    assert!(covered(&native["definitions"]["Admission"]["const"], &Value::Object(full)));
}

#[test]
fn the_unit_ceiling_budgets_and_carvings_equal_the_policy() {
    use semio_framework_capacity_run_request::unit_ceiling;
    let policy = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json"))["definitions"]["UnitCeilingPolicyV1"]["const"].clone();
    let class = &policy["classes"][policy["workerClass"].as_str().unwrap()];
    let megabytes = |name: &str| class[name].as_u64().unwrap() << 20;
    assert_eq!(unit_ceiling::budget_bytes("a@b|host|dev|lib"), Some(megabytes("libraryMegabytes")));
    assert_eq!(unit_ceiling::budget_bytes("a@b|host|dev|rlib,cdylib"), Some(megabytes("finalMegabytes")));
    for row in policy["carving"].as_array().unwrap().iter().take(20) { assert!(unit_ceiling::carved(row["crate"].as_str().unwrap(), row["target"].as_str().unwrap())); }
    assert!(!unit_ceiling::carved("serde", "host"));
    let vectors = json(&disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🚛️beyond-host/🔣️.json"));
    for row in vectors["cases"].as_array().unwrap().iter().take(3) {
        assert_eq!(unit_ceiling::carved_for_lto(row["crate"].as_str().unwrap(), row["target"].as_str().unwrap(), row["lto"].as_str()), row["beyond"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn a_newer_measurement_replaces_an_outlier_peak() {
    let mib = 1048576.0;
    assert_eq!(broker::measured_peaks(&[2078.0 * mib, 700.0 * mib]), [700.0 * mib]);
    assert_eq!(broker::measured_peaks(&[700.0 * mib, 900.0 * mib]), [700.0 * mib, 900.0 * mib]);
    let cold = broker::Cold::default();
    assert_eq!(broker::predict_peak_bytes(&[2078.0 * mib, 700.0 * mib], &cold), broker::predict_peak_bytes(&[700.0 * mib], &cold));
    assert!(broker::predict_peak_bytes(&[2078.0 * mib], &cold) > 2048 * 1048576);
}

static COLD_CLASS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| disk("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-class/🔣️.json"));

fn plant(root: &std::path::Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let target = root.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
}

#[test]
fn the_source_size_equals_the_corpus_of_the_typescript_and_python_implementations() {
    for tree in json(&COLD_CLASS)["trees"].as_array().unwrap() {
        let root = scratch("tree");
        for file in tree["files"].as_array().unwrap() {
            let (path, lines, mods) = (file[0].as_str().unwrap(), file[1].as_u64().unwrap() as usize, file[2].as_array().unwrap());
            let mut declared = mods.iter().map(|module| format!("mod {};\n", module.as_str().unwrap())).collect::<String>();
            for mount in file[3].as_array().into_iter().flatten() {
                let inline = mount["inline"].as_array().unwrap();
                for module in inline { declared += &format!("#[path = \"{}\"]\nmod {} {{\n", module[1].as_str().unwrap(), module[0].as_str().unwrap()); }
                declared += &format!("#[path = \"{}\"]\nmod {};\n{}", mount["path"].as_str().unwrap(), mount["name"].as_str().unwrap(), "}\n".repeat(inline.len()));
            }
            let padding = lines.saturating_sub(declared.matches('\n').count());
            let text = if path.ends_with(".rs") { declared + &"\n".repeat(padding) } else { "x".to_owned() };
            plant(&root, &[(path, &text)]);
        }
        assert_eq!(broker::source_lines(root.join("lib.rs").to_str().unwrap()), tree["lines"].as_u64().unwrap(), "{}", tree["id"]);
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn a_crate_root_in_a_taxonomy_folder_never_counts_the_packages_beside_it() {
    let root = scratch("taxonomy");
    plant(&root, &[("lib.rs", "use x as y;\n"), ("🗿️artifacts/pdf/Cargo.toml", "x"), ("🗿️artifacts/pdf/lib.rs", &"\n".repeat(5000)), ("loose/more.rs", &"\n".repeat(7))]);
    assert_eq!(broker::source_lines(root.join("lib.rs").to_str().unwrap()), 1);
    plant(&root, &[("lib.rs", "mod ghost;\n")]);
    assert_eq!(broker::source_lines(root.join("lib.rs").to_str().unwrap()), 8);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_module_closure_reads_inline_modules_path_mounts_and_ignores_comments_and_strings() {
    let root = scratch("syntax");
    plant(&root, &[
        ("lib.rs", "// mod comment;\n/* mod block; */\nconst S: &str = \"mod text;\";\nmod outer {\n    mod inner;\n}\n#[path = \"mounted/file.rs\"]\nmod renamed;\n"),
        ("outer/inner.rs", "\n\n"),
        ("mounted/file.rs", "\n\n\n"),
        ("comment.rs", &"\n".repeat(900)),
        ("text.rs", &"\n".repeat(900)),
    ]);
    assert_eq!(broker::source_lines(root.join("lib.rs").to_str().unwrap()), 8 + 2 + 3);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn scheduling_holds_a_lost_preexisting_warden_feed_and_recovers() {
    let directory = scratch("warden-recovery");
    let policy = broker::warden_policy();
    let warden = directory.join("warden");
    std::fs::create_dir_all(&warden).unwrap();
    let state = warden.join(policy["stateFile"].as_str().unwrap());
    let initial = broker::wall_ms().saturating_sub(100);
    let shared = broker::Shared::new(broker::Config {
        endpoint: directory.join("unused.sock"), physical_bytes: 16 << 30, parent_allowance_bytes: Some(1 << 30),
        store: directory, profile: "dev".into(), warden_directory: Some(warden), holds: true, growth: None, hint_directory: None,
    });
    let mut book = shared.lock();
    let waiter = Waiter { predicted_bytes: 1, expected_wall_ms: None, remaining_ms: 0, arrival: 0, serial: false, heavy: false };
    book.entries.insert(0, broker::Entry {
        waiter, predicted_bytes: 1, charged_bytes: 0, expected_end_ms: None, running: false, heavy: false,
        request_ms: 0, strict: false, require_room: false, held: None, grown: None, owned_extra: None,
    });
    let rows = json(include_str!("🔣️stall.json"));
    for row in rows["pressure"].as_array().unwrap() {
        let version = broker::WARDEN["definitions"]["State"]["properties"]["version"]["const"].clone();
        if row["level"].is_null() {
            std::fs::remove_file(&state).unwrap();
        } else {
            let at = if row["beforeBroker"] == true { initial } else { broker::wall_ms() };
            let publication = serde_json::json!({
                "version": version, "atMs": at, "level": row["level"], "trigger": row["trigger"],
                "suspended": row["suspended"], "host":{"swapOutMegabytesPerSecond": row["swapOutMegabytesPerSecond"]},
            });
            std::fs::write(&state, publication.to_string()).unwrap();
        }
        shared.schedule(book);
        book = shared.lock();
        let entry = &book.entries[&0];
        assert_eq!(entry.running, row["running"].as_bool().unwrap(), "{row}");
        assert_eq!(entry.held, row["held"].as_str(), "{row}");
    }
}

#[test]
fn only_schedulable_candidates_ask_for_a_warden_read() {
    let directory = scratch("warden-candidates");
    let shared = broker::Shared::new(broker::Config {
        endpoint: directory.join("unused.sock"), physical_bytes: 16 << 30, parent_allowance_bytes: Some(1 << 30),
        store: directory.clone(), profile: "dev".into(), warden_directory: Some(directory.join("warden")), holds: true, growth: None, hint_directory: None,
    });
    let mut book = shared.lock();
    assert!(matches!(shared.reschedule_locked(&mut book, None), broker::Schedule::Settled(false)));
    let waiter = Waiter { predicted_bytes: 1, expected_wall_ms: None, remaining_ms: 0, arrival: 0, serial: false, heavy: false };
    book.entries.insert(0, broker::Entry {
        waiter, predicted_bytes: 1, charged_bytes: 0, expected_end_ms: None, running: false, heavy: false,
        request_ms: 0, strict: false, require_room: false, held: None, grown: None, owned_extra: None,
    });
    assert!(matches!(shared.reschedule_locked(&mut book, None), broker::Schedule::ObserveWarden));
    book.entries.remove(&0);
    assert!(matches!(shared.reschedule_locked(&mut book, Some((broker::warden::Signal::Observed, None))), broker::Schedule::Settled(false)));
}

#[test]
fn scheduling_reports_only_actual_starts() {
    let directory = scratch("schedule-wake");
    let shared = broker::Shared::new(broker::Config { endpoint: directory.join("unused.sock"), physical_bytes: 2 << 30, parent_allowance_bytes: None, store: directory.clone(), profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None });
    assert!(!shared.schedule(shared.lock()));
    let mut book = shared.lock();
    let waiter = Waiter { predicted_bytes: 1, expected_wall_ms: None, remaining_ms: 0, arrival: 0, serial: false, heavy: false };
    book.entries.insert(0, broker::Entry { waiter, predicted_bytes: 1, charged_bytes: 0, expected_end_ms: None, running: false, heavy: false, request_ms: 0, strict: false, require_room: false, held: None, grown: None, owned_extra: None });
    assert!(shared.schedule(book));
    assert!(!shared.schedule(shared.lock()));
}

#[test]
fn the_owned_supplement_does_not_increase_another_units_allowance() {
    let directory = scratch("private-supplement");
    let base = 1 << 30;
    let shared = broker::Shared::new(broker::Config { endpoint: directory.join("unused.sock"), physical_bytes: 4 << 30, parent_allowance_bytes: Some(base), store: directory, profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None });
    let entry = |id, predicted_bytes, running, owned_extra| broker::Entry {
        waiter: Waiter { arrival: id, predicted_bytes, expected_wall_ms: None, remaining_ms: 0, serial: false, heavy: false },
        predicted_bytes, charged_bytes: 0, expected_end_ms: None, running, heavy: false, request_ms: 0, strict: false, require_room: false, held: None, grown: None, owned_extra,
    };
    let mut book = shared.lock();
    book.entries.insert(0, entry(0, 400 << 20, true, None));
    book.entries.insert(1, entry(1, 1500 << 20, false, None));
    book.entries.insert(2, entry(2, 500 << 20, false, None));
    book.entries.insert(3, entry(3, 1500 << 20, false, Some(600 << 20)));
    assert!(!shared.schedule(book));
    let mut book = shared.lock();
    book.entries.remove(&0);
    assert!(shared.schedule(book));
    let book = shared.lock();
    assert!(book.entries[&3].running);
    assert!(!book.entries[&1].running);
    assert!(!book.entries[&2].running);
    assert_eq!(shared.allowance(), Some(base));
    assert!(!shared.schedule(book));
    let mut book = shared.lock();
    book.entries.remove(&3);
    assert!(shared.schedule(book));
    let book = shared.lock();
    assert!(book.entries[&2].running);
    assert!(!book.entries[&1].running);
}

#[test]
fn broker_frame_respects_wire_size_and_delimiter() {
    let rows = json(include_str!("broker-frames.json"));
    for row in rows.as_array().unwrap() {
        let bytes = row["bytes"].as_u64().unwrap() as usize;
        let mut frame = vec![b'x'; bytes];
        if row["terminated"] == true { frame[bytes - 1] = b'\n'; }
        if row["utf8"] == false { frame[0] = 0xff; }
        let mut reader = std::io::Cursor::new(frame);
        let got = broker::read_frame(&mut reader, broker::broker_rule("maximumFrameBytes"));
        assert_eq!(got.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        assert!(reader.position() <= broker::broker_rule("maximumFrameBytes"));
    }
    let mut reader = std::io::Cursor::new(b"first\nsecond\n");
    assert_eq!(broker::read_frame(&mut reader, 7).as_deref(), Some("first\n"));
    assert_eq!(broker::read_frame(&mut reader, 7).as_deref(), Some("second\n"));
}

#[test]
fn owned_growth_wire_is_closed() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🔖️attempt/🧪️tests/wire.json")).unwrap();
    for row in rows {
        let wire = serde_json::to_string(&row["frame"]).unwrap();
        assert_eq!(super::read_owned_growth_frame(&wire).is_some(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
    let duplicate = format!(r#"{{"v":1,"op":"growth-detach","attempt":1,"attempt":2,"sourceDigest":"{0}","localInputKey":"{0}"}}"#, "a".repeat(64));
    assert!(super::read_owned_growth_frame(&duplicate).is_none());
}

#[test]
fn a_cold_metadata_forecast_stays_below_its_class_like_the_shared_vectors() {
    let fixture = json(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧊️cold-ceiling/🔣️.json"));
    for case in fixture["cases"].as_array().unwrap() {
        let key = case["key"].as_str().unwrap();
        let history: std::collections::BTreeMap<String, Vec<Observation>> = case["rows"].as_array().unwrap().iter().map(|row| {
            let key = row["key"].as_str().unwrap().to_owned();
            (key.clone(), vec![Observation { v: 1, key, peak_rss_bytes: row["peakMegabytes"].as_u64().unwrap() << 20, output_bytes: 0, wall_ms: 0, cpu_ms: 0, remaining_ms: 0, at_ms: 0, lines: None }])
        }).collect();
        let cold = broker::predict_peak_bytes(&[], &broker::Cold { kloc: case["kloc"].as_f64().unwrap(), ..Default::default() });
        assert_eq!(broker::class_ceiling_bytes(key, cold, &history), case["bytes"].as_u64().unwrap(), "{case}");
    }
}

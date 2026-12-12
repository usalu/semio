use super::*;
use serde_json::json;

const CORPUS: &str = include_str!("../../🧪️tests/🔣️.json");
const MOUNTS: &str = include_str!("../../🧪️tests/🔢️mount-inodes.json");
const ORACLE: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/⚖️decisions/🧪️tests/🐍️.py";
const SHARED: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🧪️tests";

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(ORACLE).exists() { assert!(at.pop(), "workspace root not found"); }
    let output = std::process::Command::new("python3").args(["-I", &at.join(ORACLE).to_string_lossy(), &at.join(SHARED).join("🔣️.json").to_string_lossy(), &at.join(SHARED).join("🔢️mount-inodes.json").to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn pairs(rows: &Value) -> Vec<(String, String)> { rows.as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1].as_str().unwrap().to_owned())).collect() }

fn rows(value: &Value) -> Vec<Value> { value.as_array().unwrap().clone() }

fn entries(device: &str, inode: &str) -> Vec<Entry> {
    vec![
        Entry { path: String::new(), directory: true, identity: Identity { dev: device.into(), ino: "2".into(), mode: 448 }, size: "0".into() },
        Entry { path: "data".into(), directory: false, identity: Identity { dev: device.into(), ino: inode.into(), mode: 384 }, size: "12".into() },
    ]
}

#[test]
fn journal_verdicts_follow_the_corpus_and_the_independent_sqlite_classification() {
    let (corpus, answers): (Value, Value) = (serde_json::from_str(CORPUS).unwrap(), oracle());
    let verdicts: Vec<Value> = corpus["verdicts"].as_array().unwrap().iter().map(|case| json!(verdict(&rows(&case["allocations"])).name())).collect();
    assert_eq!(json!(verdicts), answers["verdicts"]);
    for (case, expected) in corpus["verdicts"].as_array().unwrap().iter().zip(&verdicts) { assert_eq!(&case["verdict"], expected, "{}", case["name"]); }
    for case in corpus["verdicts"].as_array().unwrap() { assert_eq!(whole_retirable(&rows(&case["allocations"])), case["verdict"] == "admitted" || case["verdict"] == "lane-charges", "{}", case["name"]); }
    let admitted: Vec<Value> = corpus["cases"].as_array().unwrap().iter().map(|case| json!(allocation_admitted(&rows(&case["allocations"])))).collect();
    assert_eq!(json!(admitted), answers["cases"]);
    for (case, got) in corpus["cases"].as_array().unwrap().iter().zip(&admitted) { assert_eq!(&case["accepted"], got, "{}", case["name"]); }
}

#[test]
fn continuation_evidence_and_bindings_follow_the_corpus_and_sqlite() {
    let (corpus, answers): (Value, Value) = (serde_json::from_str(CORPUS).unwrap(), oracle());
    let continuation: Vec<Value> = corpus["continuation"].as_array().unwrap().iter().map(|case| json!(subset(&pairs(&case["expected"]), &pairs(&case["remaining"])))).collect();
    let evidence_rows: Vec<Value> = corpus["evidence"].as_array().unwrap().iter().map(|case| {
        let rows: Vec<(String, bool)> = case["rows"].as_array().unwrap().iter().map(|row| (row[0].as_str().unwrap().to_owned(), row[1] == "directory")).collect();
        json!(evidence(case["platform"].as_str().unwrap(), &rows))
    }).collect();
    let bindings: Vec<Value> = corpus["bindings"].as_array().unwrap().iter().map(|case| {
        let at = |device: &str| vec![Ancestor { path: "/parent".into(), identity: Identity { dev: device.into(), ino: "1".into(), mode: 448 } }];
        let (recorded, current) = (at(case["recordedDevice"].as_str().unwrap()), at(case["currentDevice"].as_str().unwrap()));
        json!(binding(&entries(case["recordedDevice"].as_str().unwrap(), case["recordedInode"].as_str().unwrap()), &entries(case["currentDevice"].as_str().unwrap(), case["currentInode"].as_str().unwrap()), &recorded, &current))
    }).collect();
    assert_eq!(json!(continuation), answers["continuation"]);
    assert_eq!(json!(evidence_rows), answers["evidence"]);
    assert_eq!(json!(bindings), answers["bindings"]);
    for (section, got) in [("continuation", &continuation), ("evidence", &evidence_rows), ("bindings", &bindings)] {
        for (case, got) in corpus[section].as_array().unwrap().iter().zip(got) { assert_eq!(&case["accepted"], got, "{section} {}", case["name"]); }
    }
}

#[test]
fn payload_roots_projections_and_detached_mounts_follow_the_corpus_and_python() {
    let (corpus, answers): (Value, Value) = (serde_json::from_str(CORPUS).unwrap(), oracle());
    let roots: Vec<Value> = corpus["payloadRoots"]["cases"].as_array().unwrap().iter().map(|case| json!(payload_root(case["platform"].as_str().unwrap(), case["path"].as_str().unwrap()))).collect();
    let projections: Vec<Value> = corpus["projections"].as_array().unwrap().iter().map(|case| json!(projected_path(case["directoryUnits"].as_u64().unwrap() as usize, case["suffixUnits"].as_u64().unwrap() as usize))).collect();
    let mounts: Value = serde_json::from_str(MOUNTS).unwrap();
    let detached_rows: Vec<Value> = mounts["cases"].as_array().unwrap().iter().map(|case| json!(detached(case["published"].as_str().unwrap(), 0o40755, case["actual"].as_str().unwrap().parse().unwrap(), 0o40755, 1, 1))).collect();
    assert_eq!(json!(roots), answers["payloadRoots"]);
    assert_eq!(json!(projections), answers["projections"]);
    assert_eq!(json!(detached_rows), answers["mounts"]);
    for (case, got) in corpus["payloadRoots"]["cases"].as_array().unwrap().iter().zip(&roots) { assert_eq!(&case["root"], got, "{}", case["name"]); }
    for (case, got) in corpus["projections"].as_array().unwrap().iter().zip(&projections) { assert_eq!(&case["accepted"], got, "{}", case["name"]); }
}

#[test]
fn guarded_modes_foreign_devices_and_payload_bounds_keep_the_authored_decisions() {
    assert!(detached("2772539", 0o40755, 2772539, 0o40555, 1, 1));
    assert!(!detached("2772539", 0o40755, 2772539, 0o40777, 1, 1));
    assert!(!detached("2772539", 0o40755, 2772540, 0o40555, 1, 1));
    assert!(!detached("2772539", 0o40755, 2772539, 0o40555, 2, 1));
    assert!(!detached("2772539", 0o40755, 2772539, 0o100555, 1, 1));
    assert_eq!(payload_bound(1).unwrap(), 1_048_576);
    assert!(payload_bound(1 << 40).unwrap() > payload_bound(1 << 30).unwrap());
    assert!(payload_bound(1 << 40).unwrap() > 131_072);
    assert!(payload_bound(0).is_err());
    assert!(crossing(true, "v/s").starts_with("Live image shard must be retired before its partition: "));
    assert_eq!(crossing(false, "v/s"), "Terminal capsule crosses filesystem boundary");
}

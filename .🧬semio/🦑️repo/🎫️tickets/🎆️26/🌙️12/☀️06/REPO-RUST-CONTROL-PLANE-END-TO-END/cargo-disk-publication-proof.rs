use serde_json::{json, Value};
use std::io::Write;

fn main() {
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let path = dir.join("disk-watermark.json");
    let neutral: Value = serde_json::from_str(include_str!(env!("PUBLICATION_CASES"))).unwrap();
    let mut row = serde_json::from_str::<Value>(include_str!(env!("WATERMARK_BASE"))).unwrap()["state"].clone();
    row["volume"] = json!({"partition":"/","totalBytes":1000,"freeBytes":25});
    row["thresholds"] = json!({"softBytes":35,"hardBytes":30,"targetBytes":50});
    let mut failures = Vec::new();
    for case in neutral.as_array().unwrap() {
        let _ = std::fs::remove_file(&path);
        let mode = case["mode"].as_str().unwrap();
        let mut sample = row.clone();
        if mode == "extra-member" { sample["unexpected"] = json!(1); }
        if mode != "missing" {
            let mut file = std::fs::File::create(&path).unwrap();
            serde_json::to_writer(&mut file, &sample).unwrap();
            if mode == "oversized" {
                for _ in 0..65 { file.write_all(&[b' '; 65536]).unwrap(); }
            }
        }
        let now = case["now"].as_u64().unwrap();
        let published = observe(&dir, now);
        if published != case["accepted"].as_bool().unwrap() { failures.push(case["name"].as_str().unwrap()); }
    }
    assert!(failures.is_empty(), "Mismatch for {failures:?}");
    println!("Native disk publication matched {} neutral cases",neutral.as_array().unwrap().len());
}

//! 🧪️ The reader against the cases it shares with the sealer.

use super::{path, verdict, Verdict};
use serde_json::{json, Value};
use std::{fs, path::Path, time::UNIX_EPOCH};

fn write(root: &Path, name: &str, text: &str) {
    let file = root.join(name);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

#[test]
fn every_shared_case_gets_its_verdict() {
    let data: Value = serde_json::from_str(include_str!("direct-answer.json")).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let root = std::env::temp_dir().join(format!("direct-answer-{}-{}", std::process::id(), name.replace(' ', "-")));
        for (file, text) in data["files"].as_object().unwrap() { write(&root, file, text.as_str().unwrap()); }
        let script = &data["script"];
        let task = script["task"].as_str().unwrap();
        if case["answered"] != false {
            let files: Vec<Value> = data["answer"]["files"].as_array().unwrap().iter().map(|file| {
                let file = file.as_str().unwrap();
                let facts = fs::metadata(root.join(file)).unwrap();
                let at = facts.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_nanos().to_string();
                json!([file, facts.len(), at, semio_framework_hash::sha256_hex(&fs::read(root.join(file)).unwrap())])
            }).collect();
            let free = case["free"].as_bool().unwrap_or(true);
            let answer = json!({"version": 1, "task": task, "argv": script["argv"], "cwd": script["cwd"], "free": free, "outputs": "0".repeat(64), "files": files, "absent": data["answer"]["absent"]});
            write(&root, &path(task), &answer.to_string());
        }
        for (file, text) in case["write"].as_object().into_iter().flatten() {
            std::thread::sleep(std::time::Duration::from_millis(20));
            write(&root, file, text.as_str().unwrap());
        }
        for file in case["remove"].as_array().into_iter().flatten() { fs::remove_file(root.join(file.as_str().unwrap())).unwrap(); }
        let words = case.get("argv").unwrap_or(&script["argv"]);
        let argv: Vec<String> = words.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let expected = match case["verdict"].as_str().unwrap() { "free" => Verdict::Free, "generated" => Verdict::Generated, "unanswered" => Verdict::Unanswered, _ => Verdict::Stale };
        assert_eq!(verdict(&root, task, &argv, script["cwd"].as_str().unwrap()), expected, "{name}");
        fs::remove_dir_all(&root).unwrap();
    }
}

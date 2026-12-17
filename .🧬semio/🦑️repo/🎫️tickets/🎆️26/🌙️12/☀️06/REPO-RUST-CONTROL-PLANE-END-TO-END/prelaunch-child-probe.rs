#[path = PRELAUNCH_PATH]
mod prelaunch;

use serde_json::{Value, json};
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn scenario() -> Value {
    serde_json::from_slice(&std::fs::read(std::env::var_os("PRELAUNCH_FIXTURE").unwrap()).unwrap()).unwrap()
}

fn main() {
    let (row, root) = (scenario(), PathBuf::from(std::env::var_os("PRELAUNCH_FIXTURE_ROOT").unwrap()));
    let cancel = row["cancel"].as_str().unwrap();
    let marker = root.join("child-started");
    if std::env::args_os().nth(1).is_some_and(|argument| argument == "--repo") {
        std::fs::write(&marker, "").unwrap();
        for _ in 0..row["errors"].as_u64().unwrap() {
            println!("{}", json!({"reason":"compiler-message","target":{"name":"fixture"},
                "message":{"level":"error","message":"fixture compiler error"}}));
        }
        if let Some(success) = row["finish"].as_bool() {
            println!("{}", json!({"reason":"build-finished","success":success}));
        }
        let diagnostic = row["diagnostic"].as_str().unwrap();
        if !diagnostic.is_empty() { eprintln!("{diagnostic}"); }
        io::stdout().flush().unwrap();
        if cancel == "during" { std::thread::sleep(Duration::from_secs(8)); }
        std::process::exit(row["code"].as_i64().unwrap() as i32);
    }
    let started = Instant::now();
    let request = prelaunch::Request { projects: vec!["fixture".into()], configuration: "release".into(),
        language: Some(prelaunch::Language::En) };
    std::process::exit(prelaunch::check(&root, &request, &|| cancel == "before"
        || cancel == "during" && marker.is_file() && started.elapsed() > Duration::from_millis(100)));
}

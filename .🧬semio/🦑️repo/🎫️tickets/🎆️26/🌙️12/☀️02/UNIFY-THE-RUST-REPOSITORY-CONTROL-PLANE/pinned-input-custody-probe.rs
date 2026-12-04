//! 🧪️ Runs the authored Rust Store read against an independently issued fixture.

use semio_framework_repo_cache_store::GraphStoreBackend;
use semio_framework_repo_graph_snapshot_records::inputs::TaskInputSelection;
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

use pinned_snapshot::Request;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let env = |name: &str| std::env::var(name).ok();
    let Some(request) = Request::parse(&args, &env, "nx") else { std::process::exit(75); };
    let Some(task) = TaskInputSelection::parse(request.target) else { std::process::exit(75); };
    let root = std::env::current_dir().unwrap();
    let maximum = 4 * 1024 * 1024;
    let result = pinned_snapshot::read(Path::new(&root).join(".cache/b").as_path(), GraphStoreBackend::Directory,
        &request.path, &request.digest, maximum, Instant::now()+Duration::from_secs(8), &||false,
        &|observed| eprintln!("inputs.native-custody.resource {observed}"),
        |files, cancelled| task.project(&request.digest, files, cancelled));
    let result: Value = match result {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap(),
        Err(code) => { eprintln!("inputs.native-custody.refused {code}"); std::process::exit(code); }
    };
    eprintln!("inputs.native-custody.probe");
    if let Some(document) = result["document"].as_str() { println!("{document}"); }
    else { eprintln!("error: {}", result["reason"].as_str().unwrap()); std::process::exit(1); }
}

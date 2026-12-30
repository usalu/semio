#![allow(dead_code)]

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/builds.rs"]
mod builds;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

mod machines {
    pub fn local_id(root: &std::path::Path) -> Option<String> {
        let file = machine_state::path(root, [".cache", "f", "machine.json"], &|key| std::env::var(key).ok());
        let record: serde_json::Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
        record["originId"].as_str().map(str::to_owned)
    }
}

fn main() {
    for mode in ["cold", "warm"] {
        let start = std::time::Instant::now();
        let snapshot = builds::collect(&std::env::current_dir().unwrap());
        let number = |name| snapshot[name].as_array().map_or(0, Vec::len);
        println!("{mode} build observation in {} ms with {} runs, {} workers and {} phase tables", start.elapsed().as_millis(), number("runs"), number("workers"), number("timings"));
    }
}

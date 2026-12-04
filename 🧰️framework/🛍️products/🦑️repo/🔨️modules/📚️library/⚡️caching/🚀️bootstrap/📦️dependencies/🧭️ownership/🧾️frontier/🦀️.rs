use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("frontier worker schema"));

pub(super) fn argument() -> &'static str {
    SCHEMA["definitions"]["Port"]["const"]["argument"].as_str().expect("frontier argument")
}

#[cfg(unix)]
pub(super) fn environment() -> &'static str {
    SCHEMA["definitions"]["Port"]["const"]["environment"].as_str().expect("frontier worker environment")
}

fn limit(key: &str) -> usize {
    SCHEMA["definitions"]["Port"]["const"][key].as_u64().expect("frontier limit") as usize
}

pub(super) fn run(stop: &impl Fn() -> bool) -> i32 {
    #[cfg(unix)]
    {
        return match unix::run(stop) {
            Ok(()) => 0,
            Err(_) if stop() => 130,
            Err(_) => limit("unavailable") as i32,
        };
    }
    #[cfg(not(unix))]
    {
        let _ = stop;
        limit("unavailable") as i32
    }
}

#[cfg(unix)]
#[path = "🐧️unix/🦀️.rs"]
mod unix;

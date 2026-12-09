//! 📜️ Declared policy of the native producer, read once from the schema and the repository policies it shares with the TypeScript roster.

use serde_json::Value;
use std::sync::LazyLock;

fn parse(text: &str) -> Value { serde_json::from_str(text).expect("declared policy document") }

static SCHEMA: LazyLock<Value> = LazyLock::new(|| parse(include_str!("🧬️schema/🔣️.json")));

static RUNTIME: LazyLock<Value> = LazyLock::new(|| parse(include_str!("🧬️schema/🗜️runtime/🔣️.json")));

/// 🗜️ The compact runtime subset of the shared documents the producer reads.
/// @see ./🧬️schema/🗜️runtime/🟦️.ts
pub(crate) fn runtime() -> &'static Value { &RUNTIME }

/// 🏷️ The environment variable that tells the retained reset the graph custody was reset natively.
pub const RESET_DONE: &str = "SEMIO_GRAPH_RESET_DONE";

/// 🧬️ The schema document of the producer.
pub fn schema() -> &'static Value { &SCHEMA }

fn strings(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect() }

/// 📏️ The declared constants of the producer.
pub struct Policy {
    pub config_files: Vec<String>,
    pub roster_suffixes: Vec<String>,
    pub source_extensions: Vec<String>,
    pub test_directories: Vec<String>,
    pub test_infixes: Vec<String>,
    pub extension_host_prefix: String,
    pub ownerless_project: String,
    pub cargo_targets: Vec<String>,
    pub racy_milliseconds: u64,
    pub maximum_file_bytes: u64,
    pub maximum_threads: usize,
    pub progress_stride: usize,
    pub stored_block_bytes: usize,
    pub generation_directory: String,
    pub cache_directory: String,
    pub lock_directory: String,
    pub stamps_file: String,
    pub directories_file: String,
    pub retain_generations: usize,
}

/// 📏️ The producer policy.
pub static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let p = &SCHEMA["definitions"]["Policy"]["const"];
    let text = |key: &str| p[key].as_str().expect("policy text").to_owned();
    let number = |key: &str| p[key].as_u64().expect("policy number");
    Policy {
        config_files: strings(&p["configFiles"]), roster_suffixes: strings(&p["rosterSuffixes"]),
        source_extensions: strings(&p["sourceExtensions"]), test_directories: strings(&p["testDirectories"]),
        test_infixes: strings(&p["testInfixes"]), extension_host_prefix: text("extensionHostPrefix"),
        ownerless_project: text("ownerlessProject"), cargo_targets: strings(&p["cargoTargets"]),
        racy_milliseconds: number("racyMilliseconds"), maximum_file_bytes: number("maximumFileBytes"),
        maximum_threads: number("maximumThreads") as usize, progress_stride: number("progressStride") as usize,
        stored_block_bytes: number("storedBlockBytes") as usize, generation_directory: text("generationDirectory"),
        cache_directory: text("cacheDirectory"), lock_directory: text("lockDirectory"), stamps_file: text("stampsFile"), directories_file: text("directoriesFile"), retain_generations: number("retainGenerations") as usize,
    }
});

/// 🗣️ Renders one authored message in the requested language with positional arguments.
pub fn message(language: &str, key: &str, arguments: &[&dyn std::fmt::Display]) -> String {
    let table = &SCHEMA["definitions"]["Messages"]["const"][key];
    let mut text = table[language].as_str().or_else(|| table["en"].as_str()).unwrap_or(key).to_owned();
    for (index, value) in arguments.iter().enumerate() { text = text.replace(&format!("{{{index}}}"), &value.to_string()); }
    text
}

pub(crate) mod shared {
    use super::{strings, RUNTIME};
    use std::collections::HashSet;
    use std::sync::LazyLock;

    pub struct Shared {
        pub never_names: Vec<String>,
        pub never_prefixes: Vec<String>,
        pub generated: HashSet<String>,
        pub collections: HashSet<String>,
        pub module_member: String,
        pub opaque_prefixes: Vec<String>,
        pub opaque_digits: usize,
    }

    pub static SHARED: LazyLock<Shared> = LazyLock::new(|| {
        let never = &RUNTIME["roster"];
        let cache = &RUNTIME["caching"];
        let ownership = &RUNTIME["workspaces"];
        let descriptor = &RUNTIME["descriptor"];
        let retirement = &RUNTIME["retirement"];
        let rule = &never["$defs"]["NeverInput"]["const"];
        let protocol = &descriptor["definitions"]["RelativePreservationProtocol"]["const"];
        Shared {
            never_names: strings(&rule["directoryNames"]), never_prefixes: strings(&rule["directoryPrefixes"]),
            generated: strings(&cache["generatedDirectories"]).into_iter().collect(),
            collections: strings(&ownership["collections"]["names"]).into_iter().collect(),
            module_member: ownership["collections"]["moduleMember"].as_str().expect("module member").to_owned(),
            opaque_prefixes: vec![protocol["capsulePrefix"].as_str().expect("capsule prefix").to_owned(), retirement["definitions"]["Policy"]["const"]["markerPrefix"].as_str().expect("marker prefix").to_owned()],
            opaque_digits: protocol["capsuleDigestHex"].as_u64().expect("capsule digits") as usize,
        }
    });
}

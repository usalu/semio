//! 🛤️ The base of the native Cargo session of `repo cargo`: the bilingual session texts, process liveness and the command helpers shared by the domain crates beside it (ledger, jobserver, lanes, broker, capture, receipts, lock, generated sources, image shards, seeded lane), schema-first from `🧬️schema/🔣️.json`.
//! @see ./🧬️schema/🔣️.json

static SCHEMA: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("native schema"));

/// 🗣️ A message of the schema in English and German, values filled in, joined as every repository diagnostic is: `English / Deutsch`.
pub fn message(name: &str, values: &[(&str, String)]) -> String {
    let say = |language: &str| values.iter().fold(SCHEMA["definitions"]["Messages"]["const"][language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}

/// 🫀 Whether the process `pid` still runs.
pub fn process_alive(pid: u32) -> bool { !semio_framework_process_identity::process_is_absent(u64::from(pid)) }

/// 🎯 The crate names a Cargo command is focused on: its `-p`, `--package` and `-p<name>` operands without version, sorted and unique.
pub fn focus(args: &[String]) -> Vec<String> {
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    let mut names = std::collections::BTreeSet::new();
    let mut index = 0;
    while index < head.len() {
        let word = head[index].as_str();
        let value = if word == "-p" || word == "--package" { index += 1; head.get(index).map(String::as_str) } else if let Some(value) = word.strip_prefix("--package=") { Some(value) } else { word.strip_prefix("-p").filter(|value| !value.is_empty()) };
        if let Some(value) = value.map(|text| text.split('@').next().unwrap_or(text)).filter(|text| !text.is_empty()) { names.insert(value.to_owned()); }
        index += 1;
    }
    names.into_iter().collect()
}

/// 🏷️ The Cargo profile a command compiles with: `--release`, `--profile <name>` or `dev`.
pub fn profile_of(args: &[String]) -> String {
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    let mut profile = "dev".to_owned();
    let mut index = 0;
    while index < head.len() {
        match head[index].as_str() {
            "--release" | "-r" => profile = "release".to_owned(),
            "--profile" => { index += 1; if let Some(name) = head.get(index) { profile = name.clone(); } }
            word => if let Some(name) = word.strip_prefix("--profile=") { profile = name.to_owned(); },
        }
        index += 1;
    }
    profile
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

//! 🧱️ Native `scale-fixture check` and `generate scale-fixture`: the seeded 50 plugins x 50 extensions synthetic actor registry and its
//! catalog (2550 records), written to or byte-compared with `🧪️testing/⚖️scale/🤖️generated`. Both verbs share this one generator.
//! @see ../🧱️scale-fixture/🧪️tests/🦀️.rs
//! @see https://github.com/bryc/code/blob/master/jshash/PRNGs.md#mulberry32

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 📍️ The owner of the generated registry and catalog, relative to the repository root.
pub const OWNER: &str = "🧰️framework/🛍️products/💻️os/🧪️testing/⚖️scale";
const REGISTRY: &str = "📇️registry/🔣️.json";
const CATALOG: &str = "🗂️catalog/🔣️.json";
const PROFILES: [&str; 7] = ["idle", "cpu", "ui", "io", "hang", "crash", "stateful"];

/// 🎲️ mulberry32, the single source of variation: deterministic across platforms and runs.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: f64) -> Self { Self(to_u32(seed)) }

    /// 🎯️ The next value in `[0, 1)`.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    fn below(&mut self, count: u32) -> u32 { (self.next() * f64::from(count)).floor() as u32 }
    fn pick<'a>(&mut self, options: &[&'a str]) -> &'a str { options[self.below(options.len() as u32) as usize % options.len()] }
}

fn to_u32(value: f64) -> u32 {
    if !value.is_finite() { return 0; }
    (value.trunc().rem_euclid(4_294_967_296.0)) as u32
}

/// 🔢️ A JavaScript number as JSON: integers stay integers, `NaN` and infinities become `null`.
pub fn number(value: f64) -> Json {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 { Json::Int(value as i64) } else { Json::Float(value) }
}

/// 🔢️ `Number(text)`: blank text is zero, anything unparsable is `NaN`.
pub fn js_number(text: &str) -> f64 {
    let text = text.trim();
    if text.is_empty() { return 0.0; }
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) { return u64::from_str_radix(hex, 16).map_or(f64::NAN, |value| value as f64); }
    match text { "Infinity" | "+Infinity" => f64::INFINITY, "-Infinity" => f64::NEG_INFINITY, _ if text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-')) => text.parse().unwrap_or(f64::NAN), _ => f64::NAN }
}

/// 🚩️ The numeric value of `--name <n>` or `--name=<n>`, or the fallback.
pub fn flag(segments: &[String], name: &str, fallback: f64) -> f64 {
    let long = format!("--{name}");
    let prefix = format!("--{name}=");
    segments.iter().enumerate().find_map(|(index, segment)| {
        if *segment == long { segments.get(index + 1).map(|next| js_number(next)) } else { segment.strip_prefix(&prefix).map(js_number) }
    }).unwrap_or(fallback)
}

fn activation(rng: &mut Rng, index: f64) -> Json {
    if rng.next() < 0.05 { return Json::obj().with("type", Json::str("on-startup-finished")); }
    match rng.pick(&["on-command", "on-artifact-kind", "on-view-visible"]) {
        "on-command" => Json::obj().with("type", Json::str("on-command")).with("id", Json::str(format!("scale-fixture.command-{}", display(index)))),
        "on-artifact-kind" => Json::obj().with("type", Json::str("on-artifact-kind")).with("kind", Json::str(format!("scale-fixture.artifact-{}", display(index)))),
        _ => Json::obj().with("type", Json::str("on-view-visible")).with("id", Json::str(format!("scale-fixture.view-{}", display(index)))),
    }
}

fn display(value: f64) -> String { number(value).display().unwrap_or_default() }

fn record(rng: &mut Rng, id: &str, kind: &str, parent: Option<&str>, index: f64) -> (Json, &'static str) {
    let profile = rng.pick(&PROFILES);
    let busy = 2 + rng.below(8);
    let patches = 1 + rng.below(4);
    let overrun = 2 + rng.below(3);
    let crash = 1 + rng.below(3);
    let io = format!("{id}.io");
    let event = activation(rng, index);
    let quotas = Json::obj().with("deadlineMs", Json::int(8 + rng.below(24))).with("maxEffects", Json::int(4 + rng.below(12)))
        .with("maxPatchBytes", Json::int(1024 + rng.below(7168))).with("maxFrames", Json::int(1 + rng.below(4)));
    let config = Json::obj().with("profile", Json::str(profile)).with("cpuBusyMs", Json::int(busy)).with("uiPatchesPerTurn", Json::int(patches))
        .with("hangOverrunMultiplier", Json::int(overrun)).with("crashAfterTurns", Json::int(crash)).with("ioCapabilityId", Json::str(io.clone()));
    let json = Json::obj().with("id", Json::str(id)).with("kind", Json::str(kind)).with("parentId", parent.map_or(Json::Null, Json::str))
        .with("activationEvents", Json::arr([event])).with("quotas", quotas)
        .with("capabilities", Json::arr(if profile == "io" { vec![Json::str(io)] } else { Vec::new() })).with("scaleFixture", config);
    (json, profile)
}

fn zero_counts() -> Vec<(&'static str, i64)> { PROFILES.iter().map(|profile| (*profile, 0)).collect() }

fn counts(rows: &[(&'static str, i64)]) -> Json { Json::Obj(rows.iter().map(|(name, count)| ((*name).to_owned(), Json::Int(*count))).collect()) }

fn bump(rows: &mut [(&'static str, i64)], profile: &str) { if let Some(row) = rows.iter_mut().find(|row| row.0 == profile) { row.1 += 1; } }

/// 🏗️ One generated plugin: its own record, its extension records and their profile distribution.
struct Plugin { id: String, profile: &'static str, extensions: Vec<String>, extension_counts: Vec<(&'static str, i64)> }

/// 📚️ The rendered registry and catalog text with the record count.
pub struct Rendered { pub registry: String, pub catalog: String, pub records: usize }

/// 📚️ Renders both files, or `None` once cancelled.
pub fn render(plugins: f64, extensions: f64, seed: f64, cancelled: &dyn Fn() -> bool) -> Option<Rendered> {
    let mut rng = Rng::new(seed);
    let (mut records, mut rollup, mut totals) = (Vec::new(), Vec::new(), zero_counts());
    let mut p = 0.0;
    while p < plugins {
        if cancelled() { return None; }
        let id = format!("scale-fixture-plugin-{:04}", p as i64);
        let (json, profile) = record(&mut rng, &id, "plugin", None, p);
        bump(&mut totals, profile);
        records.push(json);
        let mut plugin = Plugin { id: id.clone(), profile, extensions: Vec::new(), extension_counts: zero_counts() };
        let mut e = 0.0;
        while e < extensions {
            let extension = format!("{id}-ext-{:04}", e as i64);
            let (json, profile) = record(&mut rng, &extension, "extension", Some(&id), p * extensions + e);
            bump(&mut totals, profile);
            bump(&mut plugin.extension_counts, profile);
            plugin.extensions.push(extension);
            records.push(json);
            e += 1.0;
        }
        rollup.push(plugin);
        p += 1.0;
    }
    let total = records.len() as i64;
    let registry = Json::obj().with("seed", number(seed)).with("pluginCount", number(plugins)).with("extensionsPerPlugin", number(extensions))
        .with("recordCount", Json::Int(total)).with("records", Json::Arr(records));
    let entries = rollup.into_iter().map(|plugin| Json::obj().with("pluginId", Json::str(plugin.id)).with("profile", Json::str(plugin.profile))
        .with("extensionIds", Json::arr(plugin.extensions.into_iter().map(Json::str))).with("extensionProfileCounts", counts(&plugin.extension_counts)));
    let catalog = Json::obj().with("seed", number(seed)).with("pluginCount", number(plugins)).with("extensionsPerPlugin", number(extensions))
        .with("totalRecordCount", Json::Int(total)).with("profileTotals", counts(&totals)).with("plugins", Json::arr(entries));
    Some(Rendered { registry: format!("{}\n", registry.pretty()), catalog: format!("{}\n", catalog.pretty()), records: total as usize })
}

/// 📁️ The directory the registry and catalog are written to.
pub fn generated_directory(root: &Path) -> PathBuf { root.join(OWNER).join("🤖️generated") }

fn problem(err: &mut dyn Write, text: String) -> i32 { let _ = writeln!(err, "{text}"); 1 }

/// 🏭️ Writes the registry and catalog: `generate scale-fixture [--plugins n] [--extensions n] [--seed n]`.
pub fn generate(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let (plugins, extensions, seed) = (flag(args, "plugins", 50.0), flag(args, "extensions", 50.0), flag(args, "seed", 1.0));
    let directory = generated_directory(context.root);
    let Some(Rendered { registry, catalog, records }) = render(plugins, extensions, seed, context.cancelled) else { return context.cancel(err, "generate scale-fixture") };
    let write = || -> std::io::Result<Option<String>> {
        std::fs::create_dir_all(directory.join("📇️registry"))?;
        std::fs::create_dir_all(directory.join("🗂️catalog"))?;
        for entry in std::fs::read_dir(&directory)? {
            let name = entry?.file_name();
            if !["📇️registry", "🗂️catalog"].iter().any(|expected| name == *expected) { return Ok(Some(name.to_string_lossy().into_owned())); }
        }
        std::fs::write(directory.join(REGISTRY), &registry)?;
        std::fs::write(directory.join(CATALOG), &catalog)?;
        Ok(None)
    };
    match write() {
        Ok(Some(name)) => problem(err, context.say(format!("Unexpected scale-fixture output requires explicit review: {}", directory.join(&name).display()), format!("Unerwartete Skalierungs-Fixture-Ausgabe braucht eine ausdrückliche Prüfung: {}", directory.join(&name).display()))),
        Ok(None) => {
            let (plugins, extensions, seed) = (display(plugins), display(extensions), display(seed));
            let _ = writeln!(out, "{}", context.say(format!("scale-fixture generate: {records} records (plugins={plugins} extensions={extensions} seed={seed}) -> {}", directory.display()), format!("scale-fixture generate: {records} Datensätze (plugins={plugins} extensions={extensions} seed={seed}) -> {}", directory.display())));
            0
        }
        Err(error) => problem(err, format!("scale-fixture generate: {error}")),
    }
}

/// ✅️ Re-derives the registry and catalog from the on-disk registry's own parameters and byte-compares; never writes.
pub fn fresh(directory: &Path, cancelled: &dyn Fn() -> bool) -> Option<bool> {
    let (Ok(registry), Ok(catalog)) = (std::fs::read_to_string(directory.join(REGISTRY)), std::fs::read_to_string(directory.join(CATALOG))) else { return Some(false) };
    let Some(parsed) = Json::parse(&registry) else { return Some(false) };
    let read = |key: &str| parsed.get(key).and_then(Json::as_f64).unwrap_or(f64::NAN);
    let expected = render(read("pluginCount"), read("extensionsPerPlugin"), read("seed"), cancelled)?;
    Some(expected.registry == registry && expected.catalog == catalog)
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 🔡️ Standard padded base64 of `bytes`.
pub fn base64(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let block = u32::from(chunk[0]) << 16 | u32::from(*chunk.get(1).unwrap_or(&0)) << 8 | u32::from(*chunk.get(2).unwrap_or(&0));
        for index in 0..4 { text.push(if index <= chunk.len() { BASE64[(block >> (18 - 6 * index) & 63) as usize] as char } else { '=' }); }
    }
    text
}

fn node(path: &str, directory: bool, bytes: &[u8]) -> Json {
    Json::obj().with("bytesBase64", Json::str(base64(bytes))).with("mode", Json::Int(if directory { 0o755 } else { 0o644 })).with("nodeKind", Json::str(if directory { "directory" } else { "file" })).with("path", Json::str(path))
}

/// 🧾️ Emits the canonical scale-fixture output protocol from the seeded in-memory renderer: `scale-fixture preview [--plugins n] [--extensions n] [--seed n]`.
pub fn preview(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let (plugins, extensions, seed) = (flag(args, "plugins", 50.0), flag(args, "extensions", 50.0), flag(args, "seed", 1.0));
    let Some(Rendered { registry, catalog, .. }) = render(plugins, extensions, seed, context.cancelled) else { return context.cancel(err, "scale-fixture") };
    let directory = generated_directory(context.root);
    let root_path = directory.strip_prefix(context.root).unwrap_or(&directory).to_string_lossy().replace('\\', "/");
    let mut nodes = vec![
        (root_path.clone(), node(&root_path, true, b"")),
        (format!("{root_path}/📇️registry"), node(&format!("{root_path}/📇️registry"), true, b"")),
        (format!("{root_path}/🗂️catalog"), node(&format!("{root_path}/🗂️catalog"), true, b"")),
        (format!("{root_path}/{CATALOG}"), node(&format!("{root_path}/{CATALOG}"), false, catalog.as_bytes())),
        (format!("{root_path}/{REGISTRY}"), node(&format!("{root_path}/{REGISTRY}"), false, registry.as_bytes())),
    ];
    nodes.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
    let mut stale: Vec<String> = std::fs::read_dir(&directory).into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !["📇️registry", "🗂️catalog"].contains(&name.as_str())).map(|name| format!("{root_path}/{name}")).collect();
    stale.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let document = Json::obj().with("contractId", Json::str("scale-fixture")).with("nodes", Json::arr(nodes.into_iter().map(|row| row.1))).with("schemaVersion", Json::Int(1)).with("staleRemovals", Json::arr(stale.into_iter().map(Json::str)));
    let _ = writeln!(out, "{}", document.compact());
    0
}

/// ▶️ `scale-fixture <check|preview>`.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match args.first().map(String::as_str) {
        Some("preview") => return preview(context, &args[1..], out, err),
        Some("check") => {}
        other => {
            let word = other.unwrap_or("undefined");
            return problem(err, context.say(format!("unknown scale-fixture subcommand: {word} (expected check|preview)"), format!("unbekannter scale-fixture-Unterbefehl: {word} (erwartet: check|preview)")));
        }
    }
    match fresh(&generated_directory(context.root), context.cancelled) {
        None => context.cancel(err, "scale-fixture"),
        Some(true) => { let _ = writeln!(out, "{}", context.say("scale-fixture check: fresh", "scale-fixture check: aktuell")); 0 }
        Some(false) => problem(err, context.say("scale-fixture check: 🤖️generated/{📇️registry,🗂️catalog}/🔣️.json are stale — run `repo generate scale-fixture`", "scale-fixture check: 🤖️generated/{📇️registry,🗂️catalog}/🔣️.json sind veraltet — `repo generate scale-fixture` ausführen")),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

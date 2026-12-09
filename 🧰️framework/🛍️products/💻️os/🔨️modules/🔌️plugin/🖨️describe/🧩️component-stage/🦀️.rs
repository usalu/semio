//! 🧩️ The pure part of the describe stage of a component build: `components describe` argument law, the Cargo invocation that links one component, the canonical diff of two descriptors, the settlement of an emitted descriptor pair against the committed pair and the rotating profile independence sample. The emitter run, the stage cache and the remote offload stay with the Cargo component pass, a later stage, which reaches this crate through `semio-plugin-build-driver-stages`.
//! @see 🧬️schema/🔣️arguments.json
//! @see 🧪️tests/🧫️fixtures/🔣️.json (vectors recorded from the TypeScript describe stage)

use semio_plugin_describe_emitter::contract::{pin_arguments, Mode};
use semio_plugin_describe_emitter::path::{is_absolute, js_order, relative};
use semio_plugin_describe_emitter::{Json, Text};
use std::collections::BTreeMap;
use std::path::Path;

const ARGUMENTS_SCHEMA: &str = include_str!("🧬️schema/🔣️arguments.json");
const RECEIPT_SCHEMA: &str = include_str!("../🏷️component-receipt/🧬️schema/🔣️.json");
const NATIVE_BUILD_SCHEMA: &str = include_str!("../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json");

/// 🧬️ The constants the stage reads from the receipt, argument and native build schemas.
pub struct Schemas { pub target: String, pub shipped: Vec<(String, bool)>, pub maximum_lane_free: u64, pub feature_unification: String }

/// 🧬️ Reads the schema constants once.
pub fn schemas() -> &'static Schemas {
    static CELL: std::sync::OnceLock<Schemas> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        let receipt = Json::parse(RECEIPT_SCHEMA).expect("receipt schema");
        let defs = receipt.get("$defs").expect("$defs");
        let target = defs.get("ComponentReceiptV1").and_then(|row| row.get("properties")).and_then(|row| row.get("target")).and_then(|row| row.get("const")).and_then(Json::as_str).expect("target").to_owned();
        let policies = defs.get("ComponentProfilePolicies").and_then(|row| row.get("const")).expect("policies");
        let shipped = policies.entries().iter().map(|(name, row)| (name.clone(), row.get("shipped").and_then(Json::as_bool).unwrap_or(false))).collect();
        let maximum = Json::parse(ARGUMENTS_SCHEMA).expect("arguments schema").get("properties").and_then(|row| row.get("minimumLaneFreeBytes")).and_then(|row| row.get("maximum")).and_then(Json::as_f64).expect("maximum") as u64;
        let unification = Json::parse(NATIVE_BUILD_SCHEMA).expect("native build schema").get("definitions").and_then(|row| row.get("Policy")).and_then(|row| row.get("const")).and_then(|row| row.get("featureUnification")).and_then(Json::as_str).expect("feature unification").to_owned();
        Schemas { target, shipped, maximum_lane_free: maximum, feature_unification: unification }
    })
}

/// 🪶️ The one shipped component profile: describe, provenance, receipts, materialization and the trusted catalog act on its bytes.
pub const SHIPPED_PROFILE: Mode = Mode::Release;

/// 📖️ The usage line of `components describe`.
pub const USAGE: &str = "usage: components describe <plugin-id…>|--all [--profile release|prototype] [--facet model|browser] [--snapshot-sources|--snapshot-root <absolute-path>] [--minimum-lane-free <bytes>] [--published-emitter <binary:receipt:index>]";

fn usage() -> Text { Text::new(USAGE, "Aufruf: components describe <Plugin-Kennung…>|--all [--profile release|prototype] [--facet model|browser] [--snapshot-sources|--snapshot-root <absoluter-Pfad>] [--minimum-lane-free <Bytes>] [--published-emitter <Binärdatei:Beleg:Index>]") }

/// 🎚️ Reads a component profile; anything but `release` and `prototype` is refused.
pub fn component_profile(value: Option<&str>) -> Result<Mode, Text> {
    value.and_then(Mode::parse).ok_or_else(|| {
        let shown = value.map_or_else(|| "undefined".to_owned(), |text| Json::str(text).compact());
        Text::new(format!("component profile must be release or prototype, not {shown}"), format!("Das Komponentenprofil muss release oder prototype sein, nicht {shown}"))
    })
}

/// 🌐️ The delivery facet of a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facet { Model, Browser }

impl Facet {
    pub fn as_str(self) -> &'static str { match self { Facet::Model => "model", Facet::Browser => "browser" } }
}

/// 🎛️ A parsed component selection, delivery facet and optional source and storage requirements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescribeArguments {
    pub all: bool,
    pub plugin_ids: Vec<String>,
    pub profile: Mode,
    pub facet: Facet,
    pub snapshot_root: Option<String>,
    pub snapshot_sources: bool,
    pub minimum_lane_free_bytes: Option<u64>,
    pub published_emitter: Option<String>,
}

impl DescribeArguments {
    pub fn json(&self) -> Json {
        Json::obj().with("all", Json::Bool(self.all)).with("pluginIds", Json::arr(self.plugin_ids.iter().map(Json::str))).with("profile", Json::str(self.profile.as_str())).with("facet", Json::str(self.facet.as_str()))
            .with_some("snapshotRoot", self.snapshot_root.as_ref().map(Json::str)).with_some("snapshotSources", self.snapshot_sources.then_some(Json::Bool(true)))
            .with_some("minimumLaneFreeBytes", self.minimum_lane_free_bytes.map(|bytes| Json::Int(bytes as i64))).with_some("publishedEmitter", self.published_emitter.as_ref().map(Json::str))
    }
}

fn without(words: &[String], at: usize, count: usize) -> Vec<String> { words.iter().enumerate().filter(|(index, _)| *index < at || *index >= at + count).map(|(_, word)| word.clone()).collect() }

fn position(words: &[String], flag: &str) -> Option<usize> { words.iter().position(|word| word == flag) }

fn plugin_id(word: &str) -> bool {
    !word.is_empty() && word.split('-').all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase()))
}

/// 🎛️ Parses a component selection, delivery facet and optional source and storage requirements. `build_mode` is the `SEMIO_BUILD_MODE` of the caller and `platform` its host, both read once by the caller.
pub fn describe_arguments(segments: &[String], build_mode: Option<&str>, platform: &str) -> Result<DescribeArguments, Text> {
    let mut words = segments.to_vec();
    let emitter_flag = position(&words, "--published-emitter");
    let published_emitter = emitter_flag.and_then(|at| words.get(at + 1)).cloned();
    if emitter_flag.is_some() && !published_emitter.as_deref().is_some_and(|text| !text.is_empty()) { return Err(usage()); }
    if let Some(at) = emitter_flag { words = without(&words, at, 2); }
    let capture_flag = position(&words, "--snapshot-sources");
    let snapshot_flag = position(&words, "--snapshot-root");
    let snapshot_root = snapshot_flag.and_then(|at| words.get(at + 1)).cloned();
    if capture_flag.is_some() && snapshot_flag.is_some() { return Err(usage()); }
    if let Some(at) = capture_flag { words = without(&words, at, 1); }
    let root_flag = position(&words, "--snapshot-root");
    if root_flag.is_some() && !snapshot_root.as_deref().is_some_and(|root| !root.is_empty() && is_absolute(root)) { return Err(usage()); }
    if let Some(at) = root_flag { words = without(&words, at, 2); }
    let mut minimum_lane_free_bytes = None;
    if let Some(at) = position(&words, "--minimum-lane-free") {
        let raw = words.get(at + 1).ok_or_else(usage)?;
        let digits = !raw.is_empty() && !raw.starts_with('0') && raw.bytes().all(|byte| byte.is_ascii_digit());
        let value = digits.then(|| raw.parse::<u128>().ok()).flatten().filter(|value| *value <= 9_007_199_254_740_991 && *value <= u128::from(schemas().maximum_lane_free)).ok_or_else(usage)?;
        minimum_lane_free_bytes = Some(value as u64);
        words = without(&words, at, 2);
    }
    let profile_flag = position(&words, "--profile");
    let profile = match profile_flag {
        None => Mode::parse(build_mode.unwrap_or("")).ok_or_else(|| Text::new("Build mode must be prototype or release", "Der Build-Modus muss prototype oder release sein"))?,
        Some(at) => component_profile(words.get(at + 1).map(String::as_str))?,
    };
    if let Some(pin) = &published_emitter { pin_arguments(pin, profile.as_str(), platform)?; }
    let words = profile_flag.map_or_else(|| words.clone(), |at| without(&words, at, 2));
    let facet_flag = position(&words, "--facet");
    let facet = match facet_flag { None => Facet::Model, Some(at) => match words.get(at + 1).map(String::as_str) { Some("model") => Facet::Model, Some("browser") => Facet::Browser, _ => return Err(usage()) } };
    let rest = facet_flag.map_or_else(|| words.clone(), |at| without(&words, at, 2));
    let all = rest.len() == 1 && rest[0] == "--all";
    if !all && (rest.is_empty() || rest.iter().any(|word| !plugin_id(word))) { return Err(usage()); }
    Ok(DescribeArguments { all, plugin_ids: if all { Vec::new() } else { rest }, profile, facet, snapshot_root, snapshot_sources: capture_flag.is_some(), minimum_lane_free_bytes, published_emitter })
}

/// 🦀️ The one cargo invocation that links one component under one profile: exactly the unit the release driver's pass links (`--lib`, the same target, the same per-package feature unification), so after a driver pass it is a fresh check. Only the diagnostic `SEMIO_PLUGIN_SYMBOLS=1` build needs compiler arguments, hence `cargo rustc`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoCommand { pub command: &'static str, pub args: Vec<String>, pub environment: BTreeMap<String, String> }

pub fn component_cargo(package: &str, profile: &str, symbols: bool) -> Result<CargoCommand, Text> {
    let profile = component_profile(Some(profile))?;
    let schema = schemas();
    let mut args: Vec<String> = ["-p", package, "--lib", "--target", &schema.target, "--profile", profile.as_str()].map(str::to_owned).to_vec();
    let environment = BTreeMap::from([("CARGO_UNSTABLE_FEATURE_UNIFICATION".to_owned(), "true".to_owned()), ("CARGO_RESOLVER_FEATURE_UNIFICATION".to_owned(), schema.feature_unification.clone())]);
    if symbols { args.extend(["--", "-C", "strip=none"].map(str::to_owned)); }
    Ok(CargoCommand { command: if symbols { "rustc" } else { "build" }, args, environment })
}

fn clip(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().take(160).collect();
    String::from_utf16_lossy(&units)
}

/// 🧭️ A bounded, path-addressed difference between two descriptor values, the canonical diff a refused describe prints.
pub fn canonical_descriptor_diff(committed: &Json, emitted: &Json, limit: usize) -> Vec<String> {
    fn walk(left: Option<&Json>, right: Option<&Json>, path: &str, rows: &mut Vec<String>, limit: usize) {
        if rows.len() >= limit || left.zip(right).is_some_and(|(a, b)| semio_plugin_describe_emitter::contract::same_value(a, b)) || (left.is_none() && right.is_none()) { return; }
        match (left, right) {
            (Some(Json::Arr(a)), Some(Json::Arr(b))) => for index in 0..a.len().max(b.len()) { walk(a.get(index), b.get(index), &format!("{path}[{index}]"), rows, limit); },
            (Some(Json::Obj(a)), Some(Json::Obj(b))) => {
                let mut keys: Vec<&str> = a.iter().chain(b.iter()).map(|(key, _)| key.as_str()).collect();
                keys.sort_by(|x, y| js_order(x, y));
                keys.dedup();
                for key in keys { walk(left.and_then(|row| row.get(key)), right.and_then(|row| row.get(key)), &format!("{path}.{key}"), rows, limit); }
            }
            _ => {
                let shown = |value: Option<&Json>| value.map_or_else(|| "(absent)".to_owned(), |row| clip(&row.compact()));
                rows.push(format!("{}: committed {} → shipped {}", if path.is_empty() { "$" } else { path }, shown(left), shown(right)));
            }
        }
    }
    let mut rows = Vec::new();
    walk(Some(committed), Some(emitted), "", &mut rows, limit);
    rows
}

/// 🛂️ How the describe stage treats the committed pair: `Verify` refuses any difference with a canonical diff (the shipped `describe` target), `Write` replaces the committed pair (`components describe`), `Local` keeps the emitted pair beside the iterate bytes and only reports a difference (`components iterate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescribeMode { Verify, Write, Local }

impl DescribeMode {
    pub fn parse(value: &str) -> Option<Self> { match value { "verify" => Some(Self::Verify), "write" => Some(Self::Write), "local" => Some(Self::Local), _ => None } }
}

/// 🗂️ The committed pair and the emitted pair as the stage sees them.
pub struct Pair<'a> { pub pack: &'a [u8], pub json: &'a [u8] }

/// ⚖️ The settlement of one emitted pair: the canonical drift (empty when equal) and the warning a local describe prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settlement { pub drift: Vec<String>, pub warning: Option<Text> }

/// 🗂️ The file names of a semantic descriptor pair.
pub const PACK_FILENAME: &str = "🛂️.descriptor.semio";
pub const JSON_FILENAME: &str = "🔣️.json";

fn io_failure(error: &std::io::Error) -> Text { Text::new(format!("file system failure: {error}"), format!("Dateisystemfehler: {error}")) }

fn publish_pair(owner: &Path, emitted: &Pair<'_>) -> Result<(), Text> {
    let suffix = format!(".{}.describe", std::process::id());
    let (pack, json) = (owner.join(PACK_FILENAME), owner.join(JSON_FILENAME));
    let (pack_temp, json_temp) = (owner.join(format!("{PACK_FILENAME}{suffix}")), owner.join(format!("{JSON_FILENAME}{suffix}")));
    let write = |path: &Path, bytes: &[u8]| std::fs::OpenOptions::new().write(true).create_new(true).open(path).and_then(|mut file| std::io::Write::write_all(&mut file, bytes));
    let outcome = write(&pack_temp, emitted.pack).and_then(|()| write(&json_temp, emitted.json)).and_then(|()| std::fs::rename(&pack_temp, &pack)).and_then(|()| std::fs::rename(&json_temp, &json));
    let _ = std::fs::remove_file(&pack_temp);
    let _ = std::fs::remove_file(&json_temp);
    outcome.map_err(|error| io_failure(&error))
}

/// ⚖️ Settles an emitted semantic pair against the committed pair by `mode`. A `Verify` refusal names every differing path and the command that commits the shipped declaration.
pub fn settle_descriptor(repo_root: &str, plugin_id: &str, owner_root: &str, profile: &str, deliverable_directory: &str, emitted: &Pair<'_>, mode: DescribeMode) -> Result<Settlement, Text> {
    let profile = component_profile(Some(profile))?;
    let shipped = schemas().shipped.iter().any(|(name, flag)| name == profile.as_str() && *flag);
    if mode == DescribeMode::Verify && profile != SHIPPED_PROFILE {
        return Err(Text::new(format!("{plugin_id}: only shipped {} bytes are verified against the committed descriptor", SHIPPED_PROFILE.as_str()), format!("{plugin_id}: nur ausgelieferte {}-Bytes werden gegen den eingecheckten Deskriptor geprüft", SHIPPED_PROFILE.as_str())));
    }
    if mode == DescribeMode::Local && shipped { return Err(Text::new(format!("{plugin_id}: a local describe is for the iterate profile only"), format!("{plugin_id}: ein lokales Describe gilt nur für das Iterationsprofil"))); }
    let owner = Path::new(owner_root);
    let (committed_pack, committed_json) = (owner.join(PACK_FILENAME), owner.join(JSON_FILENAME));
    let committed = if committed_pack.exists() && committed_json.exists() { Some((std::fs::read(&committed_pack).map_err(|error| io_failure(&error))?, std::fs::read(&committed_json).map_err(|error| io_failure(&error))?)) } else { None };
    let equal = committed.as_ref().is_some_and(|(pack, json)| pack == emitted.pack && json == emitted.json);
    let parse = |bytes: &[u8]| Json::parse(&String::from_utf8_lossy(bytes)).ok_or_else(|| Text::new("descriptor JSON is not valid", "Der Deskriptor ist kein gültiges JSON"));
    let drift = match (&committed, equal) {
        (_, true) => Vec::new(),
        (None, false) => vec!["$: no committed descriptor pair".to_owned()],
        (Some((_, json)), false) => canonical_descriptor_diff(&parse(json)?, &parse(emitted.json)?, 40),
    };
    let command = format!("repo run workspace:components -- describe {plugin_id}");
    if mode == DescribeMode::Verify && !equal {
        let rows = if drift.is_empty() { vec!["$: byte encoding differs".to_owned()] } else { drift.clone() }.join("\n  ");
        let at = relative(repo_root, owner_root);
        return Err(Text::new(format!("{plugin_id}: the shipped component describes a different semantic descriptor than the committed pair at {at}:\n  {rows}\ncommit the shipped declaration with: {command}"), format!("{plugin_id}: die ausgelieferte Komponente beschreibt einen anderen semantischen Deskriptor als das eingecheckte Paar unter {at}:\n  {rows}\nDie ausgelieferte Deklaration einchecken mit: {command}")));
    }
    if mode == DescribeMode::Write && !equal { publish_pair(owner, emitted)?; }
    let mut warning = None;
    if mode == DescribeMode::Local {
        let directory = Path::new(deliverable_directory);
        std::fs::create_dir_all(directory).map_err(|error| io_failure(&error))?;
        std::fs::write(directory.join(PACK_FILENAME), emitted.pack).map_err(|error| io_failure(&error))?;
        std::fs::write(directory.join(JSON_FILENAME), emitted.json).map_err(|error| io_failure(&error))?;
        if !equal {
            let rows = drift.join("\n  ");
            warning = Some(Text::new(format!("[local-iterate] {plugin_id}: the iterated declaration differs from the committed pair (uncommitted; commit with `{command} --profile prototype`):\n  {rows}"), format!("[local-iterate] {plugin_id}: die iterierte Deklaration weicht vom eingecheckten Paar ab (nicht eingecheckt; einchecken mit `{command} --profile prototype`):\n  {rows}")));
        }
    }
    Ok(Settlement { drift, warning })
}

/// 🔁️ The rotating profile-independence sample: `count` components chosen by `seed`, deterministic for one catalog.
pub fn profile_independence_sample<'a, T>(targets: &'a [T], plugin_id: impl Fn(&T) -> &str, count: i64, seed: i64) -> Vec<&'a T> {
    let mut ordered: Vec<&T> = targets.iter().collect();
    ordered.sort_by(|left, right| plugin_id(left).cmp(plugin_id(right)));
    let length = ordered.len() as i64;
    if length == 0 || count <= 0 { return Vec::new(); }
    let start = ((seed % length) + length) % length.max(1);
    let stride = (length / count.max(1)).max(1);
    (0..count.min(length)).map(|index| ordered[((start + index * stride) % length) as usize]).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

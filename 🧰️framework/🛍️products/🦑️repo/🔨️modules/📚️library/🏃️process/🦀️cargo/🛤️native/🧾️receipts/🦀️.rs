//! 🧾 The completed-invocation provenance receipt of one Cargo run (`semio.cargo.provenance-receipt/v1`) and the owned-child handoff around it, byte-identical to what the TypeScript launcher writes and reads.
//! @see ../🧬️schema/receipt.json
//! @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts

use semio_framework_repo_cargo_capture::graph::resolve;
use semio_framework_repo_cargo_capture::Observed;
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/receipt-policy.json")).expect("receipt policy"));

fn constant(name: &str) -> &'static Value { &POLICY["definitions"][name]["const"] }

fn environment(name: &str) -> &'static str { constant("Environment")[name].as_str().expect("receipt environment") }

/// 🧾 The environment variable that carries the receipt request of a child.
pub fn request_variable() -> &'static str { environment("request") }

/// 🗣️ A receipt message in English and German joined as `English / Deutsch`.
pub fn message(name: &str, values: &[(&str, String)]) -> String {
    let say = |language: &str| values.iter().fold(constant("Messages")[language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}

/// 🔗 The sources a dep-info file names for its target, with Cargo's `\ ` space escape undone; only the first `target: deps` rule counts.
pub fn dep_info_sources(text: &str) -> Vec<String> {
    let rule = text.lines().find(|line| line.contains(": ")).unwrap_or("");
    let rest = rule.find(": ").map_or("", |at| &rule[at + 2..]);
    let (mut parts, mut current, mut previous) = (Vec::new(), String::new(), '\0');
    for character in rest.chars() {
        if character == ' ' && previous != '\\' { parts.push(std::mem::take(&mut current)); } else { current.push(character); }
        previous = character;
    }
    parts.push(current);
    parts.into_iter().filter(|part| !part.is_empty()).map(|part| part.replace("\\ ", " ")).collect()
}

/// 🔢 One consumed-byte checksum rustc wrote into a dep-info file.
#[derive(Clone, Debug, PartialEq)]
pub struct Checksum { pub path: String, pub blake3: String, pub length: u64 }

/// 🧷 The consumed-byte checksums of a dep-info file, in the order rustc wrote them.
pub fn dep_info_checksums(text: &str) -> Vec<Checksum> {
    text.lines().filter_map(|line| {
        let rest = line.strip_prefix("# checksum:blake3=")?;
        let (hash, rest) = rest.split_once(" file_len:")?;
        let (length, path) = rest.split_once(' ')?;
        (hash.len() == 64 && hash.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) && !path.is_empty() && !length.is_empty() && length.bytes().all(|byte| byte.is_ascii_digit())).then(|| Checksum { path: path.to_owned(), blake3: hash.to_owned(), length: length.parse().unwrap_or(0) })
    }).collect()
}

/// 🔗 A dep-info file kept as its digest plus the sources and checksums parsed from exactly those bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct DepInfo { pub path: String, pub sha256: String, pub base_directory: Option<String>, pub sources: Vec<String>, pub checksums: Vec<Checksum> }

/// 📎 One observed input; an absent path keeps a `None` kind and digest.
#[derive(Clone, Debug, PartialEq)]
pub struct Input { pub path: String, pub kind: Option<String>, pub sha256: Option<String> }

/// 📦 One observed compiler artifact, with its staged copy when the build published one.
#[derive(Clone, Debug, PartialEq)]
pub struct Artifact { pub path: String, pub sha256: Option<String>, pub staged_path: Option<String>, pub staged_sha256: Option<Option<String>> }

/// 🏗 One completed compiler unit.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitRow { pub message: Json, pub observed_at_ms: f64, pub dep_info: Vec<DepInfo>, pub inputs: Vec<Input>, pub artifacts: Vec<Artifact> }

/// 🛠 The resource witnesses of one build script roster.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildResources { pub package_id: String, pub out_dir: String, pub path: String, pub sha256: String, pub observed_at_ms: f64, pub resources: Vec<Json> }

/// 🔬 The resource witnesses of one proc-macro compiler resource capture.
#[derive(Clone, Debug, PartialEq)]
pub struct CompilerResources { pub path: String, pub sha256: Option<String>, pub observed_at_ms: f64, pub producer: Option<(String, String)>, pub caller: Option<(String, String, String)>, pub producer_unit: Option<Json>, pub caller_unit: Option<Json>, pub resources: Vec<Json> }

/// 📑 A completed Cargo invocation exactly as readers see it once the interned document is expanded.
#[derive(Clone, Debug, PartialEq)]
pub struct Provenance {
    pub manifest: String, pub cwd: String, pub command: String, pub args: Vec<String>, pub build_directory: Option<String>, pub built_at_ms: f64, pub status: f64, pub cancelled: bool,
    pub units: Vec<UnitRow>, pub build_scripts: Vec<Json>, pub observed_at_ms: f64, pub invocation_inputs: Vec<(String, Option<String>)>,
    pub build_resources: Vec<BuildResources>, pub compiler_resource_root: Option<String>, pub compiler_resources: Vec<CompilerResources>,
}

const PATH_KEYS: [&str; 4] = ["path", "source", "output", "symlinkTarget"];

#[derive(Default)]
struct Tables { strings: Vec<String>, index: HashMap<String, usize>, inputs: Vec<String>, input_index: HashMap<String, usize>, witnesses: Vec<String>, witness_index: HashMap<String, usize> }

impl Tables {
    fn reference(&mut self, text: &str) -> Json {
        let at = *self.index.entry(text.to_owned()).or_insert_with(|| { self.strings.push(text.to_owned()); self.strings.len() - 1 });
        Json::from(at)
    }

    fn optional(&mut self, text: &Option<String>) -> Json { text.as_ref().map_or(Json::Null, |text| self.reference(text)) }

    fn input(&mut self, row: &Input) -> Result<Json, String> {
        let text = Json::arr([self.reference(&row.path), row.kind.as_deref().into(), row.sha256.as_deref().into()]).compact();
        if let Some(known) = self.input_index.get(&row.path) {
            if self.inputs[*known] != text { return Err("Cargo provenance receipt observed one input twice with different digests".into()); }
            return Ok(Json::from(*known));
        }
        self.input_index.insert(row.path.clone(), self.inputs.len());
        self.inputs.push(text);
        Ok(Json::from(self.inputs.len() - 1))
    }

    fn intern(&mut self, value: &Json, key: Option<&str>) -> Result<Json, String> {
        Ok(match value {
            Json::Str(text) if key.is_some_and(|key| PATH_KEYS.contains(&key)) => self.reference(text),
            other if key.is_some_and(|key| PATH_KEYS.contains(&key)) && !other.is_null() => return Err(format!("Cargo provenance receipt witness field {} must be a string or null", key.unwrap_or(""))),
            Json::Arr(items) => Json::Arr(items.iter().map(|item| self.intern(item, None)).collect::<Result<_, _>>()?),
            Json::Obj(rows) => Json::Obj(rows.iter().map(|(name, item)| Ok((name.clone(), self.intern(item, Some(name))?))).collect::<Result<_, String>>()?),
            other => other.clone(),
        })
    }

    fn witness(&mut self, row: &Json) -> Result<Json, String> {
        let text = self.intern(row, None)?.compact();
        let at = match self.witness_index.get(&text) { Some(at) => *at, None => { self.witnesses.push(text.clone()); self.witness_index.insert(text, self.witnesses.len() - 1); self.witnesses.len() - 1 } };
        Ok(Json::from(at))
    }
}

fn number(value: f64) -> String { Json::Float(value).compact() }

fn text(value: &str) -> String { Json::from(value).compact() }

fn nullable(value: &Option<String>) -> String { value.as_deref().map_or("null".into(), text) }

/// 🖨 Serializes a complete invocation record to its receipt document text, exactly as `encodeCargoProvenanceV1` does.
pub fn encode(observation: &Provenance) -> Result<String, String> {
    let mut tables = Tables::default();
    let mut unit_messages: HashMap<String, i64> = HashMap::new();
    let mut out = format!("{{\"schema\":{},\"manifest\":{},\"cwd\":{},\"command\":{},\"args\":{},\"buildDirectory\":{},\"builtAtMs\":{},\"status\":{},\"cancelled\":{},\"units\":[",
        text("semio.cargo.provenance-receipt/v1"), text(&observation.manifest), text(&observation.cwd), text(&observation.command), Json::arr(observation.args.iter().map(|arg| Json::from(arg.as_str()))).compact(), nullable(&observation.build_directory), number(observation.built_at_ms), number(observation.status), observation.cancelled);
    for (count, unit) in observation.units.iter().enumerate() {
        let message = unit.message.compact();
        let seen = unit_messages.contains_key(&message);
        unit_messages.insert(message.clone(), if seen { -1 } else { count as i64 });
        let mut dep = Vec::new();
        for row in &unit.dep_info {
            let path = tables.reference(&row.path);
            let base = tables.optional(&row.base_directory);
            let sources: Vec<Json> = row.sources.iter().map(|source| tables.reference(source)).collect();
            let checksums: Vec<Json> = row.checksums.iter().map(|checksum| Json::arr([tables.reference(&checksum.path), checksum.blake3.as_str().into(), Json::from(checksum.length)])).collect();
            dep.push(Json::obj().with("path", path).with("sha256", row.sha256.as_str().into()).with("baseDirectory", base).with("sources", Json::Arr(sources)).with("checksums", Json::Arr(checksums)));
        }
        let mut artifacts = Vec::new();
        for artifact in &unit.artifacts {
            let mut row = Json::obj().with("path", tables.reference(&artifact.path)).with("sha256", artifact.sha256.as_deref().into());
            if let Some(staged) = &artifact.staged_path { row.set("stagedPath", tables.reference(staged)); }
            if let Some(staged) = &artifact.staged_sha256 { row.set("stagedSha256", staged.as_deref().into()); }
            artifacts.push(row);
        }
        let inputs: Vec<Json> = unit.inputs.iter().map(|input| tables.input(input)).collect::<Result<_, _>>()?;
        out += &format!("{}{{\"message\":{},\"observedAtMs\":{},\"depInfo\":{},\"inputs\":{},\"artifacts\":{}}}", if count == 0 { "" } else { "," }, message, number(unit.observed_at_ms), Json::Arr(dep).compact(), Json::Arr(inputs).compact(), Json::Arr(artifacts).compact());
    }
    out += &format!("],\"buildScripts\":{},\"buildResources\":[", Json::Arr(observation.build_scripts.clone()).compact());
    for (count, row) in observation.build_resources.iter().enumerate() {
        let resources: Vec<Json> = row.resources.iter().map(|witness| tables.witness(witness)).collect::<Result<_, _>>()?;
        let body = Json::obj().with("package_id", row.package_id.as_str().into()).with("out_dir", row.out_dir.as_str().into()).with("path", row.path.as_str().into()).with("sha256", row.sha256.as_str().into()).with("observedAtMs", Json::Float(row.observed_at_ms)).with("resources", Json::Arr(resources));
        out += &format!("{}{}", if count == 0 { "" } else { "," }, body.compact());
    }
    out += &format!("],\"compilerResourceRoot\":{},\"compilerResources\":[", nullable(&observation.compiler_resource_root));
    for (count, row) in observation.compiler_resources.iter().enumerate() {
        let unit_of = |message: &Option<Json>| -> Result<Json, String> {
            match message { None => Ok(Json::Null), Some(message) => match unit_messages.get(&message.compact()) { Some(at) if *at >= 0 => Ok(Json::from(*at)), _ => Err("Cargo provenance receipt compiler resource names no single recorded unit".into()) } }
        };
        let path = tables.reference(&row.path);
        let producer = match &row.producer { None => Json::Null, Some((manifest, source)) => Json::obj().with("manifest", tables.reference(manifest)).with("source", tables.reference(source)) };
        let caller = match &row.caller { None => Json::Null, Some((manifest, krate, source)) => Json::obj().with("manifest", tables.reference(manifest)).with("crate", krate.as_str().into()).with("source", tables.reference(source)) };
        let (producer_unit, caller_unit) = (unit_of(&row.producer_unit)?, unit_of(&row.caller_unit)?);
        let resources: Vec<Json> = row.resources.iter().map(|witness| tables.witness(witness)).collect::<Result<_, _>>()?;
        let body = Json::obj().with("path", path).with("sha256", row.sha256.as_deref().into()).with("observedAtMs", Json::Float(row.observed_at_ms)).with("producer", producer).with("caller", caller).with("producerUnit", producer_unit).with("callerUnit", caller_unit).with("resources", Json::Arr(resources));
        out += &format!("{}{}", if count == 0 { "" } else { "," }, body.compact());
    }
    let inputs: Vec<Json> = observation.invocation_inputs.iter().map(|(path, digest)| Json::arr([tables.reference(path), digest.as_deref().into()])).collect();
    out += &format!("],\"invocationInputs\":{},\"observedAtMs\":{},\"strings\":[{}],\"inputs\":[{}],\"witnesses\":[{}]}}\n", Json::Arr(inputs).compact(), number(observation.observed_at_ms),
        tables.strings.iter().map(|value| text(value)).collect::<Vec<_>>().join(","), tables.inputs.join(","), tables.witnesses.join(","));
    Ok(out)
}

fn refuse<T>(detail: &str) -> Result<T, String> { Err(format!("Cargo provenance receipt {detail}")) }

fn closed<'a>(value: &'a Json, name: &str, keys: &[&str]) -> Result<&'a Json, String> {
    if !matches!(value, Json::Obj(_)) { return refuse(&format!("{name} must be an object")); }
    match value.entries().iter().find(|(key, _)| !keys.contains(&key.as_str())) { Some((key, _)) => refuse(&format!("{name} carries the unknown field {key}")), None => Ok(value) }
}

fn list<'a>(value: Option<&'a Json>, name: &str) -> Result<&'a [Json], String> { match value { Some(Json::Arr(items)) => Ok(items), _ => refuse(&format!("{name} must be an array")) } }

fn string(value: Option<&Json>, name: &str) -> Result<String, String> { match value { Some(Json::Str(text)) => Ok(text.clone()), _ => refuse(&format!("{name} must be a string")) } }

fn finite(value: Option<&Json>, name: &str) -> Result<f64, String> { match value.and_then(Json::as_f64) { Some(number) if number.is_finite() => Ok(number), _ => refuse(&format!("{name} must be a finite number")) } }

fn digest(value: Option<&Json>, name: &str) -> Result<String, String> {
    match value { Some(Json::Str(text)) if text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) => Ok(text.clone()), _ => refuse(&format!("{name} must be a sha256 digest")) }
}

fn nullable_digest(value: Option<&Json>, name: &str) -> Result<Option<String>, String> { if matches!(value, Some(Json::Null)) { Ok(None) } else { digest(value, name).map(Some) } }

fn count(value: Option<&Json>, limit: usize, message: &str) -> Result<usize, String> {
    match value.and_then(Json::as_f64) { Some(at) if at >= 0.0 && at.fract() == 0.0 && (at as usize) < limit => Ok(at as usize), _ => refuse(message) }
}

fn expand(strings: &[String], value: &Json, key: Option<&str>) -> Result<Json, String> {
    if key.is_some_and(|key| PATH_KEYS.contains(&key)) {
        return if value.is_null() { Ok(Json::Null) } else { Ok(Json::from(strings[count(Some(value), strings.len(), &format!("witness {} names no interned string", key.unwrap_or("")))?].as_str())) };
    }
    Ok(match value {
        Json::Arr(items) => Json::Arr(items.iter().map(|item| expand(strings, item, None)).collect::<Result<_, _>>()?),
        Json::Obj(rows) => Json::Obj(rows.iter().map(|(name, item)| Ok((name.clone(), expand(strings, item, Some(name))?))).collect::<Result<_, String>>()?),
        other => other.clone(),
    })
}

/// 📖 Expands a receipt document into the invocation record readers verify, as `decodeCargoProvenanceV1` does.
pub fn decode(source: &str) -> Result<Provenance, String> {
    let Some(document) = Json::parse(source) else { return refuse("is not valid JSON") };
    let document = closed(&document, "document", &["schema", "manifest", "cwd", "command", "args", "buildDirectory", "builtAtMs", "status", "cancelled", "units", "buildScripts", "buildResources", "compilerResourceRoot", "compilerResources", "invocationInputs", "observedAtMs", "strings", "inputs", "witnesses"])?;
    if document.get("schema").and_then(Json::as_str) != Some("semio.cargo.provenance-receipt/v1") { return refuse("has an unknown schema"); }
    let strings: Vec<String> = list(document.get("strings"), "strings")?.iter().map(|item| string(Some(item), "string")).collect::<Result<_, _>>()?;
    let at = |value: Option<&Json>, name: &str| -> Result<String, String> { Ok(strings[count(value, strings.len(), &format!("{name} names no interned string"))?].clone()) };
    let nullable_at = |value: Option<&Json>, name: &str| -> Result<Option<String>, String> { if matches!(value, Some(Json::Null)) { Ok(None) } else { at(value, name).map(Some) } };
    let mut inputs: Vec<Input> = Vec::new();
    for row in list(document.get("inputs"), "inputs")? {
        let row = list(Some(row), "input")?;
        let kind = match row.get(1) { Some(Json::Null) => None, Some(Json::Str(kind)) if kind == "file" || kind == "directory" => Some(kind.clone()), _ => return refuse("input row lost its path, kind or digest") };
        if row.len() != 3 { return refuse("input row lost its path, kind or digest"); }
        inputs.push(Input { path: at(row.first(), "input path")?, kind, sha256: nullable_digest(row.get(2), "input digest")? });
    }
    let witness_rows = list(document.get("witnesses"), "witnesses")?;
    let witness = |value: Option<&Json>| -> Result<Json, String> {
        let row = &witness_rows[count(value, witness_rows.len(), "resource names no interned witness")?];
        let row = expand(&strings, row, None)?;
        if !matches!(row.get("input"), Some(Json::Obj(_))) { return refuse("witness input must be an object"); }
        Ok(row)
    };
    let mut units = Vec::new();
    for value in list(document.get("units"), "units")? {
        let unit = closed(value, "unit", &["message", "observedAtMs", "depInfo", "inputs", "artifacts"])?;
        let mut dep_info = Vec::new();
        for entry in list(unit.get("depInfo"), "dep-info")? {
            let dep = closed(entry, "dep-info", &["path", "sha256", "baseDirectory", "sources", "checksums"])?;
            let mut checksums = Vec::new();
            for row in list(dep.get("checksums"), "dep-info checksums")? {
                let row = list(Some(row), "dep-info checksum")?;
                let length = row.get(2).and_then(Json::as_f64).filter(|length| *length >= 0.0 && length.fract() == 0.0);
                let (true, Some(length)) = (row.len() == 3, length) else { return refuse("dep-info checksum lost its path, digest or length") };
                checksums.push(Checksum { path: at(row.first(), "dep-info checksum path")?, blake3: digest(row.get(1), "dep-info checksum digest")?, length: length as u64 });
            }
            dep_info.push(DepInfo { path: at(dep.get("path"), "dep-info path")?, sha256: digest(dep.get("sha256"), "dep-info digest")?, base_directory: nullable_at(dep.get("baseDirectory"), "dep-info base directory")?, sources: list(dep.get("sources"), "dep-info sources")?.iter().map(|source| at(Some(source), "dep-info source")).collect::<Result<_, _>>()?, checksums });
        }
        let used: Vec<Input> = list(unit.get("inputs"), "unit inputs")?.iter().map(|value| count(Some(value), inputs.len(), "unit names no interned input").map(|at| inputs[at].clone())).collect::<Result<_, _>>()?;
        let mut artifacts = Vec::new();
        for entry in list(unit.get("artifacts"), "unit artifacts")? {
            let artifact = closed(entry, "artifact", &["path", "sha256", "stagedPath", "stagedSha256"])?;
            artifacts.push(Artifact { path: at(artifact.get("path"), "artifact path")?, sha256: nullable_digest(artifact.get("sha256"), "artifact digest")?, staged_path: artifact.get("stagedPath").map(|value| at(Some(value), "staged artifact path")).transpose()?, staged_sha256: artifact.get("stagedSha256").map(|value| nullable_digest(Some(value), "staged artifact digest")).transpose()? });
        }
        let message = unit.get("message").filter(|message| matches!(message, Json::Obj(_))).ok_or("Cargo provenance receipt unit message must be an object")?.clone();
        units.push(UnitRow { message, observed_at_ms: finite(unit.get("observedAtMs"), "unit observation time")?, dep_info, inputs: used, artifacts });
    }
    let unit_message = |value: Option<&Json>| -> Result<Option<Json>, String> { if matches!(value, Some(Json::Null)) { Ok(None) } else { Ok(Some(units[count(value, units.len(), "compiler resource names no recorded unit")?].message.clone())) } };
    let mut build_resources = Vec::new();
    for value in list(document.get("buildResources"), "build resources")? {
        let row = closed(value, "build resource", &["package_id", "out_dir", "path", "sha256", "observedAtMs", "resources"])?;
        build_resources.push(BuildResources { package_id: string(row.get("package_id"), "build resource package")?, out_dir: string(row.get("out_dir"), "build resource directory")?, path: string(row.get("path"), "build resource path")?, sha256: digest(row.get("sha256"), "build resource digest")?, observed_at_ms: finite(row.get("observedAtMs"), "build resource observation time")?, resources: list(row.get("resources"), "build resource witnesses")?.iter().map(|value| witness(Some(value))).collect::<Result<_, _>>()? });
    }
    let mut compiler_resources = Vec::new();
    for value in list(document.get("compilerResources"), "compiler resources")? {
        let row = closed(value, "compiler resource", &["path", "sha256", "observedAtMs", "producer", "caller", "producerUnit", "callerUnit", "resources"])?;
        let producer = match row.get("producer") { Some(Json::Null) | None => None, Some(found) => { let found = closed(found, "compiler resource producer", &["manifest", "source"])?; Some((at(found.get("manifest"), "producer manifest")?, at(found.get("source"), "producer source")?)) } };
        let caller = match row.get("caller") { Some(Json::Null) | None => None, Some(found) => { let found = closed(found, "compiler resource caller", &["manifest", "crate", "source"])?; Some((at(found.get("manifest"), "caller manifest")?, string(found.get("crate"), "caller crate")?, at(found.get("source"), "caller source")?)) } };
        compiler_resources.push(CompilerResources { path: at(row.get("path"), "compiler resource path")?, sha256: nullable_digest(row.get("sha256"), "compiler resource digest")?, observed_at_ms: finite(row.get("observedAtMs"), "compiler resource observation time")?, producer, caller, producer_unit: unit_message(row.get("producerUnit"))?, caller_unit: unit_message(row.get("callerUnit"))?, resources: list(row.get("resources"), "compiler resource witnesses")?.iter().map(|value| witness(Some(value))).collect::<Result<_, _>>()? });
    }
    let nullable_text = |key: &str, name: &str| -> Result<Option<String>, String> { if matches!(document.get(key), Some(Json::Null)) { Ok(None) } else { string(document.get(key), name).map(Some) } };
    let invocation_inputs = list(document.get("invocationInputs"), "invocation inputs")?.iter().map(|row| { let row = list(Some(row), "invocation input")?; Ok((at(row.first(), "invocation input path")?, nullable_digest(row.get(1), "invocation input digest")?)) }).collect::<Result<_, String>>()?;
    let cancelled = match document.get("cancelled") { Some(Json::Bool(flag)) => *flag, _ => return refuse("cancelled must be a boolean") };
    Ok(Provenance {
        manifest: string(document.get("manifest"), "manifest")?, cwd: string(document.get("cwd"), "cwd")?, command: string(document.get("command"), "command")?,
        args: list(document.get("args"), "args")?.iter().map(|value| string(Some(value), "argument")).collect::<Result<_, _>>()?, build_directory: nullable_text("buildDirectory", "build directory")?,
        built_at_ms: finite(document.get("builtAtMs"), "build time")?, status: finite(document.get("status"), "status")?, cancelled, units, build_scripts: list(document.get("buildScripts"), "build scripts")?.to_vec(),
        observed_at_ms: finite(document.get("observedAtMs"), "observation time")?, invocation_inputs, build_resources, compiler_resource_root: nullable_text("compilerResourceRoot", "compiler resource root")?, compiler_resources,
    })
}

/// 🌳 The RFC 6962 Merkle tree hash over leaf digests ordered by their bytes.
/// @see https://www.rfc-editor.org/rfc/rfc6962#section-2.1
pub fn merkle_root(leaves: &[String]) -> Result<String, String> {
    if leaves.iter().any(|leaf| leaf.len() != 64 || !leaf.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))) { return Err("Provenance leaves must be SHA-256 hex digests".into()); }
    let mut sorted = leaves.to_vec();
    sorted.sort();
    let bytes = |leaf: &str| -> Vec<u8> { (0..32).map(|at| u8::from_str_radix(&leaf[at * 2..at * 2 + 2], 16).unwrap_or(0)).collect() };
    fn tree(nodes: &[Vec<u8>]) -> Vec<u8> {
        let hash = |parts: &[&[u8]]| -> Vec<u8> { let joined: Vec<u8> = parts.concat(); (0..32).map(|at| u8::from_str_radix(&sha256_hex(&joined)[at * 2..at * 2 + 2], 16).unwrap_or(0)).collect() };
        if nodes.len() == 1 { return hash(&[&[0], &nodes[0]]); }
        let mut split = 1;
        while split * 2 < nodes.len() { split *= 2; }
        hash(&[&[1], &tree(&nodes[..split]), &tree(&nodes[split..])])
    }
    if sorted.is_empty() { return Ok(sha256_hex(b"")); }
    Ok(tree(&sorted.iter().map(|leaf| bytes(leaf)).collect::<Vec<_>>()).iter().map(|byte| format!("{byte:02x}")).collect())
}

/// 🗂 SHA-256 of rows ordered by their UTF-8 bytes (fields joined by NUL) and serialized as one JSON array.
pub fn rows_digest(rows: &[Vec<Option<String>>]) -> String {
    let mut keyed: Vec<(Vec<u8>, &Vec<Option<String>>)> = rows.iter().map(|row| (row.iter().map(|cell| cell.as_deref().unwrap_or("")).collect::<Vec<_>>().join("\0").into_bytes(), row)).collect();
    keyed.sort_by(|left, right| left.0.cmp(&right.0));
    sha256_hex(Json::Arr(keyed.iter().map(|(_, row)| Json::Arr(row.iter().map(|cell| cell.as_deref().into()).collect())).collect()).compact().as_bytes())
}

/// 🦀 A path as `$BUILD/…`, `$CARGO_HOME/…`, `$REPO/…` or `$HOME/…`, with `/` separators.
pub fn provenance_path(path: &str, roots: &[(&str, &str); 4]) -> String {
    let inside = |root: &str, path: &str| -> Option<String> {
        let (root, path) = (resolve(root), resolve(path));
        let tail = path.strip_prefix(&root).ok()?;
        (!tail.as_os_str().is_empty()).then(|| tail.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
    };
    roots.iter().find_map(|(name, root)| inside(root, path).map(|tail| format!("{name}/{tail}"))).unwrap_or_else(|| path.replace('\\', "/"))
}

/// 🍃 The provenance leaf of one compiled unit: every input read and every artifact written, path-normalized, as one rows digest.
pub fn unit_leaf(unit: &UnitRow, roots: &[(&str, &str); 4]) -> String {
    let mut rows: Vec<Vec<Option<String>>> = unit.inputs.iter().map(|row| vec![Some("input".into()), Some(provenance_path(&row.path, roots)), Some(row.kind.clone().unwrap_or_default()), Some(row.sha256.clone().unwrap_or_default())]).collect();
    rows.extend(unit.artifacts.iter().map(|row| vec![Some("artifact".into()), Some(provenance_path(&row.path, roots)), Some(row.sha256.clone().unwrap_or_default())]));
    rows_digest(&rows)
}

/// 🍃 Binds present and absent Cargo invocation probes into one path-normalized leaf.
pub fn invocation_leaf(rows: &[(String, Option<String>)], roots: &[(&str, &str); 4]) -> String {
    rows_digest(&rows.iter().map(|(path, digest)| vec![Some("invocation".into()), Some(provenance_path(path, roots)), Some(digest.clone().unwrap_or_default())]).collect::<Vec<_>>())
}

fn file_digest(path: &Path) -> Option<String> { std::fs::read(path).ok().map(|bytes| sha256_hex(&bytes)) }

fn input_of(path: &Path) -> Input {
    let text = path.to_string_lossy().into_owned();
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Input { path: text, kind: Some("file".into()), sha256: file_digest(path) },
        Ok(meta) if meta.is_dir() => {
            let mut names: Vec<(Vec<u8>, String, &str, Option<String>)> = std::fs::read_dir(path).map(|rows| rows.filter_map(Result::ok).map(|row| {
                let (name, kind) = (row.file_name().to_string_lossy().into_owned(), row.file_type().ok());
                let (kind, target) = match kind { Some(kind) if kind.is_symlink() => ("symlink", std::fs::read_link(row.path()).ok().map(|link| link.to_string_lossy().into_owned())), Some(kind) if kind.is_dir() => ("directory", None), Some(kind) if kind.is_file() => ("file", None), _ => ("other", None) };
                (name.clone().into_bytes(), name, kind, target)
            }).collect()).unwrap_or_default();
            names.sort_by(|left, right| left.0.cmp(&right.0));
            let roster = Json::Arr(names.into_iter().map(|(_, name, kind, target)| Json::arr([name.as_str().into(), kind.into(), target.as_deref().into()])).collect()).compact();
            Input { path: text, kind: Some("directory".into()), sha256: Some(sha256_hex(roster.as_bytes())) }
        }
        _ => Input { path: text, kind: None, sha256: None },
    }
}

fn strip_artifact_extension(file: &str) -> String {
    let at = file.rfind('.').filter(|at| ["rlib", "rmeta", "so", "dylib", "dll", "lib", "wasm", "exe"].contains(&&file[at + 1..])).unwrap_or(file.len());
    file[..at].to_owned()
}

/// 🧱 Observes the units of one successful invocation on disk: artifact digests, dep-info of the announced artifacts, and the source inputs they name.
pub fn observe(header: Provenance, observed: &Observed, now_ms: f64) -> Provenance {
    let mut units = Vec::new();
    for unit in &observed.units {
        let message = &unit.message;
        let files: Vec<String> = message.get("filenames").map_or(Vec::new(), |names| names.as_array().iter().filter_map(|name| name.as_str().map(str::to_owned)).collect());
        let mut candidates: Vec<String> = Vec::new();
        for file in &files {
            let path = Path::new(file);
            let base = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            let bare = strip_artifact_extension(&base);
            for candidate in [format!("{}.d", strip_artifact_extension(file)), path.with_file_name(format!("{}.d", bare.strip_prefix("lib").unwrap_or(&bare))).to_string_lossy().into_owned()] { if !candidates.contains(&candidate) { candidates.push(candidate); } }
        }
        let target_source = message.get("target").and_then(|target| target.get("src_path")).and_then(Json::as_str).map(|path| resolve(path)).unwrap_or_default();
        let mut owners: BTreeSet<PathBuf> = BTreeSet::new();
        for manifest in [Some(header.manifest.as_str()), message.get("manifest_path").and_then(Json::as_str)].into_iter().flatten() {
            for owner in resolve(manifest).parent().into_iter().flat_map(Path::ancestors) { if owner.join("Cargo.toml").is_file() { owners.insert(owner.to_path_buf()); } }
        }
        let mut dep_info: Vec<DepInfo> = Vec::new();
        for file in candidates {
            let Ok(bytes) = std::fs::read(&file) else { continue };
            let body = String::from_utf8_lossy(&bytes).into_owned();
            let (sources, checksums) = (dep_info_sources(&body), dep_info_checksums(&body));
            let relative: Vec<&String> = sources.iter().filter(|source| !Path::new(source).is_absolute()).collect();
            let bases: Vec<&PathBuf> = owners.iter().filter(|base| relative.iter().any(|source| resolve(&base.join(source).to_string_lossy()) == target_source) && relative.iter().all(|source| base.join(source).symlink_metadata().is_ok())).collect();
            let base_directory = if relative.is_empty() { Some(header.cwd.clone()) } else if bases.len() == 1 { Some(bases[0].to_string_lossy().into_owned()) } else { None };
            dep_info.push(DepInfo { path: file, sha256: sha256_hex(&bytes), base_directory, sources, checksums });
        }
        let checked: Vec<DepInfo> = dep_info.iter().filter(|row| !row.checksums.is_empty()).cloned().collect();
        let owns = checked.iter().any(|row| row.base_directory.as_ref().is_some_and(|base| row.checksums.iter().any(|checksum| resolve(&Path::new(base).join(&checksum.path).to_string_lossy()) == target_source)));
        let dep_info = if owns { checked } else { dep_info };
        let mut sources: Vec<String> = Vec::new();
        for row in &dep_info {
            for source in row.sources.iter().filter(|source| Path::new(source).is_absolute() || row.base_directory.is_some()) {
                let joined = resolve(&Path::new(row.base_directory.as_deref().unwrap_or(&header.cwd)).join(source).to_string_lossy()).to_string_lossy().into_owned();
                if !sources.contains(&joined) { sources.push(joined); }
            }
        }
        let inputs = sources.iter().map(|source| input_of(Path::new(source))).collect();
        let artifacts = files.iter().map(|file| Artifact { path: file.clone(), sha256: file_digest(Path::new(file)), staged_path: None, staged_sha256: None }).collect();
        units.push(UnitRow { message: message.clone(), observed_at_ms: now_ms, dep_info, inputs, artifacts });
    }
    let mut paths: BTreeMap<Vec<u16>, String> = BTreeMap::new();
    let manifests: Vec<String> = std::iter::once(header.manifest.clone()).chain(units.iter().filter_map(|unit| unit.message.get("manifest_path").and_then(Json::as_str).map(str::to_owned))).collect();
    let mut add = |path: PathBuf| { let text = path.to_string_lossy().into_owned(); paths.insert(text.encode_utf16().collect(), text); };
    for manifest in &manifests { add(PathBuf::from(manifest)); }
    for start in std::iter::once(PathBuf::from(&header.cwd)).chain(manifests.iter().filter_map(|manifest| Path::new(manifest).parent().map(Path::to_path_buf))) {
        for directory in start.ancestors() { for name in ["Cargo.toml", ".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain", "Cargo.lock"] { add(directory.join(name)); } }
    }
    let invocation_inputs = paths.into_values().map(|path| { let digest = file_digest(Path::new(&path)); (path, digest) }).collect();
    Provenance { units, build_scripts: observed.build_scripts.clone(), observed_at_ms: now_ms, invocation_inputs, ..header }
}

/// ⏱ Milliseconds since the Unix epoch.
pub fn now_ms() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |elapsed| elapsed.as_millis() as f64) }

/// #️⃣ SHA-256 of a text as lowercase hex.
pub fn sha256(text: &str) -> String { sha256_hex(text.as_bytes()) }

/// 🚩 The invocation identity a receipt opens with; units, scripts and inputs follow from `observe`.
pub fn header(manifest: &str, cwd: &str, command: &[String], build_directory: Option<String>, status: i32, now_ms: f64) -> Provenance {
    Provenance { manifest: manifest.to_owned(), cwd: cwd.to_owned(), command: command.first().cloned().unwrap_or_default(), args: command.to_vec(), build_directory, built_at_ms: now_ms, status: f64::from(status), cancelled: false, units: Vec::new(), build_scripts: Vec::new(), observed_at_ms: now_ms, invocation_inputs: Vec::new(), build_resources: Vec::new(), compiler_resource_root: None, compiler_resources: Vec::new() }
}

/// 💾 Writes the receipt document atomically and returns its SHA-256.
pub fn write(path: &Path, observation: &Provenance) -> Result<String, String> {
    let text = encode(observation)?;
    if text.len() as u64 > limit() { return Err("Cargo provenance receipt exceeds its byte limit".into()); }
    semio_framework_repo_cargo_capture::publish(path, text.as_bytes())?;
    Ok(sha256(&text))
}

/// 📮 The private per-child receipt request carried in the issued process environment.
#[derive(Clone, Debug, PartialEq)]
pub struct Request { pub token: String }

/// 🧾 A correlated completed receipt, provisional until the outer snapshot verdict succeeds.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply { pub token: String, pub sha256: String, pub receipt: Json }

fn hex(text: &str, length: usize) -> bool { text.len() == length && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn keys(value: &Json, expected: &[&str]) -> bool { let mut found: Vec<&str> = value.entries().iter().map(|(key, _)| key.as_str()).collect(); found.sort_unstable(); found == expected }

/// 🔐 Admits only the closed per-child nonce request.
pub fn request(text: &str) -> Result<Request, String> {
    let value = Json::parse(text).filter(|value| matches!(value, Json::Obj(_)) && keys(value, &["token", "version"])).ok_or("Closed Cargo receipt request required")?;
    match (value.get("version").and_then(Json::as_f64), value.get("token").and_then(Json::as_str)) { (Some(1.0), Some(token)) if hex(token, 32) => Ok(Request { token: token.to_owned() }), _ => Err("Closed Cargo receipt request required".into()) }
}

/// 🔗 Accepts only the matching child receipt after its successful terminal exit.
pub fn reply(request: &Request, text: &str, status: i32) -> Result<Reply, String> {
    let refused = || "Matching successful Cargo receipt required".to_owned();
    let value = Json::parse(text).filter(|value| status == 0 && keys(value, &["receipt", "sha256", "token", "version"])).ok_or_else(refused)?;
    match (value.get("version").and_then(Json::as_f64), value.get("token").and_then(Json::as_str), value.get("sha256").and_then(Json::as_str), value.get("receipt")) {
        (Some(1.0), Some(token), Some(sha256), Some(receipt @ Json::Obj(_))) if token == request.token && hex(sha256, 64) => Ok(Reply { token: token.to_owned(), sha256: sha256.to_owned(), receipt: receipt.clone() }),
        _ => Err(refused()),
    }
}

fn output(directory: &str, request: &Request) -> Result<PathBuf, String> {
    if !Path::new(directory).is_absolute() { return Err("Absolute Cargo receipt directory required".into()); }
    let root = resolve(directory);
    let meta = std::fs::symlink_metadata(&root).map_err(|error| error.to_string())?;
    if meta.file_type().is_symlink() || !meta.is_dir() { return Err("Physical Cargo receipt directory required".into()); }
    Ok(root.join(format!("{}{}.json", environment("prefix"), request.token)))
}

fn limit() -> u64 { constant("Limits")["maximumBytes"].as_u64().expect("receipt limit") }

/// 📤 Copies the exact completed writer receipt into the requesting child channel under its nonce.
pub fn write_reply(request: &Request, directory: &str, receipt_path: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(receipt_path).map_err(|error| error.to_string())?;
    if !meta.is_file() || meta.len() > limit() { return Err("Bounded physical Cargo receipt required".into()); }
    let receipt = Json::parse(&std::fs::read_to_string(receipt_path).map_err(|error| error.to_string())?).filter(|value| matches!(value, Json::Obj(_))).ok_or("Cargo receipt object required")?;
    let body = receipt.compact();
    let reply = Json::obj().with("version", Json::from(1)).with("token", request.token.as_str().into()).with("sha256", sha256_hex(body.as_bytes()).into()).with("receipt", receipt);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(output(directory, request)?).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut file.metadata().map_err(|error| error.to_string())?.permissions(), 0o600);
    std::io::Write::write_all(&mut file, reply.compact().as_bytes()).map_err(|error| error.to_string())
}

/// 📥 Reads and retires only the matching successful child reply.
pub fn read_reply(request: &Request, directory: &str, status: i32) -> Result<Reply, String> {
    let path = output(directory, request)?;
    let read = || -> Result<Reply, String> {
        if status != 0 { return Err("Successful Cargo child required".into()); }
        let meta = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
        if !meta.is_file() || meta.len() > limit() + 4096 { return Err("Bounded private Cargo reply required".into()); }
        let value = reply(request, &std::fs::read_to_string(&path).map_err(|error| error.to_string())?, status)?;
        if sha256_hex(value.receipt.compact().as_bytes()) != value.sha256 { return Err("Cargo receipt transport digest differs".into()); }
        Ok(value)
    };
    let value = read();
    let _ = std::fs::remove_file(&path);
    value
}

/// 🗑 Retires an unconsumed reply after a failed or cancelled child.
pub fn discard_reply(request: &Request, directory: &str) -> Result<(), String> { let _ = std::fs::remove_file(output(directory, request)?); Ok(()) }

/// 🧰 Restores a child request from its environment without forwarding the nonce to Cargo: the request and the directory its reply goes to.
pub fn launch(variables: &BTreeMap<String, String>) -> Result<Option<(Request, String)>, String> {
    let Some(wire) = variables.get(environment("request")) else { return Ok(None) };
    let Some(directory) = variables.get(environment("artifacts")) else { return Err("Cargo receipt artifact directory required".into()) };
    let request = request(wire)?;
    output(directory, &request)?;
    Ok(Some((request, directory.clone())))
}

/// 📦 Publishes a provisional observation by the same token and its full content digest.
pub fn publish_provisional(request: &Request, directory: &str, value: &Reply) -> Result<String, String> {
    let admitted = reply(request, &Json::obj().with("version", Json::from(1)).with("token", value.token.as_str().into()).with("sha256", value.sha256.as_str().into()).with("receipt", value.receipt.clone()).compact(), 0)?;
    let body = admitted.receipt.compact();
    if body.len() as u64 > limit() || sha256_hex(body.as_bytes()) != admitted.sha256 { return Err("Provisional Cargo receipt digest differs".into()); }
    let name = format!("{}{}-{}.json", environment("provisional"), request.token, &admitted.sha256[..12]);
    output(directory, request)?;
    let path = resolve(directory).join(&name);
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|error| error.to_string())?;
    if let Err(error) = std::io::Write::write_all(&mut file, body.as_bytes()) { let _ = std::fs::remove_file(&path); return Err(error.to_string()); }
    Ok(name)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

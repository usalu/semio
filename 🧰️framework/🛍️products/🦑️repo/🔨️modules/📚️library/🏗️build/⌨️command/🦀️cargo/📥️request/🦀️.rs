//! 🧾 Parses the repository Cargo ingress using its request schema: the shared options, the capture, hold and offload options and the literal Cargo tail.
//! @see 🧬️schema/🔣️.json

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::sync::LazyLock;

#[path = "../🎯️package-manifest/🦀️.rs"]
pub mod package_manifest;

#[path = "🧭️check-route/🦀️.rs"]
pub mod check_route;

#[path = "🧭️build-route/🦀️.rs"]
pub mod build_route;

pub mod retained_test;

#[path = "../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🦀️.rs"]
pub mod locked_arguments;

pub const CONTRACT: &str = include_str!("🧬️schema/🔣️.json");
static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(CONTRACT).unwrap());
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(&SCHEMA["definitions"]["Request"].to_string()).unwrap()
});

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal<'a> {
    MissingDelimiter,
    RepeatedFreshLane,
    RepeatedHold,
    UnknownOption(&'a str),
    MissingValue(&'static str),
    MissingOptions,
    ConflictingConfiguration,
    IsolatedFreshLane,
    InvalidParallelism,
    UnknownSubcommand,
    ArgumentBounds,
    InvalidOffload,
    InvalidRequest,
}

fn policy() -> &'static Value {
    &SCHEMA["definitions"]["Configuration"]["const"]
}

fn option(name: &str) -> &'static str {
    policy()["options"][name].as_str().unwrap()
}

fn words(array: &Value) -> impl Iterator<Item = &str> {
    array.as_array().unwrap().iter().map(|value| value.as_str().unwrap())
}

fn kinds() -> impl Iterator<Item = &'static str> {
    words(&SCHEMA["definitions"]["Request"]["properties"]["kind"]["enum"])
}

/// 📜 The admitted Cargo ingress arguments and their unchanged literal tail.
#[derive(Debug, PartialEq, Eq)]
pub struct Request<'a> {
    pub store: &'a str,
    pub configuration: &'a str,
    pub parallelism: Option<u16>,
    pub kind: &'static str,
    pub fresh_lane: bool,
    pub capture: Option<&'a str>,
    pub source_root: Option<&'a str>,
    pub source_digest: Option<&'a str>,
    pub release_transaction: bool,
    pub hold: bool,
    pub offload: Option<&'a str>,
    pub cargo: &'a [&'a str],
}

impl Request<'_> {
    fn json(&self) -> Value {
        let parallelism = self.parallelism.map_or_else(|| policy()["parallelism"].clone(), |cores| json!(cores));
        let mut request = json!({"version":1,"store":self.store,"configuration":self.configuration,
            "parallelism":parallelism,"kind":self.kind,"cargo":self.cargo});
        if self.fresh_lane { request["freshLane"] = json!(true); }
        if let Some(path) = self.capture { request["capture"] = json!(path); }
        if let Some(path) = self.source_root { request["sourceRoot"] = json!(path); }
        if let Some(digest) = self.source_digest { request["sourceDigest"] = json!(digest); }
        if self.release_transaction { request["releaseTransaction"] = json!(true); }
        if self.hold { request["hold"] = json!(true); }
        if let Some(setting) = self.offload { request["offload"] = json!(setting); }
        request
    }
}

/// 🚦 Whether `setting` is an offload setting of the policy: `never`, `distribute`, `finals` or `pin:<origin>`.
fn offload_setting(setting: &str) -> bool {
    let policy = &SCHEMA["definitions"]["Configuration"]["const"]["offload"];
    words(&policy["modes"]).any(|mode| mode == setting)
        || setting.strip_prefix(policy["pinPrefix"].as_str().unwrap()).is_some_and(|origin| {
            let limit = policy["maximumOriginLength"].as_u64().unwrap() as usize;
            let mut bytes = origin.bytes();
            (1..=limit).contains(&origin.len()) && bytes.next().is_some_and(|byte| byte.is_ascii_alphanumeric()) && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        })
}

/// 🛂 Validates the request without altering bytes after the first delimiter.
pub fn read_request<'a>(args: &'a [&'a str], mode: Option<&str>) -> Result<Request<'a>, Refusal<'a>> {
    use Refusal::*;
    let delimiter = policy()["delimiter"].as_str().unwrap();
    let boundary = args.iter().position(|word| *word == delimiter).ok_or(MissingDelimiter)?;
    let (head, cargo) = (&args[..boundary], &args[boundary+1..]);
    let (fresh_flag, hold_flag) = (option("freshLane"), option("hold"));
    let count = head.iter().filter(|word| **word == fresh_flag).count();
    if count > 1 { return Err(RepeatedFreshLane); }
    if head.iter().filter(|word| **word == hold_flag).count() > 1 { return Err(RepeatedHold); }
    let hold = head.contains(&hold_flag);
    let transaction_flag = option("releaseTransaction");
    let transactions = head.iter().filter(|word| **word == transaction_flag).count();
    if transactions > 1 { return Err(InvalidRequest); }
    let mut args = head.iter().copied().filter(|word| *word != fresh_flag && *word != hold_flag && *word != transaction_flag);
    let [mut store, mut configuration, mut parallelism, mut capture, mut source_root, mut source_digest, mut offload] = [None; 7];
    while let Some(word) = args.next() {
        let (name, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        let Some((declared, field)) = [
            (option("store"), &mut store),
            (option("configuration"), &mut configuration),
            (option("parallelism"), &mut parallelism),
            (option("capture"), &mut capture),
            (option("sourceRoot"), &mut source_root),
            (option("sourceDigest"), &mut source_digest),
            (option("offload"), &mut offload),
        ].into_iter().find(|(flag, field)| name == *flag && field.is_none()) else { return Err(UnknownOption(word)); };
        let path = declared == option("capture") || declared == option("sourceRoot");
        *field = Some(value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with(if path { "--" } else { "-" })).ok_or(MissingValue(declared))?);
    }
    if offload.is_some_and(|setting| !offload_setting(setting)) { return Err(InvalidOffload); }
    let (store, configuration) = store.zip(configuration).ok_or(MissingOptions)?;
    if mode.is_some_and(|mode| mode != configuration) { return Err(ConflictingConfiguration); }
    if count == 1 && store != "shared" { return Err(IsolatedFreshLane); }
    let parallelism = match parallelism {
        None => None,
        Some(text) if text.len() <= 4 && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit()) => {
            Some(text.parse::<u16>().map_err(|_| InvalidParallelism)?)
        }
        Some(_) => return Err(InvalidParallelism),
    };
    let command = cargo.first().ok_or(UnknownSubcommand)?;
    let kind = kinds().find(|kind| words(&policy()["subcommands"][kind]).any(|name| name == *command)).ok_or(UnknownSubcommand)?;
    let limit = |name: &str| policy()[name].as_u64().unwrap() as usize;
    if cargo.len() > limit("maximumArguments") || cargo.iter().any(|word| word.contains('\0') || word.encode_utf16().count() > limit("maximumArgumentLength")) {
        return Err(ArgumentBounds);
    }
    let request = Request { store, configuration, parallelism, kind, fresh_lane: count == 1, capture, source_root, source_digest, release_transaction: transactions == 1, hold, offload, cargo };
    if source_root.is_some() != source_digest.is_some() || source_root.is_some() && retained_release_manifest(&request).is_none() && retained_test::read(&request).is_none() { return Err(InvalidRequest); }
    if request.release_transaction && (source_root.is_none() || !hold || capture.is_some() || transaction_check(&cargo.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>()).is_none()) { return Err(InvalidRequest); }
    REQUEST.is_valid_json(&request.json().to_string()).then_some(request).ok_or(InvalidRequest)
}

/// 📜 Selects the explicit manifest of the bounded retained release command.
pub fn retained_release_manifest<'a>(request: &Request<'a>) -> Option<&'a str> {
    let contract = &SCHEMA["definitions"]["RetainedRelease"]["const"];
    let mut cargo = request.cargo.iter().copied();
    let command = cargo.next()?;
    if request.store != "isolated" || request.configuration != "release" || request.offload.is_some_and(|mode| mode != "never")
        || !words(&contract["commands"]).any(|allowed| allowed == command) {
        return None;
    }
    let option = contract["manifest"].as_str()?;
    let mut manifest = None;
    let mut locked = false;
    while let Some(word) = cargo.next() {
        let path = if word == option { Some(cargo.next()?) } else { word.strip_prefix(option).and_then(|tail| tail.strip_prefix('=')) };
        if let Some(path) = path {
            if path.is_empty() || path.starts_with('-') || manifest.replace(path).is_some() { return None; }
        } else {
            if !words(&contract["flags"]).any(|allowed| allowed == word) { return None; }
            locked |= matches!(word, "--locked" | "--frozen");
        }
    }
    locked.then_some(manifest).flatten()
}

fn transaction_policy() -> &'static Value { &SCHEMA["definitions"]["RetainedRelease"]["const"]["transaction"] }

/// 🔀 Derives the exact preflight from the admitted release build words.
pub fn transaction_check(build: &[String]) -> Option<Vec<String>> {
    let policy = transaction_policy();
    let build_targets = policy["buildTargets"].as_str()?;
    let check_targets = policy["checkTargets"].as_str()?;
    let manifest = SCHEMA["definitions"]["RetainedRelease"]["const"]["manifest"].as_str()?;
    let head: Vec<_> = build.iter().enumerate().filter(|(index, _)| *index == 0 || build[*index - 1] != manifest).map(|(_, arg)| arg.as_str()).collect();
    if head.first().copied()? != policy["build"].as_str()? || head.iter().filter(|arg| **arg == build_targets).count() != 1
        || head.contains(&check_targets) {
        return None;
    }
    let mut check = build.to_vec();
    check[0] = policy["check"].as_str()?.to_owned();
    check.push(check_targets.to_owned());
    Some(check)
}

/// 📍️ Selects the canonical manifest of the release transaction.
pub fn transaction_manifest() -> &'static str { transaction_policy()["manifest"].as_str().unwrap() }

/// 📦 Targets the retained release capture must have observed.
pub fn transaction_deliverables() -> impl Iterator<Item = &'static str> { words(&transaction_policy()["deliverables"]) }

/// 📏 Bounds the streaming physical observation of each release executable.
pub fn transaction_maximum_artifact_bytes() -> u64 { transaction_policy()["maximumArtifactBytes"].as_u64().unwrap() }

/// 🧾 Verifies the complete standalone release capture document before publication.
pub fn transaction_capture_valid(value: &Value) -> bool {
    static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        OwnedJsonSchemaValidator::compile(&SCHEMA["definitions"]["ReleaseTransactionCapture"].to_string()).unwrap()
    });
    VALIDATOR.is_valid_json(&value.to_string())
}

/// 🧾 Returns the mandatory physical inputs and their observation byte limit.
pub fn retained_release_inputs() -> (impl Iterator<Item = &'static str>, u64) {
    let contract = &SCHEMA["definitions"]["RetainedRelease"]["const"];
    (words(&contract["requiredFiles"]), contract["maximumInputBytes"].as_u64().unwrap())
}

/// 🎚️ The Cargo words of a compiling request with the profile its configuration builds: `prototype` the implicit dev profile and `release` the optimized `--profile release`; a conflicting `--release` or `--profile` is refused in English and German.
/// @see 🧬️schema/🔣️.json (`Configuration.profiles`)
pub fn profiled(configuration: &str, cargo: &[String]) -> Result<Vec<String>, String> {
    let profile = policy()["profiles"][configuration].as_str().unwrap_or(configuration);
    semio_repo_build_profile::exact_profile_arguments(cargo, profile).map_err(|_| message("profileConflict", &[("configuration", configuration.to_owned()), ("profile", profile.to_owned())]))
}

/// 🧩️ The Cargo words of a compiling request with the profile selectors of the build mode when it builds components (`--target wasm32-*`) of exact `-p` packages owned by one registered workspace: the component profile the TypeScript driver selected (`--config profile.<profile>.*`), rendered by the shared profile policy; any other build keeps its words.
/// @see 🧬️schema/🔣️.json (`Configuration.profiles`)
pub fn component_profile(root: &std::path::Path, configuration: &str, cargo: &[String]) -> Result<Vec<String>, String> {
    let end = cargo.iter().position(|word| word == "--").unwrap_or(cargo.len());
    let target = cargo[..end].iter().enumerate().find_map(|(at, word)| if word == "--target" { cargo.get(at + 1).cloned() } else { word.strip_prefix("--target=").map(str::to_owned) });
    let (Some(target), Some(compositions)) = (target.filter(|target| target.starts_with("wasm32-")), semio_repo_build_profile::selected_compositions(cargo)) else { return Ok(cargo.to_vec()) };
    let Some(owner) = package_manifest::workspace_owner(root, &compositions) else { return Ok(cargo.to_vec()) };
    let refuse = |reason: String| message("profileSelectors", &[("configuration", configuration.to_owned()), ("reason", reason)]);
    let request = semio_repo_build_profile::Request::new(configuration, &target, "artifact", "build").with_compositions(compositions);
    let rendered = semio_repo_build_profile::render(&request, &owner, semio_repo_build_profile::Kind::Repository, &package_manifest::compute_packages(root, &owner)).map_err(&refuse)?;
    let profile = policy()["profiles"][configuration].as_str().unwrap_or(configuration);
    semio_repo_build_profile::append_profile_selectors(cargo, profile, &semio_repo_build_profile::session_selectors(&rendered)).map_err(refuse)
}

/// 🚦 Takes the `--offload <setting>` option out of the words before the delimiter of a command that has no other option, answering the words that remain and the setting.
pub fn take_offload<'a>(words: &[&'a str]) -> Result<(Vec<&'a str>, Option<&'a str>), Refusal<'a>> {
    let option = SCHEMA["definitions"]["Configuration"]["const"]["options"]["offload"].as_str().unwrap();
    let end = words.iter().position(|word| *word == "--").unwrap_or(words.len());
    let (mut kept, mut setting, mut index) = (Vec::new(), None, 0);
    while index < words.len() {
        let word = words[index];
        let value = if index >= end { None } else if word == option { index += 1; Some(words.get(index).copied().ok_or(Refusal::MissingValue(option))?) } else { word.strip_prefix(option).and_then(|rest| rest.strip_prefix('=')) };
        match value {
            Some(_) if setting.is_some() => return Err(Refusal::InvalidOffload),
            Some(value) if offload_setting(value) => setting = Some(value),
            Some(_) => return Err(Refusal::InvalidOffload),
            None => kept.push(word),
        }
        index += 1;
    }
    Ok((kept, setting))
}

/// 🧭 The environment variable that carries the offload setting to the compiler wrapper.
pub fn offload_variable() -> &'static str { policy()["offload"]["environment"].as_str().unwrap() }

/// 🤝 The `reason` of the line a held launch prints.
pub fn hold_reason() -> &'static str { policy()["hold"]["reason"].as_str().unwrap() }

/// 🏗️ The environment variable that names the overlay a landing gate compiles.
pub fn land_overlay_variable() -> &'static str { policy()["landOverlay"].as_str().unwrap() }

/// 🗣 A message of the contract in English and German, values filled in, joined as `English / Deutsch`.
pub fn message(name: &str, values: &[(&str, String)]) -> String {
    let say = |language: &str| values.iter().fold(SCHEMA["definitions"]["Messages"]["const"][language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}

/// 💬 Renders the localized public cargo usage refusal from the shared contract.
pub fn diagnostic(refusal: &Refusal<'_>, language: &str) -> String {
    use Refusal::*;
    let (code, option_name) = match refusal {
        MissingDelimiter => ("missingDelimiter", None),
        RepeatedFreshLane => ("repeatedFreshLane", None),
        RepeatedHold => ("repeatedHold", None),
        UnknownOption(flag) => ("unknownOption", Some(*flag)),
        MissingValue(flag) => ("missingValue", Some(*flag)),
        MissingOptions => ("missingOptions", None),
        ConflictingConfiguration => ("conflictingConfiguration", None),
        IsolatedFreshLane => ("isolatedFreshLane", None),
        InvalidParallelism => ("invalidParallelism", None),
        UnknownSubcommand => ("unknownSubcommand", None),
        ArgumentBounds => ("argumentBounds", None),
        InvalidOffload => ("invalidOffload", None),
        InvalidRequest => ("invalidRequest", None),
    };
    let message = SCHEMA["definitions"]["ArgumentDiagnostics"]["const"][code][language].as_str().unwrap();
    match refusal {
        MissingOptions => message.replace("{stores}", &words(&policy()["stores"]).collect::<Vec<_>>().join("|"))
            .replace("{configurations}", &words(&policy()["configurations"]).collect::<Vec<_>>().join("|")),
        UnknownSubcommand => message.replace("{subcommands}", &kinds().flat_map(|kind| words(&policy()["subcommands"][kind])).collect::<Vec<_>>().join(", ")),
        _ => option_name.map_or_else(|| message.to_owned(), |flag| message.replace("{option}", flag)),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

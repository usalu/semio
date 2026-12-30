//! 🔌️ The native client of the remote cache that commands share: which endpoint and credential this checkout uses, asked after a bounded refresh of the fleet facts, and the signed reads. It creates no identity.
//!
//! @see ../🛰️fleet/🟦️.ts `resolveRemoteCacheV1`, `resolveAuthorisedRemoteCacheV1`
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_repo_fleet_facts as facts;
use semio_framework_repo_fleet_http::{Failure, Response};
use semio_framework_repo_fleet_identity::signer::Signer;
use semio_framework_repo_fleet_status_reader_context::{Base, Context};
use semio_framework_repo_fleet_status_reader_fleet::cache_get;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

const SCHEMA: &str = include_str!("../../🏃️execution/🧬️schema/🌐️remote-cache.json");
const TEXTS: &str = include_str!("../📖️texts/🔣️.json");
const POLICY: &str = include_str!("../../🔣️policy.json");
/// 🗣️ The languages every message exists in.
pub const LANGUAGES: [&str; 2] = ["en", "de"];
const REFRESH_BOUND: Duration = Duration::from_millis(2000);

fn parse(bytes: &[u8]) -> Value { json::parse_bytes(bytes, JsonMemberPolicy::Reject).expect("authored remote-cache document") }

static MESSAGES: LazyLock<Value> = LazyLock::new(|| parse(TEXTS.as_bytes()));
static SETTINGS: LazyLock<Value> = LazyLock::new(|| parse(POLICY.as_bytes())["remoteCache"].clone());

/// 📖️ One message of the remote cache in one language with its variables filled in.
pub fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let template = MESSAGES["messages"][key][language].as_str().expect("remote-cache text");
    let mut result = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        result.push_str(before);
        let (name, tail) = after.split_once('}').expect("closed message variable");
        result.push_str(values.iter().find(|(field, _)| *field == name).expect("message variable").1);
        rest = tail;
    }
    result.push_str(rest);
    result
}

/// 🌍️ One message in every language, a line each.
pub fn both(key: &str, values: &[(&str, &str)]) -> String { LANGUAGES.map(|language| text(language, key, values)).join("\n") }

fn schema_references(value: &Value, found: &mut Vec<String>) {
    if let Some(fields) = value.as_object() {
        for (name, nested) in fields.iter() {
            if name == "$ref" {
                let reference = nested.as_str().and_then(|value| value.strip_prefix("#/definitions/")).expect("local schema reference");
                found.push(reference.split('/').next().unwrap_or(reference).to_owned());
            } else {
                schema_references(nested, found);
            }
        }
    } else if let Some(sequence) = value.as_array() {
        for nested in sequence { schema_references(nested, found); }
    }
}

/// 🧬️ The validator of one definition of the remote-cache schema with the definitions it refers to.
pub fn definition_validator(root: &str) -> OwnedJsonSchemaValidator {
    let schema = parse(SCHEMA.as_bytes());
    let definitions = schema["definitions"].as_object().expect("definitions");
    let mut pending = vec![root.to_owned()];
    let mut selected = json::Object::new();
    while let Some(name) = pending.pop() {
        if selected.contains_key(&name) { continue; }
        let definition = definitions.get(&name).expect("remote-cache schema reference");
        schema_references(definition, &mut pending);
        selected.insert(name, definition.clone());
    }
    let mut document = json::Object::new();
    document.insert("definitions".to_owned(), Value::Object(selected));
    document.insert("$ref".to_owned(), format!("#/definitions/{root}").into());
    OwnedJsonSchemaValidator::compile_value(&Value::Object(document)).expect("authored remote-cache schema")
}

/// ✅️ Whether a value is one definition of the remote-cache schema.
pub fn is(definition: &str, value: &Value) -> bool { definition_validator(definition).validate_value_observing(value, &ValidationControl::default(), &|| false).is_ok() }

fn filled<'a>(environment: &'a BTreeMap<String, String>, name: &str) -> Option<&'a str> { environment.get(name).map(String::as_str).filter(|value| !value.is_empty()) }

/// 🏠️ The scheme, host and port of a URL, the default port left out.
fn origin(url: &str) -> String {
    let (scheme, rest) = url.split_once("://").unwrap_or(("", url));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let default = match scheme { "http" => ":80", "https" => ":443", _ => "" };
    format!("{scheme}://{}", authority.strip_suffix(default).unwrap_or(&authority))
}

/// 🧮️ The endpoint, the contract and the credential of one checkout, and where each came from.
#[derive(Clone)]
pub struct Resolution {
    pub contract: Value,
    pub endpoint: String,
    pub limit: Duration,
    pub endpoint_from: &'static str,
    pub token_from: &'static str,
    pub instance_from: &'static str,
    pub instance_refused: Option<String>,
    pub generation: Option<u64>,
    /// 🪪️ The fleet names the endpoint and this machine has neither a token nor an identity for it.
    pub unidentified: bool,
    token: Option<String>,
    root: PathBuf,
    environment: Arc<BTreeMap<String, String>>,
    cancelled: Arc<AtomicBool>,
}

impl Resolution {
    /// 🔑️ Whether an operator token is configured.
    pub fn token(&self) -> bool { self.token.is_some() }
    /// 🖋️ Whether requests are signed with the identity of this machine.
    pub fn signed(&self) -> bool { self.token_from == "fleet-identity" }
    /// 📡️ One signed read.
    pub fn get(&self, url: &str, maximum: usize) -> Result<Response, Failure> {
        let base = Base {
            root: self.root.clone(), language: LANGUAGES[0].to_owned(), now: facts::now_milliseconds(), origin: None, worker_origin: None,
            environment: self.environment.clone(), cancelled: self.cancelled.clone(),
        };
        cache_get(&Context::new(&base, Instant::now() + self.limit), url, self.limit, maximum)
    }
}

/// 🧭️ Resolves from the environment and the local copy of the fleet facts, without the network; `None` means the remote cache is off.
pub fn resolve(root: &Path, environment: &BTreeMap<String, String>, cancelled: Arc<AtomicBool>) -> Result<Option<Resolution>, String> {
    let names = &SETTINGS["environment"];
    let defaults = &SETTINGS["defaults"];
    let name = |field: &str| names[field].as_str().expect("authored environment name");
    let copy = facts::local(root, environment, facts::now_milliseconds());
    let candidates: Vec<String> = copy.as_ref().and_then(|copy| copy.value()["candidates"].as_array()).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let overridden = filled(environment, "SEMIO_REMOTE_CACHE_ENDPOINT_OVERRIDE").is_some();
    let pointer = filled(environment, name("endpoint"));
    let superseded = pointer.is_some_and(|pointer| !overridden && !candidates.is_empty() && !candidates.iter().any(|endpoint| origin(endpoint) == origin(pointer)));
    let facts_instance = copy.as_ref().and_then(|copy| copy.facts()["cache"]["instance"].as_str());
    let own_instance = filled(environment, name("instance"));
    let refused = own_instance.filter(|value| !overridden && facts_instance.is_some_and(|known| known != *value));
    let instance_from = if facts_instance.is_some() && (own_instance.is_none() || refused.is_some()) { "fleet-facts" } else if own_instance.is_none() { "policy" } else { "environment" };
    let mut overlay = environment.clone();
    let mut endpoint_from = "environment";
    if let Some(copy) = &copy {
        if pointer.is_none() || superseded {
            match copy.selected_endpoint().map(str::to_owned).or_else(|| candidates.first().cloned()) {
                Some(endpoint) => { overlay.insert(name("endpoint").to_owned(), endpoint); }
                None => { overlay.remove(name("endpoint")); }
            }
            endpoint_from = "fleet-facts";
        }
        if instance_from == "fleet-facts" { overlay.insert(name("instance").to_owned(), facts_instance.unwrap_or_default().to_owned()); }
        if filled(environment, name("access")).is_none() { overlay.insert(name("access").to_owned(), copy.facts()["cache"]["access"].as_str().unwrap_or_default().to_owned()); }
    }
    let invalid = |detail: &str| format!("Closed remote cache contract required: {detail} / Geschlossener Remote-Cache-Vertrag erforderlich: {detail}");
    let read = |field: &str| filled(&overlay, name(field)).map(str::to_owned);
    let word = |field: &str| read(field).or_else(|| defaults[field].as_str().map(str::to_owned)).unwrap_or_default();
    let flag = |field: &str| match read(field).as_deref() { None => Ok(defaults[field].as_bool() == Some(true)), Some("true") => Ok(true), Some("false") => Ok(false), Some(_) => Err(invalid(name(field))) };
    let count = |field: &str| match read(field) {
        None => Ok(defaults[field].as_u64().unwrap_or(0)),
        Some(value) if (1..=5).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_digit()) => value.parse().map_err(|_| invalid(name(field))),
        Some(_) => Err(invalid(name(field))),
    };
    let Some(endpoint) = read("endpoint").or_else(|| defaults["endpoint"].as_str().map(str::to_owned)) else { return Ok(None) };
    let token_environment = word("tokenEnvironment");
    let timeout = count("timeoutSeconds")?;
    let mut auth = json::Object::new();
    auth.insert("tokenEnvironment".to_owned(), token_environment.clone().into());
    let mut contract = json::Object::new();
    for (key, value) in [
        ("version", 1u64.into()), ("endpoint", endpoint.clone().into()), ("instance", word("instance").into()), ("access", word("access").into()),
        ("upload", flag("upload")?.into()), ("compression", flag("compression")?.into()), ("download", word("download").into()),
        ("timeoutSeconds", Value::from(timeout)), ("retries", count("retries")?.into()), ("auth", Value::Object(auth)),
    ] { contract.insert(key.to_owned(), value); }
    let contract = Value::Object(contract);
    if !is("Contract", &contract) { return Err(invalid("contract")); }
    let token = filled(&overlay, &token_environment).map(str::to_owned);
    if token.as_ref().is_some_and(|token| !is("Token", &token.clone().into())) { return Err(invalid(&token_environment)); }
    let named = candidates.iter().any(|candidate| origin(candidate) == origin(&endpoint));
    let identified = named && Signer::load(&machine_state::path(root, [".cache", "f", "identity"], &|key: &str| environment.get(key).cloned()), "cache-read").is_some();
    let token_from = if token.is_some() { "environment" } else if identified { "fleet-identity" } else { "none" };
    if token_from == "fleet-identity" { overlay.insert("SEMIO_REMOTE_CACHE_SIGNED".to_owned(), "1".to_owned()); }
    Ok(Some(Resolution {
        contract, endpoint, limit: Duration::from_secs(timeout), endpoint_from, token_from, instance_from, instance_refused: refused.map(str::to_owned),
        generation: copy.as_ref().map(facts::LocalCopy::generation), unidentified: named && token_from == "none", token,
        root: root.to_path_buf(), environment: Arc::new(overlay), cancelled,
    }))
}

/// 📨️ What was answered, through which resolution and how the refresh of the facts ended.
pub struct Answer<T> { pub resolution: Resolution, pub state: &'static str, pub value: T }

/// 🔐️ Refreshes the facts within a short bound, resolves and asks; when nothing answered or the credential was refused, the facts are refreshed anyway and, if that changes the access, asked once more. `request` returns its value and the HTTP status it got.
pub fn ask<T>(root: &Path, environment: &Arc<BTreeMap<String, String>>, cancelled: &Arc<AtomicBool>, request: impl Fn(&Resolution) -> (T, Option<u16>)) -> Result<Option<Answer<T>>, String> {
    let refresh = |force| facts::refresh_within(facts::Request { root: root.to_path_buf(), environment: environment.clone(), force }, REFRESH_BOUND, &|| cancelled.load(Ordering::Acquire));
    let first = refresh(false);
    let Some(mut resolution) = resolve(root, environment, cancelled.clone())? else { return Ok(None) };
    let mut state = first.state.name();
    let (mut value, status) = request(&resolution);
    if matches!(status, None | Some(401 | 403)) && first.copy.is_some() && !cancelled.load(Ordering::Acquire) {
        state = refresh(true).state.name();
        if let Some(again) = resolve(root, environment, cancelled.clone())? {
            if again.endpoint != resolution.endpoint || again.token != resolution.token || again.token_from != resolution.token_from {
                resolution = again;
                value = request(&resolution).0;
            }
        }
    }
    Ok(Some(Answer { resolution, state, value }))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

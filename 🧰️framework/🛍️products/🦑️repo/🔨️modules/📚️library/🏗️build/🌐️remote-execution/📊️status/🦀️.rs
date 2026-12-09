//! 📊️ Plans and renders the public execution status from bounded transport observations.

#[path = "📡️capabilities/🦀️.rs"]
mod capabilities;
#[path = "🛑️cancellation/🦀️.rs"]
pub mod cancellation;
#[path = "🚚️loopback/🦀️.rs"]
mod loopback;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

use semio_framework_pack_json::{self as json, Value};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator, ValidationControl};
use std::{sync::LazyLock, time::Duration};

const POLICY: &str = include_str!("../../🔣️policy.json");
const SCHEMA: &str = include_str!("../../🏃️execution/🧬️schema/🌐️remote-execution.json");
const WIRE: &str = include_str!("🧬️schema/🔣️.json");
const TEXTS: &str = include_str!("../📖️texts/🔣️.json");

static POLICY_VALUE: LazyLock<Value> = LazyLock::new(|| parse(POLICY).expect("execution policy"));
static SCHEMA_VALUE: LazyLock<Value> = LazyLock::new(|| parse(SCHEMA).expect("execution report schema"));
static WIRE_VALUE: LazyLock<Value> = LazyLock::new(|| parse(WIRE).expect("execution observation schema"));
static MESSAGES: LazyLock<Value> = LazyLock::new(|| parse(TEXTS).expect("execution status texts"));
static RESPONSE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Status"));
static SERVER: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("ServerStatus"));
static OBSERVATION: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile_value(&WIRE_VALUE).expect("execution observation validator"));

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    OwnedJsonSchemaValidator::compile_value(&object([
        ("definitions", SCHEMA_VALUE["definitions"].clone()),
        ("$ref", format!("#/definitions/{definition}").into()),
    ])).expect("authored execution report validator")
}

fn parse(text: &str) -> Result<Value, String> {
    parse_bounded_buffer(text, JsonBufferBounds::for_bytes(262144), &||false).map_err(|error| error.to_string())
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut output = MESSAGES["messages"][key][language].as_str().expect("execution status message").to_owned();
    for (name, value) in values { output = output.replace(&format!("{{{name}}}"), value); }
    output
}

fn both(key: &str, values: &[(&str, &str)]) -> String {
    format!("{}\n{}", text("en", key, values), text("de", key, values))
}

fn option(word: &str) -> (&str, Option<&str>) {
    word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)))
}

/// 🧭️ The status operation owns only the join override and language selection.
#[derive(Default)]
pub struct Arguments { pub join: Option<String>, pub language: Option<String> }

impl Arguments {
    pub fn parse(prefix: &[String], tail: &[String]) -> Result<Self, String> {
        let mut result = Self::default();
        let mut input = prefix.iter().chain(tail).map(String::as_str);
        while let Some(word) = input.next() {
            let (name, value) = option(word);
            let destination = match name {
                "--join" => &mut result.join,
                "--language" => &mut result.language,
                _ => return Err(both("error.option", &[("operation", "status"), ("option", word)])),
            };
            if destination.is_some() { return Err(both("error.repeated", &[("option", name)])); }
            *destination = Some(value.or_else(|| input.next()).filter(|value| !value.is_empty() && !value.starts_with("--"))
                .ok_or_else(|| both("error.value", &[("option", name)]))?.to_owned());
        }
        Ok(result)
    }
}

fn environment_name(key: &str) -> &'static str {
    POLICY_VALUE["remoteExecution"]["environment"][key].as_str().expect("execution environment name")
}

fn filled(env: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    env(name).filter(|value| !value.is_empty())
}

/// ⏲️ Limits the owned transport process independently of its per-request timeout.
pub fn bounds() -> (usize, Duration) {
    (limit("maximumFrameBytes") + 1, Duration::from_millis(limit("maximumTransportMilliseconds") as u64))
}

fn limit(key: &str) -> usize {
    WIRE_VALUE["definitions"]["Limits"]["const"][key].as_u64().expect("authored observation bound") as usize
}

/// 🪶️ Returns whether local absence can be established without a credentialed request.
pub fn local_only(args: &Arguments, facts_absent: bool, env: &impl Fn(&str) -> Option<String>) -> bool {
    facts_absent && args.join.is_none() && filled(env, environment_name("endpoint")).is_none() && filled(env, environment_name("scheduler")).is_none()
}

fn protocol_endpoint(endpoint: &str) -> bool {
    endpoint.split_once("://").is_some_and(|(scheme, _)| matches!(scheme, "grpc" | "grpcs" | "http" | "https"))
}

fn platform_id() -> String {
    let platform = match std::env::consts::OS { "macos" => "darwin", "windows" => "windows", other => other };
    let arch = match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", "x86" => "ia32", other => other };
    format!("{platform}-{arch}")
}

fn jobs(value: &str) -> Option<u64> {
    let input = value.trim();
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if input.get(..2).is_some_and(|head| head.eq_ignore_ascii_case(prefix)) {
            return u64::from_str_radix(&input[2..], radix).ok();
        }
    }
    let number: f64 = input.parse().ok()?;
    (number.is_finite() && number.fract() == 0.0 && number >= 0.0 && number <= 512.0).then_some(number as u64)
}

fn properties(env: &impl Fn(&str) -> Option<String>) -> Result<Value, String> {
    let Some(value) = filled(env, environment_name("properties")) else { return Ok(Value::Array(Vec::new())); };
    let properties = value.split(',').map(|part| {
        let (name, value) = part.split_once('=').filter(|(name, _)| !name.is_empty()).ok_or_else(|| format!("Property name=value required: {part}"))?;
        Ok(object([("name", name.into()), ("value", value.into())]))
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(Value::Array(properties))
}

fn token(env: &impl Fn(&str) -> Option<String>) -> Value {
    let name = environment_name("workerToken");
    let worker = filled(env, name).is_some();
    let cache = &POLICY_VALUE["remoteCache"];
    let server = &cache["server"]["tokenEnvironment"];
    let available = [server["write"].as_str(), server["read"].as_str(), cache["defaults"]["tokenEnvironment"].as_str()]
        .into_iter().flatten().any(|key| filled(env, key).is_some());
    if available || worker { object([("environment", name.into()), ("present", worker.into())]) } else { Value::Null }
}

fn wire_bytes(value: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 || value.len() / 2 > limit("maximumCapabilityBytes") { return Err(both("status.invalid", &[])); }
    let mut result = Vec::with_capacity(value.len() / 2);
    for chunk in value.as_bytes().chunks_exact(2) {
        if cancelled() { return Err(both("status.invalid", &[])); }
        let digit = |byte| char::from(byte).to_digit(16).map(|value| value as u8);
        let Some((high, low)) = digit(chunk[0]).zip(digit(chunk[1])) else { return Err(both("status.invalid", &[])); };
        result.push(high * 16 + low);
    }
    Ok(result)
}

fn report(frame: &Value, args: &Arguments, env: &impl Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Result<Value, String> {
    let observed = &frame["resolution"];
    let endpoint = observed["endpoint"].as_str();
    let override_endpoint = filled(env, environment_name("endpoint"));
    let override_scheduler = args.join.clone().or_else(|| filled(env, environment_name("scheduler")));
    let scheduler = &frame["scheduler"];
    let grpc = &frame["grpc"];
    let scheduler_from = if args.join.is_some() { "argument" } else if override_scheduler.is_some() { "environment" } else { "derived" };
    let expected_endpoint_from = if override_endpoint.is_some() { "environment" } else { "fleet-facts" };
    if override_endpoint.as_deref().is_some_and(|explicit| endpoint != Some(explicit))
        || endpoint.is_some_and(|_| observed["endpointFrom"] != expected_endpoint_from)
        || override_scheduler.as_deref().is_some_and(|explicit| scheduler.as_str() != Some(explicit))
        || endpoint.is_none() && override_scheduler.is_none() && !scheduler.is_null()
        || endpoint.is_some_and(protocol_endpoint) == grpc.is_null()
        || scheduler.is_null() && !frame["server"].is_null() {
        return Err(both("status.invalid", &[]));
    }
    let contract = if let Some(endpoint) = endpoint {
        object([
            ("endpoint", endpoint.into()),
            ("platform", filled(env, environment_name("platform")).unwrap_or_else(platform_id).into()),
            ("instance", filled(env, environment_name("instance")).map(Value::from).unwrap_or_else(|| POLICY_VALUE["remoteExecution"]["server"]["defaultInstance"].clone())),
            ("properties", properties(env)?),
            ("jobs", filled(env, environment_name("jobs")).map_or(Some(128), |value| jobs(&value)).map(Value::from).unwrap_or(Value::Null)),
        ])
    } else { Value::Null };
    let grpc = if grpc.is_null() { Value::Null } else {
        let clock = grpc["milliseconds"].as_u64().ok_or_else(|| both("status.invalid", &[]))?;
        if let Some(bytes) = grpc["bytes"].as_str() {
            let bytes = wire_bytes(bytes, cancelled)?;
            capabilities::status(&bytes, clock).unwrap_or_else(|detail| capabilities::failed(clock, detail))
        } else {
            capabilities::failed(clock, grpc["detail"].as_str().ok_or_else(|| both("status.invalid", &[]))?)
        }
    };
    let control = ValidationControl::default();
    let server = frame["server"].as_str().and_then(|bytes| {
        let value = parse_bounded_buffer(bytes, JsonBufferBounds::for_bytes(limit("maximumServerBytes")), cancelled).ok()?;
        SERVER.validate_value_observing(&value, &control, cancelled).ok()?;
        Some(value)
    }).unwrap_or(Value::Null);
    let resolution = if endpoint.is_some() { object([
        ("endpointFrom", expected_endpoint_from.into()), ("schedulerFrom", scheduler_from.into()), ("factsGeneration", observed["factsGeneration"].clone()),
    ]) } else { Value::Null };
    let status = object([
        ("version", 1u64.into()), ("configured", endpoint.is_some().into()), ("contract", contract), ("scheduler", scheduler.clone()),
        ("grpc", grpc), ("server", server), ("token", token(env)), ("resolution", resolution),
    ]);
    RESPONSE.validate_value_observing(&status, &control, cancelled).map_err(|error| format!("Closed remote execution status required: {error}"))?;
    Ok(status)
}

/// 📬️ Accepts only the bounded raw transport frame and renders the actual command document.
pub fn render(frame: Option<&[u8]>, args: &Arguments, env: &impl Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Result<String, String> {
    let received = if let Some(frame) = frame {
        let frame = std::str::from_utf8(frame).map_err(|_| both("status.invalid", &[]))?;
        let observation = parse_bounded_buffer(frame, JsonBufferBounds::for_bytes(limit("maximumFrameBytes") + 1), cancelled).map_err(|_| both("status.invalid", &[]))?;
        OBSERVATION.validate_value_observing(&observation, &ValidationControl::default(), cancelled).map_err(|_| both("status.invalid", &[]))?;
        observation
    } else {
        object([("version", 1u64.into()), ("resolution", Value::Null), ("scheduler", Value::Null), ("grpc", Value::Null), ("server", Value::Null)])
    };
    Ok(json::to_string_pretty(&report(&received, args, env, cancelled)?) + "\n")
}

/// ⏳️ Uses the public language choice for a long-running probe.
pub fn progress(language: Option<&str>) -> String {
    match language {
        Some(language @ ("en" | "de")) => text(language, "status.progress", &[]),
        _ => both("status.progress", &[]),
    }
}

/// 🚧️ Reports an interrupted observation without emitting a partial report.
pub fn observation_failed() -> String { both("status.failed", &[]) }

/// 🧭️ Selects the local status request only when there is no separate capabilities probe.
pub struct LoopbackStatus { join: String, local: loopback::Local }

impl LoopbackStatus {
    pub fn select(args: &Arguments, facts_absent: bool, env: &impl Fn(&str) -> Option<String>) -> Option<Self> {
        if !facts_absent || filled(env, environment_name("endpoint")).is_some() { return None; }
        let join = args.join.clone().or_else(|| filled(env, environment_name("scheduler")))?;
        let local = loopback::Local::configured(&join, true, env)?;
        Some(Self { join, local })
    }

    pub fn supports(root: &std::path::Path) -> bool { loopback::supports(root) }

    pub fn render(self, args: &Arguments, env: &impl Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Result<String, String> {
        let route = &WIRE_VALUE["definitions"]["LoopbackSchedulerRead"]["const"];
        let timeout = Duration::from_millis(limit("timeoutMilliseconds") as u64);
        let server = self.local.request(route["method"].as_str().unwrap(), route["path"].as_str().unwrap(),
            timeout, limit("maximumServerBytes"), cancelled).ok()
            .filter(|(code, _)| (200..300).contains(code))
            .and_then(|(_, data)| String::from_utf8(data).ok()).map(Value::from).unwrap_or(Value::Null);
        let frame = object([("version", 1u64.into()), ("resolution", Value::Null),
            ("scheduler", self.join.into()), ("grpc", Value::Null), ("server", server)]);
        Ok(json::to_string_pretty(&report(&frame, args, env, cancelled)?) + "\n")
    }
}

//! 🛑️ Cancels an operation through the explicit local scheduler's operator endpoint.
use super::{both, environment_name, filled, object, option, parse, text, validator, POLICY_VALUE, Value};
use semio_framework_pack_json as json;
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator, ValidationControl};
use super::loopback::{self, Local};
use std::io;
use std::sync::LazyLock;
use std::time::Duration;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| parse(include_str!("🧬️schema/🔣️.json")).expect("cancellation contract"));
static RESPONSE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Cancellation"));
static TARGET: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile_value(&CONTRACT["definitions"]["Target"]).expect("cancellation target"));

/// 🧾️ Checks each authored document that governs the local operator path.
pub fn supports(root: &std::path::Path) -> bool {
    loopback::supports(root) && loopback::authored(root, &[
        ("🌐️remote-execution/📖️texts/🔣️.json", super::TEXTS),
        ("🌐️remote-execution/📊️status/🛑️cancellation/🧬️schema/🔣️.json", include_str!("🧬️schema/🔣️.json")),
    ])
}

fn protocol() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }
fn limit(key: &str) -> usize { protocol()[key].as_u64().expect("local cancellation limit") as usize }

/// 🎯️ The closed arguments of a single cancellation request.
pub struct Request { target: String, join: Option<String>, pub language: Option<String> }

impl Request {
    pub fn parse(prefix: &[String], tail: &[String]) -> Result<Self, String> {
        let target = tail.first().filter(|value| TARGET.validate_value_observing(&Value::from(value.as_str()), &ValidationControl::default(), &||false).is_ok())
            .ok_or_else(|| both("error.target", &[]))?.clone();
        let mut result = Self { target, join: None, language: None };
        let mut input = prefix.iter().chain(&tail[1..]).map(String::as_str);
        while let Some(word) = input.next() {
            let (name, value) = option(word);
            let destination = match name {
                "--join" => &mut result.join,
                "--lang" => &mut result.language,
                _ => return Err(both("error.option", &[("operation", "cancel"), ("option", word)])),
            };
            if destination.is_some() { return Err(both("error.repeated", &[("option", name)])); }
            *destination = Some(value.or_else(|| input.next()).filter(|value| !value.is_empty() && !value.starts_with("--"))
                .ok_or_else(|| both("error.value", &[("option", name)]))?.to_owned());
        }
        Ok(result)
    }

    pub fn started(&self, language: &str) -> String {
        text(language, "cancel.start", &[("target", &self.target)])
    }

    pub fn local(&self, env: &impl Fn(&str) -> Option<String>) -> Option<Local> {
        let join = self.join.clone().or_else(|| filled(env, environment_name("scheduler")))?;
        timeout()?;
        Local::configured(&join, false, env)
    }
}

fn timeout() -> Option<Duration> {
    let seconds = POLICY_VALUE["remoteExecution"]["worker"]["heartbeatSeconds"].as_u64()?;
    let duration = Duration::from_secs(seconds.checked_mul(2)?);
    (duration.as_millis() <= limit("maximumDurationMilliseconds") as u128).then_some(duration)
}

/// 🎫️ A local operator command has one completed response, or no replay after an attempted effect.
pub enum Failure { Cancelled, Refused(String) }

pub fn execute(request: &Request, local: Local, language: &str, cancelled: &dyn Fn() -> bool) -> Result<String, Failure> {
    let deadline = timeout().ok_or_else(|| Failure::Refused(both("cancel.transport", &[])))?;
    let path = format!("{}{}{}", protocol()["pathPrefix"].as_str().unwrap(), request.target, protocol()["pathSuffix"].as_str().unwrap());
    let (code, body) = local.request("POST", &path, deadline, limit("maximumBodyBytes"), cancelled).map_err(|error| {
        if cancelled() || error.kind() == io::ErrorKind::Interrupted { Failure::Cancelled }
        else { Failure::Refused(both("cancel.transport", &[])) }
    })?;
    if cancelled() { return Err(Failure::Cancelled); }
    if !(200..300).contains(&code) { return Err(Failure::Refused(both("error.cancel", &[("status", &code.to_string())]))); }
    response(request, &body, language, cancelled)
}

fn response(request: &Request, body: &[u8], language: &str, cancelled: &dyn Fn() -> bool) -> Result<String, Failure> {
    let refused = || if cancelled() { Failure::Cancelled } else { Failure::Refused(both("cancel.invalid", &[])) };
    let decoded = parse_bounded_buffer(std::str::from_utf8(body).map_err(|_| refused())?, JsonBufferBounds::for_bytes(limit("maximumBodyBytes")), cancelled)
        .map_err(|_| refused())?;
    let document = object([("version", 1u64.into()), ("target", request.target.as_str().into()), ("cancelled", decoded["cancelled"].clone())]);
    RESPONSE.validate_value_observing(&document, &ValidationControl::default(), cancelled).map_err(|_| refused())?;
    let rows = document["cancelled"].as_array().ok_or_else(refused)?;
    let mut output = String::new();
    if rows.is_empty() { output.push_str(&text(language, "cancel.none", &[])); output.push('\n'); }
    for row in rows {
        if cancelled() { return Err(Failure::Cancelled); }
        let value = |key: &str| row[key].as_str().unwrap_or("-");
        output.push_str(&text(language, "cancel.row", &[("id", value("id")), ("action", value("action")),
            ("stage", value("stage")), ("worker", value("worker")), ("seconds", &row["elapsedSeconds"].as_u64().unwrap_or(0).to_string())]));
        output.push('\n');
    }
    output.push_str(&text(language, "cancel.done", &[("count", &rows.len().to_string())]));
    output.push('\n');
    output.push_str(&json::to_string_pretty(&document));
    output.push('\n');
    Ok(output)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

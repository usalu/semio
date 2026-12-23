//! 🗿️ The native answerer of the `os.artifact.request` requests, the same contract the browser shell answers.
//! @see `./🧬️schema/🔣️.json`

use semio_framework_value::DslValue;

/// 📨️ The effect topic a guest publishes its requests on.
pub const ARTIFACT_REQUEST_TOPIC_V1: &str = "os.artifact.request";
const MAXIMUM_REQUEST_BYTES: usize = 4_194_304;
const MAXIMUM_WRITES: usize = 4096;
const MAXIMUM_ID_UNITS: usize = 256;

/// 🚫️ A refusal with its code and, when known, why.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactRefusalV1 {
    pub code: String,
    pub reason: Option<String>,
}

/// 📤️ One response action to dispatch on the requesting instance.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactReplyV1 {
    pub action: String,
    pub args: DslValue,
}

/// 🔌️ The operations a native composition root offers. A `watch` key keeps a read open until `stop`; `progress` answers
/// `false` once the write is to end early.
pub trait ArtifactAccessPortV1 {
    fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1>;
    fn list(&mut self, space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    fn describe(&mut self, artifact: Option<&DslValue>, kind: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    fn read(&mut self, artifact: &DslValue, watch: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    fn stop(&mut self, key: &str);
    fn may_write(&mut self, write: &DslValue) -> bool;
    fn write(&mut self, writes: &[DslValue], progress: &mut dyn FnMut(usize, usize)) -> Result<Vec<DslValue>, ArtifactRefusalV1>;
}

enum Operation<'a> {
    Kinds,
    List(Option<&'a str>),
    Describe(Option<&'a DslValue>, Option<&'a str>),
    Read(&'a DslValue, bool),
    Stop(&'a str),
    Write(&'a [DslValue], bool),
}

fn id(value: Option<&DslValue>) -> Option<&str> {
    value.and_then(DslValue::as_str).filter(|text| !text.is_empty() && text.encode_utf16().count() <= MAXIMUM_ID_UNITS)
}

fn only(value: &DslValue, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|entries| entries.iter().all(|(key, _)| keys.contains(&key.as_str())))
}

fn optional_bool(value: Option<&DslValue>) -> Option<bool> {
    value.map_or(Some(false), DslValue::as_bool)
}

fn is_reference(value: &DslValue) -> bool {
    let pin = value.get("pin");
    only(value, &["$schema", "spaceId", "artifactId", "kind", "pin"])
        && value.get("$schema").and_then(DslValue::as_str) == Some("artifact")
        && ["spaceId", "artifactId", "kind"].iter().all(|key| id(value.get(key)).is_some())
        && pin.is_some_and(|pin| pin.as_str() == Some("live") || (only(pin, &["checkpoint"]) && id(pin.get("checkpoint")).is_some()))
}

fn is_write(value: &DslValue) -> bool {
    let op = value.get("op").and_then(DslValue::as_str);
    matches!(op, Some("create" | "update"))
        && id(value.get("mutationId")).is_some()
        && value.get("inputs").is_some_and(|inputs| inputs.as_object().is_some())
        && ["kind", "artifactId", "mutation"].iter().all(|key| value.get(key).is_none() || id(value.get(key)).is_some())
        && value.get("name").is_none_or(|name| name.as_str().is_some())
        && id(value.get(if op == Some("create") { "kind" } else { "artifactId" })).is_some()
}

fn decode(request: &DslValue) -> Option<(&str, &str, Operation<'_>)> {
    let request_id = id(request.get("requestId"))?;
    let action = id(request.get("responseAction"))?;
    let members = |extra: &[&str]| only(request, &[&["requestId", "responseAction", "op"][..], extra].concat());
    let operation = match request.get("op").and_then(DslValue::as_str)? {
        "kinds" if members(&[]) => Operation::Kinds,
        "list" if members(&["spaceId"]) => match request.get("spaceId") {
            None => Operation::List(None),
            space => Operation::List(Some(id(space)?)),
        },
        "describe" if members(&["artifact", "kind"]) => match (request.get("artifact"), request.get("kind")) {
            (Some(artifact), None) if is_reference(artifact) => Operation::Describe(Some(artifact), None),
            (None, kind @ Some(_)) => Operation::Describe(None, Some(id(kind)?)),
            _ => return None,
        },
        "read" if members(&["artifact", "watch"]) => Operation::Read(request.get("artifact").filter(|artifact| is_reference(artifact))?, optional_bool(request.get("watch"))?),
        "unwatch" if members(&["watchId"]) => Operation::Stop(id(request.get("watchId"))?),
        "cancel" if members(&["cancelId"]) => Operation::Stop(id(request.get("cancelId"))?),
        "write" if members(&["writes", "progress"]) => {
            let writes = request.get("writes")?.as_array()?;
            if writes.is_empty() || writes.len() > MAXIMUM_WRITES || !writes.iter().all(is_write) {
                return None;
            }
            Operation::Write(writes, optional_bool(request.get("progress"))?)
        }
        _ => return None,
    };
    Some((request_id, action, operation))
}

fn capability(operation: &Operation<'_>, op: &str) -> &'static str {
    match operation {
        Operation::Kinds | Operation::List(_) => "registry-query",
        Operation::Read(..) | Operation::Describe(Some(_), _) => "artifact-read",
        Operation::Describe(..) => "artifact-write",
        Operation::Stop(_) if op == "unwatch" => "artifact-read",
        Operation::Stop(_) | Operation::Write(..) => "artifact-write",
    }
}

fn object<const N: usize>(entries: [(&str, DslValue); N]) -> DslValue {
    DslValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), value)))
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

/// ✅️ The answer that carries a value, also used for each later change of a watched read.
pub fn artifact_succeeded_v1(request_id: &str, action: &str, value: DslValue) -> ArtifactReplyV1 {
    ArtifactReplyV1 { action: action.to_string(), args: object([("requestId", text(request_id)), ("ok", DslValue::Bool(true)), ("value", value)]) }
}

fn refused(request_id: &str, action: &str, refusal: ArtifactRefusalV1) -> ArtifactReplyV1 {
    let mut error = vec![("code".to_string(), DslValue::String(refusal.code))];
    if let Some(reason) = refusal.reason {
        error.push(("reason".to_string(), DslValue::String(reason)));
    }
    ArtifactReplyV1 { action: action.to_string(), args: object([("requestId", text(request_id)), ("ok", DslValue::Bool(false)), ("error", DslValue::Object(error))]) }
}

/// 🛂️ Answers one request of `owner`. A request that cannot be decoded has nobody to answer and yields no reply.
pub fn answer_artifact_request_v1(payload: &[u8], owner: &str, capabilities: &[String], port: Option<&mut dyn ArtifactAccessPortV1>) -> Vec<ArtifactReplyV1> {
    if payload.len() > MAXIMUM_REQUEST_BYTES {
        return Vec::new();
    }
    let Some(request) = std::str::from_utf8(payload).ok().and_then(|source| semio_framework_pack_json::from_json_str::<DslValue>(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()) else { return Vec::new() };
    let Some((request_id, action, operation)) = decode(&request) else { return Vec::new() };
    let code = |code: &str| ArtifactRefusalV1 { code: code.to_string(), reason: None };
    let needed = capability(&operation, request.get("op").and_then(DslValue::as_str).unwrap_or_default());
    if !capabilities.iter().any(|held| held == needed) {
        return vec![refused(request_id, action, code("capability"))];
    }
    let Some(port) = port else { return vec![refused(request_id, action, code("unavailable"))] };
    let key = |id: &str| format!("{owner}\u{0}{id}");
    let mut replies = Vec::new();
    let outcome = match operation {
        Operation::Kinds => port.kinds(),
        Operation::List(space_id) => port.list(space_id),
        Operation::Describe(artifact, kind) => port.describe(artifact, kind),
        Operation::Stop(target) => {
            port.stop(&key(target));
            Ok(DslValue::Null)
        }
        Operation::Read(artifact, watch) => {
            let watch_key = key(request_id);
            port.stop(&watch_key);
            port.read(artifact, watch.then_some(watch_key.as_str()))
        }
        Operation::Write(writes, wants_progress) => {
            let mut permitted = Vec::new();
            let mut denied = Vec::new();
            for write in writes {
                if port.may_write(write) {
                    permitted.push(write.clone());
                } else {
                    denied.push(object([("mutationId", write.get("mutationId").cloned().unwrap_or(DslValue::Null)), ("code", text("missing-right"))]));
                }
            }
            let mut progress = |done: usize, total: usize| {
                if wants_progress {
                    let step = object([("done", DslValue::uint(done as u64)), ("total", DslValue::uint(total as u64))]);
                    replies.push(ArtifactReplyV1 { action: action.to_string(), args: object([("requestId", text(request_id)), ("ok", DslValue::Bool(true)), ("progress", step)]) });
                }
            };
            let written = if permitted.is_empty() { Ok(Vec::new()) } else { port.write(&permitted, &mut progress) };
            written.map(|mut answers| {
                answers.append(&mut denied);
                DslValue::Array(answers)
            })
        }
    };
    replies.push(match outcome {
        Ok(value) => artifact_succeeded_v1(request_id, action, value),
        Err(refusal) => refused(request_id, action, refusal),
    });
    replies
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

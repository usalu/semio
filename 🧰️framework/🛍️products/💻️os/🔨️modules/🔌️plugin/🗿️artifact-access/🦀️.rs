//! 🗿️ The native answerer of the `os.artifact.request` requests, the same contract the browser shell answers, and the
//! native access port over a host's programs.
//! @see `./🧬️schema/🔣️.json`

use semio_framework_value::DslValue;

#[path = "🚪️port/🦀️.rs"]
pub mod port;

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

/// 🎚️ What a long operation is given: `opening` tells the requester that an artifact is being opened, `cancelled` whether
/// the requester gave up.
pub struct ArtifactControlV1<'a> {
    pub opening: &'a mut dyn FnMut(),
    pub cancelled: &'a dyn Fn() -> bool,
}

/// 👀️ Who is told of the later changes of a watched read.
#[derive(Clone, Copy, Debug)]
pub struct ArtifactWatchRequestV1<'a> {
    pub key: &'a str,
    pub action: &'a str,
    pub request_id: &'a str,
}

/// 🔌️ The operations a native composition root offers. `write` answers the row of one write, `None` once cancelled;
/// `begin_writes` and `end_writes` bracket one request, so what several writes need stays open in between.
#[allow(async_fn_in_trait)]
pub trait ArtifactAccessPortV1 {
    async fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1>;
    async fn list(&mut self, space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    async fn describe(&mut self, artifact: Option<&DslValue>, kind: Option<&str>, control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1>;
    async fn read(&mut self, artifact: &DslValue, watch: Option<ArtifactWatchRequestV1<'_>>, control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1>;
    async fn stop(&mut self, key: &str);
    async fn may_write(&mut self, write: &DslValue) -> bool;
    async fn begin_writes(&mut self, writes: &[DslValue]);
    async fn write(&mut self, write: &DslValue, control: ArtifactControlV1<'_>) -> Option<DslValue>;
    async fn end_writes(&mut self);
}

/// 🕳️ The port of a host that offers none.
pub enum NoArtifactPortV1 {}

impl ArtifactAccessPortV1 for NoArtifactPortV1 {
    async fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1> {
        match *self {}
    }
    async fn list(&mut self, _space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1> {
        match *self {}
    }
    async fn describe(&mut self, _artifact: Option<&DslValue>, _kind: Option<&str>, _control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1> {
        match *self {}
    }
    async fn read(&mut self, _artifact: &DslValue, _watch: Option<ArtifactWatchRequestV1<'_>>, _control: ArtifactControlV1<'_>) -> Result<DslValue, ArtifactRefusalV1> {
        match *self {}
    }
    async fn stop(&mut self, _key: &str) {
        match *self {}
    }
    async fn may_write(&mut self, _write: &DslValue) -> bool {
        match *self {}
    }
    async fn begin_writes(&mut self, _writes: &[DslValue]) {
        match *self {}
    }
    async fn write(&mut self, _write: &DslValue, _control: ArtifactControlV1<'_>) -> Option<DslValue> {
        match *self {}
    }
    async fn end_writes(&mut self) {
        match *self {}
    }
}

enum Operation<'a> {
    Kinds,
    List(Option<&'a str>),
    Describe(Option<&'a DslValue>, Option<&'a str>, bool),
    Read(&'a DslValue, bool, bool),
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
        && ["kind", "spaceId", "artifactId", "mutation"].iter().all(|key| value.get(key).is_none() || id(value.get(key)).is_some())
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
        "describe" if members(&["artifact", "kind", "progress"]) => match (request.get("artifact"), request.get("kind"), optional_bool(request.get("progress"))?) {
            (Some(artifact), None, progress) if is_reference(artifact) => Operation::Describe(Some(artifact), None, progress),
            (None, kind @ Some(_), progress) => Operation::Describe(None, Some(id(kind)?), progress),
            _ => return None,
        },
        "read" if members(&["artifact", "watch", "progress"]) => Operation::Read(request.get("artifact").filter(|artifact| is_reference(artifact))?, optional_bool(request.get("watch"))?, optional_bool(request.get("progress"))?),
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
        Operation::Read(..) | Operation::Describe(Some(_), ..) => "artifact-read",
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

fn progressed(request_id: &str, action: &str, done: usize, total: usize, opening: bool) -> ArtifactReplyV1 {
    let mut step = vec![("done".to_string(), DslValue::uint(done as u64)), ("total".to_string(), DslValue::uint(total as u64))];
    if opening {
        step.push(("phase".to_string(), text("opening")));
    }
    ArtifactReplyV1 { action: action.to_string(), args: object([("requestId", text(request_id)), ("ok", DslValue::Bool(true)), ("progress", DslValue::Object(step))]) }
}

/// 🛂️ Answers one request of `owner`, handing every answer to `reply` at once; `reply` answers `false` once the requester
/// is gone and `cancelled` says whether it withdrew the request of that key. A request that cannot be decoded has nobody
/// to answer and yields no reply; a withdrawn read or description answers nothing.
pub async fn answer_artifact_request_v1<P: ArtifactAccessPortV1>(payload: &[u8], owner: &str, capabilities: &[String], port: Option<&mut P>, reply: &mut dyn FnMut(ArtifactReplyV1) -> bool, cancelled: &dyn Fn(&str) -> bool) {
    if payload.len() > MAXIMUM_REQUEST_BYTES {
        return;
    }
    let Some(request) = std::str::from_utf8(payload).ok().and_then(|source| semio_framework_pack_json::from_json_str::<DslValue>(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()) else { return };
    let Some((request_id, action, operation)) = decode(&request) else { return };
    let code = |code: &str| ArtifactRefusalV1 { code: code.to_string(), reason: None };
    let needed = capability(&operation, request.get("op").and_then(DslValue::as_str).unwrap_or_default());
    if !capabilities.iter().any(|held| held == needed) {
        reply(refused(request_id, action, code("capability")));
        return;
    }
    let Some(port) = port else {
        reply(refused(request_id, action, code("unavailable")));
        return;
    };
    let key = |id: &str| format!("{owner}\u{0}{id}");
    let own = key(request_id);
    let gone = std::cell::Cell::new(false);
    let withdrawn = || gone.get() || cancelled(&own);
    let mut send = |answer: ArtifactReplyV1| {
        if !reply(answer) {
            gone.set(true);
        }
    };
    let outcome = match operation {
        Operation::Kinds => port.kinds().await,
        Operation::List(space_id) => port.list(space_id).await,
        Operation::Stop(target) => {
            port.stop(&key(target)).await;
            Ok(DslValue::Null)
        }
        Operation::Describe(artifact, kind, progress) => {
            let mut opening = || if progress { send(progressed(request_id, action, 0, 1, true)) };
            let described = port.describe(artifact, kind, ArtifactControlV1 { opening: &mut opening, cancelled: &withdrawn }).await;
            if withdrawn() {
                return;
            }
            described
        }
        Operation::Read(artifact, watch, progress) => {
            port.stop(&own).await;
            let mut opening = || if progress { send(progressed(request_id, action, 0, 1, true)) };
            let watch = watch.then_some(ArtifactWatchRequestV1 { key: &own, action, request_id });
            let read = port.read(artifact, watch, ArtifactControlV1 { opening: &mut opening, cancelled: &withdrawn }).await;
            if withdrawn() {
                port.stop(&own).await;
                return;
            }
            read
        }
        Operation::Write(writes, progress) => {
            let mut permitted = Vec::new();
            let mut denied = Vec::new();
            for write in writes {
                if port.may_write(write).await {
                    permitted.push(write.clone());
                } else {
                    denied.push(object([("mutationId", write.get("mutationId").cloned().unwrap_or(DslValue::Null)), ("code", text("missing-right"))]));
                }
            }
            let mut answers = Vec::new();
            port.begin_writes(&permitted).await;
            for write in &permitted {
                if withdrawn() {
                    break;
                }
                let done = answers.len();
                let mut opening = || if progress { send(progressed(request_id, action, done, permitted.len(), true)) };
                let Some(answer) = port.write(write, ArtifactControlV1 { opening: &mut opening, cancelled: &withdrawn }).await else { break };
                answers.push(answer);
                if progress {
                    send(progressed(request_id, action, answers.len(), permitted.len(), false));
                }
            }
            port.end_writes().await;
            answers.append(&mut denied);
            Ok(DslValue::Array(answers))
        }
    };
    send(match outcome {
        Ok(value) => artifact_succeeded_v1(request_id, action, value),
        Err(refusal) => refused(request_id, action, refusal),
    });
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

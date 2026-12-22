//! 🧭️ Puts the sorted keys of a parsed record into the key order the TypeScript twin emits, so the facts stay byte-identical.

use semio_framework_io_ordered_json::Json;
use serde_json::Value;

/// 📐️ The key order of a record: a plain value, an object with its keys in order, or a list of one shape.
pub enum Shape { Leaf, Obj(&'static [(&'static str, Shape)]), List(&'static Shape) }

fn number(value: &Value) -> Json {
    match value.as_f64() {
        Some(float) if value.as_i64().is_none() && float.is_finite() && float.fract() == 0.0 && float.abs() < 9e15 => Json::Int(float as i64),
        _ => Json::from_value(value),
    }
}

/// 🧭️ The value with every object of the shape in the shape's key order; keys the shape does not name follow in their own order.
pub fn arrange(value: &Value, shape: &Shape) -> Json {
    match (value, shape) {
        (Value::Object(map), Shape::Obj(keys)) => {
            let mut rows: Vec<(String, Json)> = keys.iter().filter_map(|(key, inner)| map.get(*key).map(|found| ((*key).to_owned(), arrange(found, inner)))).collect();
            rows.extend(map.iter().filter(|(key, _)| !keys.iter().any(|(name, _)| name == key)).map(|(key, found)| (key.clone(), Json::from_value(found))));
            Json::Obj(rows)
        }
        (Value::Array(items), Shape::List(inner)) => Json::Arr(items.iter().map(|item| arrange(item, inner)).collect()),
        (Value::Number(_), _) => number(value),
        (Value::Array(items), _) => Json::Arr(items.iter().map(|item| arrange(item, &Shape::Leaf)).collect()),
        _ => Json::from_value(value),
    }
}

pub const ROW: Shape = Shape::Obj(&[
    ("origin", Shape::Leaf), ("platform", Shape::Leaf), ("liveness", Shape::Leaf), ("recorded", Shape::Leaf), ("stage", Shape::Leaf),
    ("stageIndex", Shape::Leaf), ("stageCount", Shape::Leaf), ("attempts", Shape::Leaf), ("recordAgeSeconds", Shape::Leaf), ("recordUpdatedMs", Shape::Leaf), ("heartbeatAgeSeconds", Shape::Leaf),
    ("refusal", Shape::Obj(&[("code", Shape::Leaf), ("en", Shape::Leaf), ("de", Shape::Leaf)])),
    ("fault", Shape::Leaf), ("recent", RECENT),
    ("degraded", Shape::Obj(&[("stage", Shape::Leaf), ("capabilitiesWithheld", Shape::Leaf)])),
    ("serving", Shape::Obj(&[("serves", Shape::Leaf), ("reason", Shape::Leaf), ("detail", Shape::Leaf), ("en", Shape::Leaf), ("de", Shape::Leaf)])),
]);

pub const RECENT: Shape = Shape::Obj(&[("hours", Shape::Leaf), ("ok", Shape::Leaf), ("failed", Shape::Leaf), ("stalled", Shape::Leaf), ("timedOut", Shape::Leaf), ("seconds", Shape::Leaf)]);

pub const DETAILS: Shape = Shape::Obj(&[
    ("access", Shape::Leaf),
    ("collect", Shape::Obj(&[("id", Shape::Leaf), ("ageSeconds", Shape::Leaf), ("state", Shape::Leaf), ("bytes", Shape::Leaf), ("dryRun", Shape::Leaf)])),
    ("crashLoops", Shape::Leaf),
    ("disk", Shape::Obj(&[("ageSeconds", Shape::Leaf), ("freeBytes", Shape::Leaf), ("totalBytes", Shape::Leaf), ("imagesBytes", Shape::Leaf), ("ticketOutputBytes", Shape::Leaf),
        ("largest", Shape::Obj(&[("name", Shape::Leaf), ("bytes", Shape::Leaf)]))])),
    ("heals", Shape::Leaf),
    ("hostName", Shape::Obj(&[("state", Shape::Leaf), ("label", Shape::Leaf), ("others", Shape::Leaf)])),
    ("mapping", Shape::Obj(&[("taken", Shape::Leaf), ("waiting", Shape::Leaf), ("step", Shape::Leaf), ("longestWaitedSeconds", Shape::Leaf), ("holderKind", Shape::Leaf), ("holderPid", Shape::Leaf),
        ("holderCommand", Shape::Leaf), ("holderSeconds", Shape::Leaf), ("queued", Shape::Leaf), ("sharedGrants", Shape::Leaf), ("sharedWaitedSeconds", Shape::Leaf),
        ("sharedLongestSeconds", Shape::Leaf), ("exclusiveHeldSeconds", Shape::Leaf), ("ageSeconds", Shape::Leaf)])),
]);

pub const MEMORY: Shape = Shape::Obj(&[
    ("origin", Shape::Leaf), ("ageSeconds", Shape::Leaf), ("absent", Shape::Leaf), ("mode", Shape::Leaf), ("level", Shape::Leaf), ("hold", Shape::Leaf),
    ("guardMegabytes", Shape::Leaf), ("dangerMegabytes", Shape::Leaf), ("availableMegabytes", Shape::Leaf), ("totalMegabytes", Shape::Leaf), ("swapUsedMegabytes", Shape::Leaf),
    ("swapOutMegabytesPerSecond", Shape::Leaf), ("compressedMegabytes", Shape::Leaf), ("pressure", Shape::Leaf), ("subjects", Shape::Leaf), ("subjectMegabytes", Shape::Leaf),
    ("suspended", Shape::Leaf), ("counters", Shape::Obj(&[("suspended", Shape::Leaf), ("resumed", Shape::Leaf), ("cancelled", Shape::Leaf)])),
    ("lastAlarm", Shape::Obj(&[("atMs", Shape::Leaf), ("action", Shape::Leaf), ("kind", Shape::Leaf), ("pid", Shape::Leaf), ("owner", Shape::Leaf), ("megabytes", Shape::Leaf),
        ("text", Shape::Obj(&[("en", Shape::Leaf), ("de", Shape::Leaf)]))])),
    ("overhead", Shape::Obj(&[("tickMillisecondsP95", Shape::Leaf), ("cpuBasisPoints", Shape::Leaf), ("residentMegabytes", Shape::Leaf)])),
]);

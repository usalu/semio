//! 📣️ The blobs one origin cannot read and asks the fleet to put back: the record `origins/<origin>/wants.json` of the store, twin of the TypeScript client.
//! @see ./🧬️schema/🔣️.json

use semio_framework_replica_journal::{hlc::is_origin, store::{list_origins, replace_origin_file, store_paths}, Error};
use serde_json::Value;
use std::{fs, path::Path, sync::LazyLock};

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json")).expect("blobs schema")["definitions"].clone());

const FILE_NAME: &str = "wants.json";

/// 🔢️ How many wants one record carries.
pub fn wants_limit() -> usize { DEFINITIONS["Wants"]["properties"]["wants"]["maxItems"].as_u64().expect("wants limit") as usize }

/// 🧺️ How many hashes a replica holds as wanted before source wants displace Git wants.
pub fn wants_queue_limit() -> usize { DEFINITIONS["WantQueue"]["const"]["queueLimit"].as_u64().expect("want queue limit") as usize }

/// 🙋️ One blob an origin cannot read and the path whose entry needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want { pub sha256: String, pub path: String }

/// 📣️ The wants record of one origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wants { pub origin_id: String, pub wall_ms: u64, pub wants: Vec<Want> }

fn is_hex64(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn keys(value: &serde_json::Map<String, Value>) -> String { let mut names: Vec<&str> = value.keys().map(String::as_str).collect(); names.sort_unstable(); names.join(",") }

/// 🔎️ Parses a value as a closed wants record; `None` when it is not one.
pub fn valid_wants(value: &Value) -> Option<Wants> {
    let record = value.as_object()?;
    if keys(record) != "originId,version,wallMs,wants" || record["version"].as_u64() != Some(1) { return None; }
    let origin_id = record["originId"].as_str().filter(|origin| is_origin(origin))?;
    let wall_ms = record["wallMs"].as_u64()?;
    let items = record["wants"].as_array().filter(|items| items.len() <= wants_limit())?;
    let wants = items.iter().map(|item| {
        let item = item.as_object().filter(|item| keys(item) == "path,sha256")?;
        let (sha256, path) = (item["sha256"].as_str().filter(|sha| is_hex64(sha))?, item["path"].as_str()?);
        let units = path.encode_utf16().count();
        (1..=4096).contains(&units).then(|| Want { sha256: sha256.to_owned(), path: path.to_owned() })
    }).collect::<Option<Vec<_>>>()?;
    Some(Wants { origin_id: origin_id.to_owned(), wall_ms, wants })
}

fn encode(record: &Wants) -> String {
    let text = |value: &str| serde_json::to_string(value).expect("string");
    let wants = record.wants.iter().map(|want| format!("{{\"sha256\":{},\"path\":{}}}", text(&want.sha256), text(&want.path))).collect::<Vec<_>>().join(",");
    format!("{{\"version\":1,\"originId\":{},\"wallMs\":{},\"wants\":[{}]}}", text(&record.origin_id), record.wall_ms, wants)
}

/// ✍️ Writes the wants of the own origin atomically.
pub fn write_wants(store: &Path, record: &Wants) -> Result<(), Error> {
    let text = encode(record);
    let reread = serde_json::from_str::<Value>(&text).ok().and_then(|value| valid_wants(&value));
    if reread.as_ref() != Some(record) { return Err(Error::Refused("blob wants", record.origin_id.clone())); }
    replace_origin_file(store, &record.origin_id, FILE_NAME, &text)
}

/// 📖️ Reads the wants of one origin; `None` when there are none or the file is not a closed record of that origin.
pub fn read_wants(store: &Path, origin: &str) -> Option<Wants> {
    let value = serde_json::from_str::<Value>(&fs::read_to_string(store_paths(store).origins.join(origin).join(FILE_NAME)).ok()?).ok()?;
    valid_wants(&value).filter(|record| record.origin_id == origin)
}

/// 🧺️ The non-empty wants of every origin except `except`, in the order of the origin ids.
pub fn read_others_wants(store: &Path, except: &str) -> Vec<Wants> {
    let mut origins = list_origins(store).unwrap_or_default();
    origins.sort();
    origins.iter().filter(|origin| *origin != except).filter_map(|origin| read_wants(store, origin)).filter(|record| !record.wants.is_empty()).collect()
}

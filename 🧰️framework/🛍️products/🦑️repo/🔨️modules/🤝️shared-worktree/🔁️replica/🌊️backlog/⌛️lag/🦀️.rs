//! ⌛️ Determines canonical replica lag from attested cursors, flat heads and published journal ranges.

use super::{model, tail::{self, Range}};
use semio_framework_repo_dashboard_fleet::store::origin_names;
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, read_dir, symlink_metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, mpsc};

static JOURNAL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../📒️journal/🧬️schema/🔣️.json")).expect("journal schema"));
static ATTEST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🩺️attest/🧬️schema/🔣️.json")).expect("attestation schema"));
static TOPOLOGY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🗺️topology/🔣️.json")).expect("fleet topology"));
static SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = ATTEST.clone();
    schema["$ref"] = "#/definitions/Attestation".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("closed attestation schema")
});

type Position = (u64, u64);
type Cursors = BTreeMap<String, Position>;
struct Head { source: String, position: Position, events: u64 }

fn integer(value: &JsonValue) -> u64 { value.as_f64().expect("validated attestation count") as u64 }

struct Attestation { cursors: Cursors, document: String, older: bool, wall: u64, sync: bool }

/// 🗳️ Whether an origin still holds its backlog against the fleet: its attestation is fresh (`stale_ms`, the `replica.compaction.staleHours` of the topology the compaction retires the journal by) and has synchronisation on, so a machine that left the roster and is offline presses nobody, exactly as `readHoldersV1` of the compaction decides it.
fn holds(wall: u64, sync: bool, now: u64, stale_ms: f64) -> bool { sync && (now as f64 - wall as f64) <= stale_ms }

fn stale_ms() -> f64 { TOPOLOGY["replica"]["compaction"]["staleHours"].as_f64().expect("compaction stale hours") * 3_600_000.0 }

fn wall_clock() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.as_millis() as u64) }

fn facts(document: &str) -> (u64, bool) {
    let value: Value = serde_json::from_str(document).unwrap_or(Value::Null);
    (value["wallMs"].as_u64().unwrap_or(0), value["sync"].as_bool().unwrap_or(true))
}

fn bounds() -> &'static Value { &super::super::SCHEMA["definitions"]["NativeReplicaLagPolicy"]["const"] }

fn closed_cursors(document: &str, origin: &str) -> Option<Cursors> {
    let (closed, _) = SCHEMA.validate_document_with_control(document, &ValidationControl::default()).ok()?;
    if closed["originId"].as_str() != Some(origin) { return None; }
    let cursors = closed["cursors"].as_object()?.iter()
        .map(|(origin, cursor)| (origin.to_owned(), (integer(&cursor["segment"]), integer(&cursor["bytes"])))).collect();
    Some(cursors)
}

fn attestation(path: &Path, origin: &str) -> io::Result<Option<Attestation>> {
    let file = path.join(origin).join("attest.json");
    let limit = bounds()["maximumAttestationBytes"].as_u64().expect("replica attestation limit");
    let regular = match symlink_metadata(&file) {
        Ok(metadata) => metadata.is_file() && metadata.len() <= limit,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };
    if !regular { return Ok(None); }
    let stamp = symlink_metadata(&file).ok().map(|metadata| (metadata.len(), model::nanos(&metadata)));
    let key = format!("attestation\u{1f}{}", file.display());
    if let Some(known) = stamp.and_then(|(size, modified)| model::blob(&key, size, modified)).and_then(|row| recalled(&row)) { return Ok(Some(known)); }
    let found = read_attestation(&file, origin, limit)?;
    if let (Some((size, modified)), Some(found)) = (stamp, &found) { model::remember_blob(&key, size, modified, json!({"wall": found.wall, "sync": found.sync, "cursors": found.cursors.iter().map(|(origin, (segment, bytes))| (origin.clone(), json!([segment, bytes]))).collect::<serde_json::Map<_, _>>(), "document": found.document, "older": found.older})); }
    Ok(found)
}

fn recalled(row: &Value) -> Option<Attestation> {
    let cursors = row["cursors"].as_object()?.iter().map(|(origin, cursor)| Some((origin.clone(), (cursor[0].as_u64()?, cursor[1].as_u64()?)))).collect::<Option<Cursors>>()?;
    Some(Attestation { cursors, document: row["document"].as_str()?.to_owned(), older: row["older"].as_bool()?, wall: row["wall"].as_u64()?, sync: row["sync"].as_bool()? })
}

fn read_attestation(file: &Path, origin: &str, limit: u64) -> io::Result<Option<Attestation>> {
    let mut bytes = Vec::new();
    match File::open(file).and_then(|input| input.take(limit+1).read_to_end(&mut bytes)) {
        Ok(_) => {},
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    if bytes.len() as u64 > limit { return Ok(None); }
    let Ok(raw) = String::from_utf8(bytes) else { return Ok(None) };
    if let Some(cursors) = closed_cursors(&raw, origin) {
        let (wall, sync) = facts(&raw);
        return Ok(Some(Attestation { cursors, document: raw, older: false, wall, sync }));
    }
    let Ok(mut doc) = serde_json::from_str::<Value>(&raw) else { return Ok(None) };
    if doc["originId"] != origin || doc.get("guards").is_some() { return Ok(None); }
    let Some(record) = doc.as_object_mut() else { return Ok(None) };
    record.insert("guards".into(), Value::Null);
    record.entry("latency").or_insert_with(|| ATTEST["definitions"]["UnobservedLatency"]["const"].clone());
    let document = doc.to_string();
    let (wall, sync) = facts(&document);
    Ok(closed_cursors(&document, origin).map(|cursors| Attestation { cursors, document, older: true, wall, sync }))
}

fn physical_head(store: &semio_framework_filesystem_workspace::Workspace, origin: &str) -> io::Result<Option<Value>> {
    static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        let definitions = &JOURNAL["definitions"];
        let schema = json!({"$ref":"#/definitions/Head","definitions":{
            "Head":definitions["Head"],"Count":definitions["Count"],"Hlc":definitions["Hlc"]
        }});
        OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("closed journal head schema")
    });
    let maximum = JOURNAL["definitions"]["CurrentHeadPolicy"]["const"]["maximumBytes"].as_u64().unwrap() as usize;
    let Some(bytes) = store.read_opened_record(&format!("v1/origins/{origin}/head.json"), maximum, &|| false).map_err(io::Error::other)? else { return Ok(None); };
    let text = String::from_utf8_lossy(&bytes);
    VALIDATOR.validate_document_with_control(&text, &ValidationControl::default())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid published head"))?;
    serde_json::from_str(&text).map(Some).map_err(io::Error::other)
}

pub(crate) fn read_published_heads(root: PathBuf, input: impl Read) -> io::Result<Value> {
    read_published_heads_with_definitions(root, input, &super::super::SCHEMA["definitions"])
}

fn read_published_heads_with_definitions(root: PathBuf, input: impl Read, definitions: &Value) -> io::Result<Value> {
    let invalid_schema = |field: &str| io::Error::new(io::ErrorKind::InvalidData, format!("invalid replica head runtime schema: {field}"));
    let maximum = definitions["NativeReplicaHeadPolicy"]["const"]["maximumInputBytes"].as_u64()
        .and_then(|value| value.checked_add(1)).ok_or_else(|| invalid_schema("NativeReplicaHeadPolicy.maximumInputBytes"))?;
    let max_items = definitions["NativeReplicaHeadRequest"]["maxItems"].as_u64()
        .ok_or_else(|| invalid_schema("NativeReplicaHeadRequest.maxItems"))?;
    let mut bytes = Vec::new();
    input.take(maximum).read_to_end(&mut bytes)?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "invalid published head request");
    if bytes.len() as u64 >= maximum { return Err(invalid()); }
    let origins: Vec<String> = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if origins.len() as u64 > max_items
        || origins.iter().any(|name| !super::origin(name))
        || origins.iter().collect::<BTreeSet<_>>().len() != origins.len() { return Err(invalid()); }
    let observed = (|| {
        let mut heads = BTreeMap::new();
        if origins.is_empty() { return Ok::<_, io::Error>(heads); }
        let store = semio_framework_filesystem_workspace::Workspace::new(&root).map_err(io::Error::other)?;
        let parallel = JOURNAL["definitions"]["CurrentHeadPolicy"]["const"]["parallelOrigins"].as_u64().unwrap() as usize;
        for row in semio_framework_repo_dashboard_fleet::store::read_parallel(origins, parallel, move |origin| {
            physical_head(&store, origin).map(|head| head.map(|head| (origin.clone(), head)))
        }) {
            if let Some((origin, head)) = row? { heads.insert(origin, head); }
        }
        Ok(heads)
    })();
    Ok(observed.map_or_else(|_| json!({"type":"declined"}), |heads| json!({"type":"heads","heads":heads})))
}

fn flat_head(name: &str) -> Option<Head> {
    let mut fields = name.split('_');
    let source = fields.next().filter(|value| super::origin(value))?.to_owned();
    let mut count = || {
        let raw = fields.next()?;
        if raw.len() > 16 || !raw.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        raw.parse::<u64>().ok().filter(|value| *value <= 9_007_199_254_740_991)
    };
    let position = (count()?, count()?);
    let events = count()?;
    (fields.next().is_some_and(|clock| tail::clock(&Value::String(clock.into()))) && fields.next().is_none()).then_some(Head {source, position, events})
}

fn heads(base: &Path) -> io::Result<Vec<Head>> {
    let directory = base.with_file_name("heads");
    let stamp = symlink_metadata(&directory).ok().map(|metadata| model::nanos(&metadata));
    let key = format!("heads\u{1f}{}", directory.display());
    if let Some(rows) = stamp.and_then(|modified| model::blob(&key, 0, modified)).and_then(|row| row.as_array().and_then(|rows| rows.iter().map(|row| Some(Head { source: row[0].as_str()?.to_owned(), position: (row[1].as_u64()?, row[2].as_u64()?), events: row[3].as_u64()? })).collect::<Option<Vec<_>>>())) { return Ok(rows); }
    let rows = list_heads(&directory)?;
    if let Some(modified) = stamp { model::remember_blob(&key, 0, modified, json!(rows.iter().map(|row| json!([row.source, row.position.0, row.position.1, row.events])).collect::<Vec<_>>())); }
    Ok(rows)
}

fn list_heads(directory: &Path) -> io::Result<Vec<Head>> {
    let entries = match read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::NotADirectory) => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows: Vec<Head> = Vec::new();
    for (count, entry) in entries.enumerate() {
        if count == super::limit("maximumEntries") { return Err(io::Error::other("flat head inventory exceeds bound")); }
        let Some(head) = entry?.file_name().to_str().and_then(flat_head) else { continue };
        if let Some(old) = index.get(&head.source) {
            if head.position > rows[*old].position { rows[*old] = head; }
        } else {
            index.insert(head.source.clone(), rows.len());
            rows.push(head);
        }
    }
    Ok(rows)
}

fn estimate(origin: &str, cursors: &Cursors, heads: &[Head], capacity: f64) -> f64 {
    heads.iter().filter(|row| row.source != origin).map(|row| {
        let ((segment, bytes), events) = (row.position, row.events as f64);
        let Some(&(cursor, consumed)) = cursors.get(&row.source) else { return segment as f64 * capacity + events; };
        if (cursor, consumed) >= (segment, bytes) { return 0.0; }
        if cursor == segment { return events - (events * consumed as f64 / bytes.max(1) as f64).floor(); }
        (segment - cursor) as f64 * capacity + events
    }).sum()
}

fn observe(base: &Path, share: bool, workspace: Option<&Path>, send: &mpsc::Sender<Value>) -> io::Result<()> {
    let base_for_heads = base.to_owned();
    let reading = std::thread::spawn(move || heads(&base_for_heads));
    let (origins, complete) = match origin_names(base, super::limit("maximumEntries"), super::origin) {
        Ok(rows) => rows,
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), true),
        Err(error) => return Err(error),
    };
    if !complete || origins.len() > super::limit("maximumOrigins") { return Err(io::Error::other("attested origin inventory exceeds bound")); }
    let disconnected = || io::Error::other("replica lag reader disconnected");
    if share { send.send(json!({"type":"attestation-origins","origins":origins})).map_err(|_| disconnected())?; }
    let directory = base.to_owned();
    let mut budget = bounds()["maximumSharedAttestationBytes"].as_u64().expect("shared attestation limit") as usize;
    let maximum_document = bounds()["maximumAttestationBytes"].as_u64().expect("attestation limit") as usize;
    let mut sharing = share;
    let (mut rows, now, stale) = (Vec::new(), wall_clock(), stale_ms());
    for result in super::super::read_parallel(origins, super::limit("parallelism"), move |origin| {
        attestation(&directory, origin).map(|row| row.map(|row| (origin.clone(), row)))
    }) {
        let Some((origin, doc)) = result? else { continue };
        if sharing {
            if doc.document.len() > budget || doc.document.len() > maximum_document { sharing = false; }
            else {
                budget -= doc.document.len();
                let digest = semio_framework_hash::sha256_hex(doc.document.as_bytes());
                send.send(json!({"type":"attestation","origin":origin,"document":doc.document,"digest":digest,"older":doc.older})).map_err(|_| disconnected())?;
            }
        }
        if holds(doc.wall, doc.sync, now, stale) { rows.push((origin,doc.cursors)); }
    }
    if share { send.send(json!({"type":"attestations-complete","complete":sharing})).map_err(|_| disconnected())?; }
    let heads = reading.join().map_err(|_| io::Error::other("flat head reader stopped"))??;
    let capacity = JOURNAL["definitions"]["SegmentPolicy"]["const"]["maximumEvents"].as_f64().expect("segment events");
    let mut behind: Vec<_> = rows.into_iter().map(|(origin, cursors)| (estimate(&origin, &cursors, &heads, capacity), origin, cursors)).collect();
    behind.sort_by(|left, right| right.0.total_cmp(&left.0).then(left.1.cmp(&right.1)));
    let counts: Vec<_> = behind.iter().map(|(events, origin, _)| json!({"origin":origin,"events":*events})).collect();
    send.send(json!({"type":"behind","rows":counts})).map_err(|_| io::Error::other("replica lag reader disconnected"))?;
    let budget = &super::WATCH["definitions"]["Policy"]["const"]["backlog"];
    let threshold = budget["maximumBehindEvents"].as_f64().expect("watch backlog threshold");
    let Some((_, worst, cursors)) = behind.first().filter(|(events, _, _)| *events > threshold) else { return Ok(()); };
    let local = workspace.and_then(|path| tail::witness_directory(path,base,"lw"));
    let ranges = heads.into_iter().filter(|row| row.source != *worst).map(|row| Range {start:cursors.get(&row.source).copied().unwrap_or_default(),head:row.position,origin:row.source});
    tail::ordered_tail(base, ranges, budget["tailEvents"].as_u64().expect("watch backlog tail events"), local.as_deref(), send)
}

pub(crate) fn collect(base: PathBuf, share: bool, workspace: Option<PathBuf>, send: mpsc::Sender<Value>) -> io::Result<()> {
    let result = observe(&base, share, workspace.as_deref(), &send);
    let _ = model::save(super::limit("maximumModelBytes"));
    if let Err(error) = &result { let _ = send.send(json!({"type":"error","message":error.to_string()})); }
    let _ = send.send(json!({"type":"complete","complete":result.is_ok()}));
    Ok(())
}

#[cfg(test)]
mod holder_tests {
    use super::*;

    #[test]
    fn holders_follow_the_shared_fixture_and_the_topology() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🫀️holders.json")).unwrap();
        assert_eq!(fixture["staleHours"].as_f64().unwrap() * 3_600_000.0, stale_ms());
        let now = fixture["nowMs"].as_u64().unwrap();
        for row in fixture["attestations"].as_array().unwrap() {
            let wall = (now as i64 - row["ageMs"].as_i64().unwrap()) as u64;
            assert_eq!(holds(wall, row["sync"].as_bool().unwrap(), now, stale_ms()), row["holds"].as_bool().unwrap(), "{}", row["origin"]);
        }
    }
}

#[cfg(test)]
mod head_policy_tests {
    use super::*;

    #[test]
    fn projected_limits_fail_closed() {
        let fixtures: Value = serde_json::from_str(include_str!("../🧪️tests/📏️head-policy.json")).unwrap();
        for case in fixtures.as_array().unwrap() {
            let result = read_published_heads_with_definitions(PathBuf::new(), &b"[]"[..], &case["definitions"]);
            if let Some(field) = case["error"].as_str() {
                let error = result.unwrap_err();
                assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{}", case["name"]);
                assert!(error.to_string().contains(field), "{}: {error}", case["name"]);
            } else {
                assert_eq!(result.unwrap(), json!({"type":"heads","heads":{}}), "{}", case["name"]);
            }
        }
    }
}

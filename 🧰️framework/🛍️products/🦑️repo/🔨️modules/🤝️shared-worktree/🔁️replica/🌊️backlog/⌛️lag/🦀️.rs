//! ⌛️ Determines canonical replica lag from attested cursors, flat heads and published journal ranges.

use super::tail::{self, Range};
use semio_framework_repo_dashboard_fleet::store::origin_names;
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::{File, read_dir, symlink_metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, mpsc};

static JOURNAL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../📒️journal/🧬️schema/🔣️.json")).expect("journal schema"));
static ATTEST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🩺️attest/🧬️schema/🔣️.json")).expect("attestation schema"));
static SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let mut schema = ATTEST.clone();
    schema["$ref"] = "#/definitions/Attestation".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("closed attestation schema")
});

type Position = (u64, u64);
type Cursors = BTreeMap<String, Position>;
struct Head { source: String, position: Position, events: u64 }

fn integer(value: &JsonValue) -> u64 { value.as_f64().expect("validated attestation count") as u64 }

struct Attestation { cursors: Cursors, document: String, older: bool }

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
    let mut bytes = Vec::new();
    match File::open(file).and_then(|input| input.take(limit+1).read_to_end(&mut bytes)) {
        Ok(_) => {},
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    if bytes.len() as u64 > limit { return Ok(None); }
    let Ok(raw) = String::from_utf8(bytes) else { return Ok(None) };
    if let Some(cursors) = closed_cursors(&raw, origin) {
        return Ok(Some(Attestation { cursors, document: raw, older: false }));
    }
    let Ok(mut doc) = serde_json::from_str::<Value>(&raw) else { return Ok(None) };
    if doc["originId"] != origin || doc.get("guards").is_some() { return Ok(None); }
    let Some(record) = doc.as_object_mut() else { return Ok(None) };
    record.insert("guards".into(), Value::Null);
    record.entry("latency").or_insert_with(|| ATTEST["definitions"]["UnobservedLatency"]["const"].clone());
    let document = doc.to_string();
    Ok(closed_cursors(&document, origin).map(|cursors| Attestation { cursors, document, older: true }))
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
    let mut rows = Vec::new();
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
        rows.push((origin,doc.cursors));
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

pub(in super::super) fn collect(base: PathBuf, share: bool, workspace: Option<PathBuf>, send: mpsc::Sender<Value>) -> io::Result<()> {
    let result = observe(&base, share, workspace.as_deref(), &send);
    if let Err(error) = &result { let _ = send.send(json!({"type":"error","message":error.to_string()})); }
    let _ = send.send(json!({"type":"complete","complete":result.is_ok()}));
    Ok(())
}

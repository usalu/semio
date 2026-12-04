//! 📜️ Reads paths in the published journal extent for replica backlog attribution.

use semio_framework_repo_dashboard_fleet::{journal_span::{visit_span, Witness}, physical_observations::descriptor_stamp};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::fs::{File, symlink_metadata};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, mpsc};

static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("NativeReplicaTailRequest"));
static GAP_REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("NativeReplicaGapRequest"));
static ATTEST: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🩺️attest/🧬️schema/🔣️.json")).expect("attestation schema"));

type Position = (u64, u64);

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let definitions = &super::super::SCHEMA["definitions"];
    let schema = json!({"$ref":format!("#/definitions/{definition}"),"definitions":{
        (definition):definitions[definition],
        "NativeReplicaTailPosition":definitions["NativeReplicaTailPosition"],
    }});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native replica range schema")
}

fn bounds() -> &'static Value {
    &super::super::SCHEMA["definitions"]["NativeReplicaTailPolicy"]["const"]
}

fn invalid(message: impl Into<String>) -> io::Error { io::Error::other(message.into()) }

fn position(value: &Value) -> (u64, u64) {
    let count = |key| value[key].as_f64().expect("validated count") as u64;
    (count("segment"), count("bytes"))
}

fn digest(text: &Value) -> bool {
    text.as_str().is_some_and(|text| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))
}

pub(super) fn clock(text: &Value) -> bool {
    let Some(text) = text.as_str() else { return false };
    text.get(..13).is_some_and(|millis| millis.bytes().all(|byte| byte.is_ascii_digit()))
        && text.as_bytes().get(13) == Some(&b'-')
        && text.get(14..20).is_some_and(|count| count.bytes().all(|byte| byte.is_ascii_digit()))
        && text.as_bytes().get(20) == Some(&b'-')
        && text.get(21..).is_some_and(super::origin)
}

fn event_path(event: &Value) -> Option<&str> {
    let row = event.as_object()?;
    let path = row.get("path")?.as_str()?;
    let base = row.get("base")?;
    if event["version"].as_f64() != Some(1.0) || !clock(&event["hlc"]) || (!base.is_null() && !digest(base))
        || path.chars().count() > super::limit("maximumPathBytes") || path.contains(['\\', '\0']) || path.split('/').any(str::is_empty) { return None; }
    let valid = match event["operation"].as_str()? {
        "put" => row.len() == 8 && digest(&event["sha256"]) && event["executable"].is_boolean()
            && event["bytes"].as_f64().is_some_and(|bytes| (0.0..=9_007_199_254_740_991.0).contains(&bytes) && bytes.fract() == 0.0),
        "delete" => row.len() == 5,
        "link" => row.len() == 6 && event["target"].as_str().is_some_and(|target| !target.is_empty() && target.chars().count() <= 4096),
        _ => false,
    };
    valid.then_some(path)
}

fn parse_event(line: &[u8], name: &str, origin: &str, byte: u64) -> io::Result<(String,u64)> {
    let event: Value = serde_json::from_str(&String::from_utf8_lossy(line)).map_err(|error|
        invalid(format!("Fleet segment {name} of {origin} is corrupt at byte {byte}: {error}")))?;
    if let Some(path) = event_path(&event) {
        let millis = event["hlc"].as_str().expect("validated clock")[..13].parse().expect("validated clock milliseconds");
        return Ok((path.into(),millis));
    }
    if let Some(version) = event.get("version").filter(|version| version.as_f64() != Some(1.0)) {
        let version = version.as_str().map_or_else(|| version.to_string(), str::to_owned);
        return Err(invalid(format!("Fleet segment {name} of {origin} holds an unsupported event version {version} at byte {byte}: this daemon cannot read it and waits for newer code")));
    }
    Err(invalid(format!("Fleet segment {name} of {origin} is corrupt at byte {byte}: Closed fleet event required")))
}

struct Output {
    send: mpsc::SyncSender<io::Result<Vec<String>>>,
    paths: Vec<String>,
    remaining: u64,
}

impl Output {
    fn flush(&mut self) -> io::Result<()> {
        if self.paths.is_empty() { return Ok(()); }
        self.send.send(Ok(std::mem::take(&mut self.paths))).map_err(|_| invalid("replica tail reader disconnected"))
    }

    fn append(&mut self, path: String) -> io::Result<()> {
        self.paths.push(path);
        self.remaining -= 1;
        if self.paths.len() as u64 == bounds()["batchPaths"].as_u64().expect("replica tail batch bound") { self.flush()?; }
        Ok(())
    }
}

fn scan(base: &Path, range: &Range, last: u64, mut visit: impl FnMut(String, u64, Position)->io::Result<bool>, mut revisions: Option<&mut Vec<String>>) -> io::Result<Position> {
    let Range { origin, start, head } = range;
    if start >= head { return Ok(*start); }
    let directory = base.join(origin).join("segments");
    let maximum = super::limit("maximumSegmentBytes") as u64;
    let mut cursor = *start;
    for (index, segment) in (start.0..=last).enumerate() {
        if index == super::limit("maximumSegmentsPerOrigin") { return Err(invalid("replica tail segment count exceeds bound")); }
        let from = if segment == start.0 { start.1 } else { 0 };
        if segment == head.0 && head.1 <= from { cursor = (segment,from); continue; }
        let name = format!("{segment:012}.jsonl");
        let path = directory.join(&name);
        let open = || {
            if !symlink_metadata(&path)?.is_file() { return Err(invalid("expected a physical file")); }
            File::open(&path)
        };
        let mut file = open().map_err(|error| invalid(format!("Fleet segment {name} of {origin}: {error}")))?;
        let metadata = file.metadata()?;
        let size = metadata.len();
        let end = if segment == head.0 { head.1.min(size) } else { size };
        let length = end.saturating_sub(from);
        if length > maximum { return Err(invalid(format!("Fleet segment {name} of {origin} exceeds the replica tail byte bound"))); }
        file.seek(SeekFrom::Start(from))?;
        let before = revisions.as_ref().and_then(|_| descriptor_stamp(&path,&file,&metadata));
        let mut read = BufReader::with_capacity(super::limit("segmentReadBlockBytes").min(length as usize), (&file).take(length));
        let mut line = Vec::new();
        cursor = (segment,from);
        loop {
            line.clear();
            if read.read_until(b'\n', &mut line)? == 0 { break; }
            if line.pop() != Some(b'\n') { return Ok(cursor); }
            let byte = cursor.1;
            cursor.1 += line.len() as u64 + 1;
            if !line.is_empty() {
                let (path,millis) = parse_event(&line, &name, origin, byte)?;
                if !visit(path,millis,cursor)? { return Ok(cursor); }
            }
        }
        if let Some(revisions) = revisions.as_mut() {
            if let Some(before) = before.filter(|stamp| file.metadata().ok().and_then(|facts| descriptor_stamp(&path,&file,&facts)).as_ref() == Some(stamp)) {
                revisions.push(before);
            }
        }
        if segment == last && last < head.0 { cursor = (segment+1,0); }
    }
    Ok(cursor)
}

pub(super) struct Range { pub origin: String, pub start: Position, pub head: Position }

fn start_range(base: PathBuf, range: Range, remaining: u64, local: Option<PathBuf>, slot: usize) -> mpsc::Receiver<io::Result<Vec<String>>> {
    let (send, receive) = mpsc::sync_channel(2);
    std::thread::spawn(move || {
        let mut output = Output { remaining, paths: Vec::new(), send };
        let read = observed(&base, &range, range.head.0, local.as_deref(), slot, |path,_,_| { output.append(path)?; Ok(output.remaining > 0) });
        if output.flush().is_ok() {
            if let Err(error) = read { let _ = output.send.send(Err(error)); }
        }
    });
    receive
}

pub(super) fn ordered_tail(base: &Path, ranges: impl Iterator<Item=Range>, mut remaining: u64, local: Option<&Path>, send: &mpsc::Sender<Value>) -> io::Result<()> {
    let parallel = bounds()["parallelOrigins"].as_u64().expect("replica tail parallel bound") as usize;
    let ranges: Vec<_> = ranges.collect();
    let mut names: Vec<_> = ranges.iter().map(|range| range.origin.clone()).collect();
    names.sort_unstable();
    let mut ranges = ranges.into_iter().filter(|range| range.start < range.head).map(|range| (names.binary_search(&range.origin).expect("witness scope"), range));
    let mut pending = VecDeque::new();
    loop {
        while pending.len() < parallel {
            let Some((slot, range)) = ranges.next() else { break };
            pending.push_back(start_range(base.to_owned(), range, remaining, local.map(Path::to_owned), slot));
        }
        let Some(next) = pending.pop_front() else { break };
        for chunk in next {
            let mut paths = chunk?;
            paths.truncate(remaining as usize);
            remaining -= paths.len() as u64;
            send.send(json!({"type":"paths","paths":paths})).map_err(|_| invalid("replica tail reader disconnected"))?;
            if remaining == 0 { return Ok(()); }
        }
    }
    Ok(())
}

fn observed(base: &Path, range: &Range, last: u64, local: Option<&Path>, slot: usize, visit: impl FnMut(String, u64, Position)->io::Result<bool>) -> io::Result<Position> {
    let directory = base.join(&range.origin).join("segments");
    let local = local.filter(|_| slot < tail_limit("maximumWitnessSlots"));
    static POLICY: LazyLock<String> = LazyLock::new(|| semio_framework_hash::sha256_hex(include_bytes!("../../../📒️journal/🧬️schema/🔣️.json")));
    let witness = local.map(|path| Witness::new(path,slot,tail_limit("maximumWitnessBytes") as u64,super::limit("maximumSegmentBytes") as u64,
        tail_limit("maximumWitnessSegments") as u64,&POLICY,&directory,range.start,range.head,last));
    visit_span(witness, |visitor,revisions| scan(base, range, last, visitor, revisions), visit)
}

fn tail_limit(name: &str) -> usize { bounds()[name].as_u64().expect("replica tail policy bound") as usize }

pub(super) fn witness_directory(workspace: &Path, base: &Path, name: &str) -> Option<PathBuf> {
    super::super::observation_directory(workspace, base.parent()?.parent()?, name, tail_limit("maximumWitnessSlots"))
}

fn request(input: impl Read, schema: &OwnedJsonSchemaValidator) -> io::Result<Value> {
    let maximum = bounds()["maximumInputBytes"].as_u64().expect("replica range input bound");
    let mut raw = String::new();
    input.take(maximum+1).read_to_string(&mut raw)?;
    if raw.len() as u64 > maximum || schema.validate_json(&raw).is_err() { return Err(invalid("invalid replica range request")); }
    Ok(serde_json::from_str(&raw)?)
}

fn range(row: &Value) -> Range {
    Range { origin:row["origin"].as_str().expect("validated origin").to_owned(), start:position(&row["start"]),head:position(&row["head"]) }
}

pub(in super::super) fn collect_gaps(base: PathBuf, input: impl Read, send: mpsc::Sender<Value>) -> io::Result<()> {
    let request = request(input,&GAP_REQUEST)?;
    let local = request["workspace"].as_str().map(Path::new).filter(|path| path.is_absolute()).and_then(|path| witness_directory(path,&base,"gw"));
    let ranges = request["ranges"].as_array().expect("validated gap ranges").iter().enumerate().map(|(slot,row)| (slot,range(row),position(&row["to"]))).collect();
    let stream = send.clone();
    let limit = &ATTEST["definitions"]["GapReadPolicy"]["const"];
    let batch = bounds()["batchPaths"].as_u64().expect("replica gap batch") as usize;
    for row in super::super::read_parallel(ranges,bounds()["parallelOrigins"].as_u64().expect("replica gap concurrency") as usize,move |(slot,range,to)| {
        let origin = &range.origin;
        let mut remaining = limit["events"].as_u64().expect("replica gap event bound");
        let mut events = Vec::new();
        let available = range.start < *to && *to <= range.head && to.0-range.start.0 < limit["segments"].as_u64().expect("replica gap segment bound")
            && observed(&base,range,to.0,local.as_deref(),*slot,|path,ms,(segment,bytes)| {
                remaining -= 1;
                if (segment,bytes) <= *to { events.push(json!({"path":path,"ms":ms,"end":{"segment":segment,"bytes":bytes}})); }
                if events.len() == batch {
                    stream.send(json!({"type":"events","origin":origin,"events":std::mem::take(&mut events)})).map_err(|_| invalid("replica gap reader disconnected"))?;
                }
                Ok(remaining > 0)
            }).is_ok_and(|cursor| cursor >= *to);
        if available && !events.is_empty() { let _ = stream.send(json!({"type":"events","origin":origin,"events":events})); }
        json!({"type":"window","origin":origin,"available":available})
    }) {
        if send.send(row).is_err() { return Ok(()); }
    }
    let _ = send.send(json!({"type":"complete","complete":true}));
    Ok(())
}

pub(in super::super) fn collect(base: &Path, input: impl Read, send: mpsc::Sender<Value>) -> io::Result<()> {
    let result = (|| {
        let request = request(input,&REQUEST)?;
        let remaining = super::WATCH["definitions"]["Policy"]["const"]["backlog"]["tailEvents"].as_u64().expect("watch backlog tail events");
        let local = request["workspace"].as_str().map(Path::new).filter(|path| path.is_absolute()).and_then(|path| witness_directory(path,base,"lw"));
        let ranges = request["ranges"].as_array().expect("validated ranges").iter().map(range);
        ordered_tail(base, ranges, remaining, local.as_deref(), &send)
    })();
    if let Err(error) = &result { let _ = send.send(json!({"type":"error","message":error.to_string()})); }
    let _ = send.send(json!({"type":"complete","complete":result.is_ok()}));
    Ok(())
}

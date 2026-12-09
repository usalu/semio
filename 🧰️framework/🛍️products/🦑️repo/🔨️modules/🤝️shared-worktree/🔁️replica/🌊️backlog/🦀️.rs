//! 🌊️ Bounded physical ticket activity observations from the published journal.

use semio_framework_repo_dashboard_fleet::journal_observations::{self as cache, Event, Origins, Segment, Segments};
use semio_framework_repo_dashboard_fleet::store::origin_names;
use serde_json::{Value, json};
use std::fs::{self, File, read_dir};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, mpsc};
use std::time::UNIX_EPOCH;

#[path = "🧭️segment-model/🦀️.rs"]
pub(crate) mod model;

#[path = "📜️tail/🦀️.rs"]
pub(crate) mod tail;

#[cfg(test)]
#[path = "🧪️tests/🧭️segment-model/🦀️.rs"]
mod model_tests;

#[path = "⌛️lag/🦀️.rs"]
pub(crate) mod lag;

const WATCH_SCHEMA: &str = include_str!("../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🧬️schema/🔣️.json");
static WATCH: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(WATCH_SCHEMA).expect("watch policy"));

fn limit(key: &str) -> usize {
    super::SCHEMA["definitions"]["NativeBacklogReadPolicy"]["const"][key].as_u64().expect("native backlog limit") as usize
}

fn origin(name: &str) -> bool {
    name.len() <= 40 && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && name.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn segment(name: &str) -> bool {
    name.strip_suffix(".jsonl").is_some_and(|date| date.len() == 12 && date.bytes().all(|byte| byte.is_ascii_digit()))
}

fn interesting(path: &str, extensions: &[Value]) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.rsplit_once('.').is_some_and(|(stem, suffix)| !stem.is_empty() &&
        extensions.iter().filter_map(Value::as_str).any(|extension| suffix.eq_ignore_ascii_case(extension)))
}

fn may_contain_output(line: &[u8], extensions: &[Value]) -> bool {
    if line.contains(&b'\\') { return true; }
    for (index, _) in line.iter().enumerate().filter(|(_, byte)| **byte == b'.') {
        let suffix = &line[index + 1..];
        if extensions.iter().filter_map(Value::as_str).any(|extension| {
            let length = extension.len();
            suffix.get(length) == Some(&b'"') && suffix[..length].eq_ignore_ascii_case(extension.as_bytes())
        }) { return true; }
    }
    false
}

fn read_segment(file: &File, since: u64, extensions: &[Value], output: &mut Vec<Event>) -> io::Result<bool> {
    let bound = limit("maximumSegmentBytes") as u64;
    let mut buffer = BufReader::with_capacity(limit("segmentReadBlockBytes"), file.take(bound + 1));
    let mut consumed = 0;
    let mut line = Vec::new();
    loop {
        line.clear();
        let bytes = buffer.read_until(b'\n', &mut line)? as u64;
        if bytes == 0 { return Ok(true); }
        consumed += bytes;
        if consumed > bound { return Ok(false); }
        if !may_contain_output(&line, extensions) { continue; }
        let Ok(event) = serde_json::from_slice::<Value>(&line) else { continue };
        let Some(path) = event["path"].as_str().filter(|path| interesting(path, extensions)) else { continue };
        if event["operation"] != "put" { continue; }
        let Some(at) = event["hlc"].as_str().and_then(|hlc| hlc.get(..13))
            .and_then(|time| time.parse::<u64>().ok()).filter(|time| *time >= since) else { continue };
        if output.len() >= limit("maximumEventsPerOrigin") || path.len() > limit("maximumPathBytes") { return Ok(false); }
        let bytes = event["bytes"].as_f64().filter(|value| value.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(value)).map(|size| size as u64);
        output.push(Event { path:path.into(), at, bytes });
    }
}

fn cached_segment(
    path: &Path, since: u64, extensions: &[Value], prior: Option<&Segment>, recording: bool, output: &mut Vec<Event>,
) -> io::Result<(bool, Option<Segment>, bool)> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() < since as u128 {
        return Ok((true,None,false));
    }
    if metadata.len() > limit("maximumSegmentBytes") as u64 { return Ok((false,None,false)); }

    #[cfg(windows)]
    let opened = Some(File::open(path)?);
    #[cfg(not(windows))]
    let opened: Option<File> = None;
    let revision = cache::revision(opened.as_ref(), &metadata);
    let start = output.len();
    let remaining = limit("maximumEventsPerOrigin") - start;
    if let Some(record) = prior.filter(|record| Some(&record.revision) == revision.as_ref() && record.since <= since) {
        let mut events = record.events.iter().filter(|row| row.at >= since);
        output.extend(events.by_ref().take(remaining).cloned());
        let complete = events.next().is_none();
        let cache = complete.then(|| Segment { revision: record.revision.clone(), since, events: output[start..].to_vec() });
        return Ok((complete,cache,true));
    }

    let file = match opened { Some(file) => file, None => File::open(path)? };
    let before = cache::revision(Some(&file), &file.metadata()?);
    if revision.is_some() && revision != before { return Ok((false,None,false)); }
    let complete = match read_segment(&file, since, extensions, output) {
        Ok(complete) => complete,
        Err(error) => { output.truncate(start); return Err(error); }
    };
    let handle_after = cache::revision(Some(&file), &file.metadata()?);
    #[cfg(unix)]
    let path_after = fs::symlink_metadata(path).ok().filter(fs::Metadata::is_file).and_then(|facts| cache::revision(None, &facts));
    #[cfg(windows)]
    let path_after = fs::symlink_metadata(path).ok().filter(fs::Metadata::is_file)
        .and_then(|facts| File::open(path).ok().and_then(|file| cache::revision(Some(&file),&facts)));
    #[cfg(not(any(unix,windows)))]
    let path_after = None;
    if before.is_some() && (before != handle_after || before != path_after) {
        output.truncate(start);
        return Ok((false,None,false));
    }
    let record = before.filter(|_|complete && recording).map(|revision| Segment { revision, since, events: output[start..].to_vec() });
    Ok((complete,record,false))
}

struct OriginRead {
    events: Vec<Event>,
    complete: bool,
    scanned: usize,
    reused: usize,
    segments: Segments,
}

fn read_origin(base: &Path, name: &str, since: u64, extensions: &[Value], prior: Option<&Segments>, recording: bool) -> OriginRead {
    let mut found = OriginRead { events: Vec::new(), complete: true, scanned:0, reused:0, segments: Segments::new() };
    let directory = base.join(name).join("segments");
    let entries = match read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) => {
            found.complete = error.kind() == io::ErrorKind::NotFound;
            return found;
        }
    };
    let mut names = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index == limit("maximumSegmentsPerOrigin") { found.complete = false; break; }
        let Ok(entry) = entry else { found.complete = false; continue };
        if let Ok(name) = entry.file_name().into_string() {
            if segment(&name) { names.push(name); }
        }
    }
    names.sort_unstable();
    let tail = names.last().cloned();
    for name in names {
        let prior = prior.filter(|_|tail.as_ref()!=Some(&name)).and_then(|rows| rows.get(&name));
        match cached_segment(&directory.join(&name), since, extensions, prior, recording, &mut found.events) {
            Ok((complete, record, reused)) => {
                found.complete &= complete;
                if let Some(record) = record.filter(|_| found.segments.len() < limit("maximumCachedSegments")) {
                    found.reused += usize::from(reused);
                    found.scanned += usize::from(!reused);
                    found.segments.insert(name, record);
                }
                if !complete && found.events.len() == limit("maximumEventsPerOrigin") { break; }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => found.complete = false,
        }
    }
    found
}

pub(crate) fn collect(base: PathBuf, now: u64, cache_file: Option<PathBuf>, send: mpsc::Sender<Value>) -> io::Result<()> {
    let policy = &WATCH["definitions"]["Policy"]["const"]["toolOutput"];
    let since = now.saturating_sub(policy["lookbackHours"].as_u64().expect("ticket look-back").saturating_mul(3_600_000));
    let extensions = policy["extensions"].as_array().expect("ticket output extensions");
    let source = base.to_str().map(str::to_owned);
    let policy_digest = semio_framework_hash::sha256_hex(WATCH_SCHEMA.as_bytes());
    let prior = Arc::new(cache_file.as_ref().zip(source.as_ref()).map_or_else(Origins::new, |(path,source)|
        cache::load(path, source, &policy_digest, limit("maximumCacheBytes") as u64)));
    let (mut names, listed) = match origin_names(&base, limit("maximumEntries"), origin) {
        Ok(observed) => observed,
        Err(error) if error.kind() == io::ErrorKind::NotFound => (Vec::new(), true),
        Err(error) => return Err(error),
    };
    let mut complete = listed && names.len() <= limit("maximumOrigins");
    names.truncate(limit("maximumOrigins"));
    let mut remaining = limit("maximumEvents");
    let mut cache_remaining = limit("maximumCachedSegments");
    let mut observed = Origins::new();
    let count = cache_file.is_some();
    for (name, mut found) in super::read_parallel(names,limit("parallelism"),move |name| {
        (name.clone(), read_origin(&base, name, since, extensions, prior.get(name), count))
    }) {
        complete &= found.complete && found.events.len() <= remaining;
        found.events.truncate(remaining);
        remaining -= found.events.len();
        let mut frame= json!({"type":"origin","origin":name,"events":found.events});
        if count {
            frame["scannedSegments"] = found.scanned.into();
            frame["reusedSegments"] = found.reused.into();
            if cache_remaining > 0 && !found.segments.is_empty() {
                let segments: Segments = found.segments.into_iter().take(cache_remaining).collect();
                cache_remaining -= segments.len();
                observed.insert(name,segments);
            }
        }
        if send.send(frame).is_err() { return Ok(()); }
    }
    if complete {
        if let Some((path,source)) = cache_file.zip(source) {
            let _ = cache::save(&path, source, policy_digest, observed, limit("maximumCacheBytes"));
        }
    }
    let _ = send.send(json!({"type":"complete","complete":complete}));
    Ok(())
}

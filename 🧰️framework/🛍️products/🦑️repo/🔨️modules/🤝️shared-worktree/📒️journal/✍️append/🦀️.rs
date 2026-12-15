//! ✍️ The append of events to the own journal: validate, fsync one segment at a time, then publish the new head (`head.json` through tmp + rename, then the flat copy).
//! @see ../🧬️schema/🔣️.json `SegmentPolicy`, `StorePolicy`

use super::{check, event::{Event, Head}, hlc, policy, read, segment_events, store, Cancelled, Error};
use std::{fs, io::{Read, Seek, SeekFrom, Write}, path::Path};

/// 🩹️ A segment that was shorter than its head: it was sealed at `bytes` holding `found` complete events and the append went on in the next segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair { pub segment: u64, pub bytes: u64, pub found: u64 }

/// ✍️ Appends events of `origin`; returns the new head. `on_repair` is told about a sealed segment; `cancelled` is polled between segments.
pub fn append_events(store_root: &Path, origin: &str, events: &[Event], on_repair: &mut dyn FnMut(Repair), cancelled: Cancelled<'_>) -> Result<Head, Error> { append_events_marked(store_root, origin, events, &[], on_repair, cancelled) }

/// 🧳️ The line of an event with the change-set mark `(id, size)` it belongs to, if any (twin of `markSetsV1`).
fn marked_line(event: &Event, mark: Option<&(String, u64)>) -> String {
    let line = event.to_line();
    match mark { Some((id, size)) => format!("{},\"set\":{{\"id\":\"{id}\",\"size\":{size}}}}}", line.strip_suffix('}').expect("event line")), None => line }
}

/// ✍️ `append_events` with the change-set marks of the events (one per event, `None` for an unmarked one; fewer marks than events leave the rest unmarked).
pub fn append_events_marked(store_root: &Path, origin: &str, events: &[Event], marks: &[Option<(String, u64)>], on_repair: &mut dyn FnMut(Repair), cancelled: Cancelled<'_>) -> Result<Head, Error> {
    hlc::require_origin(origin)?;
    for (index, event) in events.iter().enumerate() {
        if hlc::parse_hlc(&event.hlc)?.origin != origin { return Err(Error::Refused("event hlc of this origin", event.hlc.clone())); }
        Event::from_value(&serde_json::from_str(&marked_line(event, marks.get(index).and_then(Option::as_ref))).map_err(|error| Error::Refused("event", error.to_string()))?)?;
    }
    let prior = read::read_head(store_root, origin)?;
    if events.is_empty() { return prior.ok_or_else(|| Error::Refused("append of at least one event", origin.to_owned())); }
    let paths = store::store_paths(store_root);
    let directory = paths.origins.join(origin);
    let segments = directory.join("segments");
    store::ensure_directory(store_root, &segments)?;
    let lines: Vec<Vec<u8>> = events.iter().enumerate().map(|(index, event)| format!("{}\n", marked_line(event, marks.get(index).and_then(Option::as_ref))).into_bytes()).collect();
    let (mut segment, mut bytes, mut count, mut stamp, mut index) = prior.as_ref().map_or((0, 0, 0, String::new(), 0), |head| (head.segment, head.bytes, head.events, head.hlc.clone(), 0usize));
    let (segment_bytes, limit) = (policy("segmentBytes"), segment_events());
    while index < lines.len() {
        check(cancelled)?;
        if count >= limit || bytes >= segment_bytes { segment += 1; bytes = 0; count = 0; }
        let mut file = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(segments.join(store::segment_name(segment)))?;
        let current = file.metadata()?.len();
        let mid = bytes > 0 && current >= bytes && { let mut edge = [0u8; 1]; file.seek(SeekFrom::Start(bytes - 1))?; file.read_exact(&mut edge).is_err() || edge[0] != b'\n' };
        if current < bytes || mid {
            let mut kept = vec![0u8; current.min(bytes) as usize];
            file.seek(SeekFrom::Start(0))?;
            file.read_exact(&mut kept)?;
            let complete = kept.iter().rposition(|byte| *byte == b'\n').map_or(0, |at| at + 1);
            if (complete as u64) < current { file.set_len(complete as u64)?; }
            on_repair(Repair { segment, bytes: complete as u64, found: kept[..complete].iter().filter(|byte| **byte == b'\n').count() as u64 });
            segment += 1; bytes = 0; count = 0;
            continue;
        }
        let (mut end, mut length) = (index, 0u64);
        while end < lines.len() && count + ((end - index) as u64) < limit {
            let line = &lines[end];
            if end > index && bytes + length + line.len() as u64 > segment_bytes { break; }
            length += line.len() as u64;
            end += 1;
        }
        if current > bytes { file.set_len(bytes)?; }
        file.seek(SeekFrom::Start(bytes))?;
        file.write_all(&lines[index..end].concat())?;
        file.sync_all()?;
        let size = file.metadata()?.len();
        if size != bytes + length { file.set_len(bytes)?; return Err(Error::Refused("an append of an origin no other writer touches", format!("{}: expected {} bytes, found {size}", store::segment_name(segment), bytes + length))); }
        for event in &events[index..end] { if event.hlc > stamp { stamp = event.hlc.clone(); } }
        bytes += length; count += (end - index) as u64; index = end;
    }
    let head = Head { segment, bytes, events: count, hlc: stamp };
    Head::from_value(&serde_json::from_str(&head.to_json()).map_err(|error| Error::Refused("head", error.to_string()))?)?;
    store::replace_file(store_root, origin, &directory.join("head.json"), &head.to_json())?;
    let _ = read::publish_flat_head(store_root, origin, &head);
    Ok(head)
}

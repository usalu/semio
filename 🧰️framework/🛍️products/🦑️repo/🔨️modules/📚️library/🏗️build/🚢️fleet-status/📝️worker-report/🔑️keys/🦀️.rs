//! 🔑️ Verifies signed scheduler references against their raw CAS bytes and compares unit keys.

use super::{number, object, row_text, watchdog, CONTRACT};
use semio_framework_pack_json::{to_string, Object, Value};
use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, OwnedJsonSchemaValidator};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, Read, Write};
use std::sync::{mpsc, LazyLock};
use std::time::Instant;

static HEADER: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile_value(&CONTRACT["keySamples"]["request"]).expect("native key reference schema")
});
static SAMPLES: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile_value(&CONTRACT["keySamples"]["sample"]).expect("published key sample schema")
});

fn read_length(input: &mut impl Read) -> Option<usize> {
    let mut width = [0; 4];
    input.read_exact(&mut width).ok()?;
    Some(u32::from_be_bytes(width) as usize)
}

fn checked_document(bytes: &[u8], maximum: u64, entries: u64, validator: &OwnedJsonSchemaValidator, cancelled: &dyn Fn()->bool) -> Option<Value> {
    let bounds = JsonBufferBounds { maximum_bytes: maximum as usize, maximum_depth: 4, maximum_entries: entries as usize };
    let value = parse_bounded_buffer(std::str::from_utf8(bytes).ok()?,bounds,cancelled).ok()?;
    validator.validate_value_observing(&value,&Default::default(),cancelled).ok()?;
    Some(value)
}

fn read_samples(mut input: impl Read, hash: fn(&[u8])->String, cancelled: &(dyn Fn()->bool+Sync)) -> Option<Value> {
    let limits = &CONTRACT["keySamples"]["limits"];
    let size = read_length(&mut input)?;
    let header_bound = number(limits,"maximumHeaderBytes");
    if size as u64 > header_bound { return None; }
    let mut bytes = vec![0;size];
    input.read_exact(&mut bytes).ok()?;
    let header_count = number(&CONTRACT["keySamples"]["request"]["properties"]["refs"],"maxItems");
    let header = checked_document(&bytes,header_bound,header_count,&HEADER,cancelled)?;
    let refs = header["refs"].as_array()?;
    let mut by_origin = BTreeSet::new();
    let mut pending = BTreeSet::new();
    for row in refs {
        if !by_origin.insert(row_text(row,"origin")) { return None; }
        pending.insert(row_text(row,"blob"));
    }
    if pending.len() as u64 > number(limits,"maximumBlobs") { return None; }
    let maximum = number(&CONTRACT["keySamples"],"maximumBytes");
    let sample_schema = &CONTRACT["keySamples"]["sample"]["properties"]["samples"];
    let sample_entries = number(sample_schema,"maxItems").max(number(&sample_schema["items"]["properties"]["components"],"maxProperties"));
    let available = std::thread::available_parallelism().map_or(1,std::num::NonZeroUsize::get);
    let parallelism = pending.len().min(number(limits,"validationParallelism") as usize).min(available).max(1);
    let loaded = std::thread::scope(|scope| {
        let (send, results) = mpsc::channel();
        let mut workers = Vec::with_capacity(parallelism);
        for index in (0..parallelism).cycle() {
            if cancelled() { return None; }
            let size = read_length(&mut input)?;
            if size == 0 {
                if input.read(&mut [0]).ok()? != 0 { return None; }
                break;
            }
            if size as u64 > maximum { return None; }
            let mut digest = [0;64];
            input.read_exact(&mut digest).ok()?;
            let expected = pending.take(std::str::from_utf8(&digest).ok()?)?;
            let mut bytes = vec![0;size];
            input.read_exact(&mut bytes).ok()?;
            if workers.len()==index {
                let (submit, jobs) = mpsc::sync_channel::<(String,Vec<u8>)>(1);
                let send = send.clone();
                scope.spawn(move || {
                    for (expected, bytes) in jobs {
                        if cancelled() { break; }
                        if hash(&bytes)==expected {
                            if let Some(sample) = checked_document(&bytes,maximum,sample_entries,&SAMPLES,cancelled) {
                                if send.send((expected,sample)).is_err() { break; }
                            }
                        }
                    }
                });
                workers.push(submit);
            }
            workers[index].send((expected.into(),bytes)).ok()?;
        }
        drop(workers);
        drop(send);
        Some(results.into_iter().collect())
    })?;
    if cancelled() { return None; }
    compare(refs,&loaded,cancelled)
}

struct Group<'a> {
    crate_name: &'a str,
    slot: &'a str,
    rows: BTreeMap<&'a str,&'a Value>,
}

fn aligned_columns<'a>(first: &'a Object, rest: impl Iterator<Item = &'a Value>) -> Option<Vec<&'a str>> {
    let mut differs = vec![false;first.len()];
    for row in rest {
        let next = row["components"].as_object()?;
        if first.len()!=next.len() { return None; }
        for (index,((name,value),(other,compared))) in first.iter().zip(next.iter()).enumerate() {
            if name!=other { return None; }
            differs[index] |= value!=compared;
        }
    }
    Some(first.iter().zip(differs).filter_map(|((name,_),different)|different.then_some(name)).collect())
}

fn changed_components<'a>(group: &Group<'a>) -> Option<Vec<&'a str>> {
    let mut rows = group.rows.values().copied();
    let first = rows.next()?["components"].as_object()?;
    if let Some(differs) = aligned_columns(first,rows) {
        return Some(differs);
    }
    let mut names = HashMap::<&str,(&str,usize,bool)>::new();
    for row in group.rows.values() {
        for (name,digest) in row["components"].as_object()?.iter() {
            let digest = digest.as_str()?;
            let cell = names.entry(name).or_insert((digest,0,false));
            cell.1+=1;
            cell.2 |= cell.0 != digest;
        }
    }
    Some(names.into_iter().filter_map(|(name,(_,seen,differs))|
        (differs||seen!=group.rows.len()).then_some(name)).collect())
}

fn compare(refs: &[Value], loaded: &BTreeMap<String,Value>, cancelled: &dyn Fn()->bool) -> Option<Value> {
    if loaded.is_empty() { return Some(Value::Null); }
    let mut indices = HashMap::new();
    let mut groups = Vec::<Group>::new();
    let mut origins = 0u64;
    for row in refs {
        let origin = row_text(row,"origin");
        let Some(document) = loaded.get(row_text(row,"blob")) else { continue };
        origins+=1;
        for sample in document["samples"].as_array()? {
            if cancelled() { return None; }
            let (crate_name,slot) = (row_text(sample,"crate"),row_text(sample,"slot"));
            let index = *indices.entry((crate_name,slot)).or_insert_with(|| {
                let index = groups.len();
                groups.push(Group {crate_name,slot,rows:BTreeMap::new()});
                index
            });
            groups[index].rows.insert(origin,sample);
        }
    }
    let mut diffs = Vec::new();
    let mut by_component = Object::new();
    let mut units = 0u64;
    for group in groups.iter().filter(|group|group.rows.len()>1) {
        if cancelled() { return None; }
        units+=1;
        let mut differs = changed_components(group)?;
        if differs.is_empty() { continue; }
        differs.sort_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
        let mut values = Object::new();
        for name in &differs {
            let category = match name.split_once(':') {
                Some(("extern", suffix)) if !suffix.contains(['\n','\r','\u{2028}','\u{2029}']) => "extern:*",
                Some(("env", suffix)) if !suffix.contains(['\n','\r','\u{2028}','\u{2029}']) => "env:*",
                _ => name,
            };
            let count = by_component.get(category).and_then(Value::as_u64).unwrap_or_default();
            by_component.insert(category,(count+1).into());
            let shown: Object = group.rows.iter().filter_map(|(origin,row)|
                row["values"].get(name).cloned().map(|value|((*origin).to_owned(),value))).collect();
            if !shown.is_empty() { values.insert(*name,Value::Object(shown)); }
        }
        let mut names: Vec<_> = group.rows.keys().collect();
        names.sort_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
        let mut row = object([("crate",group.crate_name.into()),("slot",group.slot.into()),
            ("origins",Value::Array(names.into_iter().map(|name|(*name).into()).collect())),
            ("differs",Value::Array(differs.iter().map(|name|(*name).into()).collect())),
            ("sameSource",(!differs.contains(&"source")).into())]);
        if !values.is_empty() { row.as_object_mut()?.insert("values",Value::Object(values)); }
        diffs.push((group.rows.len(),group.crate_name,row));
    }
    diffs.sort_by(|left,right|right.0.cmp(&left.0).then_with(||left.1.encode_utf16().cmp(right.1.encode_utf16())));
    Some(object([("origins",origins.into()),("units",units.into()),("diffs",Value::Array(diffs.into_iter().map(|(_,_,row)|row).collect())),("byComponent",Value::Object(by_component))]))
}

/// 📡️ Receives the bounded key sample stream and returns a comparison only after its complete terminator.
pub fn run(hash: fn(&[u8])->String) -> i32 {
    let deadline = watchdog();
    let cancelled = || Instant::now() >= deadline;
    let Some(comparison) = read_samples(io::stdin().lock(),hash,&cancelled) else {return 2;};
    let frame = to_string(&object([("type","keys".into()),("comparison",comparison)]));
    if cancelled() || frame.len() as u64>number(&CONTRACT["keySamples"]["limits"],"maximumOutputBytes") {return 2;}
    let mut stdout = io::stdout().lock();
    if writeln!(stdout,"{frame}").and_then(|_|writeln!(stdout,r#"{{"type":"complete","complete":true}}"#)).and_then(|_|stdout.flush()).is_ok() {0}else{1}
}

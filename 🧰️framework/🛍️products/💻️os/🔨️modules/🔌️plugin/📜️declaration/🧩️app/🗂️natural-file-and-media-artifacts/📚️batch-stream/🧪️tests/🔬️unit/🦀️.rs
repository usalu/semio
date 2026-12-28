//! 🧪️ The shared fixture: chunk and file boundaries, files left out, shared budget, refusals, names and cancel.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure};
use semio_framework_value::RetainedCloneGrant;
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};

fn law() -> serde_json::Value { serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap() }

fn value(json: &serde_json::Value) -> DslValue {
    match json {
        serde_json::Value::String(text) => DslValue::String(text.clone()),
        serde_json::Value::Number(number) => semio_framework_value::ToValue::to_value(&number.as_u64().unwrap()),
        serde_json::Value::Array(rows) => DslValue::Array(rows.iter().map(value).collect()),
        serde_json::Value::Object(fields) => DslValue::object(fields.iter().map(|(name, field)| (name.clone(), value(field))).collect::<Vec<_>>()),
        _ => DslValue::Null,
    }
}

fn limits(law: &serde_json::Value) -> BatchLimits {
    let number = |key: &str| law["limits"][key].as_u64().unwrap();
    BatchLimits { count: number("count") as usize, file_bytes: number("fileBytes"), total_bytes: number("totalBytes") }
}

struct Echo { bytes: Vec<u8>, noted: u64, steps: u64, dropped: Arc<AtomicUsize> }
impl Drop for Echo { fn drop(&mut self) { self.dropped.fetch_add(1, Ordering::Relaxed); } }
impl BatchFile<String, u64> for Echo {
    fn push(&mut self, piece: BatchFilePiece<'_>, budget: &mut u64) -> Result<(), BatchFileFailure> {
        self.bytes.extend_from_slice(piece.bytes);
        if self.bytes.first() == Some(&b'!') { return Err(BatchFileFailure::new("test.bad")); }
        *budget = budget.checked_sub(piece.bytes.len() as u64).ok_or_else(|| BatchFileFailure::new("test.budget"))?;
        Ok(())
    }
    fn left_out(&mut self, budget: &mut u64) { *budget -= self.noted; }
    fn finish(&mut self, _budget: &mut u64, _context: &mut StepContext<'_>) -> Result<Option<BatchFileOutput<String>>, BatchFileFailure> {
        if self.steps > 0 { self.steps -= 1; return Ok(None); }
        if self.bytes.first() == Some(&b'?') { return Err(BatchFileFailure::new("test.bad")); }
        let text = String::from_utf8(self.bytes.clone()).unwrap();
        Ok(Some(BatchFileOutput { select: vec![text.clone()], mutations: vec![text] }))
    }
}

fn joined(files: &serde_json::Value) -> (DslValue, Vec<u8>) {
    let mut source = Vec::new();
    let rows = files.as_array().unwrap().iter().map(|file| {
        let content = file["content"].as_str().unwrap().as_bytes();
        source.extend_from_slice(content);
        serde_json::json!({ "name": file["name"], "mediaType": file["mediaType"], "byteLength": content.len() })
    }).collect::<Vec<_>>();
    (value(&serde_json::json!({ "files": rows })), source)
}

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

/// 🚰️ One step as the streamed decoder takes it: input while the stream has room, else its own work, then the finish.
fn step_once(caller: &mut OriginalJobFixtureCaller, stream: &mut BatchNaturalFileStream<String, u64>, source: &[u8], at: &mut usize, chunk: usize) -> Option<Vec<String>> {
    let room = stream.input_room();
    if *at < source.len() && room > 0 {
        let end = source.len().min(*at + chunk.min(room));
        stream.push(&source[*at..end]).unwrap();
        *at = end;
        return None;
    }
    let mut output = None;
    caller.turn(grant(), |cx| cx.with_original_work_loan(1, u64::MAX, |cx| {
        if *at < source.len() { stream.work(cx).unwrap(); } else { output = stream.finish(cx).unwrap(); }
        Ok::<(), OriginalTurnFailure>(())
    })).unwrap();
    output
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(913), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    caller
}

#[test]
fn every_list_splits_at_its_file_boundaries_and_leaves_bad_files_out() {
    let law = law();
    for row in law["lists"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let (args, source) = joined(&row["files"]);
        let places = Arc::new(Mutex::new(Vec::new()));
        let seen = places.clone();
        let dropped = Arc::new(AtomicUsize::new(0));
        let budget = row["budgetBytes"].as_u64().unwrap_or(u64::MAX);
        let mut stream = BatchNaturalFileStream::new(Some(&args), source.len() as u64, limits(&law), budget, move |place, _budget| {
            seen.lock().unwrap().push((place.index as u64, place.accepted as u64));
            Ok(Box::new(Echo { bytes: Vec::new(), noted: 0, steps: 1, dropped: dropped.clone() }) as Box<dyn BatchFile<String, u64>>)
        }).unwrap().selecting("domain", "item");
        let sizes = row["chunks"].as_array().unwrap().iter().map(|size| size.as_u64().unwrap() as usize).collect::<Vec<_>>();
        let mut caller = caller();
        let (mut at, mut turn) = (0, 0);
        let mutations = loop {
            if let Some(mutations) = step_once(&mut caller, &mut stream, &source, &mut at, sizes[turn % sizes.len()]) { break mutations; }
            turn += 1;
            assert!(turn < 1_000, "{id}");
        };
        caller.retire(grant());
        let expect = &row["expect"];
        assert_eq!(serde_json::json!(mutations), expect["mutations"], "{id}");
        assert_eq!(serde_json::json!(*places.lock().unwrap()), expect["places"], "{id}");
        assert_eq!(serde_json::json!(stream.report().failed), expect["failed"], "{id}");
        let notice = stream.take_notice();
        assert_eq!(notice.as_ref().map(|notice| notice.code.as_str()), expect["notice"].as_str(), "{id}");
        let selected = stream.take_selection().into_iter().flat_map(|write| write.targets).map(|target| target.id).collect::<Vec<_>>();
        assert_eq!(selected, mutations, "{id}");
    }
}

#[test]
fn remarks_follow_the_files_left_out_in_one_notice() {
    let law = law();
    for row in law["remarks"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let (args, source) = joined(&row["files"]);
        let dropped = Arc::new(AtomicUsize::new(0));
        let mut stream = BatchNaturalFileStream::new(Some(&args), source.len() as u64, limits(&law), 100, move |_, _| Ok(Box::new(Echo { bytes: Vec::new(), noted: 50, steps: 0, dropped: dropped.clone() }) as Box<dyn BatchFile<String, u64>>)).unwrap().with_remarks(|budget, _| {
            let remark = NaturalFileNotice::new("test.used", Severity::Info).with("used", &(100 - budget).to_string());
            vec![remark, NaturalFileNotice::new("test.last", Severity::Info)]
        });
        let mut caller = caller();
        let mut at = 0;
        while step_once(&mut caller, &mut stream, &source, &mut at, source.len()).is_none() {}
        caller.retire(grant());
        let notice = stream.take_notice().unwrap();
        let params = notice.params.iter().map(|(name, value)| (name.clone(), serde_json::json!(value))).collect::<serde_json::Map<_, _>>();
        assert_eq!(serde_json::json!({ "code": notice.code, "warning": notice.severity == Severity::Warning, "params": params }), row["expect"], "{id}");
    }
}

#[test]
fn a_list_is_refused_before_its_first_byte() {
    let law = law();
    for row in law["refusals"].as_array().unwrap() {
        let refusal = batch_file_entries(Some(&value(&row["args"])), row["sourceBytes"].as_u64().unwrap(), limits(&law)).unwrap_err();
        assert_eq!(refusal.code(), row["code"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn long_names_keep_their_extension() {
    for row in law()["names"].as_array().unwrap() {
        assert_eq!(batch_file_name(row["name"].as_str().unwrap()), row["shown"].as_str().unwrap());
    }
}

#[test]
fn dropping_a_cancelled_list_releases_the_current_file_and_hands_out_nothing() {
    let law = law();
    let row = &law["cancel"];
    let (args, source) = joined(&row["files"]);
    let started = Arc::new(AtomicUsize::new(0));
    let dropped = Arc::new(AtomicUsize::new(0));
    let (starts, drops, steps) = (started.clone(), dropped.clone(), row["finishSteps"].as_u64().unwrap());
    let mut stream = BatchNaturalFileStream::new(Some(&args), source.len() as u64, limits(&law), u64::MAX, move |_, _| {
        starts.fetch_add(1, Ordering::Relaxed);
        Ok(Box::new(Echo { bytes: Vec::new(), noted: 0, steps, dropped: drops.clone() }) as Box<dyn BatchFile<String, u64>>)
    }).unwrap();
    let mut caller = caller();
    let mut at = 0;
    while (started.load(Ordering::Relaxed) as u64) < row["cancelAfterStarted"].as_u64().unwrap() {
        assert!(step_once(&mut caller, &mut stream, &source, &mut at, source.len()).is_none());
    }
    caller.retire(grant());
    drop(stream);
    assert_eq!(started.load(Ordering::Relaxed) as u64, row["expect"]["started"].as_u64().unwrap());
    assert_eq!(dropped.load(Ordering::Relaxed) as u64, row["expect"]["dropped"].as_u64().unwrap());
}

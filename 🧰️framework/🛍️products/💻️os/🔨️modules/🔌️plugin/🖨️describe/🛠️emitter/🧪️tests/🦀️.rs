use crate::contract::*;
use crate::freshness::{recorded_path, stale_inputs, DiskDigests};
use crate::path::{is_absolute, join, js_length, relative, resolve};
use crate::prerequisite::*;
use crate::release_handoff::{self as handoff, ReleaseAuthority, ReleaseJob, Request};
use crate::sealed::{assert_sealed_files, SealedFile};
use crate::text::Text;
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use std::cell::RefCell;

fn vectors() -> Json { Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("vectors are valid JSON") }
fn rows<'a>(vectors: &'a Json, name: &str) -> &'a [Json] { vectors.get(name).unwrap_or_else(|| panic!("section {name}")).as_array() }
fn word<'a>(row: &'a Json, key: &str) -> &'a str { row.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} in {}", row.compact())) }
fn field<'a>(row: &'a Json, key: &str) -> &'a Json { row.get(key).unwrap_or_else(|| panic!("{key} in {}", row.compact())) }

fn expect(row: &Json, actual: Result<Json, Text>) {
    let result = field(row, "result");
    match (result.get("ok"), result.get("error"), actual) {
        (Some(want), _, Ok(got)) => assert!(same_value(want, &got), "{}\nwant {}\n got {}", row.compact(), want.compact(), got.compact()),
        (_, Some(Json::Str(want)), Err(text)) => assert_eq!(&text.en, want, "{}", row.compact()),
        (_, _, actual) => panic!("{}\nactual {actual:?}", row.compact()),
    }
}

fn strings(value: &Json) -> Json { Json::arr(value.as_array().iter().cloned()) }

fn limits(vectors: &Json) -> ArtifactLimits {
    let row = field(vectors, "limits");
    ArtifactLimits { maximum_files: field(row, "maximumFiles").as_f64().unwrap() as u64, maximum_bytes: field(row, "maximumBytes").as_f64().unwrap() as u64 }
}

#[test]
fn the_closed_selection_matches_the_typescript_contract() {
    let vectors = vectors();
    let limits = limits(&vectors);
    for row in rows(&vectors, "intent") { expect(row, read_intent(field(row, "input")).map(|intent| intent.json())); }
    for row in rows(&vectors, "pin") { expect(row, read_pin(field(row, "input")).map(|pin| pin.json())); }
    for row in rows(&vectors, "pinArguments") {
        let (mode, platform) = (field(row, "mode").as_str().unwrap_or(""), field(row, "platform").as_str().unwrap_or(""));
        expect(row, pin_arguments(word(row, "value"), mode, platform).map(|pin| pin.json()));
    }
    for row in rows(&vectors, "binding") {
        let actual = field(row, "actual");
        expect(row, read_binding(field(row, "value"), word(actual, "mode"), word(actual, "componentSha256"), word(actual, "semanticSha256")).map(|binding| binding.json()));
    }
    for row in rows(&vectors, "request") { expect(row, read_intent(field(row, "intent")).and_then(|intent| emitter_request(word(row, "root"), &intent, limits)).map(|request| request.json())); }
    for row in rows(&vectors, "pinnedRequest") { expect(row, read_pin(field(row, "pin")).and_then(|pin| pinned_request(word(row, "root"), &pin, limits)).map(|request| request.json())); }
    for row in rows(&vectors, "binaryName") { expect(row, read_intent(field(row, "intent")).map(|intent| Json::str(binary_name(&intent)))); }
    for row in rows(&vectors, "publicationFiles") { expect(row, read_intent(field(row, "intent")).map(|intent| Json::arr(publication_files(&intent).into_iter().map(Json::Str)))); }
    for row in rows(&vectors, "cargoArguments") { expect(row, cargo_arguments(word(row, "mode")).map(|arguments| Json::arr(arguments.into_iter().map(Json::Str)))); }
    for row in rows(&vectors, "capabilities") { expect(row, require_capabilities(word(row, "stdout")).map(|()| Json::Null)); }
    for row in rows(&vectors, "preparedSelection") {
        let selected = prepared_selection(Mode::parse(word(row, "mode")).unwrap(), field(row, "pinned") == &Json::Bool(true), word(row, "variant")).map(|(manifest, packages)| Json::obj().with("manifest", Json::Str(manifest)).with("packages", Json::arr(packages.into_iter().map(Json::Str))));
        assert!(same_value(field(row, "result"), &selected.unwrap_or(Json::Null)), "{}", row.compact());
    }
    assert!(rows(&vectors, "request").len() > 30 && rows(&vectors, "intent").len() >= 13);
}

#[test]
fn paths_are_lexical_and_measure_in_utf16_units() {
    assert_eq!((resolve("/a/./b/../c/"), join(&["/a", "b", "..", "c"]), relative("/a/b", "/a/c/d"), relative("/a", "/a")), ("/a/c".to_owned(), "/a/c".to_owned(), "../c/d".to_owned(), String::new()));
    assert!(is_absolute("/x") && !is_absolute("x") && js_length("🦀") == 2);
}

#[test]
fn recorded_paths_follow_snapshots_and_the_live_origin() {
    let vectors = vectors();
    for row in rows(&vectors, "recordedPath") {
        let origin = row.get("origin").and_then(Json::as_str);
        assert_eq!(Json::str(recorded_path(word(row, "root"), word(row, "path"), origin)), *field(row, "result"), "{}", row.compact());
    }
}

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!("semio-emitter-{tag}-{}-{}", std::process::id(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn text(&self) -> String { self.0.to_string_lossy().replace('\\', "/") }
}

impl Drop for Scratch { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

#[test]
fn stale_inputs_follow_the_hashed_receipt_of_the_compiler() {
    let vectors = vectors();
    assert!(rows(&vectors, "stale").len() >= 14);
    for row in rows(&vectors, "stale") {
        let (workspace, outside, origin, state) = (Scratch::new("ws"), Scratch::new("out"), Scratch::new("origin"), Scratch::new("state"));
        let real = |text: &str| text.replace("{workspace}", &workspace.text()).replace("{outside}", &outside.text()).replace("{origin}", &origin.text()).replace("{state}", &state.text());
        let inputs = field(row, "inputs").as_array();
        let mut table = Vec::new();
        let mut hashed = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let path = real(word(input, "path"));
            table.push(Json::Str(path.clone()));
            let digest = match input.get("hashOverride") { Some(over) => over.clone(), None => Json::Str(sha256_hex(input.get("recorded").and_then(Json::as_str).unwrap_or("").as_bytes())) };
            hashed.push(Json::arr([input.get("indexOverride").cloned().unwrap_or(Json::Int(index as i64)), Json::str(input.get("kind").and_then(Json::as_str).unwrap_or("file")), digest]));
            if let Some(disk) = input.get("disk").and_then(Json::as_str).filter(|_| path.starts_with('/') || path.as_bytes().get(1) == Some(&b':')) {
                let file = std::path::Path::new(&path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, disk).unwrap();
            }
        }
        let receipt = match row.get("malformed") { Some(Json::Str(text)) => text.clone(), _ => Json::obj().with("strings", Json::Arr(table)).with("inputs", Json::Arr(hashed)).compact() };
        let origin_path = row.get("origin").and_then(Json::as_str).map(&real);
        let actual = stale_inputs(&receipt, &workspace.text(), origin_path.as_deref(), &DiskDigests, &|| false);
        let want = field(row, "result");
        match (want.get("checked").map(|_| want), want.get("error"), actual) {
            (Some(ok), _, Ok(found)) => {
                assert_eq!(field(ok, "checked").as_f64().unwrap() as usize, found.checked, "{}", row.compact());
                assert_eq!(field(ok, "stale").as_array().iter().filter_map(Json::as_str).collect::<Vec<_>>(), found.stale.iter().map(String::as_str).collect::<Vec<_>>(), "{}", row.compact());
            }
            (_, Some(Json::Str(_)), Err(Some(_))) => {}
            (_, _, actual) => panic!("{}\n{actual:?}", row.compact()),
        }
    }
}

#[test]
fn a_cancelled_freshness_check_stops_without_a_verdict() {
    let receipt = format!("{{\"strings\":[\"/w/a.rs\"],\"inputs\":[[0,\"file\",\"{}\"]]}}", sha256_hex(b"x"));
    assert_eq!(stale_inputs(&receipt, "/w", None, &DiskDigests, &|| true), Err(None));
}

fn failure(spec: &Json) -> Failure {
    if let Some(value) = spec.get("value") { return Failure::Value(match value { Json::Str(text) => text.clone(), Json::Null => "null".to_owned(), other => other.compact() }); }
    Failure::Error { message: word(spec, "message").to_owned(), cause: spec.get("cause").map(|inner| Box::new(failure(inner))), children: spec.get("aggregate").map(|rows| rows.as_array().iter().map(failure).collect()).unwrap_or_default() }
}

fn message(failure: &Failure) -> String { match failure { Failure::Error { message, .. } => message.clone(), Failure::Value(text) => text.clone() } }

#[test]
fn rebuild_reasons_and_failure_text_are_bilingual_and_name_the_root_cause() {
    let vectors = vectors();
    for row in rows(&vectors, "rebuildReason") {
        let state = field(row, "state");
        let state = match word(state, "kind") { "missing" => EmitterState::Missing, "stale" => EmitterState::Stale { changed: field(state, "changed").as_f64().unwrap() as usize, first: word(state, "first").to_owned() }, _ => EmitterState::Unreadable { reason: word(state, "reason").to_owned() } };
        assert_eq!(Json::str(rebuild_reason(&state).unwrap().render(None)), *field(row, "result"));
        assert!(rebuild_reason(&state).unwrap().de.contains("Deskriptor-Emitter"));
    }
    assert_eq!(rebuild_reason(&EmitterState::Fresh), None);
    for row in rows(&vectors, "prerequisiteResource") { assert_eq!(Json::str(resource(Mode::parse(word(row, "mode")).unwrap(), Platform::parse(word(row, "platform")).unwrap())), *field(row, "result")); }
    for row in rows(&vectors, "failureDetail") {
        let spec = failure(field(row, "spec"));
        assert_eq!(Json::str(failure_detail(&spec, 0)), *field(row, "result"), "{}", row.compact());
        assert_eq!(Json::str(message(&build_failure(spec))), *field(row, "build"), "{}", row.compact());
    }
}

struct Script { states: RefCell<Vec<EmitterState>>, log: RefCell<Vec<String>>, build: Option<Failure>, body: Option<Failure>, aborted: bool }

impl EmitterPorts for Script {
    fn inspect(&self) -> Result<EmitterState, Failure> {
        self.log.borrow_mut().push("inspect".to_owned());
        let mut states = self.states.borrow_mut();
        Ok(if states.len() > 1 { states.remove(0) } else { states[0].clone() })
    }
    fn publish(&self, publishing: &mut dyn FnMut(&mut dyn FnMut() -> Result<(), Failure>) -> Result<(), Failure>) -> Result<(), Failure> {
        self.log.borrow_mut().push("build".to_owned());
        if let Some(failure) = &self.build { return Err(failure.clone()); }
        publishing(&mut || { self.log.borrow_mut().push("publish".to_owned()); self.body.clone().map_or(Ok(()), Err) })
    }
    fn serialize(&self, body: &mut dyn FnMut() -> Result<(), Failure>) -> Result<(), Failure> { self.log.borrow_mut().push("serialize".to_owned()); body() }
    fn report(&self, line: &str) { self.log.borrow_mut().push(format!("report:{line}")); }
    fn cancelled(&self) -> bool { self.aborted }
}

fn state(row: &Json) -> EmitterState {
    match word(row, "kind") { "fresh" => EmitterState::Fresh, "missing" => EmitterState::Missing, "stale" => EmitterState::Stale { changed: field(row, "changed").as_f64().unwrap() as usize, first: word(row, "first").to_owned() }, _ => EmitterState::Unreadable { reason: word(row, "reason").to_owned() } }
}

#[test]
fn ensuring_a_fresh_emitter_calls_the_ports_in_the_order_of_the_typescript() {
    let vectors = vectors();
    for row in rows(&vectors, "ensure") {
        let script = Script { states: RefCell::new(field(row, "inspect").as_array().iter().map(state).collect()), log: RefCell::new(Vec::new()), build: row.get("publishThrows").map(failure), body: row.get("bodyThrows").map(failure), aborted: row.get("aborted") == Some(&Json::Bool(true)) };
        let actual = match ensure_fresh(&script) { Ok(done) => Json::str(done.as_str()), Err(Ended::Cancelled) => Json::str("aborted"), Err(Ended::Failed(failure)) => Json::str(message(&failure)) };
        let want = field(row, "result");
        assert_eq!(&actual, want.get("ok").or_else(|| want.get("error")).unwrap(), "{}", row.compact());
        assert_eq!(strings(&Json::arr(script.log.borrow().iter().map(Json::str))), *field(row, "log"), "{}", row.compact());
    }
}

#[test]
fn an_attempt_reports_its_start_and_its_settlement_as_compact_json() {
    let vectors = vectors();
    for row in rows(&vectors, "attempt") {
        let mut lines: Vec<String> = Vec::new();
        let outcome = word(row, "outcome");
        let result = report_attempt::<Failure>("attempt-1", Mode::Prototype, Platform::Linux, &mut |line| lines.push(line.to_owned()), || match outcome { "fresh" => Ok(Ensured::Fresh), "built" => Ok(Ensured::Built), _ => Err(Failure::error("boom")) });
        assert_eq!(Json::arr(lines.iter().map(Json::str)), *field(row, "lines"));
        assert_eq!(result.is_ok(), field(row, "result").get("ok").is_some());
    }
    assert_eq!(retain_fresh::<u8, ()>(|| Ok(()), || Ok(7), |picked| if *picked == 7 { Ok(()) } else { Err(()) }), Ok(7));
    assert_eq!(retain_fresh::<u8, &str>(|| Err("ensure"), || Ok(1), |_| Ok(())), Err("ensure"));
}

#[test]
fn the_release_handoff_accepts_only_the_exact_sealed_reply() {
    let vectors = vectors();
    let limits = limits(&vectors);
    for row in rows(&vectors, "releaseAccepts") { assert_eq!(handoff::job_accepts(field(row, "exit").as_f64().unwrap() as i32, field(row, "restart").as_f64().unwrap() as i32, field(row, "sealed") == &Json::Bool(true)), field(row, "result") == &Json::Bool(true)); }
    for row in rows(&vectors, "releaseReply") {
        let expected = handoff::request(field(row, "expected")).unwrap();
        expect(row, handoff::read_reply(field(row, "value"), &expected).map(|evidence| Json::obj().with("version", Json::Int(1)).with("mode", Json::str("release")).with("platform", Json::str(evidence.platform.as_str())).with("binarySha256", Json::Str(evidence.binary_sha256)).with("receiptSha256", Json::Str(evidence.receipt_sha256)).with("indexSha256", Json::Str(evidence.index_sha256))));
    }
    for row in rows(&vectors, "releaseArtifactRequest") { expect(row, handoff::artifact_request(word(row, "root"), field(row, "value"), limits).map(|request| request.json())); }
    assert_eq!(handoff::protocol().environment, "SEMIO_DESCRIPTOR_EMITTER_RELEASE_HANDOFF");
}

struct Authority { nonces: RefCell<Vec<&'static str>>, sealed: bool, admitted: bool }

impl ReleaseAuthority for Authority {
    fn caller_sha256(&self) -> Result<String, Text> { Ok(sha256_hex(b"caller")) }
    fn platform(&self) -> Platform { Platform::Linux }
    fn nonce(&self) -> String { self.nonces.borrow_mut().remove(0).to_owned() }
    fn admitted(&self) -> Result<(), Text> { if self.admitted { Ok(()) } else { Err(Text::new("not admitted", "nicht zugelassen")) } }
    fn verify(&self, _: &Request) -> bool { self.sealed }
}

#[test]
fn a_release_job_selects_the_first_sealed_attempt_and_passes_foreign_failures_through() {
    let authority = Authority { nonces: RefCell::new(vec!["0123456789abcdef0123456789abcdef", "fedcba9876543210fedcba9876543210"]), sealed: true, admitted: true };
    let mut job = ReleaseJob::new(&authority, 75);
    assert!(job.selected().is_err());
    assert_eq!(job.attempt().unwrap().settle(3), Ok(3));
    assert!(job.selected().is_err());
    let attempt = job.attempt().unwrap();
    assert_eq!(attempt.settle(75), Ok(0));
    assert_eq!(job.selected().unwrap().id, "fedcba9876543210fedcba9876543210");
    assert_eq!((job.requests().len(), job.distinct_requests()), (2, 2));
    let unsealed = Authority { nonces: RefCell::new(vec!["0123456789abcdef0123456789abcdef", "fedcba9876543210fedcba9876543210"]), sealed: false, admitted: true };
    let mut job = ReleaseJob::new(&unsealed, 75);
    assert_eq!(job.attempt().unwrap().settle(0).unwrap_err().en, "Release descriptor emitter exited without a sealed same-request reply");
    assert_eq!(job.attempt().unwrap().settle(75), Ok(75));
    let closed = Authority { nonces: RefCell::new(Vec::new()), sealed: true, admitted: false };
    assert!(ReleaseJob::new(&closed, 75).attempt().is_err());
}

#[test]
fn sealed_files_name_every_drifted_path_with_both_digests() {
    let vectors = vectors();
    for row in rows(&vectors, "sealed") {
        let files: Vec<SealedFile> = field(row, "files").as_array().iter().map(|file| SealedFile { path: word(file, "path").to_owned(), sha256: word(file, "sha256").to_owned() }).collect();
        let digests = field(row, "digests");
        let result = assert_sealed_files(&files, &|path| digests.get(path).and_then(Json::as_str).map(str::to_owned));
        let want = field(row, "result");
        match (want.get("error"), result) {
            (Some(Json::Str(text)), Err(found)) => { assert_eq!(&found.en, text); assert!(found.de.starts_with("Versiegelte")); }
            (None, Ok(())) => {}
            (_, other) => panic!("{}\n{other:?}", row.compact()),
        }
    }
}

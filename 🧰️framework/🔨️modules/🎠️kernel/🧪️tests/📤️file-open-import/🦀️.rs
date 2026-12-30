//! 📤️ The `Effect::RequestFileOpen` import law, driven by the language-agnostic fixture
//! `🧫️fixtures/📤️file-open-import/🔣️.json` that `🎠️kernel/🗄️file-open-import/🟦️.ts`'s TypeScript twin drives too.
//!
//! The defects this pins, all measured on 6118 for ticket 26/09/09/PROCEDURAL-3D-END-TO-END:
//!   1. the wgpu door dropped `request-file-open` outright (`unmapped effect … dropped`), so
//!      `Import Document…` reached the guest, produced its effect, and stopped there;
//!   2. the two renderers disagreed about what one import invocation carries — React sent
//!      `{payload, name, chunk, chunkCount}` per chunk, the wgpu shell `{json, payload}` once;
//!   3. an unchunked import asks the fixed guest heap for one contiguous block the size of the whole
//!      file, several times its own per-request ceiling;
//!   4. `chunk`/`chunkCount` are `u32` in the guest, and `FromValue`'s unsigned arm refuses a float —
//!      so the envelope's integers may never widen on a lossy hop.

use super::*;

#[derive(serde::Deserialize)]
struct PayloadRepeat {
    character: String,
    count: usize,
}

#[derive(serde::Deserialize)]
struct ChunkCase {
    id: String,
    #[serde(default)]
    payload: Option<String>,
    #[serde(rename = "payloadRepeat", default)]
    payload_repeat: Option<PayloadRepeat>,
    #[serde(rename = "payloadRuns", default)]
    payload_runs: Vec<PayloadRepeat>,
    #[serde(default)]
    chunks: Option<Vec<String>>,
    #[serde(rename = "chunkLengths", default)]
    chunk_lengths: Option<Vec<usize>>,
    #[serde(rename = "chunkByteLengths", default)]
    chunk_byte_lengths: Option<Vec<usize>>,
}

impl ChunkCase {
    fn payload(&self) -> String {
        match (&self.payload, &self.payload_repeat) {
            (Some(text), _) => text.clone(),
            (None, Some(repeat)) => repeat.character.repeat(repeat.count),
            (None, None) if !self.payload_runs.is_empty() => self.payload_runs.iter().map(|run| run.character.repeat(run.count)).collect(),
            (None, None) => panic!("{} states no payload fixture", self.id),
        }
    }
}

#[derive(serde::Deserialize)]
struct FanOut {
    index: usize,
    total: usize,
}

#[derive(serde::Deserialize)]
struct ArgumentChunk {
    payload: String,
    chunk: usize,
    #[serde(rename = "chunkCount")]
    chunk_count: usize,
}

#[derive(serde::Deserialize)]
struct ArgumentCase {
    id: String,
    name: String,
    chunk: ArgumentChunk,
    #[serde(rename = "fanOut")]
    fan_out: Option<FanOut>,
    arguments: serde_json::Map<String, serde_json::Value>,
}

#[derive(serde::Deserialize)]
struct FileOpenImportSnapshot {
    #[serde(rename = "importChunkBytes")]
    import_chunk_bytes: usize,
    #[serde(rename = "chunkCases")]
    chunk_cases: Vec<ChunkCase>,
    #[serde(rename = "argumentCases")]
    argument_cases: Vec<ArgumentCase>,
}

fn fixture() -> FileOpenImportSnapshot {
    serde_json::from_str(include_str!("../🧫️fixtures/📤️file-open-import/🔣️.json")).expect("file-open-import fixture JSON")
}

/// 📏️ The chunk extent is derived from the guest's own contiguous-request ceiling, and the fixture
/// records the same number both twins compute.
#[test]
fn the_chunk_extent_is_half_the_guest_contiguous_ceiling() {
    assert_eq!(IMPORT_CHUNK_BYTES, semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES / 2);
    assert_eq!(fixture().import_chunk_bytes, IMPORT_CHUNK_BYTES);
}

/// 📥️ Every fixture payload slices into exactly the chunks it declares, positioned as its own run.
#[test]
fn every_fixture_payload_slices_into_its_declared_chunks() {
    let fixture = fixture();
    assert!(fixture.chunk_cases.len() >= 6, "fixture rows: {}", fixture.chunk_cases.len());
    for case in &fixture.chunk_cases {
        let payload = case.payload();
        let chunks = import_payload_chunks(&payload);
        if let Some(expected) = &case.chunks {
            assert_eq!(chunks.iter().map(|chunk| chunk.payload.clone()).collect::<Vec<_>>(), *expected, "{}", case.id);
        }
        if let Some(expected) = &case.chunk_lengths {
            assert_eq!(chunks.iter().map(|chunk| chunk.payload.chars().count()).collect::<Vec<_>>(), *expected, "{} character lengths", case.id);
        }
        if let Some(expected) = &case.chunk_byte_lengths {
            assert_eq!(chunks.iter().map(|chunk| chunk.payload.len()).collect::<Vec<_>>(), *expected, "{} byte lengths", case.id);
        }
        for (position, chunk) in chunks.iter().enumerate() {
            assert_eq!(chunk.chunk, position, "{} names its position", case.id);
            assert_eq!(chunk.chunk_count, chunks.len(), "{} names its run length", case.id);
        }
    }
}

/// 🧊️ No chunk may exceed the extent the guest can serve as one contiguous block, and reassembling
/// the run must give the payload back byte for byte — the whole reason the slicing exists.
#[test]
fn no_chunk_exceeds_the_extent_and_the_run_reassembles_exactly() {
    for case in fixture().chunk_cases {
        let payload = case.payload();
        let chunks = import_payload_chunks(&payload);
        assert!(!chunks.is_empty(), "{} must produce at least one chunk", case.id);
        for chunk in &chunks {
            assert!(chunk.payload.len() <= IMPORT_CHUNK_BYTES, "{} chunk {} is {} B", case.id, chunk.chunk, chunk.payload.len());
        }
        assert_eq!(chunks.iter().map(|chunk| chunk.payload.as_str()).collect::<String>(), payload, "{} must reassemble", case.id);
    }
}

/// 🔬️ Third-party oracle: `std`'s own UTF-8 boundary discipline. Every chunk boundary of every
/// fixture payload must be a character boundary of the ORIGINAL string — a slice counted in UTF-16
/// units would land inside a code point on the multibyte rows.
#[test]
fn every_chunk_boundary_is_a_utf8_character_boundary_of_the_payload() {
    for case in fixture().chunk_cases {
        let payload = case.payload();
        let mut cut = 0usize;
        for chunk in import_payload_chunks(&payload) {
            assert!(payload.is_char_boundary(cut), "{} cut {cut} is not a character boundary", case.id);
            assert_eq!(&payload[cut..cut + chunk.payload.len()], chunk.payload, "{} chunk {} is not the payload's own slice", case.id, chunk.chunk);
            cut += chunk.payload.len();
        }
        assert_eq!(cut, payload.len(), "{} must consume the whole payload", case.id);
    }
}

/// 🧫️ One chunk's dispatch arguments are exactly the fixture's, with the fan-out present only for a
/// multi-file pick.
#[test]
fn every_chunk_dispatches_its_declared_arguments() {
    let fixture = fixture();
    assert!(fixture.argument_cases.len() >= 3, "fixture rows: {}", fixture.argument_cases.len());
    for case in &fixture.argument_cases {
        let chunk = ImportChunk { payload: case.chunk.payload.clone(), chunk: case.chunk.chunk, chunk_count: case.chunk.chunk_count };
        let arguments = import_chunk_arguments(&case.name, &chunk, case.fan_out.as_ref().map(|fan_out| (fan_out.index, fan_out.total)));
        let semio_framework_value::DslValue::Object(entries) = &arguments else { panic!("{} must build an object", case.id) };
        assert_eq!(entries.len(), case.arguments.len(), "{} argument count", case.id);
        for (key, expected) in &case.arguments {
            let actual = entries.iter().find(|(name, _)| name == key).map(|(_, value)| value).unwrap_or_else(|| panic!("{} is missing {key}", case.id));
            match expected {
                serde_json::Value::String(text) => assert_eq!(actual, &semio_framework_value::DslValue::String(text.clone()), "{} {key}", case.id),
                serde_json::Value::Number(number) => {
                    let semio_framework_value::DslValue::Number(actual_number) = actual else { panic!("{} {key} must be a number", case.id) };
                    assert!(actual_number.is_integer(), "{} {key} widened onto a float, which the guest's `u32` decode refuses", case.id);
                    assert_eq!(actual_number.as_u64(), number.as_u64(), "{} {key}", case.id);
                }
                other => panic!("{} {key} has an unsupported fixture shape {other:?}", case.id),
            }
        }
        assert_eq!(case.fan_out.is_some(), case.arguments.contains_key(IMPORT_ARGUMENT_INDEX), "{} fan-out presence", case.id);
    }
}

/// 🚨️ The envelope's positions are exact unsigned integers. A float here is the shape that took every
/// wgpu dispatch down once the view state first carried a `u64`.
#[test]
fn the_chunk_envelope_never_widens_its_integers_onto_floats() {
    let chunk = ImportChunk { payload: "x".into(), chunk: 2, chunk_count: 5 };
    let semio_framework_value::DslValue::Object(entries) = import_chunk_arguments("a.stl", &chunk, Some((1, 3))) else { panic!("object") };
    for key in [IMPORT_ARGUMENT_CHUNK, IMPORT_ARGUMENT_CHUNK_COUNT, IMPORT_ARGUMENT_INDEX, IMPORT_ARGUMENT_TOTAL] {
        let (_, value) = entries.iter().find(|(name, _)| name == key).unwrap_or_else(|| panic!("missing {key}"));
        let semio_framework_value::DslValue::Number(number) = value else { panic!("{key} must be a number") };
        assert!(number.is_integer(), "{key} must stay an exact integer");
        assert_eq!(<u32 as semio_framework_value::FromValue>::from_value(value.clone()).unwrap_or_else(|error| panic!("{key} must decode as the guest's own u32: {error}")), match key {
            IMPORT_ARGUMENT_CHUNK => 2,
            IMPORT_ARGUMENT_CHUNK_COUNT => 5,
            IMPORT_ARGUMENT_INDEX => 1,
            _ => 3,
        });
    }
}

/// 📦️ The effect really carries the envelope the shells read — `read_as` is optional, `multiple` is
/// not, and `import_action` is the verb a shell re-dispatches once per chunk.
#[test]
fn the_effect_envelope_names_the_verb_a_shell_redispatches() {
    let effect = Effect::RequestFileOpen { max_file_bytes: None, req: RequestId(131), accept: ".stl".into(), read_as: Some("dataUrl".into()), import_action: "importDocument".into(), multiple: false, args: None };
    let Effect::RequestFileOpen { req, accept, read_as, import_action, multiple, .. } = &effect else { panic!("variant") };
    assert_eq!(req.0, 131);
    assert_eq!(accept, ".stl");
    assert_eq!(read_as.as_deref(), Some("dataUrl"));
    assert_eq!(import_action, "importDocument");
    assert!(!multiple);
}

/// 🌉️ The friendly JSON each renderer door produces is exactly what this crate parses back into an
/// `Effect` — the seam the wgpu bridge crosses as `InvocationResult.requested_effects` text.
#[test]
fn every_fixture_friendly_effect_parses_back_into_the_kernel_effect() {
    #[derive(serde::Deserialize)]
    struct WireCase {
        id: String,
        friendly: serde_json::Value,
    }
    #[derive(serde::Deserialize)]
    struct WireFixture {
        #[serde(rename = "wireCases")]
        wire_cases: Vec<WireCase>,
    }
    let fixture: WireFixture = serde_json::from_str(include_str!("../🧫️fixtures/📤️file-open-import/🔣️.json")).expect("fixture JSON");
    assert!(fixture.wire_cases.len() >= 4, "fixture rows: {}", fixture.wire_cases.len());
    for case in fixture.wire_cases {
        let effect: Effect = serde_json::from_value(case.friendly.clone()).unwrap_or_else(|error| panic!("{} must parse: {error}", case.id));
        let Effect::RequestFileOpen { accept, import_action, max_file_bytes, .. } = &effect else { panic!("{} must be a RequestFileOpen", case.id) };
        let expected = case.friendly.get("requestFileOpen").expect("friendly shape");
        assert_eq!(accept, expected.get("accept").and_then(serde_json::Value::as_str).unwrap_or_default(), "{}", case.id);
        assert_eq!(import_action, expected.get("importAction").and_then(serde_json::Value::as_str).unwrap_or_default(), "{}", case.id);
        assert_eq!(max_file_bytes.map(u64::from), expected["maxFileBytes"].as_u64(), "{}", case.id);
        assert_eq!(serde_json::to_value(&effect).unwrap()["requestFileOpen"]["args"], expected["args"], "{}: retained invocation arguments", case.id);
    }
}

//#region 📥️ImportStaging
#[derive(serde::Deserialize)]
struct StagingRun {
    name: String,
    #[serde(default)]
    payload: Option<String>,
    #[serde(rename = "payloadRepeat", default)]
    payload_repeat: Option<PayloadRepeat>,
    #[serde(rename = "fanOut", default)]
    fan_out: Option<FanOut>,
}

impl StagingRun {
    fn payload(&self) -> String {
        match (&self.payload, &self.payload_repeat) {
            (Some(text), _) => text.clone(),
            (None, Some(repeat)) => repeat.character.repeat(repeat.count),
            (None, None) => panic!("staging run {} states neither `payload` nor `payloadRepeat`", self.name),
        }
    }
}

#[derive(serde::Deserialize)]
struct StagingSend {
    run: usize,
    chunk: usize,
    #[serde(rename = "chunkCount", default)]
    chunk_count: Option<usize>,
    #[serde(rename = "payloadRepeat", default)]
    payload_repeat: Option<PayloadRepeat>,
}

#[derive(serde::Deserialize)]
struct StagingCase {
    id: String,
    runs: Vec<StagingRun>,
    #[serde(default)]
    extra: serde_json::Map<String, serde_json::Value>,
    sends: Vec<StagingSend>,
    outcomes: Vec<String>,
    #[serde(rename = "openRunsAfter")]
    open_runs_after: usize,
    #[serde(rename = "maximumBytes", default)]
    maximum_bytes: Option<usize>,
}

#[derive(serde::Deserialize)]
struct StagingFixture {
    #[serde(rename = "stagingCases")]
    staging_cases: Vec<StagingCase>,
}

/// ⚖️ LAW: every staging case of the language-agnostic fixture — a chunk sequence exactly as a shell dispatches it
/// ([`import_chunk_arguments`]) — reassembles or refuses exactly as stated; a whole file reaches the app as
/// `payload` + `name` (+ fan-out and every other argument) byte for byte, never with its chunk envelope; and the
/// staging keeps no run it should not (memory bound: at most [`IMPORT_STAGING_RUNS`] open runs).
#[test]
fn every_staging_case_reassembles_or_refuses_exactly_as_the_fixture_states() {
    let fixture: StagingFixture = serde_json::from_str(include_str!("../🧫️fixtures/📤️file-open-import/🔣️.json")).expect("file-open-import fixture JSON");
    assert!(fixture.staging_cases.len() >= 9, "fixture rows: {}", fixture.staging_cases.len());
    for case in &fixture.staging_cases {
        assert_eq!(case.sends.len(), case.outcomes.len(), "{} states one outcome per send", case.id);
        let payloads: Vec<String> = case.runs.iter().map(StagingRun::payload).collect();
        let chunks: Vec<Vec<ImportChunk>> = payloads.iter().map(|payload| import_payload_chunks(payload)).collect();
        let mut staging = ImportStaging::default();
        for (send, expected) in case.sends.iter().zip(&case.outcomes) {
            let run = &case.runs[send.run];
            let derived = &chunks[send.run][send.chunk.min(chunks[send.run].len() - 1)];
            let chunk = ImportChunk {
                payload: send.payload_repeat.as_ref().map_or_else(|| derived.payload.clone(), |repeat| repeat.character.repeat(repeat.count)),
                chunk: send.chunk,
                chunk_count: send.chunk_count.unwrap_or(derived.chunk_count),
            };
            let semio_framework_value::DslValue::Object(mut entries) = import_chunk_arguments(&run.name, &chunk, run.fan_out.as_ref().map(|fan_out| (fan_out.index, fan_out.total))) else { panic!("{} must build an object", case.id) };
            for (key, value) in &case.extra {
                entries.push((key.clone(), semio_framework_value::DslValue::String(value.as_str().unwrap_or_else(|| panic!("{} extra {key} must be text", case.id)).to_string())));
            }
            let outcome = staging.admit_args(Some(&semio_framework_value::DslValue::Object(entries)), case.maximum_bytes.unwrap_or(IMPORT_STAGING_MAXIMUM_BYTES));
            let actual = match &outcome {
                Ok(ImportArguments::NotAnImport) => "not-an-import".to_string(),
                Ok(ImportArguments::Staged { next_chunk, chunk_count }) => format!("staged:{next_chunk}/{chunk_count}"),
                Ok(ImportArguments::Whole(_)) => format!("whole:{}", send.run),
                Err(refusal) => format!("refused:{}", refusal.code()),
            };
            assert_eq!(&actual, expected, "{} send run {} chunk {}", case.id, send.run, send.chunk);
            if let Ok(ImportArguments::Whole(semio_framework_value::DslValue::Object(arguments))) = outcome {
                let get = |key: &str| arguments.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone());
                assert_eq!(get(IMPORT_ARGUMENT_PAYLOAD), Some(semio_framework_value::DslValue::String(payloads[send.run].clone())), "{} reassembles run {} byte for byte", case.id, send.run);
                assert_eq!(get(IMPORT_ARGUMENT_NAME), Some(semio_framework_value::DslValue::String(run.name.clone())), "{} names the file", case.id);
                assert!(get(IMPORT_ARGUMENT_CHUNK).is_none() && get(IMPORT_ARGUMENT_CHUNK_COUNT).is_none(), "{} the chunk envelope never reaches the app", case.id);
                assert_eq!(get(IMPORT_ARGUMENT_INDEX).and_then(|value| value.as_u64()), run.fan_out.as_ref().map(|fan_out| fan_out.index as u64), "{} keeps the multi-file position", case.id);
                for (key, value) in &case.extra {
                    assert_eq!(get(key), value.as_str().map(|text| semio_framework_value::DslValue::String(text.to_string())), "{} keeps {key}", case.id);
                }
            }
        }
        assert_eq!(staging.open_runs().len(), case.open_runs_after, "{} open runs after its last send", case.id);
        assert!(staging.open_runs().len() <= IMPORT_STAGING_RUNS, "{} holds at most the run slots", case.id);
    }
}

/// ✉️ LAW: arguments that carry no chunk envelope are no import — every ordinary action passes the staging untouched.
#[test]
fn arguments_without_a_chunk_envelope_are_not_an_import() {
    let mut staging = ImportStaging::default();
    assert_eq!(staging.admit_args(None, IMPORT_STAGING_MAXIMUM_BYTES), Ok(ImportArguments::NotAnImport));
    assert_eq!(staging.admit_args(Some(&semio_framework_value::DslValue::object([("value".to_string(), semio_framework_value::DslValue::String("x".into()))])), IMPORT_STAGING_MAXIMUM_BYTES), Ok(ImportArguments::NotAnImport));
    assert_eq!(staging.admit_args(Some(&semio_framework_value::DslValue::String("x".into())), IMPORT_STAGING_MAXIMUM_BYTES), Ok(ImportArguments::NotAnImport));
}

/// ✖️ LAW: a cancel drops every open run, and the staged bytes of a run never exceed its byte authority.
#[test]
fn cancel_drops_every_open_run_and_a_run_stays_within_its_byte_authority() {
    let payload = "é".repeat(40_000);
    let chunks = import_payload_chunks(&payload);
    let mut staging = ImportStaging::default();
    assert_eq!(staging.admit_args(Some(&import_chunk_arguments("a.json", &chunks[0], None)), IMPORT_STAGING_MAXIMUM_BYTES), Ok(ImportArguments::Staged { next_chunk: 1, chunk_count: 3 }));
    let (_, _, _, bytes) = staging.open_runs()[0].clone();
    assert!(bytes <= IMPORT_STAGING_MAXIMUM_BYTES);
    assert_eq!(bytes, chunks[0].payload.len());
    staging.cancel_all();
    assert!(staging.open_runs().is_empty());
    assert_eq!(staging.admit_args(Some(&import_chunk_arguments("a.json", &chunks[1], None)), IMPORT_STAGING_MAXIMUM_BYTES), Err(ImportStagingRefusal::Gap));
}

#[test]
fn reserved_runs_are_owner_scoped_and_do_not_resurrect() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📤️file-open-import/run-control.json")).unwrap();
    let action = fixture["action"].as_str().unwrap();
    let owner = ImportStagingScope { actor: fixture["owner"]["actor"].as_str().unwrap(), instance: fixture["owner"]["instance"].as_u64().unwrap() as u32, action };
    let other = ImportStagingScope { actor: fixture["other"]["actor"].as_str().unwrap(), instance: owner.instance, action };
    let a = fixture["runs"][0].as_str().unwrap();
    let b = fixture["runs"][1].as_str().unwrap();
    let chunk = |run: &str, index: usize| {
        let chunk = ImportChunk { payload: fixture["chunks"][index].as_str().unwrap().into(), chunk: index, chunk_count: 2 };
        let DslValue::Object(mut args) = import_chunk_arguments(fixture["name"].as_str().unwrap(), &chunk, None) else { unreachable!() };
        args.push((IMPORT_ARGUMENT_RUN.into(), DslValue::String(run.into())));
        DslValue::Object(args)
    };
    let mut staging = ImportStaging::default();
    assert_eq!(staging.begin_run(a, owner), Ok(()));
    assert_eq!(staging.begin_run(b, owner), Ok(()));
    assert_eq!(staging.admit_args_scoped(Some(&chunk(a, 0)), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Ok(ImportArguments::Staged { next_chunk: 1, chunk_count: 2 }));
    assert_eq!(staging.admit_args_scoped(Some(&chunk(b, 0)), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Ok(ImportArguments::Staged { next_chunk: 1, chunk_count: 2 }));
    assert_eq!(staging.abort_run(b, other), Err(ImportStagingRefusal::Authority));
    assert_eq!(staging.abort_run(a, owner), Ok(true));
    assert_eq!(staging.admit_args_scoped(Some(&chunk(a, 1)), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Err(ImportStagingRefusal::NotBegun));
    let ImportArguments::Whole(whole) = staging.admit_args_scoped(Some(&chunk(b, 1)), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)).unwrap() else { panic!("completed second run") };
    assert_eq!(whole.get("payload").and_then(DslValue::as_str), fixture["whole"].as_str());
    assert!(whole.get(IMPORT_ARGUMENT_RUN).is_none());
    assert_eq!(staging.abort_run(b, owner), Ok(false));
}

#[test]
fn abandoned_empty_reservations_cannot_block_new_imports_or_reactivate() {
    let owner = ImportStagingScope { actor: "actor", instance: 1, action: "importMeshFile" };
    let chunk = |run: &str| {
        let chunk = ImportChunk { payload: "a".into(), chunk: 0, chunk_count: 2 };
        let DslValue::Object(mut args) = import_chunk_arguments("same.obj", &chunk, None) else { unreachable!() };
        args.push((IMPORT_ARGUMENT_RUN.into(), DslValue::String(run.into())));
        DslValue::Object(args)
    };
    let mut staging = ImportStaging::default();
    staging.begin_run("old1", owner).unwrap();
    staging.begin_run("old2", owner).unwrap();
    staging.begin_run("fresh", owner).unwrap();
    assert_eq!(staging.admit_args_scoped(Some(&chunk("old1")), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Err(ImportStagingRefusal::NotBegun));
    assert!(matches!(staging.admit_args_scoped(Some(&chunk("fresh")), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Ok(ImportArguments::Staged { .. })));
    staging.begin_run("next", owner).unwrap();
    assert_eq!(staging.admit_args_scoped(Some(&chunk("old2")), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Err(ImportStagingRefusal::NotBegun));
    assert!(matches!(staging.admit_args_scoped(Some(&chunk("next")), IMPORT_STAGING_MAXIMUM_BYTES, Some(owner)), Ok(ImportArguments::Staged { .. })));
    assert_eq!(staging.begin_run("full", owner), Err(ImportStagingRefusal::Capacity));
}
//#endregion 📥️ImportStaging

#[test]
fn an_oversized_import_names_its_size_the_limit_and_the_reason() {
    let chunk = &import_payload_chunks(&"a".repeat(3_000))[0];
    let refusal = ImportStaging::default().admit_args(Some(&import_chunk_arguments("a.svg", chunk, None)), 2_048).expect_err("over the limit");
    assert_eq!(refusal.params(), vec![("offered", "3".to_string()), ("maximum", "2".to_string())]);
    let message = refusal.message();
    assert!(["3 KiB", "2 KiB", "one request", "eine Anfrage"].iter().all(|fact| message.contains(fact)), "{message}");
}

/// 📎️ LAW: a file field's answer is the import envelope plus `mediaType` and `size`; the app receives the whole payload with
/// every other argument, and two fields taking same-named files never share pages.
#[test]
fn file_answers_reassemble_per_field_with_their_media_type_and_size() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧫️input-constraints/🔣️.json")).expect("input constraints fixture JSON");
    let value = |json: &serde_json::Value| -> semio_framework_value::DslValue { serde_json::from_value(json.clone()).expect("argument value") };
    let staged = &fixture["fileAnswer"]["staged"];
    let mut staging = ImportStaging::default();
    let mut wholes = Vec::new();
    for send in staged["sends"].as_array().expect("sends") {
        if let ImportArguments::Whole(whole) = staging.admit_args(Some(&value(send)), IMPORT_STAGING_MAXIMUM_BYTES).expect("admitted chunk") {
            wholes.push(serde_json::to_value(&whole).expect("whole arguments"));
        }
    }
    assert_eq!(serde_json::Value::from(wholes), staged["wholes"]);
    assert!(staging.open_runs().is_empty());
}

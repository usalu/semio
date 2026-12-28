//! 🧊️ What a drawing kept since the first public release depends on: command rows, mutation variants, the relational format and the
//! bytes of the released archive. Later builds add; they never renumber, drop or require anything the release did not write.
use semio_s_artifact_draw_drawing_editor::DrawingCommand;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use store::os_pack::snapshot::{ArtifactPack, ArtifactSqliteSnapshot};

fn record() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧊️first-release/🔣️.json")).expect("release record")
}

fn words(row: &serde_json::Value) -> Vec<&str> {
    row.as_array().expect("recorded rows").iter().map(|word| word.as_str().expect("word")).collect()
}

fn golden_document() -> DrawingSnapshot {
    semio_framework_pack_json::from_json_str(&record()["golden"]["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the released document")
}

#[test]
fn released_command_rows_and_mutation_variants_keep_their_places() {
    let record = record();
    let codec = super::io().native.codec;
    assert_eq!(record["schema"].as_str(), Some(codec.schema.as_str()));
    let mutations: Vec<String> = <DrawingMutation as semio_framework_dsl_record::DslVariants>::variants().into_iter().map(|(keyword, _)| keyword.to_string()).collect();
    assert!(DrawingCommand::TOOL_JOB_IDS.starts_with(&words(&record["commands"])), "a released command row was renumbered or dropped; new rows go at the end: {:?}", DrawingCommand::TOOL_JOB_IDS);
    if record["mutations"].is_null() {
        eprintln!("record these mutation variants: {mutations:?}");
        return;
    }
    let released = words(&record["mutations"]);
    assert!(mutations.len() >= released.len() && mutations.iter().zip(&released).all(|(now, then)| now == then), "a released mutation variant was renumbered or dropped; new variants go at the end: {mutations:?}");
}

#[test]
fn the_released_relational_format_is_only_added_to() {
    let now = <DrawingSnapshot as ArtifactSqliteSnapshot>::SQLITE_SCHEMA;
    let record = record();
    let Some(released) = record["sqliteSchema"].as_str() else {
        eprintln!("record sqliteSchema: {}", serde_json::Value::from(now));
        return;
    };
    store::sqlite_snapshot::require_additive_sqlite_format(released, now).expect("a released table changed");
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 📼️ The released bytes under `value`, else the ones this build writes, printed to be recorded.
fn released_or(value: &serde_json::Value, name: &str, produce: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    match value.as_str() {
        Some(hex) => (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex")).collect(),
        None => {
            let bytes = produce();
            eprintln!("record golden.{name}: "{}"", hex(&bytes));
            bytes
        }
    }
}

#[test]
fn the_released_archive_opens_with_the_same_document() {
    let document = golden_document();
    let bytes = released_or(&record()["golden"]["pack"], "pack", || document.encode_pack());
    assert_eq!(DrawingSnapshot::decode_pack(&bytes).expect("the released archive opens"), document);
}

#[test]
fn the_released_sqlite_file_opens_with_the_same_document() {
    let document = golden_document();
    let mut accept = |_| true;
    let mut control = store::sqlite_snapshot::SqliteSnapshotControl::new(&mut accept, Default::default());
    let bytes = released_or(&record()["golden"]["sqlite"], "sqlite", || {
        let database = document.to_sqlite_database(&mut control).expect("relational projection");
        store::sqlite_snapshot::export_sqlite_database(&database, Default::default(), &mut |_| true).expect("SQLite file")
    });
    let database = store::sqlite_snapshot::import_sqlite_database(&bytes, Default::default(), &mut |_| true).expect("the released file parses");
    assert_eq!(<DrawingSnapshot as ArtifactSqliteSnapshot>::from_sqlite_database(&database, &mut control).expect("the released file opens"), document);
}

type ReleasedStore = store::ArtifactStore<DrawingSnapshot, DrawingMutation>;

async fn opened(envelope: store::os_store::store_schema::ArtifactEnvelope<DrawingSnapshot, DrawingMutation>) -> ReleasedStore {
    let mut document = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("a document store");
    document.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("document owners"));
    document
}

async fn run(document: &mut ReleasedStore, command: store::os_store::store_schema::ArtifactCommand<DrawingMutation>) {
    document.dispatch(command, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a history command");
}

async fn edit(document: &mut ReleasedStore, json: &str) -> DrawingSnapshot {
    let mutation: DrawingMutation = semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a released mutation");
    run(document, store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![mutation], transaction: None }).await;
    document.snapshot_ref().clone()
}

/// 🕰️ Writes the released history: two edits, undo, redo, a third edit, undo, so the saved head still has a redo.
async fn history() -> (Vec<u8>, Vec<u8>, Vec<DrawingSnapshot>) {
    use store::os_store::store_schema::ArtifactCommand;
    let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>(semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA, "released", golden_document(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut document = opened(envelope).await;
    let mut states = vec![golden_document()];
    states.push(edit(&mut document, r#"{"mutation":"setLayerVisible","layerId":"stroked","visible":false}"#).await);
    states.push(edit(&mut document, r#"{"mutation":"setLayerLocked","layerId":"caption","locked":true}"#).await);
    run(&mut document, ArtifactCommand::Undo).await;
    run(&mut document, ArtifactCommand::Redo).await;
    states.push(edit(&mut document, r#"{"mutation":"setLayerOpacity","layerId":"released-shape","opacity":0.5}"#).await);
    run(&mut document, ArtifactCommand::Undo).await;
    let files = document.snapshot_pack().await.expect("the pair saves");
    semio_os_store_test_support::close_plain_test_store(&mut document);
    (files.pack, files.spr, states)
}

#[semio_framework_async_macros::async_test]
async fn the_released_browser_archive_opens_and_walks_its_history() {
    use store::os_store::store_schema::ArtifactCommand;
    let record = record();
    let recorded = &record["golden"]["browser"];
    let (pack, spr, states) = if recorded.is_null() {
        let (pack, spr, states) = history().await;
        let words: Vec<String> = states.iter().map(|state| semio_framework_pack_json::to_json_string(state)).collect();
        eprintln!("record golden.browser: {{"pack":"{}","spr":"{}","states":[{}]}}", hex(&pack), hex(&spr), words.join(","));
        (pack, spr, states)
    } else {
        let states = recorded["states"].as_array().expect("recorded states").iter().map(|state| semio_framework_pack_json::from_json_str(&state.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a recorded state")).collect();
        (released_or(&recorded["pack"], "browser.pack", Vec::new), released_or(&recorded["spr"], "browser.spr", Vec::new), states)
    };
    let parsed = store::os_store::text_format::parse_document_spr::<DrawingSnapshot, DrawingMutation>(&pack, &spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("the released history opens");
    let mut document = opened(parsed.envelope).await;
    assert_eq!(document.snapshot_ref(), &states[2], "the saved position");
    for (command, state) in [(ArtifactCommand::Undo, 1), (ArtifactCommand::Undo, 0), (ArtifactCommand::Redo, 1), (ArtifactCommand::Redo, 2), (ArtifactCommand::Redo, 3)] {
        run(&mut document, command).await;
        assert_eq!(document.snapshot_ref(), &states[state], "state {state}");
    }
    semio_os_store_test_support::close_plain_test_store(&mut document);
}

/// 🖨️ The golden document through the registered export route into `kind`.
fn exported(kind: &str) -> Vec<u8> {
    exported_of(&golden_document(), kind)
}

fn exported_of(document: &DrawingSnapshot, kind: &str) -> Vec<u8> {
    let declaration = super::io();
    let entry = declaration.entries.iter().find(|entry| entry.from.artifact_kind == "s.draw.drawing" && entry.into.artifact_kind == kind).expect("registered export");
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 512 };
    let (mut receive, mut publish) = (|_| true, |_| true);
    let mut decode = semio_framework_value::NativeDecodeControl::new_retained(&mut receive);
    let mut encode = semio_framework_value::NativeEncodeControl::new_retained(&mut publish);
    let mut control = semio_os_kernel::io::io_mechanism::IoRunControl::new(&mut decode, &mut encode, grant);
    match (entry.run)(&semio_framework::io_schema::IoPayload::Binary(document.encode_pack()), &mut control).expect("export").value {
        semio_framework::io_schema::IoPayload::Text(text) => text.into_bytes(),
        semio_framework::io_schema::IoPayload::Binary(bytes) => bytes,
    }
}

fn pixels(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("PNG header");
    let mut data = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut data).expect("PNG frame");
    assert_eq!((frame.color_type, frame.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    data.truncate(frame.buffer_size());
    (frame.width as usize, frame.height as usize, data)
}

#[test]
fn the_released_picture_is_painted_as_it_was() {
    let record = record();
    let tolerance = |name: &str| record["antialias"][name].as_u64().expect("tolerance") as u8;
    let (flat, contrast, edge) = (tolerance("flat"), tolerance("edgeContrast"), tolerance("edge"));
    let picture = exported("s.stdio.png");
    let (width, height, golden) = pixels(&released_or(&record["golden"]["png"], "png", || picture.clone()));
    let (now_width, now_height, now) = pixels(&picture);
    assert_eq!((now_width, now_height), (width, height));
    let far = |a: usize, b: &[u8], c: usize| (0..4).map(|channel| golden[a * 4 + channel].abs_diff(b[c * 4 + channel])).max().unwrap();
    for at in 0..width * height {
        let difference = far(at, &now, at);
        if difference <= flat {
            continue;
        }
        let (x, y) = (at % width, at / width);
        let on_edge = [(x > 0).then(|| at - 1), (x + 1 < width).then(|| at + 1), (y > 0).then(|| at - width), (y + 1 < height).then(|| at + width)].into_iter().flatten().any(|next| far(at, &golden, next) > contrast);
        assert!(on_edge && difference <= edge, "pixel {x},{y} differs by {difference}");
    }
    if record["golden"]["svg"].is_null() {
        eprintln!("record golden.svg: {}", serde_json::Value::from(String::from_utf8(exported("s.stdio.svg")).expect("SVG text")));
    }
}

/// 🗜️ An already folded document: a filled genesis, three edits, the first depending on an operation no journal holds.
async fn folded() -> (Vec<u8>, Vec<u8>, Vec<DrawingSnapshot>) {
    use semio_os_kernel::os_spr;
    let (pack, spr, states) = history_of(3).await;
    let mut log = os_spr::decode_history(&spr, &os_spr::DecodeOptions::default()).await.expect("history decodes");
    let mut edits = os_spr::history::HistoryEdits::empty();
    for (at, edit) in log.edits.iter().enumerate() {
        let mut edit = edit.clone();
        if at == 0 {
            edit.meta.as_mut().expect("operation metadata")[0].dependencies = vec!["operation-folded-away".to_string()];
        }
        edits.push(edit);
    }
    log.edits = edits;
    let spr = os_spr::encode_history(&log, &os_spr::EncodeOptions { write_backwards_section: true, ..os_spr::EncodeOptions::default() }).await.expect("history encodes");
    (pack, spr, states)
}

async fn history_of(count: usize) -> (Vec<u8>, Vec<u8>, Vec<DrawingSnapshot>) {
    let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>(semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA, "folded", golden_document(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut document = opened(envelope).await;
    let mut states = vec![golden_document()];
    let edits = [r#"{"mutation":"setLayerVisible","layerId":"stroked","visible":false}"#, r#"{"mutation":"setLayerLocked","layerId":"caption","locked":true}"#, r#"{"mutation":"setLayerOpacity","layerId":"released-shape","opacity":0.5}"#];
    for json in &edits[..count] {
        states.push(edit(&mut document, json).await);
    }
    let files = document.snapshot_pack().await.expect("the pair saves");
    semio_os_store_test_support::close_plain_test_store(&mut document);
    (files.pack, files.spr, states)
}

async fn reopened(pack: &[u8], spr: &[u8]) -> ReleasedStore {
    let parsed = store::os_store::text_format::parse_document_spr::<DrawingSnapshot, DrawingMutation>(pack, spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("a folded history opens without the operation it names");
    opened(parsed.envelope).await
}

#[semio_framework_async_macros::async_test]
async fn an_already_folded_document_opens_undoes_to_its_genesis_and_goes_on() {
    use store::os_store::store_schema::ArtifactCommand;
    let record = record();
    let recorded = &record["golden"]["folded"];
    let (pack, spr, states) = if recorded.is_null() {
        let (pack, spr, states) = folded().await;
        let words: Vec<String> = states.iter().map(|state| semio_framework_pack_json::to_json_string(state)).collect();
        eprintln!("record golden.folded: {{\"pack\":\"{}\",\"spr\":\"{}\",\"states\":[{}]}}", hex(&pack), hex(&spr), words.join(","));
        (pack, spr, states)
    } else {
        let states = recorded["states"].as_array().expect("recorded states").iter().map(|state| semio_framework_pack_json::from_json_str(&state.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a recorded state")).collect();
        (released_or(&recorded["pack"], "folded.pack", Vec::new), released_or(&recorded["spr"], "folded.spr", Vec::new), states)
    };
    let mut document = reopened(&pack, &spr).await;
    assert_eq!(document.snapshot_ref(), &states[3], "genesis plus three edits");
    for state in [2, 1, 0] {
        run(&mut document, ArtifactCommand::Undo).await;
        assert_eq!(document.snapshot_ref(), &states[state], "state {state}");
    }
    let _ = document.dispatch(ArtifactCommand::Undo, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    assert_eq!(document.snapshot_ref(), &states[0], "no undo past the genesis");
    let after = edit(&mut document, r#"{"mutation":"setLayerLocked","layerId":"stroked","locked":true}"#).await;
    let files = document.snapshot_pack().await.expect("the folded document saves");
    semio_os_store_test_support::close_plain_test_store(&mut document);
    let mut again = reopened(&files.pack, &files.spr).await;
    assert_eq!(again.snapshot_ref(), &after, "reopens equal");
    assert!(!exported_of(again.snapshot_ref(), "s.stdio.svg").is_empty() && !exported_of(again.snapshot_ref(), "s.stdio.png").is_empty());
    semio_os_store_test_support::close_plain_test_store(&mut again);
}

#[test]
fn an_archive_with_a_field_this_build_does_not_declare_is_refused() {
    let document = golden_document();
    let bytes = document.encode_pack();
    assert_eq!(DrawingSnapshot::decode_pack(&bytes).expect("own archive"), document);
    let (envelope, inner) = store::semio_format::unwrap_binary(&bytes).expect("envelope");
    let mut spec = DrawingSnapshot::__dsl_spec();
    let (mut record, _) = store::pack_rt::decode_document(&inner, &spec, &store::PackDecodeOptions::default()).expect("own record");
    spec.fields.push(semio_framework_dsl_record::FieldSpec::new(999, "laterContent", semio_framework_dsl_record::Shape::Bool));
    record.fields.insert(999, semio_framework_dsl_record::FieldValue::Bool(true));
    let later = store::semio_format::wrap_binary(&envelope, &store::pack_rt::encode_document(&spec, &record, &store::PackEncodeOptions::default()).expect("later archive"));
    if record()["golden"]["newerPack"].is_null() {
        eprintln!("record golden.newerPack: \"{}\"", hex(&later));
    }
    let refused = DrawingSnapshot::decode_pack(&later).expect_err("a newer archive is never opened");
    assert!(format!("{refused:?}").contains(store::sqlite_snapshot::NEWER_FORMAT), "{refused:?}");
}

fn row_spec(later: bool) -> semio_framework_dsl_record::RecordSpec {
    let mut fields = vec![semio_framework_dsl_record::FieldSpec::new(1, "kept", semio_framework_dsl_record::Shape::Bool)];
    if later {
        fields.push(semio_framework_dsl_record::FieldSpec::new(2, "later", semio_framework_dsl_record::Shape::Bool));
    }
    semio_framework_dsl_record::RecordSpec::new(None, semio_framework_dsl_record::RecordLayout::Lines, fields)
}

fn table_spec(row: semio_framework_dsl_record::RecordSpecProducer) -> semio_framework_dsl_record::RecordSpec {
    semio_framework_dsl_record::RecordSpec::new(None, semio_framework_dsl_record::RecordLayout::Lines, vec![semio_framework_dsl_record::FieldSpec::new(1, "rows", semio_framework_dsl_record::Shape::Table(row))])
}

#[test]
fn a_column_this_build_does_not_declare_is_reported() {
    let first = semio_framework_dsl_record::RecordSpecProducer { ordinary: || row_spec(false), decoding: |_| Ok(row_spec(false)), encoding: |_| Ok(row_spec(false)) };
    let later = semio_framework_dsl_record::RecordSpecProducer { ordinary: || row_spec(true), decoding: |_| Ok(row_spec(true)), encoding: |_| Ok(row_spec(true)) };
    for used in [false, true] {
        let mut row = semio_framework_dsl_record::RecordValue::default();
        row.fields.insert(1, semio_framework_dsl_record::FieldValue::Bool(true));
        if used {
            row.fields.insert(2, semio_framework_dsl_record::FieldValue::Bool(true));
        }
        let mut record = semio_framework_dsl_record::RecordValue::default();
        record.fields.insert(1, semio_framework_dsl_record::FieldValue::List(vec![semio_framework_dsl_record::FieldValue::Record(row)]));
        let bytes = store::pack_rt::encode_document(&table_spec(later), &record, &store::PackEncodeOptions::default()).expect("later archive");
        let (_, report) = store::pack_rt::decode_document(&bytes, &table_spec(first), &store::PackDecodeOptions::default()).expect("decodes");
        assert_eq!(report.refuse_newer().is_err(), used);
    }
}

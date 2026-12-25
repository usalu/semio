/// 🫴️ A file action driven through the whole reserved job: the guest takes the file page by page, the fake editor's reader finishes in bounded steps, and either exactly one batch is published or nothing is, with the instance ready for the next file.
const SURFACE_FILE_ACTION: crate::app_contract::FileActionSpec = crate::app_contract::FileActionSpec { action: "importCounts", accept: ".counts", media_type: "application/vnd.semio.testkit-counts", maximum_bytes: 33_554_432 };

static SURFACE_FILE_ACTION_PUSHED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SURFACE_FILE_ACTION_FINISHED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SURFACE_FILE_ACTION_EXTENT: std::sync::Mutex<Option<crate::app_contract::DocumentExtent>> = std::sync::Mutex::new(None);

/// 🔢️ Reads big-endian words: the finishing steps, the value count and the values, each of which becomes one mutation; what follows is skipped and a value of -1 is refused.
#[derive(Default)]
struct SurfaceCountsStream {
    word: Vec<u8>,
    steps: Option<u32>,
    expected: Option<u32>,
    values: Vec<i32>,
    notice: Option<crate::app_contract::NaturalFileNotice>,
}

impl crate::app_contract::NaturalFileStream<Vec<SurfaceMutation>> for SurfaceCountsStream {
    fn push(&mut self, chunk: &[u8]) -> Result<(), semio_framework::MediaError> {
        SURFACE_FILE_ACTION_PUSHED.fetch_add(chunk.len(), std::sync::atomic::Ordering::Relaxed);
        for byte in chunk {
            if self.expected.is_some_and(|expected| self.values.len() == expected as usize) {
                return Ok(());
            }
            self.word.push(*byte);
            let Ok(word) = <[u8; 4]>::try_from(self.word.as_slice()) else { continue };
            self.word.clear();
            match (self.steps, self.expected) {
                (None, _) => self.steps = Some(u32::from_be_bytes(word)),
                (Some(_), None) => self.expected = Some(u32::from_be_bytes(word)),
                _ if i32::from_be_bytes(word) == -1 => return Err(semio_framework::MediaError::Payload("importCounts".into(), "a count of -1 cannot be read".into())),
                _ if i32::from_be_bytes(word) == -2 => return Err(semio_framework::MediaError::Payload("importCounts".into(), "natural-file.secret-rejected".into())),
                _ => self.values.push(i32::from_be_bytes(word)),
            }
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<Option<Vec<SurfaceMutation>>, semio_framework::MediaError> {
        SURFACE_FILE_ACTION_FINISHED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let steps = self.steps.get_or_insert(0);
        if *steps > 0 {
            *steps -= 1;
            return Ok(None);
        }
        if !self.values.is_empty() {
            self.notice = Some(crate::app_contract::NaturalFileNotice::new("surface.counts-imported", semio_framework::Severity::Info).with("count", &self.values.len().to_string()));
        }
        Ok(Some(std::mem::take(&mut self.values).into_iter().map(|value| SetSurfaceCount { value }.into()).collect()))
    }

    fn take_notice(&mut self) -> Option<crate::app_contract::NaturalFileNotice> {
        self.notice.take()
    }

    fn measured(&mut self, extent: crate::app_contract::DocumentExtent) {
        *SURFACE_FILE_ACTION_EXTENT.lock().expect("extent") = Some(extent);
    }
}

fn surface_file_action_stream(args: Option<&semio_framework_value::DslValue>) -> Result<Box<dyn crate::app_contract::NaturalFileStream<Vec<SurfaceMutation>>>, semio_framework::MediaError> {
    if matches!(args, Some(semio_framework_value::DslValue::Object(fields)) if fields.iter().any(|(name, _)| name == "refuse")) {
        return Err(semio_framework::MediaError::Payload("importCounts".into(), "the arguments are refused".into()));
    }
    Ok(Box::<SurfaceCountsStream>::default())
}

fn surface_counts_file(row: &serde_json::Value) -> Vec<u8> {
    let values = row["values"].as_array().expect("values");
    let mut file = Vec::new();
    file.extend_from_slice(&(row["finishSteps"].as_u64().unwrap_or(0) as u32).to_be_bytes());
    file.extend_from_slice(&(values.len() as u32).to_be_bytes());
    for value in values {
        file.extend_from_slice(&(value.as_i64().expect("value") as i32).to_be_bytes());
    }
    file.resize(file.len() + row["paddingBytes"].as_u64().unwrap_or(0) as usize, 0);
    file
}

fn surface_counts_args(row: &serde_json::Value) -> Vec<u8> {
    if let Some(bytes) = row["argsBytes"].as_array() {
        return bytes.iter().map(|byte| byte.as_u64().expect("byte") as u8).collect();
    }
    let fields = if row["refuse"] == true { vec![("refuse".to_string(), semio_framework_value::DslValue::Bool(true))] } else { Vec::new() };
    store::pack_rt::encode_wire_value(&semio_framework_value::DslValue::Object(fields))
}

fn surface_notice(bytes: &[u8]) -> serde_json::Value {
    fn json(value: semio_framework_value::DslValue) -> serde_json::Value {
        match value {
            semio_framework_value::DslValue::String(text) => serde_json::Value::String(text),
            semio_framework_value::DslValue::Object(fields) => serde_json::Value::Object(fields.into_iter().map(|(name, value)| (name, json(value))).collect()),
            other => panic!("a notice holds text and objects only: {other:?}"),
        }
    }
    json(store::pack_rt::decode_wire_value(bytes).expect("a notice is a packed value"))
}

/// 🚚️ Takes one file from the offer to its terminal receipt, the way the reactor drives the same owners.
async fn drive_surface_file_action<P: PluginApp>(app: &mut P, row: &serde_json::Value, seq: u64, cx: &mut semio_framework_job::StepContext<'_>) -> (semio_plugin_decl_media::original_media::natural_source::NaturalSourceStatus, Option<Vec<u8>>) {
    use crate::app_testing::artifact_app_laws as laws;
    use semio_framework_replication_command_ingress::CommandPageCursor;
    use semio_plugin_decl_media::original_media::natural_source::{NaturalFileSourceGuest, NaturalSourceStatus as Status};
    use semio_plugin_decl_media::original_media::natural_source_gate::{NaturalSourceBegin, NaturalSourceOffer, NaturalSourceOperation, NATURAL_SOURCE_COMMAND_KIND, NATURAL_SOURCE_PAGE_BYTES};
    use std::sync::atomic::Ordering;
    const TURNS: usize = 100_000;
    let policy = laws::fixture_mounted_policy();
    let fuel = laws::OriginalFixtureCaller::turn_fuel();
    let (grant, _) = cx.original_turn_ceiling();
    macro_rules! turns {
        ($step:expr, $done:pat) => {{
            let mut done = false;
            for _ in 0..TURNS {
                laws::fixture_renew_turn(cx, fuel, grant).expect("the turn is funded");
                if matches!($step, $done) {
                    done = true;
                    break;
                }
            }
            assert!(done, "{}: {} never finished", row["id"], stringify!($step));
        }};
    }
    SURFACE_FILE_ACTION_PUSHED.store(0, Ordering::Relaxed);
    SURFACE_FILE_ACTION_FINISHED.store(0, Ordering::Relaxed);
    let instance = meta("local").instance_id;
    let file = surface_counts_file(row);
    let extent = file.len() as u32;
    let spec = SURFACE_FILE_ACTION;
    let (declaration, maximum) = app.file_action_capability(spec.action, spec.accept, spec.media_type).expect("the action is declared");
    let live = NaturalSourceOperation { operation: 1, generation: 5, instance };
    let mut slot: Option<NaturalFileSourceGuest> = None;
    turns!(NaturalFileSourceGuest::prepare(live, true, declaration, maximum, seq, NaturalSourceOffer { declaration, extent }, &mut slot, cx).expect("prepare"), Status::Accepted);
    app.retain_file_action(Some((spec.action.to_string(), surface_counts_args(row))));
    let source = slot.as_mut().expect("the source is issued");
    let control = NaturalSourceBegin { loan: source.loan(), owner: u64::from(instance), seq, kind: NATURAL_SOURCE_COMMAND_KIND, extent };
    turns!(source.begin(control, live, true, cx).expect("begin"), Status::Accepted);
    let pages = file.chunks(NATURAL_SOURCE_PAGE_BYTES as usize).collect::<Vec<_>>();
    for (index, page) in pages.iter().enumerate() {
        let cursor = CommandPageCursor { owner: u64::from(instance), generation: live.generation, command_index: 0, command_count: 1, instance, seq, kind: NATURAL_SOURCE_COMMAND_KIND, page_index: index as u32, page_count: pages.len() as u32, item_count: 1, metadata: extent };
        let mut incoming = Some((cursor, page.to_vec()));
        turns!(source.stage_page(&mut incoming, live, true, cx).expect("stage"), Status::Pending);
        turns!(source.poll_page(live, true, cx).expect("poll"), Some(_));
        if row["cancel"] == "transfer" {
            turns!(source.cancel(control, live, true, cx).expect("cancel"), Status::Accepted);
            laws::fixture_renew_turn(cx, fuel, grant).expect("the turn is funded");
            return (source.terminal_receipt(cx).expect("receipt").expect("a cancelled transfer has its receipt"), None);
        }
    }
    turns!(source.complete(control, live, true, cx).expect("complete"), Status::Pending);
    let mut cancelled = false;
    for _ in 0..TURNS {
        laws::fixture_renew_turn(cx, fuel, grant).expect("the turn is funded");
        let pushed = SURFACE_FILE_ACTION_PUSHED.load(Ordering::Relaxed);
        let finished = SURFACE_FILE_ACTION_FINISHED.load(Ordering::Relaxed);
        let cancel_now = !cancelled && match row["cancel"].as_str() {
            Some("decoding") => pushed > 0 && finished == 0,
            Some("finishing") => finished > 0,
            _ => false,
        };
        if cancel_now {
            let status = source.cancel(control, live, false, cx).expect("cancel");
            cancelled = status == Status::Pending;
            continue;
        }
        if source.format_runnable() || source.cancellation_pending() {
            app.advance_natural_source_format(source, cx).await.expect("the format owner advances");
        }
        if let Err(fault) = laws::advance_registered_typed_operation_within(app, instance, policy, &mut laws::fixture_identity(), cx, 1).await {
            assert!(row["status"] == "refused" || cancelled, "{}: {fault:?}", row["id"]);
        }
        if app.natural_source_format_closed() {
            laws::fixture_renew_turn(cx, fuel, grant).expect("the turn is funded");
            if cancelled {
                source.retire(true, cx).expect("retire");
            }
            if let Some(status) = source.terminal_receipt(cx).expect("receipt") {
                assert_eq!(cancelled, row["cancel"].is_string(), "{}: the cancel arrived too late or not at all", row["id"]);
                return (status, if cancelled { None } else { source.notice() });
            }
        }
    }
    panic!("{}: no terminal receipt", row["id"]);
}

#[semio_framework_async_macros::async_test]
async fn a_file_action_publishes_one_batch_or_nothing_and_the_next_one_succeeds() {
    use crate::app_testing::artifact_app_laws as laws;
    use semio_plugin_decl_media::original_media::natural_source::NaturalSourceStatus as Status;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🫴️file-action-job/🔣️.json")).expect("file action fixture");
    let mut caller = laws::OriginalFixtureCaller::admit().expect("original caller policy admission");
    let mut context = caller.context();
    let cx = &mut context;
    let policy = laws::fixture_mounted_policy();
    let mut app = new_registered_app::<EditorApp<SurfaceEditorFixture>, _>(surface_manifest(), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), policy, &mut laws::fixture_identity()).await;
    laws::ensure_fixture_cancellation_issuer(&mut app, cx).expect("the instance is born");
    let mut seq = 0;
    for (index, case) in fixture["cases"].as_array().expect("cases").iter().enumerate() {
        let follow = serde_json::json!({ "id": format!("after {}", case["id"]), "values": [1, 100 + index], "status": "accepted", "notice": { "code": "surface.counts-imported", "severity": "info", "params": { "count": "2" } } });
        for row in [case, &follow] {
            seq += 1;
            let before = app.snapshot().expect("snapshot").count;
            let rows = app.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.edit_id.is_some()).count();
            let archive = protocol::encode_document_archive_bytes(&app.document_archive().await.expect("archive")).expect("the archive encodes").len();
            SURFACE_FILE_ACTION_EXTENT.lock().expect("extent").take();
            let (status, notice) = drive_surface_file_action(&mut app, row, seq, cx).await;
            if let Some(extent) = SURFACE_FILE_ACTION_EXTENT.lock().expect("extent").take() {
                assert!(extent.taken() <= archive && archive - extent.taken() <= 8, "{}: {extent:?} against an archive of {archive} bytes", row["id"]);
                assert!(extent.maximum < semio_framework::kernel::COMMAND_MAXIMUM_BYTES && extent.maximum <= protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES);
            } else {
                assert_ne!(row["status"], "accepted", "{}: a recorded file action was measured", row["id"]);
            }
            assert_eq!(notice.map(|bytes| surface_notice(&bytes)), row.get("notice").cloned(), "{}", row["id"]);
            let expected = if row["status"] == "refused" { Status::Refused } else { Status::Accepted };
            assert_eq!(status, expected, "{}", row["id"]);
            let published = row["status"] == "accepted";
            let count = if published { row["values"].as_array().and_then(|values| values.last()).and_then(serde_json::Value::as_i64).expect("last value") as i32 } else { before };
            assert_eq!(app.snapshot().expect("snapshot").count, count, "{}", row["id"]);
            let after = app.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.edit_id.is_some()).count();
            assert_eq!(after, rows + usize::from(published), "{}: one published batch or none", row["id"]);
        }
    }
    close_registered_fixture_app(&mut app, policy, cx).expect("original fixture terminal close");
    let fuel = cx.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original caller paid terminal retirement");
}

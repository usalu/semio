//! 🧪️ Exact native host owners preserve cancellation, retirement and store publication laws.

use crate::op::WriterMutation;
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use store::os_store::owned_schema_decode::ArtifactEnvelopeMutationFieldTarget;
#[allow(unused_imports)]
use semio_framework_value::OwnedValueRetirementFactory;
use crate::host::owned::{WRITER_ENVELOPE_FIELD_BYTES};
use crate::host::owned::*;
use crate::standards::v1::subsets::any::io::binary::mutations::*;
use crate::{schema, WriterSnapshot};
use semio_framework_value::retained_clone::RetainedCloneGrant;

/// 🎟️ Unbounded retained grant: the pre-migration step budget carried no retained limit.
const UNBOUNDED_STEP_GRANT: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };

fn funded_retirement_grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }
}

fn retire_to_terminal<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let grant = funded_retirement_grant();
    let mut bank = semio_framework_value_testing_admission::stocked_bank();
    let mut slot = Some(value);
    let (poll, _) = semio_framework_value_testing_admission::bank_run(&mut bank, grant, 1 << 20, |effect| semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::retirement::admit_owned_retirement(&mut slot, effect)));
    let admitted = match poll {
        semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result.unwrap_or_else(|error| panic!("Writer owner admission refused: {error:?}")),
        semio_framework_value::RetainedWorkPoll::Pending { .. } => panic!("Writer owner admission stayed pending"),
    };
    let (owner, progress) = admitted.expect("the Writer owner is admitted within its exact grant");
    assert!(progress.fits(grant));
    close_retirement(owner);
}

#[semio_framework_async_macros::async_test]
async fn writer_snapshot_and_mutation_owners_retire_to_terminal_within_exact_grants() {
    retire_to_terminal(crate::writer_snapshot_with_text("writer.document", "deep", "plaintext", "writer://deep", "body"));
    retire_to_terminal(WriterMutation::EditText(schema::mutations::EditText { text: "x".repeat(WRITER_ENVELOPE_FIELD_BYTES) }));
    retire_to_terminal(WriterMutation::SpliceText(schema::mutations::SpliceText { start: 0, deleted: "a".into(), insert: "b".into(), before: "c".into(), after: "d".into() }));
}

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct UnusedWriterEditRetirementFactory;

impl store::ArtifactOwnedValueRetirementFactory<protocol::Edit<WriterMutation>> for UnusedWriterEditRetirementFactory {
    fn retirement_birth_bytes(&self, _value: &protocol::Edit<WriterMutation>) -> usize {
        0
    }

    fn retire_owned_work_demand(&self, _value: &protocol::Edit<WriterMutation>) -> Result<u64, semio_framework_value::ValueError> {
        Ok(0)
    }

    fn retire_owned_demands(&self, _value: &protocol::Edit<WriterMutation>) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(Default::default())
    }

    fn retire_owned<'reply>(&self, _value: &mut Option<protocol::Edit<WriterMutation>>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _reply: semio_framework_value::FactoryProducerReply<'reply, dyn semio_framework_value::ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        panic!("successful Writer edit fixtures take the exact decoded owner")
    }

    fn recover_retire_owned<'reply>(&self, _value: &mut Option<protocol::Edit<WriterMutation>>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _reply: semio_framework_value::FactoryProducerReply<'reply, dyn semio_framework_value::ErasedSnapshotRetirement, semio_framework_value::OriginalRetirementFailure>) -> semio_framework_value::FactoryProducerReplyComplete<'reply, semio_framework_value::OriginalRetirementFailure> {
        panic!("successful Writer edit fixtures take the exact decoded owner")
    }
}

fn writer_edit_source(bytes: &[u8]) -> store::os_store::owned_schema_decode::OwnedSchemaRecordCursor {
    const FIELDS: &[store::os_store::owned_schema_decode::OwnedSchemaFieldSpec] = &[store::os_store::owned_schema_decode::OwnedSchemaFieldSpec { id: 1, key: "value", required: true }];
    let mut pages = store::os_store::owned_schema_decode::OwnedSchemaDecodePages::try_with_credits(store::os_store::owned_schema_decode::OwnedSchemaDecodeCredits { maximum_pages: 1, maximum_bytes: bytes.len() }).expect("exact Writer edit page credits");
    pages.admit_page(store::os_store::owned_schema_decode::OwnedSchemaDecodePage::try_from_slice(bytes).expect("bounded Writer edit page")).unwrap_or_else(|_| panic!("pre-admitted Writer edit page"));
    pages.seal().expect("sealed Writer edit source");
    let tokens = store::os_store::owned_schema_decode::OwnedSchemaTokenCursor::try_new(None, pages).unwrap_or_else(|_| panic!("sealed Writer edit tokens"));
    store::os_store::owned_schema_decode::OwnedSchemaRecordCursor::try_new(store::os_store::owned_schema_decode::OwnedSchemaRecordSpec { fields: FIELDS }, tokens).unwrap_or_else(|_| panic!("valid Writer edit wrapper schema"))
}

/// 🧹️ Retires one entry authority (and the mutation array beneath it) to its exact terminal-empty
/// witness. Both assert in `Drop` unless they got there, and a Drop panic raised while the test is
/// already unwinding is a `panic in a destructor during cleanup` → SIGABRT that kills the whole test
/// binary — which is why every exit path of `drive_writer_edit` below goes through here, including
/// the refusal paths a malformed fixture takes.
fn retire_writer_edit_authority(authority: &mut dyn store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryAuthority<protocol::Edit<WriterMutation>>) {
    let mut bank = semio_framework_value_testing_admission::stocked_bank();
    let refusal = |diagnostic: store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic| -> usize { panic!("a Writer edit authority quotes its close: {}", diagnostic.code) };
    for _ in 0..100_000 {
        if authority.terminal_is_empty() {
            return;
        }
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: authority.next_close_copy_byte_demand().unwrap_or_else(refusal).max(WRITER_ENVELOPE_FIELD_BYTES),
            maximum_capacity_bytes: authority.next_close_capacity_byte_demand(WRITER_ENVELOPE_FIELD_BYTES).unwrap_or_else(refusal),
            maximum_release_bytes: authority.next_close_release_byte_demand().unwrap_or_else(refusal),
            maximum_depth: authority.next_close_depth_demand().unwrap_or_else(refusal).max(1),
        };
        let (poll, _) = semio_framework_value_testing_admission::bank_run(&mut bank, grant, 1 << 20, |effect| authority.close_step(effect));
        match poll {
            semio_framework_value::RetainedWorkPoll::Complete(turn) => {
                turn.result.unwrap_or_else(|diagnostic| panic!("a Writer edit authority retires through bounded close steps: {}", diagnostic.code));
            }
            semio_framework_value::RetainedWorkPoll::Pending { .. } => panic!("a Writer edit authority close stayed pending"),
        }
    }
    panic!("Writer edit authority did not reach its terminal-empty witness within its bounded close ladder")
}

fn drive_writer_edit(bytes: &[u8], cancel: semio_framework_job::CancelToken) -> Result<protocol::Edit<WriterMutation>, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
    let mut source = writer_edit_source(bytes);
    let decoder = store::os_store::owned_schema_decode::ArtifactEnvelopeOwnedFieldCatalog::<WriterSnapshot, WriterMutation>::edit_history_decoder(&WriterEnvelopeOwnedFieldCatalog);
    let mut authority = store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryDecoder::begin_entry(
        decoder.as_ref(),
        None,
        store::os_store::owned_schema_decode::OwnedSchemaPath::field("value").expect("bounded Writer test path"),
        std::sync::Arc::new(UnusedWriterEditRetirementFactory),
    );
    let outcome = drive_writer_edit_tokens(&mut source, authority.as_mut(), cancel);
    retire_writer_edit_authority(authority.as_mut());
    outcome
}

fn drive_writer_edit_tokens(
    source: &mut store::os_store::owned_schema_decode::OwnedSchemaRecordCursor,
    authority: &mut dyn store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryAuthority<protocol::Edit<WriterMutation>>,
    cancel: semio_framework_job::CancelToken,
) -> Result<protocol::Edit<WriterMutation>, store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic> {
    let mut pending = None;
    let mut preview_sequence = 0;
    for _ in 0..100_000 {
        let mut context_retained = semio_framework_job::RetainedCloneProgress::default();
        let mut context =
            semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(3, u64::MAX, UNBOUNDED_STEP_GRANT), cancel.clone(), semio_framework_job::default_now_us, &mut preview_sequence, &mut context_retained);
        let field = match pending.take() {
            Some(field) => field,
            None => match source.step(&mut context) {
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::Pending => continue,
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::FieldToken { field_id: 1, token, terminal } => (token, terminal),
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::Fault(diagnostic) => return Err(diagnostic),
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::Cancelled => return Err(store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { code: "writer-envelope.test-source-cancelled", offset: 0, line: 0, column: 0, path: store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT , refusal_kind: semio_framework_value::ValueRefusalKind::InvariantViolated, retained_progress: semio_framework_value::RetainedCloneProgress::default() }),
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::Complete => break,
                store::os_store::owned_schema_decode::OwnedSchemaRecordStep::FieldToken { .. } => unreachable!("single Writer wrapper field"),
            },
        };
        match authority.accept_token(field.0, field.1, source, &mut context) {
            Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::Pending) => pending = Some(field),
            Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::TokenComplete) => {}
            Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::FieldComplete) => {
                return authority.take_value().ok_or(store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { code: "writer-envelope.test-value-missing", offset: 0, line: 0, column: 0, path: store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT , refusal_kind: semio_framework_value::ValueRefusalKind::InvariantViolated, retained_progress: semio_framework_value::RetainedCloneProgress::default() });
            }
            Ok(store::os_store::owned_schema_decode::ArtifactEnvelopeFieldDecodeStep::RecordComplete) => unreachable!("entry authority never owns the wrapper record"),
            Err(diagnostic) => return Err(diagnostic),
        }
    }
    Err(store::os_store::owned_schema_decode::OwnedSchemaDecodeDiagnostic { code: "writer-envelope.test-did-not-complete", offset: 0, line: 0, column: 0, path: store::os_store::owned_schema_decode::OwnedSchemaPath::ROOT , refusal_kind: semio_framework_value::ValueRefusalKind::InvariantViolated, retained_progress: semio_framework_value::RetainedCloneProgress::default() })
}

#[semio_framework_async_macros::async_test]
async fn writer_edit_history_decoder_uses_begin_mutation_and_faults_malformed_input() {
    let edit = protocol::Edit { line: None,
        id: "edit-1".into(),
        actor: None,
        forwards: vec![WriterMutation::RenameWriter(schema::mutations::RenameWriter { new_id: "next".into() })],
        inverse: Vec::new().into(),
        mutation_meta: Vec::new(), verb: None,
        sequence_number: 1,
        started_at: "1".into(),
        finished_at: None,
    };
    let bytes = semio_framework_pack_json::to_json_string(&semio_framework_pack_json::json!({ "value": edit })).into_bytes();
    let decoded = drive_writer_edit(&bytes, semio_framework_job::root_cancel_token()).expect("Writer owns its retained edit and mutation decoders");
    assert_eq!(decoded, edit);
    assert!(drive_writer_edit(br#"{"value":{"id":"broken","forwards":[{"mutation":"unknown","newId":"x"}],"inverse":[],"sequenceNumber":1,"startedAt":"1"}}"#, semio_framework_job::root_cancel_token()).is_err());
    retire_to_terminal(decoded.forwards.into_iter().next().expect("decoded mutation owner"));
}

/// ✍️ Hand-built representative document — used across the artifact's own component tests.
fn jack_snapshot() -> WriterSnapshot {
    crate::writer_snapshot_with_text("writer.document", "jack", "jack", "writer://jack", "MATCH (a:Piece)-[r:Connection]->(b:Piece)\nWHERE a.name = \"core\"\nRETURN a.name, b.name")
}

/// 🧬️ Reaches `jack_snapshot()` from `empty_writer_snapshot()` via the semantic vocabulary —
/// `SetSnapshot` (whole-document replace) is banned, so what used to be one mutation is now the
/// sequence of scalar mutations that actually differ between the two documents (`schema` is
/// identical in both, so it gets no mutation). `EditText` mints its `document` handle from
/// `base.id`/`base.language_id` at apply time, so it must run LAST, after `RenameWriter`/
/// `ChangeLanguage` have already landed — otherwise its handle would target the wrong owner id.
fn jack_mutations() -> Vec<WriterMutation> {
    let jack = jack_snapshot();
    let text = crate::writer_text(&jack);
    vec![
        WriterMutation::RenameWriter(schema::mutations::RenameWriter { new_id: jack.id }),
        WriterMutation::ChangeLanguage(schema::mutations::ChangeLanguage { new_language_id: jack.language_id }),
        WriterMutation::ChangeUri(schema::mutations::ChangeUri { new_uri: jack.uri }),
        WriterMutation::EditText(schema::mutations::EditText { text }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn writer_document_text_round_trips_through_the_store() {
    let mut store = new_writer_store(store::os_store::document_materialize::create_document_envelope(crate::WRITER_DOCUMENT_SCHEMA, "writer", schema::empty_writer_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: jack_mutations(), transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    assert_eq!(store.snapshot().expect("snapshot"), jack_snapshot());
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
}

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law (`POLICY_COMMAND_ENVELOPE_COMPLETENESS_ALLOWLIST`): proves
/// `WriterMutation`'s `Edit` round-trips through `protocol::MutationEnvelope`s beside this file's
/// existing pack round-trip law.
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use protocol::{ArtifactId, Edit, SchemaId};

    let mut store = new_writer_store(store::os_store::document_materialize::create_document_envelope(crate::WRITER_DOCUMENT_SCHEMA, "writer", schema::empty_writer_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: jack_mutations(), transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    let edit: &Edit<WriterMutation> = store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    semio_os_store_test_support::assert_command_envelope_round_trip::<WriterSnapshot, WriterMutation>(edit, &ArtifactId(store.envelope().id.clone()), &SchemaId(store.envelope().schema.clone())).await;
}
//#endregion 🔖️CommandEnvelopeTests

/// 🧯️ LAW: a Drop witness must never turn a REPORTED failure into a process abort. See the identical
/// law in `🎞️animate`'s own binary leaf for the full reasoning: a witness that fires while the thread
/// is already unwinding from a test's own failed assertion becomes a `panic in a destructor during
/// cleanup` — a NON-unwinding abort that kills the whole test binary and hides the first, real
/// failure. Every witness in this file therefore checks `std::thread::panicking()` first, the shape
/// `store::os_store::store_schema::ArtifactEnvelope::drop` already uses.
///
/// This law can only pass when the guard is there: without it the panic below aborts the process
/// instead of being caught here.
#[semio_framework_async_macros::async_test]
async fn a_live_owner_dropped_during_a_panic_unwinds_instead_of_aborting() {
    let decoder = store::os_store::owned_schema_decode::ArtifactEnvelopeOwnedFieldCatalog::<WriterSnapshot, WriterMutation>::edit_history_decoder(&WriterEnvelopeOwnedFieldCatalog);
    let authority = store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryDecoder::begin_entry(
        decoder.as_ref(),
        None,
        store::os_store::owned_schema_decode::OwnedSchemaPath::field("value").expect("bounded Writer test path"),
        std::sync::Arc::new(UnusedWriterEditRetirementFactory),
    );
    assert!(!authority.terminal_is_empty(), "a freshly begun entry authority is NOT terminal-empty, or this law proves nothing");
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _live = authority;
        panic!("a test failure while an undrained edit authority is still live");
    }));
    std::panic::set_hook(previous);
    assert!(outcome.is_err(), "the fixture panic must reach this caller as an unwind");
}

//#region 🔖️HubTailInitialization
/// 🔁️ The hub's catch-up tail of STEP 8 (ticket 26/09/23 C12, captured from hub 7800): a replica folds each operation as a remote edit
/// named after its mutation id. Parsed from the fixture's verbatim wire fields.
fn hub_tail_envelope(value: &serde_json::Value) -> protocol::MutationEnvelope {
    let text = |node: &serde_json::Value| node.as_str().expect("hub tail fixture string").to_string();
    let bytes = |node: &serde_json::Value| node["payload"].as_array().expect("hub tail payload bytes").iter().map(|byte| u8::try_from(byte.as_u64().expect("hub tail byte")).expect("hub tail byte fits u8")).collect::<Vec<u8>>();
    let paged = |node: &serde_json::Value| semio_framework_value::paged::PagedBytes::<{ isize::MAX as usize }>::try_from_slice(&bytes(node)).expect("hub tail payload fits its paged carrier");
    let number = |node: &serde_json::Value| node.as_u64().expect("hub tail timestamp field");
    protocol::MutationEnvelope {
        mutation_id: protocol::MutationId(text(&value["mutation_id"])),
        document_id: protocol::ArtifactId(text(&value["document_id"])),
        actor: protocol::ActorId(text(&value["actor"]).into()),
        dependencies: value["dependencies"].as_array().expect("hub tail dependencies").iter().map(|id| protocol::MutationId(text(id))).collect(),
        observed: value["observed"].as_str().map(|id| protocol::MutationId(id.to_string())),
        target: value["target"].as_array().expect("hub tail target").iter().map(text).collect(),
        diff: protocol::ArtifactDiff { schema: protocol::SchemaId(text(&value["diff"]["schema"])), payload: paged(&value["diff"]) },
        inverse: protocol::InverseMutation { schema: protocol::SchemaId(text(&value["inverse"]["schema"])), payload: paged(&value["inverse"]) },
        timestamp: protocol::HybridLogicalTimestamp { actor: number(&value["timestamp"]["actor"]), physical_ms: number(&value["timestamp"]["physical_ms"]), logical: number(&value["timestamp"]["logical"]) },
        transaction: None, verb: None, line: value["line"].as_str().map(str::to_owned),
        references: None,
    }
}

/// 🌱️ LAW: a document a replica folded from the hub's tail — beside its own local edits, STEP 8's mixed shape — prints and reloads again through the document pack. Every folded operation is
/// an edit whose id IS its only operation's mutation id — one causal node, which SeedHistory used to seed twice and refuse as
/// `duplicate mutation id` (collab-e2e STEP 8: the reload after a Check In showed "Document restore failed … initializer-failed").
/// The reloaded envelope must carry every folded operation.
#[semio_framework_async_macros::async_test]
async fn a_document_folded_from_the_hub_tail_reloads_again() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔁️hub-tail-after-check-in/🔣️.json")).expect("hub tail fixture decodes");
    let document_id = fixture["documentId"].as_str().expect("hub tail document id");
    let tail = fixture["envelopes"].as_array().expect("hub tail envelopes");
    assert_eq!(tail.len(), 17, "the captured tail: four edits, a Check In, eleven two-author edits, a second Check In");
    let current: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔁️hub-tail-after-check-in/🧭️current-checkpoints/🔣️.json")).expect("closed current checkpoint semantics");
    let current_rows = current["checkpoints"].as_array().expect("current checkpoint rows");
    assert_eq!(current_rows.len(), 2);
    for row in current_rows {
        let value = &row["transition"];
        let text = |key: &str| value[key].as_str().expect("current checkpoint string").to_owned();
        let optional = |key: &str| value[key].as_str().map(str::to_owned);
        let checkpoint = protocol::TransitionCheckpoint { checkpoint_id: text("checkpointId"), parent_id: optional("parentId"), change_id: text("changeId"), mutation_ids: value["mutationIds"].as_array().unwrap().iter().map(|id| protocol::MutationId(id.as_str().unwrap().to_owned())).collect(), description: optional("description"), saved_at: text("savedAt"), authors: value["authors"].as_array().unwrap().iter().map(|author| protocol::Author { id: author["id"].as_str().unwrap().to_owned(), name: author["name"].as_str().unwrap().to_owned(), avatar: author["avatar"].as_str().map(str::to_owned) }).collect(), message: optional("message"), timestamp: text("timestamp"), line_id: optional("lineId") };
        let transition = protocol::HistoryTransition::Commit(checkpoint);
        let payload = protocol::encode_history_transition(&transition);
        assert_eq!(protocol::decode_history_transition(&payload).expect("current producer decoder"), transition);
        let envelope = hub_tail_envelope(&tail[row["index"].as_u64().unwrap() as usize]);
        let id = protocol::history_transition_id(&envelope.timestamp, &payload);
        assert_eq!(payload, envelope.diff.payload.to_vec_owner(), "captured checkpoint includes the explicit current line field");
        assert_eq!(id, envelope.mutation_id, "current checkpoint address covers all bytes");
    }
    let mut folded = new_writer_store(store::os_store::document_materialize::create_document_envelope(crate::WRITER_DOCUMENT_SCHEMA, document_id, schema::empty_writer_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid writer store fixture");
    folded.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![schema::mutations::edit_text("user1 typed before the hub tail".to_string())], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a locally authored edit before the tail");
    for value in tail {
        folded.ingest_remote(hub_tail_envelope(value)).await.expect("every operation and transition of the hub tail folds");
    }
    folded.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![schema::mutations::edit_text("user1 typed after the hub tail".to_string())], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a locally authored edit after the tail");
    let hub_actors: std::collections::BTreeSet<&str> = tail.iter().map(|value| value["actor"].as_str().expect("hub tail actor")).collect();
    let edits = &folded.envelope().vcs.edits;
    let from_hub = edits.iter().filter(|edit| edit.actor.as_deref().is_some_and(|actor| hub_actors.contains(actor))).count();
    assert_eq!((from_hub, edits.len() - from_hub), (15, 2), "STEP 8's mixed shape: the hub's 15 operations beside this replica's own 2 edits");
    assert!(edits.iter().all(|edit| edit.mutation_meta.first().and_then(|meta| meta.mutation_id.as_ref()).is_some_and(|id| id.0 == edit.id)), "every edit — folded or authored here — is named after its own operation, the shape SeedHistory must seed once");
    let edit_count = folded.envelope().vcs.edits.len();
    let files = store::os_store::text_format::print_document_pack(folded.envelope()).await.expect("print the folded document pack");
    let parsed: store::os_store::text_format::ParsedDocumentText<WriterSnapshot, WriterMutation> = store::os_store::text_format::parse_document_pack(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("parse the folded document pack");
    let reloaded = parsed.into_envelope();
    assert_eq!(reloaded.vcs.edits.len(), edit_count, "the folded hub tail reloads with every operation and transition, not a duplicate mutation id fault");
    retire_writer_envelope(reloaded);
}
//#endregion 🔖️HubTailInitialization

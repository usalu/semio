#[allow(unused_imports)]
use store::PackError;
use crate::FormsSnapshot;
use crate::standards::v1::subsets::any::io::binary::snapshot::*;
use crate::standards::v1::subsets::any::io::text::snapshot as dsl;
use crate::{forms_children_from_steps, FormStep, FORMS_DOCUMENT_SCHEMA};

#[semio_framework_async_macros::async_test]
async fn snapshot_pack_round_trips_with_composed_children() {
    let steps = vec![FormStep { id: "s1".into(), title: "Step".into(), description: None, blocks: Vec::new(), condition: None }];
    let (structure, results) = forms_children_from_steps(&steps);
    let snapshot = FormsSnapshot { schema: FORMS_DOCUMENT_SCHEMA.into(), id: "forms".into(), version: "1".into(), title: None, definition: Default::default(), responses: Vec::new(), structure, results };
    semio_os_store_test_support::assert_pack_schema_identity(&snapshot);
}

#[semio_framework_async_macros::async_test]
async fn building_component_fixture_pack_agrees_with_dsl() {
    let spec = dsl::parse_dsl(dsl::BUILDING_COMPONENT_EXAMPLE_TEXT).expect("📋️building-component.forms parses");
    semio_os_store_test_support::assert_dsl_pack_equivalence(&spec);
    let bytes = encode(&spec);
    assert_eq!(decode(&bytes).expect("decode"), spec);
}

#[semio_framework_async_macros::async_test]
async fn default_fixture_pack_agrees_with_dsl() {
    let spec = dsl::parse_dsl(dsl::DEFAULT_EXAMPLE_TEXT).expect("📋️default.forms parses");
    semio_os_store_test_support::assert_dsl_pack_equivalence(&spec);
    let bytes = encode(&spec);
    assert_eq!(decode(&bytes).expect("decode"), spec);
}

#[semio_framework_async_macros::async_test]
async fn onboarding_fixture_pack_agrees_with_dsl() {
    let spec = dsl::parse_dsl(dsl::ONBOARDING_EXAMPLE_TEXT).expect("📋️onboarding.forms parses");
    semio_os_store_test_support::assert_dsl_pack_equivalence(&spec);
    let bytes = encode(&spec);
    assert_eq!(decode(&bytes).expect("decode"), spec);
}

//#region 🔖️CommandEnvelopeTests
/// 🎫️ CW7 command-envelope law (`POLICY_COMMAND_ENVELOPE_COMPLETENESS_ALLOWLIST`): proves
/// `FormMutation`'s `CreateStep` round-trips through `protocol::MutationEnvelope`s beside this file's
/// existing dsl/pack round-trip laws (same pattern as `mathematical`'s own
/// `command_envelope_round_trip_holds_for_an_applied_operation`).
#[semio_framework_async_macros::async_test]
async fn command_envelope_round_trip_holds_for_an_applied_operation() {
    use crate::{op::FormMutation, FormStep, FORMS_DOCUMENT_SCHEMA};
    use protocol::{ArtifactId, Edit, SchemaId};
    use store::{os_store::document_materialize::create_document_envelope, os_store::store_schema::ArtifactCommand};

    let document = crate::forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &[FormStep { id: "s".into(), title: "Inputs".into(), description: None, blocks: Vec::new(), condition: None }]);
    let mut store = crate::host::owned::new_forms_store(create_document_envelope(FORMS_DOCUMENT_SCHEMA, "forms-demo", document, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    let step = FormStep { id: "step-2".into(), title: "Review".into(), description: None, blocks: Vec::new(), condition: None };
    store.dispatch(ArtifactCommand::Apply { mutations: vec![FormMutation::CreateStep(crate::mutations::create_step::mutation::CreateStep { step, index: None })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    let edit: &Edit<FormMutation> = store.envelope().vcs.edits.last().expect("dispatch must have recorded an edit");
    semio_os_store_test_support::assert_command_envelope_round_trip::<FormsSnapshot, FormMutation>(edit, &ArtifactId(store.envelope().id.clone()), &SchemaId(store.envelope().schema.clone())).await;
}
//#endregion 🔖️CommandEnvelopeTests

/// 🧫️ The snapshot both implementations share as SQLite bytes, carrying every record kind.
fn shared_snapshot() -> FormsSnapshot {
    use store::sqlite_snapshot::{import_sqlite_database, SqliteSnapshotControl};
    let bytes = include_bytes!("../../../../🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🪶️bytes/🗄️.sqlite");
    let database = import_sqlite_database(bytes, Default::default(), &mut |_| true).expect("shared database");
    let mut callback = |_| true;
    crate::standards::v1::subsets::any::io::sqlite::snapshot::reconstruct(&database, &mut SqliteSnapshotControl::new(&mut callback, Default::default())).expect("shared snapshot")
}

#[semio_framework_async_macros::async_test]
async fn shared_snapshot_survives_pack_bytes() {
    let snapshot = shared_snapshot();
    let bytes = encode(&snapshot);
    let decoded = decode(&bytes).expect("decode");
    assert_eq!(decoded, snapshot);
    assert_eq!(encode(&decoded), bytes);
    let (_, inner) = store::semio_format::unwrap_binary(&bytes).expect("enveloped");
    semio_framework_dsl::verify_protocol_source(COMPONENT_PROTOCOL_SEMIO, &inner).expect("described bytes");
}

#[semio_framework_async_macros::async_test]
async fn truncated_or_corrupt_pack_bytes_are_refused_without_a_panic() {
    let bytes = encode(&shared_snapshot());
    for length in (0..bytes.len()).step_by(7).chain([bytes.len() - 1]) {
        assert!(decode(&bytes[..length]).is_err(), "length {length}");
    }
    for at in (0..bytes.len()).step_by(5) {
        let mut corrupt = bytes.clone();
        corrupt[at] ^= 0xff;
        let _ = decode(&corrupt);
    }
}

#[semio_framework_async_macros::async_test]
async fn structure_child_keeps_every_step_and_question_record() {
    let steps = vec![shared_snapshot().definition.steps.swap_remove(1)];
    assert_eq!(crate::forms_steps_from_structure(&crate::forms_structure_from_steps(&steps)), steps);
}

#[semio_framework_async_macros::async_test]
async fn new_records_and_file_answers_survive_the_document_archive() {
    use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{document_archive_member, encode_document_archive};
    use std::io::Read;
    let mut snapshot = shared_snapshot();
    snapshot.definition.steps.remove(0);
    snapshot.responses.remove(0);
    let bytes = encode_document_archive(&snapshot).expect("archive");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("third-party zip reader");
    let mut text = String::new();
    archive.by_name(&document_archive_member::<FormsSnapshot>()).expect("authoritative member").read_to_string(&mut text).expect("utf-8 member");
    assert_eq!(<FormsSnapshot as semio_os_kernel::os_store::ArtifactDsl>::parse_dsl(&text).expect("member text"), snapshot);
}

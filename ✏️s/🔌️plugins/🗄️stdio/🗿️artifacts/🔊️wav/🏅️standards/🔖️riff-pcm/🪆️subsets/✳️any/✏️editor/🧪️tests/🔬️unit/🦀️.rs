use crate::standards::riff_pcm::subsets::any::schema::mutations::WavMutation;
use crate::{standards::riff_pcm::subsets::any::schema::snapshot::WavData, standards::riff_pcm::subsets::any::schema::snapshot::WavSnapshot};
use crate::{STDIO_WAV_DOCUMENT_SCHEMA, WAV_DIALECT};
use semio_plugin::ArtifactEditor;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::InteractiveJobClassification;
use semio_s_artifact_stdio_contract::editing;
use crate::editor::wav::{WavDetailsProvider};
use crate::editor::wav::*;

/// 🧬️ Registers the document schema wav's declaration contributes — the registered contract every snapshot edit validates
/// against; a fixture editor runs without the plugin assembly that publishes it.
fn register_document_schema() {
    semio_framework_schema_registry::register_artifact_schema_descriptors(vec![crate::standards::riff_pcm::subsets::any::schema::wav_artifact_schema_descriptor()]).expect("the wav document schema registers");
}

#[semio_framework_async_macros::async_test]
async fn create_editor_builds_a_definition_for_the_editor_role() {
    let def = create_wav_editor();
    assert_eq!(def.role, semio_framework::AppRole::Editor);
    assert_eq!(def.dialect, WAV_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<WavEditor as ArtifactEditor>::DIALECT, WAV_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_registers_every_natural_audio_action_as_retained_work() {
    let definition = create_wav_editor();
    for action_id in edit_audio::TOOL_IDS {
        let job = definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter())).find(|action| action.id == *action_id).map(|action| action.semantics.execution.interactive_job).or_else(|| definition.commands.iter().find(|command| command.id == *action_id).map(|command| command.semantics.execution.interactive_job)).expect("natural audio verb");
        assert_eq!(job, InteractiveJobClassification::Migrated);
    }
}

fn quoted_grant(demand: semio_framework_value::RetirementDemand) -> semio_framework_value::retained_clone::RetainedCloneGrant {
    semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}

fn drain_publication(publication: &mut store::os_store::one_item_publication::ArtifactStoreBatchPublication<WavSnapshot, WavMutation>) {
    for _ in 0..4_096 {
        if publication.terminal_is_empty() {
            return;
        }
        let demand = publication.retirement_demands(store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES).expect("WAV publication close demand");
        let step = publication.close_step(quoted_grant(demand)).expect("WAV publication closes");
        if matches!(step, semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
            return;
        }
    }
    panic!("WAV publication did not retire");
}

fn published(event: &editing::SnapshotEditEvent, base: &WavSnapshot) -> WavSnapshot {
    let emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, base).expect("the edit resolves to a kind");
    let mut next = base.clone();
    emit.artifact_mutations.iter().for_each(|mutation| {
        crate::apply_mutation(&mut next, mutation);
    });
    next
}

#[semio_framework_async_macros::async_test]
async fn one_mebibyte_sample_lane_edits_without_generic_value_expansion() {
    register_document_schema();
    let samples = vec![7u8; 1_048_576];
    let snapshot = WavSnapshot { data: WavData::Raw(samples.clone()), ..WavSnapshot::default() };
    let event = editing::SnapshotEditEvent::SetValue { path: "/fmt/sampleRate".into(), value: semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(48_000)) };
    assert!(<WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_is_admitted(&event, &snapshot));
    let next = published(&event, &snapshot);
    assert_eq!(next.fmt.sample_rate, 48_000);
    assert_eq!(next.data, WavData::Raw(samples));
}

#[semio_framework_async_macros::async_test]
async fn data_kind_edit_publishes_the_requested_variant_and_reopens_natively() {
    register_document_schema();
    let mut snapshot = WavSnapshot::default();
    snapshot.fmt.bits_per_sample = 8;
    snapshot.fmt.byte_rate = snapshot.fmt.sample_rate;
    snapshot.fmt.block_align = 1;
    snapshot.data = WavData::Raw(vec![1, 2]);
    let event = editing::SnapshotEditEvent::SetValue { path: "/data/kind".into(), value: semio_framework_value::DslValue::String("pcm8".into()) };
    let next = published(&event, &snapshot);
    assert_eq!(next.data, WavData::Pcm8(vec![1, 2]));
    let emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).expect("data discriminator edit emits");
    let [mutation] = emit.artifact_mutations.as_slice() else { panic!("data discriminator edit must emit one mutation") };
    let published = protocol::apply_diff_cold(<WavMutation as protocol::ColdMutation<WavSnapshot>>::diff(mutation, &snapshot).diff(), &snapshot).expect("data discriminator mutation applies");
    assert_eq!(published.data, WavData::Pcm8(vec![1, 2]));
    let native = crate::standards::riff_pcm::subsets::any::io::encode_wav(&published);
    let reopened = crate::standards::riff_pcm::subsets::any::io::decode_wav(&native).expect("edited WAV reopens");
    assert_eq!(reopened.data, WavData::Pcm8(vec![1, 2]));
}

#[semio_framework_async_macros::async_test]
async fn chunk_layout_and_pad_bytes_are_visible_details_and_an_unaddressed_path_is_refused() {
    register_document_schema();
    let snapshot = WavSnapshot {
        data: WavData::Raw(vec![7]),
        data_pad_byte: 0xA5,
        other_chunks: vec![crate::standards::riff_pcm::subsets::any::schema::snapshot::RiffChunk { fourcc: "JUNK".into(), data: vec![1, 2, 3], pad_byte: 0x7F }],
        chunk_order: vec![
            crate::standards::riff_pcm::subsets::any::schema::snapshot::WavChunkRef::Other(0),
            crate::standards::riff_pcm::subsets::any::schema::snapshot::WavChunkRef::Format,
            crate::standards::riff_pcm::subsets::any::schema::snapshot::WavChunkRef::Samples,
        ],
        ..WavSnapshot::default()
    };
    let provider = WavDetailsProvider::new(&snapshot);
    assert_eq!(editing::SnapshotDetailsProvider::value(&provider, &[editing::SnapshotDetailPathSegment::Key("dataPadByte".into())],), Some(editing::SnapshotDetailValue::Number(semio_framework_value::Number::UInt(0xA5))),);
    assert_eq!(
        editing::SnapshotDetailsProvider::value(&provider, &[editing::SnapshotDetailPathSegment::Key("otherChunks".into()), editing::SnapshotDetailPathSegment::Index(0), editing::SnapshotDetailPathSegment::Key("padByte".into()),],),
        Some(editing::SnapshotDetailValue::Number(semio_framework_value::Number::UInt(0x7F))),
    );
    let event = editing::SnapshotEditEvent::SetValue { path: "/dataPadByte".into(), value: semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(0x5A)) };
    let emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).expect("a pad byte edit resolves to the pad-byte kind");
    assert!(matches!(emit.artifact_mutations.as_slice(), [WavMutation::SetPadBytes(_)]));
    assert_eq!(published(&event, &snapshot).data_pad_byte, 0x5A);
    let schema = editing::SnapshotEditEvent::SetValue { path: "/schema".into(), value: semio_framework_value::DslValue::String("other".into()) };
    let refused = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&schema, &snapshot).err().expect("no kind edits the schema identity");
    assert_eq!(refused.code.0, "stdio.snapshot-edit.unsupported-path");
}

#[semio_framework_async_macros::async_test]
async fn sample_edit_patch_data_replays_and_inverts_without_losing_siblings() {
    register_document_schema();
    let base = WavSnapshot { data: WavData::Raw(vec![1, 2, 3]), ..WavSnapshot::default() };
    let event = editing::SnapshotEditEvent::SetValue { path: "/data/value/1".into(), value: semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(9)) };
    let next = published(&event, &base);
    assert_eq!(next.data, WavData::Raw(vec![1, 9, 3]));
    let emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &base).expect("sample edit emits");
    let [mutation] = emit.artifact_mutations.as_slice() else { panic!("sample edit must emit one mutation") };
    let encoded = <WavMutation as store::OpBinary>::encode_op(mutation).expect("binary encode");
    let decoded = <WavMutation as store::OpBinary>::decode_op(&encoded).expect("binary decode");
    let mut replayed = base.clone();
    crate::apply_mutation(&mut replayed, &decoded);
    assert_eq!(replayed, next);
    for inverse in <WavMutation as protocol::ColdMutation<WavSnapshot>>::inverse(mutation, &base).expect("valid retained mutation inverse fixture") {
        crate::apply_mutation(&mut replayed, &inverse);
    }
    assert_eq!(replayed, base);
}

#[semio_framework_async_macros::async_test]
async fn large_sample_edit_publishes_cancels_undoes_redoes_and_preserves_metadata() {
    register_document_schema();
    let sample_count = 2_097_152;
    let edit_index = 1_500_000;
    let snapshot = WavSnapshot { data: WavData::Raw(vec![7; sample_count]), ..WavSnapshot::default() };
    let event = editing::SnapshotEditEvent::SetValue { path: format!("/data/value/{edit_index}"), value: semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(9)) };
    let started = std::time::Instant::now();
    let emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&event, &snapshot).expect("sample edit emits");
    assert!(started.elapsed() < std::time::Duration::from_secs(2), "one sample edit of a {sample_count}-sample document took {:?}", started.elapsed());
    let [mutation] = emit.artifact_mutations.as_slice() else { panic!("sample edit must emit one mutation") };
    assert!(matches!(mutation, WavMutation::PatchData(_)));
    assert!(<WavMutation as protocol::OpBinary>::encode_op(mutation).expect("patch encodes").len() < store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES);

    let envelope = store::os_store::document_materialize::create_document_envelope(STDIO_WAV_DOCUMENT_SCHEMA, "wav-large-sample-publication", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("WAV store opens");
    store.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<WavSnapshot, WavMutation>().expect("funded WAV owners")).map_err(|(error, _)| error).expect("WAV owners install");
    let factory = <WavEditor as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().expect("WAV retained factory");
    let generation = store.generation_now();
    let root = store.snapshot_root();
    let mut cancelled = store
        .begin_apply_batch(semio_framework_job::OperationId(1), generation, store.content_revision_now(), "wav-large-sample-cancel".into(), vec![mutation.clone()], store::os_store::store_schema::HistoryLane::Document, Some(&factory), None)
        .expect("bounded patch cancellation candidate admits");
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES, maximum_capacity_bytes: store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES, maximum_release_bytes: store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES, maximum_depth: 64 };
    for _ in 0..64 {
        match store.advance_apply_batch(&mut cancelled, grant).expect("cancel candidate advances") {
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_) => panic!("candidate published before its cancellation point"),
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Progress(_) if cancelled.staged_items() == 1 => break,
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked => panic!("cancel candidate blocked"),
            _ => {}
        }
    }
    assert!(store.cancel_apply_batch(&mut cancelled));
    drain_publication(&mut cancelled);
    assert!(cancelled.terminal_is_empty());
    drop(cancelled);
    assert_eq!(store.generation_now(), generation);
    assert!(std::sync::Arc::ptr_eq(&root, &store.snapshot_root()));

    let mut publication = store
        .begin_apply_batch(
            semio_framework_job::OperationId(2),
            store.generation_now(),
            store.content_revision_now(),
            "wav-large-sample-publication".into(),
            vec![mutation.clone()],
            store::os_store::store_schema::HistoryLane::Document,
            Some(&factory),
            None,
        )
        .expect("bounded patch admits despite the one-mebibyte base snapshot");
    let mut published = false;
    for _ in 0..64 {
        match store.advance_apply_batch(&mut publication, grant).expect("retained publication advances") {
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_) => {
                published = true;
                break;
            }
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked => panic!("admitted WAV patch blocked"),
            _ => {}
        }
    }
    assert!(published);
    let WavData::Raw(samples) = &store.snapshot_ref().data else { panic!("raw samples retained") };
    assert_eq!(samples.len(), sample_count);
    assert_eq!(samples[edit_index], 9);
    assert!(publication.acknowledge());
    drain_publication(&mut publication);
    assert!(publication.terminal_is_empty());
    drop(publication);

    semio_plugin::with_authoring_identity!(|identity| store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo, &mut identity).await).expect("patch undo");
    let WavData::Raw(samples) = &store.snapshot_ref().data else { panic!("raw samples retained after undo") };
    assert_eq!(samples.len(), sample_count);
    assert_eq!(samples[edit_index], 7);
    semio_plugin::with_authoring_identity!(|identity| store.dispatch(store::os_store::store_schema::ArtifactCommand::Redo, &mut identity).await).expect("patch redo");
    let WavData::Raw(samples) = &store.snapshot_ref().data else { panic!("raw samples retained after redo") };
    assert_eq!(samples.len(), sample_count);
    assert_eq!(samples[edit_index], 9);

    let fmt_event = editing::SnapshotEditEvent::SetValue { path: "/fmt/sampleRate".into(), value: semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(48_000)) };
    let fmt_emit = <WavEditor as editing::SnapshotEditingEditor>::snapshot_edit_emit(&fmt_event, store.snapshot_ref()).expect("metadata edit emits");
    let [fmt_mutation] = fmt_emit.artifact_mutations.as_slice() else { panic!("metadata edit must emit one mutation") };
    assert!(matches!(fmt_mutation, WavMutation::SetFmt(_)), "one format field publishes as the format leaf");
    let mut metadata_publication = store
        .begin_apply_batch(
            semio_framework_job::OperationId(3),
            store.generation_now(),
            store.content_revision_now(),
            "wav-large-metadata-publication".into(),
            vec![fmt_mutation.clone()],
            store::os_store::store_schema::HistoryLane::Document,
            Some(&factory),
            None,
        )
        .expect("small metadata mutation admits against a two-mebibyte snapshot");
    let mut metadata_published = false;
    for _ in 0..64 {
        match store.advance_apply_batch(&mut metadata_publication, grant).expect("metadata publication advances") {
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_) => {
                metadata_published = true;
                break;
            }
            store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked => panic!("admitted WAV metadata edit blocked"),
            _ => {}
        }
    }
    assert!(metadata_published);
    assert_eq!(store.snapshot_ref().fmt.sample_rate, 48_000);
    let WavData::Raw(samples) = &store.snapshot_ref().data else { panic!("raw samples retained after metadata edit") };
    assert_eq!(samples.len(), sample_count);
    assert_eq!(samples[edit_index], 9);
    assert!(metadata_publication.acknowledge());
    drain_publication(&mut metadata_publication);
    assert!(metadata_publication.terminal_is_empty());
    drop(metadata_publication);
    semio_plugin::with_authoring_identity!(|identity| store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo, &mut identity).await).expect("metadata undo");
    assert_eq!(store.snapshot_ref().fmt.sample_rate, 44_100);
    semio_plugin::with_authoring_identity!(|identity| store.dispatch(store::os_store::store_schema::ArtifactCommand::Redo, &mut identity).await).expect("metadata redo");
    assert_eq!(store.snapshot_ref().fmt.sample_rate, 48_000);
    let native = crate::standards::riff_pcm::subsets::any::io::encode_wav(store.snapshot_ref());
    let reopened = crate::standards::riff_pcm::subsets::any::io::decode_wav(&native).expect("edited native WAV reopens");
    assert_eq!(reopened.fmt.sample_rate, 48_000);
    assert_eq!(crate::standards::riff_pcm::subsets::any::io::encode_wav(&reopened), native, "native WAV bytes stabilize after reopen");

    let mut disposer = semio_plugin::ArtifactDocumentStoreDisposer::<WavSnapshot, WavMutation>::new();
    for _ in 0..100_000 {
        let demand = semio_plugin::ArtifactOwnedDisposer::retirement_demands(&disposer, &store, store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).expect("WAV store close demand");
        let funded = quoted_grant(demand);
        let step = semio_plugin::ArtifactOwnedDisposer::close_step(&mut disposer, &mut store, funded).expect("WAV store closes");
        if matches!(step, semio_plugin::PluginLifecycleStep::Complete(_)) {
            break;
        }
    }
    assert!(semio_plugin::ArtifactOwnedDisposer::terminal_is_empty(&disposer, &store));
}

semio_plugin::history_edit_acceptance_law!("stdio", crate::editor::wav::WavEditor, || semio_plugin::App { definition: crate::editor::wav::create_wav_editor(), examples: Vec::new() }, "../../🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any");

#[semio_framework_async_macros::async_test]
async fn natural_file_route_uses_plugin_media_and_isolates_fresh_owner_history() {
    use semio_plugin::plugin_app_close_prelude::{MediaArtifact, MediaArtifactDescriptor};
    use semio_plugin::{artifact_app_laws, EditorApp, MediaWireFormat, PluginApp, NATURAL_FILE_PORT};
    let source = crate::standards::riff_pcm::subsets::any::io::try_encode_wav(&WavSnapshot {
        fmt: crate::standards::riff_pcm::subsets::any::schema::snapshot::WavFmt { channels: 1, sample_rate: 8_000, byte_rate: 16_000, block_align: 2, bits_per_sample: 16, ..Default::default() },
        data: WavData::Pcm16(vec![0, 1_024, -1_024, 0]),
        ..WavSnapshot::default()
    })
    .expect("neutral natural WAV fixture encodes");
    let codec = <WavEditor as ArtifactEditor>::natural_file_codec().expect("paired natural codec");
    assert_eq!((codec.format_kind, codec.extension, codec.media_type, codec.binary), ("s.stdio.wav@riff-pcm", ".wav", "audio/wav", true));
    let artifact = MediaArtifact {
        descriptor: MediaArtifactDescriptor {
            edge_id: None,
            port_id: Some(NATURAL_FILE_PORT.into()),
            kind_id: Some(codec.format_kind.into()),
            media_type: None,
            wire: MediaWireFormat::Binary { format_kind: codec.format_kind.into() },
            blob_hash: None,
        },
        data: source,
    };
    let initial = <WavEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::new_registered_app::<EditorApp<WavEditor>, _>(async { semio_plugin::App { definition: create_wav_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    let mut outside = artifact.clone();
    outside.data.push(0x7f);
    semio_plugin::artifact_app_laws::consume_media(&mut app, NATURAL_FILE_PORT, artifact, scope.cx()).await.expect("registered natural import");
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).expect("natural import publishes");
    let opened = app.snapshot().expect("opened snapshot").clone();
    let refused = match semio_plugin::artifact_app_laws::consume_media(&mut app, NATURAL_FILE_PORT, outside, scope.cx()).await {
        Err(_) => true,
        Ok(_) => semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).is_err(),
    };
    assert!(refused);
    assert_eq!(app.snapshot().expect("refused WAV preserves the owner"), opened);
    let saved = semio_s_artifact_stdio_contract::testing::with_encoding_async(async |native_owner| semio_plugin::artifact_app_laws::produce_fixture_media(&mut app, NATURAL_FILE_PORT, native_owner, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).await).await.expect("registered natural save");
    assert_eq!(saved.descriptor.port_id.as_deref(), Some(NATURAL_FILE_PORT));
    assert_eq!(saved.descriptor.kind_id.as_deref(), Some(codec.format_kind));
    let oracle = semio_s_artifact_stdio_wav_test_oracle::standards::v_riff_pcm::subsets::any::oracle_identity_round_trip(&saved.data).expect("riff independently reopens and writes the WAV export");
    let observed = semio_s_artifact_stdio_wav_test_oracle::standards::v_riff_pcm::subsets::any::project_wav_mutation(&saved.data).expect("project WAV export");
    let expected = semio_s_artifact_stdio_wav_test_oracle::standards::v_riff_pcm::subsets::any::project_wav_mutation(&oracle).expect("project independent WAV output");
    assert_eq!(observed, expected);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut reopened = semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::new_registered_app::<EditorApp<WavEditor>, _>(async { semio_plugin::App { definition: create_wav_editor(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity).await);
    reopened.bind_instance_id(2).await;
    semio_plugin::artifact_app_laws::consume_media(&mut reopened, NATURAL_FILE_PORT, saved, scope.cx()).await.expect("fresh owner imports exported bytes");
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_registered_typed_operation(&mut reopened, 2, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await).expect("fresh owner import publishes");
    let reopened_snapshot = reopened.snapshot().expect("reopened snapshot").clone();
    assert_eq!(reopened_snapshot, opened);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "undo", 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().expect("source undo snapshot"), initial);
    assert_eq!(reopened.snapshot().expect("reopened snapshot remains isolated"), reopened_snapshot);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut app, "redo", 1, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(app.snapshot().expect("source redo snapshot"), opened);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut reopened, "undo", 2, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(reopened.snapshot().expect("reopened undo snapshot"), initial);
    assert_eq!(app.snapshot().expect("source remains isolated"), opened);
    semio_plugin::with_authoring_identity!(|identity| artifact_app_laws::settle_history_verb(&mut reopened, "redo", 2, semio_s_artifact_stdio_contract::testing::mounted_policy(), &mut identity, scope.cx()).await);
    assert_eq!(reopened.snapshot().expect("reopened redo snapshot"), reopened_snapshot);
    artifact_app_laws::close_registered_fixture_app(&mut reopened, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("original caller paid app close");
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<WavEditor>>(create_wav_editor).await;
}

#[test]
fn native_snapshot_manifest_and_projection_follow_the_shared_law() {
    use semio_framework_dsl_record::{DslField, native_encoding::FieldProjectionView as V};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📸️snapshot-export.json")).unwrap();
    let definition = create_wav_editor();
    let command = definition.commands.iter().find(|command| command.id == law["action"].as_str().unwrap()).unwrap();
    assert_eq!(command.category, law["category"].as_str().unwrap());
    for (argument, key) in [("outputPort", "port"), ("filename", "filename"), ("mediaType", "mediaType"), ("formatKind", "formatKind")] {
        assert_eq!(command.args.iter().find(|arg| arg.id == argument).unwrap().default.as_ref().and_then(|value| value.as_str()), law[key].as_str());
    }
    assert!(definition.io.ports.iter().any(|port| port.id == law["port"].as_str().unwrap()));
    for case in law["samples"].as_array().unwrap() {
        let data = match case["kind"].as_str().unwrap() {
            "pcm16" => WavData::Pcm16(vec![-32768, 123, 32767]),
            "pcm8" => WavData::Pcm8(vec![0, 128, 255]),
            "float32" => WavData::Float32(vec![-1.0, 0.0, 0.5]),
            "raw" => WavData::Raw(vec![1, 2, 3]),
            _ => unreachable!(),
        };
        assert!(matches!(DslField::projection_view(&data, &[]).unwrap(), V::Record(&[1, 2, 3, 4, 5])));
        assert!(matches!(DslField::projection_view(&data, &[0]).unwrap(), V::Enum(n) if u64::from(n) == case["ordinal"].as_u64().unwrap()));
        let slot = case["slot"].as_u64().unwrap() as usize;
        assert!(matches!(DslField::projection_view(&data, &[slot]).unwrap(), V::List(3)));
        for index in 0..3 {
            let actual = match DslField::projection_view(&data, &[slot, index]).unwrap() {
                V::Int(v) => v as f64, V::UInt(v) => v as f64, V::Float(v) => v, _ => panic!("expected sample"),
            };
            assert_eq!(actual, case["values"][index].as_f64().unwrap());
        }
    }
}

#[test]
fn chunk_order_projection_preserves_variant_and_index() {
    use crate::standards::riff_pcm::subsets::any::schema::snapshot::WavChunkRef;
    use semio_framework_dsl_record::{DslField, native_encoding::FieldProjectionView as V};
    for (item, kind, index) in [(WavChunkRef::Format, 0, None), (WavChunkRef::Samples, 1, None), (WavChunkRef::Other(42), 2, Some(42))] {
        assert!(matches!(DslField::projection_view(&item, &[]).unwrap(), V::Record(&[1, 2])));
        assert!(matches!(DslField::projection_view(&item, &[0]).unwrap(), V::Enum(actual) if actual == kind));
        match (DslField::projection_view(&item, &[1]).unwrap(), index) {
            (V::Absent, None) => {}, (V::UInt(actual), Some(expected)) => assert_eq!(actual, expected), _ => panic!("unexpected chunk index"),
        }
    }
}

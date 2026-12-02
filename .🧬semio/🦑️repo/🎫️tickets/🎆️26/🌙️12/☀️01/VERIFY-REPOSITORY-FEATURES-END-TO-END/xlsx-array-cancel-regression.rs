// Ticket test input: include within each XLSX editor's unit test module after adapting the fixture path.
// This is an uncompiled regression proposal, not product source or a runtime result.
macro_rules! array_lookup_cancellation_law {
    ($name:ident, $editor:ty, $command:expr) => {
        #[semio_framework_async_macros::async_test]
        async fn $name() {
            use semio_plugin::artifact_app_laws::OriginalWorkFixture;
            use semio_plugin::plugin_app_close_prelude::store;
            use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandSnapshotRead, ArtifactCommandWorkStep};
            use semio_s_artifact_stdio_contract::editing::BoundedNativeEditingEditor;
            use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook, STDIO_XLSX_DOCUMENT_SCHEMA}};
            use semio_framework_value::retained_clone::RetainedCloneGrant;

            let case: serde_json::Value = serde_json::from_str(include_str!("xlsx-array-cancel-case.json")).unwrap();
            let count = case["sheetCount"].as_u64().unwrap() as usize;
            let target = case["targetSheet"].as_str().unwrap();
            let snapshot = build_minimal_xlsx(XlsxWorkbook {
                sheets: (0..count).map(|i| XlsxSheet { name: format!("Sheet {i}"), cells: vec![] }).collect(),
                ..Default::default()
            });
            assert_eq!(snapshot.project_workbook().unwrap().sheets.len(), count);
            let before = snapshot.clone();
            let envelope = store::os_store::document_materialize::create_document_envelope(
                STDIO_XLSX_DOCUMENT_SCHEMA, "array-lookup-cancel", snapshot, None,
                &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
            );
            let store = store::ArtifactStore::<XlsxSnapshot, XlsxMutation>::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(
                envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),
            ).await.unwrap();
            let root = store.snapshot_root();
            let revision = store.content_revision_now();
            let generation = store.generation_now();
            let command = ($command)(target, case["range"].as_str().unwrap(), case["formula"].as_str().unwrap());
            let config = NoConfig::default();
            let history = semio_plugin::HistoryView::empty();
            let interaction = protocol::InteractionState::default();
            let hover = semio_plugin::app::InteractionHoverState::default();
            let operation = semio_plugin::AppOperationContext {
                app_instance_id: 1, parent_document_id: "array-lookup-cancel".into(), operation_id: 991,
                generation, canonical_base_revision: revision, authoring_seed: "array-cancel".into(),
                retained: OriginalWorkFixture::stock(),
            };
            let input = ArtifactCommandInputs {
                snapshot_owner: Some(&root), snapshot: root.as_ref(), command: &command,
                snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation),
                config: &config, history: &history, interaction: &interaction, hover: &hover,
                context: None, operation: &operation,
            };
            let mut work = <$editor as BoundedNativeEditingEditor>::native_edit_work("create-array-formula");
            let mut scope = OriginalWorkFixture::hosted(1 << 44);
            let stock = OriginalWorkFixture::stock();
            let mut lookup_turns = 0;
            for _ in 0..case["maxTurns"].as_u64().unwrap() {
                let demand = work.work_demands(&input, stock.maximum_copy_bytes).unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes,
                    maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes,
                    maximum_depth: demand.depth.max(1) };
                let step = scope.work_turn(grant, 1, |cx| {
                    assert!(cx.retained_work_can_enter(demand));
                    work.step(&input, cx)
                }).unwrap();
                match step {
                    ArtifactCommandWorkStep::Pending { stage, .. } | ArtifactCommandWorkStep::Replay { stage, .. } | ArtifactCommandWorkStep::Progress { stage, .. } => {
                        if stage == "xlsx-worksheet-lookup" { lookup_turns += 1; }
                    }
                    _ => panic!("array creation completed before cancellation during lookup"),
                }
                if lookup_turns == case["requiredLookupTurns"].as_u64().unwrap() { break; }
            }
            assert_eq!(lookup_turns, case["requiredLookupTurns"].as_u64().unwrap());
            scope.cancel().cancel_now();
            work.begin_close();
            for _ in 0..case["maxTurns"].as_u64().unwrap() {
                if work.terminal_is_empty() { break; }
                let grant = RetainedCloneGrant { maximum_items: 1,
                    maximum_copy_bytes: work.next_close_copy_byte_demand().unwrap(),
                    maximum_capacity_bytes: work.next_close_capacity_byte_demand(stock.maximum_copy_bytes).unwrap(),
                    maximum_release_bytes: work.next_close_release_byte_demand().unwrap(),
                    maximum_depth: work.next_close_depth_demand().unwrap().max(1) };
                scope.close(&mut work, grant).unwrap();
            }
            assert!(work.terminal_is_empty());
            assert!(std::sync::Arc::ptr_eq(&root, &store.snapshot_root()));
            assert_eq!(*store.snapshot_root(), before);
            assert_eq!(store.content_revision_now(), revision);
            assert_eq!(store.generation_now(), generation);
            drop(work);
            scope.finish();
        }
    };
}

// Instantiate in each respective unit module:
// array_lookup_cancellation_law!(base_array_lookup_cancel, XlsxEditor, |sheet: &str, range: &str, value: &str|
//     semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name: sheet.into(), range: range.into(), value: value.into() }));
// Replace XlsxEditor/XlsxEditorCommand by XlsxStrictEditor/XlsxStrictEditorCommand and
// XlsxTransitionalEditor/XlsxTransitionalEditorCommand in the other two modules.

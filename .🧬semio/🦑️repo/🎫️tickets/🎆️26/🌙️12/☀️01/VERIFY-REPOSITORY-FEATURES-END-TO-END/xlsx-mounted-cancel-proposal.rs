// Ticket-only test-first input. The mounted adapter and lookup stage are not implemented.
macro_rules! mounted_array_cancel_law {
    ($test:ident, $mount:path) => {
        #[semio_framework_async_macros::async_test]
        async fn $test() {
            let case: serde_json::Value = serde_json::from_str(include_str!("xlsx-array-cancel-case.json")).unwrap();
            let sheet = case["targetSheet"].as_str().unwrap();
            let mut app = $mount(case["sheetCount"].as_u64().unwrap() as usize).await;
            let before = app.store_observation().await;
            let before_package = app.export_package().await;
            app.dispatch("create-array-formula", serde_json::json!({
                "sheetName": sheet, "range": case["range"], "value": case["formula"]
            })).await.unwrap();
            let mut lookup_turns = 0;
            for _ in 0..case["maxTurns"].as_u64().unwrap() {
                let turn = app.tick_one_work_unit().await;
                assert!(!turn.published && turn.fault.is_none());
                if turn.stage.as_deref() == Some("xlsx-worksheet-lookup") {
                    assert!(turn.captured_store_read_issuer);
                    lookup_turns += 1;
                    if lookup_turns == case["requiredLookupTurns"].as_u64().unwrap() { break; }
                }
                assert!(turn.pending, "creation finished before cancellable lookup");
            }
            assert_eq!(lookup_turns, case["requiredLookupTurns"].as_u64().unwrap());
            app.cancel_exact_current_operation().await.unwrap();
            let mut terminal = false;
            for _ in 0..case["maxTurns"].as_u64().unwrap() {
                let turn = app.tick_and_acknowledge().await;
                assert!(!turn.published && turn.fault.is_none());
                terminal |= turn.cancel_terminal;
                if turn.retired { break; }
            }
            assert!(terminal && app.operation_is_retired());
            assert_eq!(app.store_observation().await, before);
            let after_package = app.export_package().await;
            app.independent_package_assert_unchanged(&before_package, &after_package).await;
            for _ in 0..3 {
                let turn = app.tick_and_acknowledge().await;
                assert!(!turn.published && !turn.completed && !turn.has_effect);
            }
            let write = &case["followup"];
            let row = write["row"].as_u64().unwrap() as u32;
            let column = write["column"].as_u64().unwrap() as u32;
            let value = write["value"].to_string();
            let revision = app.vacancy_revision(sheet, row, column).await;
            app.dispatch("set-cell", serde_json::json!({
                "sheetName": sheet, "row": row, "column": column,
                "revision": revision, "value": value, "locale": "en"
            })).await.unwrap();
            app.settle_successfully().await;
            assert_eq!(app.independent_cell_value(sheet, row, column).await, value);
            assert!(app.no_array_declaration(sheet, case["range"].as_str().unwrap()).await);
            assert_eq!(app.committed_edit_count().await, before.committed_edits + 1);
            app.close_and_retire().await;
        }
    };
}

// Instantiate against the three real mounted profile adapters:
// mounted_array_cancel_law!(base_mounted_array_cancel, mount_base_xlsx);
// mounted_array_cancel_law!(strict_mounted_array_cancel, mount_strict_xlsx);
// mounted_array_cancel_law!(transitional_mounted_array_cancel, mount_transitional_xlsx);

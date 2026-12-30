//! 🧪 Cancels direct-entry validation after its original emission is retained.
use super::*;

#[semio_framework_async_macros::async_test]
async fn cancel_direct_entry_after_progress_retires_its_emission_and_allows_retry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("validation-cas.json")).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &fixture, |snapshot| {
        let address = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address(snapshot, "Sheet 0").unwrap();
        let semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Element { children, .. } = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap() else { panic!("worksheet root"); };
        for _ in 0..64 { children.push(semio_s_artifact_stdio_xml::schema::snapshot::XmlNode::Text { text: " ".into() }); }
    }).await;
    let original = app.0.snapshot().unwrap();
    let revision = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_target_revision(&original, "Sheet 0", 1, 0).unwrap();
    let reads = app.0.stores.store.outstanding_snapshot_read_count();
    let input = serde_json::json!({"sheetName":"Sheet 0","row":1,"column":0,"revision":revision,"value":"5","locale":"en"});
    mounted_dispatch(&mut app, "set-cell", input.clone()).await;
    let mut progress = None;
    for _ in 0..2048 {
        progress = app.0.tools.operation_progress_snapshot().into_iter().find(|operation| operation.tool_id == "set-cell" && operation.completed_units >= 3);
        if progress.is_some() { break; }
        let (_, _, finished) = mounted_laws::advance_registered_typed_operation_within(&mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(), &mut mounted_laws::fixture_identity(), app.1.cx(), 1).await.expect("advance the paid validation scan");
        assert!(!finished, "validation completed before its cancellable scan");
    }
    let progress = progress.expect("validation must expose retained progress");
    assert_eq!(app.0.snapshot().unwrap(), original);
    let cancel = serde_json::json!({"operationId":format!("{:016x}",progress.operation_id),"generation":format!("{:016x}",progress.generation)});
    mounted_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(semio_framework_value::DslValue::from(&cancel)), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("cancel the exact mounted operation");
    let cancelled = mounted_settle(&mut app).await;
    assert!(cancelled.lanes.contains(&TypedOperationResultLane::Terminal));
    assert!(!cancelled.lanes.contains(&TypedOperationResultLane::Fault));
    assert_eq!(app.0.snapshot().unwrap(), original);
    assert_eq!(mounted_edits(&mut app).await, 0);
    assert_eq!(app.0.stores.store.outstanding_snapshot_read_count(), reads);
    mounted_dispatch(&mut app, "set-cell", input).await;
    let completed = mounted_settle(&mut app).await;
    assert!(!completed.lanes.contains(&TypedOperationResultLane::Fault));
    assert_ne!(app.0.snapshot().unwrap(), original);
    assert_eq!(mounted_edits(&mut app).await, 1);
}

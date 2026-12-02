#[derive(Clone, Copy, PartialEq, Eq)]
struct MountedLookupReceipt {
    operation: u64,
    generation: u64,
    charged_lookup_turns: usize,
}

fn mounted_cancel_arguments(lookup: MountedLookupReceipt) -> serde_json::Value {
    serde_json::json!({
        "operationId": format!("{:016x}", lookup.operation),
        "generation": format!("{:016x}", lookup.generation),
    })
}

async fn mounted_array_cancel(
    app: &mut MountedXlsx,
    case: &serde_json::Value,
    mut take_lookup: impl FnMut(&mut MountedXlsx) -> Option<MountedLookupReceipt>,
) {
    use calamine::Reader;
    mounted_load_workbook(app, case).await;
    let before = app.0.snapshot().expect("mounted workbook");
    let generation = app.0.artifact_generation_now();
    let edits = mounted_edits(app).await;
    let sheet = case["targetSheet"].as_str().expect("sheet name");
    let max_turns = case["maxTurns"].as_u64().expect("turn limit") as usize;
    let required = case["requiredLookupTurns"].as_u64().expect("lookup turns") as usize;
    assert!(required > 0);
    mounted_dispatch(app, "create-array-formula", serde_json::json!({
        "sheetName": sheet, "range": case["range"], "value": case["formula"],
    })).await;

    let mut previous: Option<MountedLookupReceipt> = None;
    for _ in 0..max_turns {
        let (receipt, _, complete) = mounted_laws::advance_registered_typed_operation_within(
            &mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(),
            &mut mounted_laws::fixture_identity(), app.1.cx(), 1,
        ).await.expect("mounted lookup advances");
        assert!(!complete);
        assert!(receipt.effects.is_empty() && receipt.events.is_empty());
        assert_eq!(receipt.completions, 0);
        if let Some(lookup) = take_lookup(app) {
            assert_eq!(lookup.generation, generation.0);
            assert!(lookup.charged_lookup_turns > 0);
            if let Some(prior) = previous {
                assert_eq!(lookup.operation, prior.operation);
                assert!(lookup.charged_lookup_turns > prior.charged_lookup_turns);
            }
            previous = Some(lookup);
            if lookup.charged_lookup_turns >= required { break; }
        }
    }
    let lookup = previous.expect("charged lookup receipt");
    assert!(lookup.charged_lookup_turns >= required);
    mounted_dispatch(app, "cancelTypedOperation", mounted_cancel_arguments(lookup)).await;
    let settled = mounted_settle(app).await;
    assert!(settled.effects.is_empty() && settled.downloads.is_empty());
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(app.0.artifact_generation_now(), generation);
    assert_eq!(mounted_edits(app).await, edits);
    let after = app.0.snapshot().expect("mounted workbook after cancellation");
    assert_eq!(before, after);
    assert_eq!(XlsxEditor::encode_natural_file(&before).unwrap(), XlsxEditor::encode_natural_file(&after).unwrap());
    for _ in 0..3 {
        let (receipt, _, complete) = mounted_laws::advance_registered_typed_operation_within(
            &mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(),
            &mut mounted_laws::fixture_identity(), app.1.cx(), 1,
        ).await.expect("closed operation leaves no further work");
        assert!(complete);
        assert!(receipt.effects.is_empty() && receipt.events.is_empty() && receipt.lanes.is_empty());
        assert_eq!(receipt.completions, 0);
    }
    assert_eq!(mounted_edits(app).await, edits);
    let write = &case["followup"];
    let row = u32::try_from(write["row"].as_u64().unwrap()).unwrap();
    let column = u32::try_from(write["column"].as_u64().unwrap()).unwrap();
    let value = write["value"].as_i64().expect("numeric follow-up fixture");
    let vacancy = xlsx_cell_vacancy_address(&after, sheet, row, column).expect("cancellation preserves vacancy");
    mounted_dispatch(app, "set-cell", serde_json::json!({
        "sheetName": sheet, "row": row, "column": column,
        "revision": vacancy.worksheet.revision, "value": value.to_string(), "locale": "en",
    })).await;
    let followup = mounted_settle(app).await;
    assert!(!followup.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(mounted_edits(app).await, edits + 1);
    let workbook = app.0.snapshot().expect("workbook after follow-up");
    let bytes = XlsxEditor::encode_natural_file(&workbook).expect("XLSX follow-up export");
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(oracle.sheet_names().len(), case["sheetCount"].as_u64().unwrap() as usize);
    let target = oracle.worksheet_range(sheet).unwrap();
    assert!(matches!(target.get_value((row - 1, column)), Some(calamine::Data::Float(v)) if *v == value as f64));
}

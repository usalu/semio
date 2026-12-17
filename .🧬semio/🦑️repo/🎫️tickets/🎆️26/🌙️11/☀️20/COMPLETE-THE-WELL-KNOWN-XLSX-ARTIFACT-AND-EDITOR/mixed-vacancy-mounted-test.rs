//! 🧪️ Candidate to append to Base mounted-store/clipboard.rs with its neutral fixture beside it.

#[semio_framework_async_macros::async_test]
async fn mounted_native_paste_mixed_vacancy_formula_one_history_edit() {
    let fixture: Value = serde_json::from_str(include_str!("mixed-vacancy-native-fixture.json")).unwrap();
    let initial = XlsxWorkbook {
        sheets: vec![XlsxSheet {
            name: fixture["sheet"].as_str().unwrap().into(),
            cells: vec![
                XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(5.0) },
                XlsxCell { row: 3, col: 1, value: XlsxCellValue::Number(1.0) },
                XlsxCell { row: 3, col: 2, value: XlsxCellValue::Formula { expr: "1".into(), cached: Some(Box::new(XlsxCellValue::Number(1.0))) } },
            ],
        }],
        ..Default::default()
    };
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &json!({"sheetCount": 1}), |snapshot| *snapshot = build_minimal_xlsx(initial)).await;
    let before = app.0.snapshot().unwrap();
    let history_before = super::mounted_edits(&mut app).await;
    let fragment = ClipboardFragment {
        schema: "stdio.xlsx.clipboard.typed-range".into(),
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        dsl_text: String::new(),
        pack_bytes: Some(serde_json::to_vec(&fixture["packet"]).unwrap()),
        source_app: "test".into(),
        label: "mixed native fixture".into(),
    };
    let args = semio_framework_value::DslValue::from(&json!({
        "fragment": fragment,
        "anchor": fixture["placement"]["anchor"],
        "position": fixture["placement"]["position"],
    }));
    let policy = mounted_laws::fixture_mounted_policy();
    let admission = mounted_laws::dispatch_fixture_action(&mut app.0, "paste", Some(args), &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("native paste admission");
    mounted_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("native paste publication");
    let settled = mounted_settle(&mut app).await;
    assert!(!settled.lanes.contains(&super::TypedOperationResultLane::Fault));
    let after = app.0.snapshot().unwrap();
    assert_eq!(super::mounted_edits(&mut app).await, history_before + 1);
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut workbook = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(bytes)).unwrap();
    let values = workbook.worksheet_range("Calc").unwrap();
    for (address, value) in [((0, 1), 5.0), ((2, 1), 9.0), ((2, 2), 14.0), ((3, 1), 12.0), ((3, 2), 13.0)] {
        assert_eq!(values.get_value(address), Some(&calamine::Data::Float(value)), "{address:?}");
    }
    let formulas = workbook.worksheet_formula("Calc").unwrap();
    assert_eq!(formulas.get_value((2, 2)).map(String::as_str), Some(fixture["expected"]["after"][2]["expression"].as_str().unwrap()));
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
}

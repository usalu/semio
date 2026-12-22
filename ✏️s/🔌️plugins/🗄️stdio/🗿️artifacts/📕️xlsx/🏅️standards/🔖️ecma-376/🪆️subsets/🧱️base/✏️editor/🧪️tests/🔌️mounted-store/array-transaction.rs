//! 🧮 Array creation and cache publication through the mounted Store.
use super::*;
use calamine::{Data, Reader};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, cell_address, create_array_formula::CreateArrayFormula, update_array_formula::UpdateArrayFormula};

fn publish_batch(store: &mut store::os_store::ArtifactStore<XlsxSnapshot, XlsxMutation>, scope: &mut mounted_laws::OriginalFixtureScope, mutations: Vec<XlsxMutation>, before: &XlsxSnapshot) -> bool {
    use store::os_store::one_item::{ArtifactStoreOneItemAdvance, ArtifactStoreOneItemGrant};
    let mut publication = store.begin_member_apply_batch(scope.cx().operation(), store.generation_now(), store.content_revision_now(), store.local_actor_id().0.clone(), mutations).unwrap_or_else(|refused| panic!("batch admission: {}", refused.reason));
    let mut result = None;
    for _ in 0..262_144 {
        let cx = scope.cx();
        mounted_laws::fixture_next_host_turn(cx).unwrap();
        let ceiling = cx.original_turn_ceiling().0;
        let mut outcome = None;
        let mut step = None;
        if !cx.with_native_receiving(&mut outcome, |native, issued| {
            step = Some(store.advance_apply_batch_with_turn_ceiling(&mut publication, issued.maximum_copy_bytes, ArtifactStoreOneItemGrant::from_retained(issued), ceiling, native));
            Ok(())
        }).unwrap() { continue; }
        cx.settle_receiving_scope().unwrap();
        let outcome = outcome.unwrap();
        assert!(outcome.source_refusal.is_none() && outcome.call.is_ok());
        cx.consume_fuel(publication.last_turn_work());
        let step = step.unwrap().unwrap();
        if matches!(step, ArtifactStoreOneItemAdvance::Published(_, _)) { result = Some(true); break; }
        assert_eq!(store.snapshot_root().as_ref(), before);
        if matches!(step, ArtifactStoreOneItemAdvance::PreparationRefused) { result = Some(false); break; }
    }
    let published = result.expect("batch publication stalled");
    if published { assert!(publication.acknowledge()); }
    for _ in 0..4096 {
        if !publication.holds_store_custody() { break; }
        let cx = scope.cx();
        mounted_laws::fixture_next_host_turn(cx).unwrap();
        let grant = cx.retained_grant();
        if let Some((receipt, work)) = cx.with_original_source_effect(grant, |_, effect| store.prepare_apply_batch_close(&mut publication, effect)).unwrap() {
            cx.consume_fuel(u64::try_from(work).unwrap());
            if let Some(progress) = receipt.unwrap() { cx.consume_retained(progress).unwrap(); }
        }
    }
    assert!(!publication.holds_store_custody());
    let mut publication = Some(publication);
    assert!(store.handoff_batch_publication_close(&mut publication).unwrap() && publication.is_none());
    published
}

#[semio_framework_async_macros::async_test]
async fn creation_then_cache_is_one_undoable_store_gesture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("array-transaction.json")).unwrap();
    let mounted: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let sheet = mounted["targetSheet"].as_str().unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook_with(&mut app, &mounted, |snapshot| super::install_mounted_row(snapshot, sheet, "<row r=\"2\"><c r=\"A2\"><v>2</v></c></row>")).await;
    let before = app.0.snapshot().unwrap();
    let creation = XlsxMutation::CreateArrayFormula(CreateArrayFormula {
        dynamic: false,
        worksheet: cell_address::xlsx_worksheet_address(&before, sheet).unwrap(), first_row: 2, first_col: 1, last_row: 2, last_col: 1,
        formula: fixture["formula"].as_str().unwrap().into(),
    });
    let mut staged = before.clone();
    assert!(apply_xlsx_mutation(&mut staged, &creation).messages().is_empty());
    let anchor = cell_address::xlsx_cell_address(&staged, sheet, 2, 1).unwrap();
    let update = XlsxMutation::UpdateArrayFormula(UpdateArrayFormula { address: anchor.clone(), formula: None, cache: Some(vec![XlsxCellValue::Number(fixture["cache"].as_f64().unwrap())]), restore: None });
    let mut expected = staged.clone();
    assert!(apply_xlsx_mutation(&mut expected, &update).messages().is_empty());
    let original_address = cell_address::xlsx_cell_address(&before, sheet, 2, 0).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| !case["accepted"].as_bool().unwrap()) {
        let mut bad = match &update { XlsxMutation::UpdateArrayFormula(value) => value.clone(), _ => unreachable!() };
        match case["id"].as_str().unwrap() {
            "old-revision" => bad.address.revision = original_address.revision.clone(),
            "missing-anchor" => bad.address = original_address.clone(),
            "wrong-namespace" => bad.address.namespace_uri.push_str("/foreign"),
            "wrong-cache-size" => bad.cache.as_mut().unwrap().push(XlsxCellValue::Number(3.0)),
            _ => panic!("unknown case"),
        }
        let mut refused = staged.clone();
        assert!(!apply_xlsx_mutation(&mut refused, &XlsxMutation::UpdateArrayFormula(bad.clone())).messages().is_empty(), "{}", case["id"]);
        assert_eq!(refused, staged);
        let revision = app.0.stores.store.content_revision();
        let reads = app.0.stores.store.outstanding_snapshot_read_count();
        let edits = mounted_edits(&mut app).await;
        assert!(!publish_batch(&mut app.0.stores.store, &mut app.1, vec![creation.clone(), XlsxMutation::UpdateArrayFormula(bad)], &before));
        assert_eq!(app.0.snapshot().unwrap(), before);
        assert_eq!(app.0.stores.store.content_revision(), revision);
        assert_eq!(app.0.stores.store.outstanding_snapshot_read_count(), reads);
        assert_eq!(mounted_edits(&mut app).await, edits);
    }
    let edits = mounted_edits(&mut app).await;
    assert!(publish_batch(&mut app.0.stores.store, &mut app.1, vec![creation, update], &before));
    let after = app.0.snapshot().unwrap();
    assert_eq!(after, expected);
    assert_eq!(mounted_edits(&mut app).await, edits + 1);
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reader.worksheet_formula(sheet).unwrap().get_value((1, 1)).map(String::as_str), fixture["formula"].as_str());
    assert_eq!(reader.worksheet_range(sheet).unwrap().get_value((1, 1)), Some(&Data::Float(fixture["cache"].as_f64().unwrap())));
    mounted_history_action(&mut app, "undo").await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    mounted_history_action(&mut app, "redo").await;
    assert_eq!(app.0.snapshot().unwrap(), after);
}

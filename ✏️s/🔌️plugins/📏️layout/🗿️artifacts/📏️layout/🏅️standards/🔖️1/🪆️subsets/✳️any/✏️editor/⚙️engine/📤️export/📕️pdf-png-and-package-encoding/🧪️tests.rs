//! 🧪️ Verifies that one bounded PNG work turn advances across a painted slice.

use super::*;

#[test]
fn png_paints_multiple_pixels_per_original_turn() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🧪️tests/🧫️fixtures/🎨️export-fidelity/🔣️.json")).unwrap();
    let snapshot: LayoutSnapshot = semio_framework_pack_json::from_json_str(&fixture["artifact"]["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let operation = Operation::new(semio_framework_job::OperationId(93), semio_framework_job::RevisionId(19), semio_framework_job::Generation(3), 17);
    let source = Arc::new(snapshot);
    let request = LayoutExportRequest { kind: LayoutExportKind::Png, page_id: Some(source.pages[0].id.clone()), snapshot: Arc::clone(&source), preflight_json: None, parent_document_id: "png-turn".into(), canonical_base_revision_hex: "19".repeat(32) };
    let mut job = LayoutExportJob::from_admitted(operation, (operation.operation, operation.generation), request, ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES));
    let mut caller = layout_export_fixture_caller(operation, operation.generation);
    let mut batched = false;
    for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET {
        let row = job.encode_cursor;
        let shape = job.png_shape_cursor;
        let x = job.png_fill_x;
        let fill = job.stage == ExportStage::Encode && job.png_row_section == PngRowSection::Fill;
        let step = caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.advance_original_work(cx, None)).unwrap();
        batched = fill && x > 0 && row == job.encode_cursor && shape == job.png_shape_cursor && job.png_fill_x > x + 1;
        if batched || step == LayoutExportWorkTurn::Ready { break; }
    }
    job.begin_close();
    for _ in 0..LAYOUT_EXPORT_FIXTURE_TURN_BUDGET {
        if job.terminal_is_empty() { break; }
        caller.turn(LAYOUT_EXPORT_FIXTURE_TURN, |cx| job.close_step(cx)).unwrap();
    }
    assert!(job.terminal_is_empty());
    caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);
    assert!(batched, "a funded fill turn must paint more than one pixel");
}

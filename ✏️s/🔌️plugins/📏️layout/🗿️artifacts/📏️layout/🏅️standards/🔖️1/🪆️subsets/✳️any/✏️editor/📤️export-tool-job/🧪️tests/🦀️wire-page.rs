//! 🧪 Keeps the wire-declared page bound to a retained export request.

use super::{wire_export_matches, LayoutExportKind, LayoutExportRequest, LayoutExportToolJob, LayoutExportToolPayload};
use semio_framework_job::{Generation, Operation, OperationId, RevisionId};
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_artifact_layout_layout_engine_export::{drive_job_batch, LayoutExportObserved, LAYOUT_EXPORT_PAYLOAD_SCHEMA, MAX_LAYOUT_EXPORT_OUTPUT_BYTES};
use std::sync::Arc;
use crate::LayoutCommand;
use semio_s_artifact_layout_layout_editor_commands::{export_step::ExportStep, export_svg::ExportSvg};

#[test]
fn retained_step_wire_pages_match_the_prepared_request() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️wire-page.json")).unwrap();
    for row in rows {
        let page_id = row["page"].as_str().map(str::to_owned);
        let command = match row["command"].as_str().unwrap() {
            "exportStep" => LayoutCommand::ExportStep(ExportStep { page_id }),
            "exportSvg" => LayoutCommand::ExportSvg(ExportSvg { page_id, pages: None }),
            command => panic!("unexpected fixture command {command}"),
        };
        let wire = <LayoutCommand as protocol::OpBinary>::encode_op(&command).unwrap();
        assert_eq!(
            wire_export_matches(LayoutExportKind::Step, row["preparedPage"].as_str(), &wire),
            row["matches"].as_bool().unwrap(),
            "{row}",
        );
    }
}

fn request(kind: LayoutExportKind) -> LayoutExportRequest {
    let snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page_id = (!matches!(kind, LayoutExportKind::Package)).then(|| snapshot.pages[0].id.clone());
    LayoutExportRequest { kind, page_id, snapshot: Arc::new(snapshot), preflight_json: None, parent_document_id: "layout-test-document".into(), canonical_base_revision_hex: "09".repeat(32) }
}

#[test]
fn production_retained_wire_factory_decodes_before_reducer_and_closes_cancel_fault_and_success_owners() {
    let operation = Operation::new(OperationId(71), RevisionId(9), Generation(3), 17);
    let bus = semio_framework::ActionBus::new();
    bus.register(super::LayoutExportJobFactory::new("layout-original-test")).expect("registered original producer");
    let dispatch = |raw_verb: &str, kind: LayoutExportKind| {
        let command = match raw_verb {
            "exportSvg" => LayoutCommand::ExportSvg(ExportSvg{page_id:None,pages:None}),
            "exportPdf" => LayoutCommand::ExportPdf(semio_s_artifact_layout_layout_editor_commands::export_pdf::ExportPdf{page_id:None,pages:None}),
            other => panic!("fixture verb {other}"),
        };
        let raw = <LayoutCommand as protocol::OpBinary>::encode_op(&command).expect("fixture wire");
        let (admission, mut input) = bus.begin_exact_wire("layout-original-test", raw_verb, LAYOUT_EXPORT_PAYLOAD_SCHEMA, raw.len()).unwrap_or_else(|_| panic!("exact wire extent admitted"));
        for bytes in raw.chunks(semio_framework_action_bus::TOOL_WIRE_PAGE_BYTES) {
            input.admit_page(semio_framework_action_bus::ToolWirePage::try_copy_from(bytes).expect("bounded raw page")).ok().expect("preadmitted page");
        }
        input.seal().expect("truthful encoded prefix");
        let request = request(kind);
        let witness = Arc::clone(&request.snapshot);
        let payload = LayoutExportToolPayload { request, output_chunks: ArtifactOutputChunks::new(MAX_LAYOUT_EXPORT_OUTPUT_BYTES), completion: None };
        (LayoutExportToolJob::from_wire_payload(operation, payload, input).unwrap_or_else(|error| panic!("retained production job: {error}")), witness, admission)
    };
    let drive = |dispatched: (LayoutExportToolJob, Arc<semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot>, _), cancelled: bool| {
        let (job, witness, admission) = dispatched;
        let outcome = drive_job_batch(job, operation, operation.generation, cancelled, "layout.retained-wire.worker-test", || ()).0;
        drop((witness, admission));
        outcome
    };
    assert!(matches!(drive(dispatch("exportSvg", LayoutExportKind::Svg), false), LayoutExportObserved::Complete { .. }));
    assert!(matches!(drive(dispatch("exportPdf", LayoutExportKind::Svg), false), LayoutExportObserved::Fault(_)));
    assert!(matches!(drive(dispatch("exportSvg", LayoutExportKind::Svg), true), LayoutExportObserved::Cancelled));
}


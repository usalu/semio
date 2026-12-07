//! 🧪 Keeps the wire-declared page bound to a retained export request.

use super::{wire_export_matches, LayoutExportKind};
use crate::LayoutCommand;
use semio_s_artifact_layout_layout_editor_commands::{export_step::ExportStep, export_svg::ExportSvg};

#[test]
fn retained_step_wire_pages_match_the_prepared_request() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️wire-page.json")).unwrap();
    for row in rows {
        let page_id = row["page"].as_str().map(str::to_owned);
        let command = match row["command"].as_str().unwrap() {
            "exportStep" => LayoutCommand::ExportStep(ExportStep { page_id }),
            "exportSvg" => LayoutCommand::ExportSvg(ExportSvg { page_id }),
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

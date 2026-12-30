//! 📤️ `export-snapshot` command: the node kind as JSON, ZIP or text, or its page drawing as SVG, DXF, DWG, PDF or PNG.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use semio_s_artifact_block_2d_io_write::picture::{write_drawing, write_pdf, SemioDrawingFormat};
use semio_s_artifact_block_2d_io_write::serializers::artifacts::{json::v_rfc8259::any::json_text, txt::v_utf_8::any::dsl_text, zip::v2_0::any::archive_of};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{file_stem, publication, requested_format, Publication};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportSnapshot")]
pub struct ExportSnapshot {
    #[value(default)]
    pub format: String,
}

/// 📤️ The file of one format and how it leaves the editor, with the notices of what it does not hold in the view's language.
pub fn export_publication(snapshot: &Block2dSnapshot, format: &str, locale: &str) -> Result<Publication, Fault> {
    let format = requested_format(format);
    if format == "puzzle-catalog" {
        use semio_s_artifact_block_2d_io_write::puzzle_catalog::puzzle2d_manifest_fragment;
        use semio_s_plugin_block_exchange::{Language, language};
        let within_rows = snapshot.handle_kinds.len() <= 64 && snapshot.compatibility.len() <= 64;
        let json = within_rows.then(|| puzzle2d_manifest_fragment(snapshot).to_string());
        let Some(json) = json.filter(|content| content.len() <= 256 * 1024) else {
            let message = match language(locale) {
                Some(Language::De) => "Der Puzzle-2D-Katalog ist zu groß für den Export (höchstens 64 Griffarten und 64 Regeln, 256 KiB).",
                Some(Language::En) => "The Puzzle 2D catalog is too large to export (at most 64 handle kinds and 64 rules, 256 KiB).",
                None => "block2d.puzzle-catalog.capacity",
            };
            return Ok(Publication::Refused(message.into()));
        };
        let name = file_stem(&snapshot.node_kind.name);
        return publication(format!("{name}.puzzle2d-catalog.json"), "json", json.as_bytes(), None);
    }
    let filename = format!("{}.{format}", file_stem(&snapshot.node_kind.name));
    let drawing = |kind| write_drawing(snapshot, kind);
    let written = match format.as_str() {
        "json" => Ok((json_text(snapshot).into_bytes(), Vec::new())),
        "txt" => Ok((dsl_text(snapshot).into_bytes(), Vec::new())),
        "zip" => encode_zip(&archive_of(snapshot)).map(|bytes| (bytes, Vec::new())).map_err(|error| error.to_string()),
        "svg" => drawing(SemioDrawingFormat::Svg).map(|written| (written.value, written.notices)),
        "dxf" => drawing(SemioDrawingFormat::Dxf).map(|written| (written.value, written.notices)),
        "dwg" => drawing(SemioDrawingFormat::Dwg).map(|written| (written.value, written.notices)),
        "png" => drawing(SemioDrawingFormat::Png).map(|written| (written.value, written.notices)),
        "pdf" => write_pdf(snapshot).map(|written| (written.value, written.notices)),
        other => Err(format!("unknown export format {other}")),
    };
    match written {
        Ok((bytes, notices)) => {
            let lines: Vec<&str> = notices.iter().filter_map(|notice| notice.text.in_locale(locale)).collect();
            publication(filename, &format, &bytes, (!lines.is_empty()).then(|| lines.join("\n")))
        }
        Err(message) => Ok(Publication::Refused(format!("{filename}: {message}"))),
    }
}

/// 📤️ The dispatch without a view or a streaming lane: an inline download, else a notice.
pub fn handle(payload: &ExportSnapshot, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(match export_publication(doc.snapshot, &payload.format, "")? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: format!("{}: streamed download requires the editor window", payload.format) }),
    })
}

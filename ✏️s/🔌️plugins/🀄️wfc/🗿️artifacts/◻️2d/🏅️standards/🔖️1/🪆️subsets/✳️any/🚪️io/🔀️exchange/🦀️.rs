//! 🔀️ Files in and out of the wfc2d editor: the picture as svg, png, pdf, dxf and dwg, the problem as json and as its own text.
//! The problem is not recoverable from a picture, so svg, pdf, dxf, dwg and png are never read back.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 7] = ["svg", "png", "pdf", "dxf", "dwg", "json", "txt"];
/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 3] = [".json", ".txt", ".wfc2d"];

/// 📄️ One file ready to save and what it could not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<Notice>,
}

/// 🖨️ The bytes of the picture in a drawing format.
pub fn encode_picture(drawing: &SemioDrawingSnapshot, format: &str) -> Result<Noticed<Vec<u8>>, String> {
    let writer = match format {
        "svg" => SemioDrawingFormat::Svg,
        "png" => SemioDrawingFormat::Png,
        "dxf" => SemioDrawingFormat::Dxf,
        "dwg" => SemioDrawingFormat::Dwg,
        "pdf" => return semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.4"),
        other => return Err(format!("unknown picture format {other} / unbekanntes Bildformat {other}")),
    };
    semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting(drawing, writer)
}

fn mime_of(format: &str) -> &'static str {
    match format {
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "pdf" => "application/pdf",
        "dxf" => "image/vnd.dxf",
        "dwg" => "application/acad",
        "json" => "application/json",
        _ => "text/plain",
    }
}

fn extension_of(name: &str) -> String {
    name.rsplit(['/', '\\']).next().and_then(|name| name.rsplit_once('.')).map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default()
}

use super::picture::picture;
use crate::schema::snapshot::{Wfc2dSnapshot, WFC_2D_DOCUMENT_SCHEMA};
use crate::schema::mutations::replace_content::Wfc2dContent;
use std::collections::{BTreeMap, BTreeSet};

/// 📤️ One file of the board in `format`; `assignments` is the solve the preview shows.
pub fn export_file(snapshot: &Wfc2dSnapshot, assignments: &BTreeMap<String, String>, format: &str) -> Result<ExportedFile, String> {
    let written = match format {
        "json" => Noticed::plain(semio_framework_pack_json::to_json_string(snapshot).into_bytes()),
        "txt" => Noticed::plain(<Wfc2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot).into_bytes()),
        other => {
            let drawn = picture(snapshot, assignments)?;
            let mut written = encode_picture(&drawn.value, other)?;
            written.notices.splice(0..0, drawn.notices);
            written
        }
    };
    Ok(ExportedFile { name: format!("wfc2d.{format}"), mime: mime_of(format), bytes: written.value, notices: written.notices })
}

/// 🧹️ Refuses a document this artifact cannot hold and returns it in canonical order.
fn admitted(mut document: Wfc2dSnapshot) -> Result<Wfc2dSnapshot, String> {
    if document.schema != WFC_2D_DOCUMENT_SCHEMA {
        return Err(format!("this is a {} document, not a wfc2d board / dies ist ein {}-Dokument, kein wfc2d-Brett", document.schema, document.schema));
    }
    document.solver.validate().map_err(str::to_string)?;
    let content = Wfc2dContent::of(&document);
    (document.slots, document.edges, document.tiles, document.rules) = (content.slots, content.edges, content.tiles, content.rules);
    let distinct = |ids: Vec<&str>| {
        let count = ids.len();
        ids.into_iter().collect::<BTreeSet<_>>().len() == count
    };
    if !distinct(document.slots.iter().map(|row| row.id.as_str()).collect()) || !distinct(document.edges.iter().map(|row| row.id.as_str()).collect()) || !distinct(document.tiles.iter().map(|row| row.id.as_str()).collect()) || !distinct(document.rules.iter().map(|row| row.id.as_str()).collect()) {
        return Err("two rows share one id / zwei Zeilen teilen sich eine Id".into());
    }
    let slots: BTreeSet<&str> = document.slots.iter().map(|row| row.id.as_str()).collect();
    let tiles: BTreeSet<&str> = document.tiles.iter().map(|row| row.id.as_str()).collect();
    let edges_hold = document.edges.iter().all(|edge| slots.contains(edge.from_slot_id.as_str()) && slots.contains(edge.to_slot_id.as_str()));
    let rules_hold = document.rules.iter().all(|rule| tiles.contains(rule.tile_a_id.as_str()) && tiles.contains(rule.tile_b_id.as_str()));
    let pins_hold = document.slots.iter().all(|slot| slot.pinned_tile_id.iter().chain(&slot.allowed_tile_ids).all(|tile| tiles.contains(tile.as_str())));
    if !edges_hold || !rules_hold || !pins_hold {
        return Err("a row names a slot or tile that is missing / eine Zeile nennt einen fehlenden Slot oder eine fehlende Kachel".into());
    }
    Ok(document)
}

/// 📥️ The board of a picked or dropped file; the extension of `name` selects json or the native text.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Wfc2dSnapshot, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 text / die Datei ist kein UTF-8-Text".to_string())?;
    let document = match extension_of(name).as_str() {
        "json" => semio_framework_pack_json::from_json_str::<Wfc2dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the JSON is not a wfc2d board: {error} / das JSON ist kein wfc2d-Brett: {error}"))?,
        "txt" | "wfc2d" => <Wfc2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| format!("the text is not a wfc2d board: {error} / der Text ist kein wfc2d-Brett: {error}"))?,
        other => return Err(format!("a .{other} file cannot be read as a board / eine .{other}-Datei lässt sich nicht als Brett lesen")),
    };
    admitted(document)
}

/// 🔀️ One registry hop into a picture format: the authored pins are the whole solve a headless export holds, and every loss rides along as a warning.
pub fn serialized_picture(snapshot: &Wfc2dSnapshot, format: &str) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
    use semio_framework_diagnostic::{Diagnostic, FaultScope, Severity, TextSpan};
    let file = export_file(snapshot, &Default::default(), format).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error)))?;
    let diagnostics = file.notices.into_iter().map(|notice| Diagnostic { code: notice.code, severity: Severity::Warning, span: TextSpan::at(1, 1), message: format!("{} / {}", notice.text.en, notice.text.de), expected: None, scope: FaultScope::default() }).collect();
    Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

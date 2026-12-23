//! 🔀️ Files in and out of the grid2d editor: the picture as svg, png, pdf, dxf and dwg, the problem as json and as its own text.
//! The problem is not recoverable from a picture, so svg, pdf, dxf, dwg and png are never read back.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 7] = ["svg", "png", "pdf", "dxf", "dwg", "json", "txt"];
/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 3] = [".json", ".txt", ".wfcgrid2d"];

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
use crate::schema::snapshot::{cell_key, Grid2dSnapshot, WFC_GRID2D_DOCUMENT_SCHEMA, WFC_GRID2D_MAX_EXTENT};
use std::collections::{BTreeMap, BTreeSet};

/// 📤️ One file of the grid in `format`; `assignments` is the solve the preview shows.
pub fn export_file(snapshot: &Grid2dSnapshot, assignments: &BTreeMap<(u32, u32), String>, format: &str) -> Result<ExportedFile, String> {
    let written = match format {
        "json" => Noticed::plain(semio_framework_pack_json::to_json_string(snapshot).into_bytes()),
        "txt" => Noticed::plain(<Grid2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot).into_bytes()),
        other => {
            let drawn = picture(snapshot, assignments)?;
            let mut written = encode_picture(&drawn.value, other)?;
            written.notices.splice(0..0, drawn.notices);
            written
        }
    };
    Ok(ExportedFile { name: format!("wfcgrid2d.{format}"), mime: mime_of(format), bytes: written.value, notices: written.notices })
}

fn distinct<T: Ord>(rows: impl Iterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    rows.into_iter().all(|row| seen.insert(row))
}

/// 🧹️ Refuses a document this artifact cannot hold and returns its cell lists in row-major order.
fn admitted(mut document: Grid2dSnapshot) -> Result<Grid2dSnapshot, String> {
    if document.schema != WFC_GRID2D_DOCUMENT_SCHEMA {
        return Err(format!("this is a {} document, not a wfc grid / dies ist ein {}-Dokument, kein WFC-Raster", document.schema, document.schema));
    }
    if let Some(reason) = document.solver.refusal() {
        return Err(format!("the solver settings are refused: {reason} / die Löser-Einstellungen werden abgelehnt: {reason}"));
    }
    let extent = 1..=WFC_GRID2D_MAX_EXTENT;
    if !extent.contains(&document.width) || !extent.contains(&document.height) || ![document.cell_width, document.cell_height].iter().all(|size| size.is_finite() && *size > 0.0) {
        return Err(format!("the grid needs 1 to {WFC_GRID2D_MAX_EXTENT} cells per side and a positive cell size / das Raster braucht 1 bis {WFC_GRID2D_MAX_EXTENT} Zellen je Seite und eine positive Zellgröße"));
    }
    document.pinned.sort_by_key(|cell| cell_key(cell.x, cell.y));
    document.masked.sort_by_key(|cell| cell_key(cell.x, cell.y));
    document.restricted.sort_by_key(|cell| cell_key(cell.x, cell.y));
    if !distinct(document.tiles.iter().map(|row| &row.id)) || !distinct(document.rules.iter().map(|row| &row.id)) || !distinct(document.pinned.iter().map(|cell| (cell.x, cell.y))) || !distinct(document.masked.iter().map(|cell| (cell.x, cell.y))) || !distinct(document.restricted.iter().map(|cell| (cell.x, cell.y))) {
        return Err("two rows share one id or cell / zwei Zeilen teilen sich eine Id oder Zelle".into());
    }
    let tiles: BTreeSet<&str> = document.tiles.iter().map(|row| row.id.as_str()).collect();
    let inside = |x: u32, y: u32| x < document.width && y < document.height;
    let rules_hold = document.rules.iter().all(|rule| tiles.contains(rule.tile_a_id.as_str()) && tiles.contains(rule.tile_b_id.as_str()));
    let pins_hold = document.pinned.iter().all(|cell| inside(cell.x, cell.y) && tiles.contains(cell.tile_id.as_str()));
    let masks_hold = document.masked.iter().all(|cell| inside(cell.x, cell.y));
    let restrictions_hold = document.restricted.iter().all(|cell| inside(cell.x, cell.y) && cell.tile_ids.iter().all(|tile| tiles.contains(tile.as_str())));
    if !rules_hold || !pins_hold || !masks_hold || !restrictions_hold {
        return Err("a row names a missing tile or a cell outside the grid / eine Zeile nennt eine fehlende Kachel oder eine Zelle außerhalb des Rasters".into());
    }
    Ok(document)
}

/// 📥️ The grid of a picked or dropped file; the extension of `name` selects json or the native text.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Grid2dSnapshot, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 text / die Datei ist kein UTF-8-Text".to_string())?;
    let document = match extension_of(name).as_str() {
        "json" => semio_framework_pack_json::from_json_str::<Grid2dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the JSON is not a wfc grid: {error} / das JSON ist kein WFC-Raster: {error}"))?,
        "txt" | "wfcgrid2d" => <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| format!("the text is not a wfc grid: {error} / der Text ist kein WFC-Raster: {error}"))?,
        other => return Err(format!("a .{other} file cannot be read as a grid / eine .{other}-Datei lässt sich nicht als Raster lesen")),
    };
    admitted(document)
}

/// 🔀️ One registry hop into a picture format: the authored pins are the whole solve a headless export holds, and every loss rides along as a warning.
pub fn serialized_picture(snapshot: &Grid2dSnapshot, format: &str) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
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

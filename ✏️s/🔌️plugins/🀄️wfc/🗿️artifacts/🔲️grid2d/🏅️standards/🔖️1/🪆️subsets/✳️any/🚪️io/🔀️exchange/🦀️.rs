//! 🔀️ Files in and out of the grid2d editor: the picture as svg, png, pdf, dxf and dwg, the problem as json and as its own text.
//! The problem is not recoverable from a picture, so svg, pdf, dxf, dwg and png are never read back.

use semio_framework_diagnostic::notice::{notices_value, Notice, Noticed};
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

/// 🚫️ Every reason a file is refused, by stable code: what is wrong and what to do, with `{name}` places filled from the notice.
pub const REFUSALS: [(&str, &str, &str); 26] = [
    ("wfc.grid2d.export.format", "The format {format} cannot be written. Choose SVG, PNG, PDF, DXF, DWG, JSON or text.", "Das Format {format} lässt sich nicht schreiben. SVG, PNG, PDF, DXF, DWG, JSON oder Text wählen."),
    ("wfc.grid2d.export.extent", "The grid has no drawable extent. Resize it, or export it as JSON or text.", "Das Raster hat keine zeichenbare Ausdehnung. Die Größe ändern oder als JSON oder Text exportieren."),
    ("wfc.grid2d.export.area", "The grid has no finite area. Change the cell size, or export it as JSON or text.", "Das Raster hat keine endliche Fläche. Die Zellgröße ändern oder als JSON oder Text exportieren."),
    ("wfc.grid2d.export.encoder", "The picture cannot be written. Choose another format. Technical detail: {detail}", "Das Bild lässt sich nicht schreiben. Ein anderes Format wählen. Technische Einzelheit: {detail}"),
    ("wfc.grid2d.import.encoding", "The file is not UTF-8 text. Open a JSON or wfcgrid2d text file of a grid.", "Die Datei ist kein UTF-8-Text. Eine JSON- oder wfcgrid2d-Textdatei eines Rasters öffnen."),
    ("wfc.grid2d.import.extension", "{file} cannot be read as a grid. Open a JSON or wfcgrid2d text file.", "{file} lässt sich nicht als Raster lesen. Eine JSON- oder wfcgrid2d-Textdatei öffnen."),
    ("wfc.grid2d.import.json", "The file is no valid grid JSON. Open a JSON file of a grid. Technical detail: {detail}", "Die Datei ist kein gültiges Raster-JSON. Eine JSON-Datei eines Rasters öffnen. Technische Einzelheit: {detail}"),
    ("wfc.grid2d.import.text", "The file is no valid grid text, line {line}. Correct that line. Technical detail: {detail}", "Die Datei ist kein gültiger Rastertext, Zeile {line}. Diese Zeile berichtigen. Technische Einzelheit: {detail}"),
    ("wfc.grid2d.import.document", "The file holds a {schema} document, not a grid. Open a grid file.", "Die Datei enthält ein {schema}-Dokument, kein Raster. Eine Rasterdatei öffnen."),
    ("wfc.grid2d.import.solver-attempts", "The solver needs at least one attempt. Set maxAttempts to 1 or more.", "Der Löser braucht mindestens einen Versuch. maxAttempts auf 1 oder mehr setzen."),
    ("wfc.grid2d.import.solver-never", "A solver that never restarts takes no base and no factor. Remove them.", "Ein Löser ohne Neustart nimmt weder Basis noch Faktor. Beide entfernen."),
    ("wfc.grid2d.import.solver-base", "A fixed or Luby restart needs a base of at least 1 and no factor.", "Ein fester oder Luby-Neustart braucht eine Basis ab 1 und keinen Faktor."),
    ("wfc.grid2d.import.solver-geometric", "A geometric restart needs a base of at least 1 and a factor above 1.", "Ein geometrischer Neustart braucht eine Basis ab 1 und einen Faktor über 1."),
    ("wfc.grid2d.import.extent", "The grid needs 1 to {limit} cells per side and a positive cell size.", "Das Raster braucht 1 bis {limit} Zellen je Seite und eine positive Zellgröße."),
    ("wfc.grid2d.import.duplicate-tile", "Two tiles share the id {id}. Give each tile its own id.", "Zwei Kacheln teilen sich die Id {id}. Jeder Kachel eine eigene Id geben."),
    ("wfc.grid2d.import.duplicate-rule", "Two rules share the id {id}. Give each rule its own id.", "Zwei Regeln teilen sich die Id {id}. Jeder Regel eine eigene Id geben."),
    ("wfc.grid2d.import.duplicate-cell", "Cell {cell} is listed twice. Keep one row for it.", "Zelle {cell} steht doppelt in der Datei. Nur eine Zeile dafür behalten."),
    ("wfc.grid2d.import.rule-tile", "Rule {id} names a tile that the file does not hold.", "Die Regel {id} nennt eine Kachel, die in der Datei fehlt."),
    ("wfc.grid2d.import.pin", "The pin of cell {cell} is outside the grid or names a missing tile.", "Die Anheftung der Zelle {cell} liegt außerhalb des Rasters oder nennt eine fehlende Kachel."),
    ("wfc.grid2d.import.mask", "The masked cell {cell} is outside the grid.", "Die ausgeblendete Zelle {cell} liegt außerhalb des Rasters."),
    ("wfc.grid2d.import.restriction", "The restriction of cell {cell} is outside the grid or names a missing tile.", "Die Einschränkung der Zelle {cell} liegt außerhalb des Rasters oder nennt eine fehlende Kachel."),
    ("wfc.grid2d.image.size", "A grid has 1 to {limit} cells per side, the picture is {size}. Scale it down.", "Ein Raster hat 1 bis {limit} Zellen je Seite, das Bild ist {size} groß. Das Bild verkleinern."),
    ("wfc.grid2d.image.frame", "The picture has no readable frame.", "Das Bild hat kein lesbares Einzelbild."),
    ("wfc.grid2d.image.colors", "An import makes at most {limit} tiles. Reduce the colors of the picture.", "Ein Import erzeugt höchstens {limit} Kacheln. Die Farben des Bildes verringern."),
    ("wfc.grid2d.image.payload", "No picture was handed over. Technical detail: {detail}", "Es wurde kein Bild übergeben. Technische Einzelheit: {detail}"),
    ("wfc.grid2d.image.export-size", "The picture would be {size} pixels, at most {limit} per side. Use smaller tiles or a smaller grid.", "Das Bild wäre {size} Pixel groß, höchstens {limit} je Seite. Kleinere Kacheln oder ein kleineres Raster verwenden."),
];

/// 🚫️ The reason `code` with its places filled, each language on its own.
pub fn refusal(code: &str, params: &[(&str, String)]) -> Notice {
    let (_, en, de) = REFUSALS.iter().find(|row| row.0 == code).copied().unwrap_or((code, code, code));
    let filled = |text: &str| params.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
    Notice::new(code, params, filled(en), filled(de))
}

/// 📦️ A reason as data with its code and both texts, for a caller that shows no language.
pub fn refusal_data(reason: &Notice) -> String {
    semio_framework_pack_json::to_json_string(&notices_value(std::slice::from_ref(reason)))
}

/// 🖨️ The bytes of the picture in a drawing format.
pub fn encode_picture(drawing: &SemioDrawingSnapshot, format: &str) -> Result<Noticed<Vec<u8>>, Notice> {
    let writer = match format {
        "svg" => SemioDrawingFormat::Svg,
        "png" => SemioDrawingFormat::Png,
        "dxf" => SemioDrawingFormat::Dxf,
        "dwg" => SemioDrawingFormat::Dwg,
        "pdf" => return semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.4").map_err(|detail| refusal("wfc.grid2d.export.encoder", &[("detail", detail.to_string())])),
        other => return Err(refusal("wfc.grid2d.export.format", &[("format", other.to_string())])),
    };
    semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting(drawing, writer).map_err(|detail| refusal("wfc.grid2d.export.encoder", &[("detail", detail.to_string())]))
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
pub fn export_file(snapshot: &Grid2dSnapshot, assignments: &BTreeMap<(u32, u32), String>, format: &str) -> Result<ExportedFile, Notice> {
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

/// 🔁️ The first key that appears twice.
fn repeated<T: Ord + Clone>(rows: impl Iterator<Item = T>) -> Option<T> {
    let mut seen = BTreeSet::new();
    rows.into_iter().find(|row| !seen.insert(row.clone()))
}

fn cell(x: u32, y: u32) -> [(&'static str, String); 1] {
    [("cell", format!("({x}, {y})"))]
}

/// 🧹️ Refuses a document this artifact cannot hold and returns its cell lists in row-major order.
fn admitted(mut document: Grid2dSnapshot) -> Result<Grid2dSnapshot, Notice> {
    if document.schema != WFC_GRID2D_DOCUMENT_SCHEMA {
        return Err(refusal("wfc.grid2d.import.document", &[("schema", document.schema.clone())]));
    }
    if let Some(reason) = document.solver.refusal() {
        let code = match reason {
            "grid2d-solver-max-attempts-below-one" => "wfc.grid2d.import.solver-attempts",
            "grid2d-solver-restart-never-takes-no-parameters" => "wfc.grid2d.import.solver-never",
            "grid2d-solver-restart-needs-base-at-least-one-and-no-factor" => "wfc.grid2d.import.solver-base",
            _ => "wfc.grid2d.import.solver-geometric",
        };
        return Err(refusal(code, &[]));
    }
    let extent = 1..=WFC_GRID2D_MAX_EXTENT;
    if !extent.contains(&document.width) || !extent.contains(&document.height) || ![document.cell_width, document.cell_height].iter().all(|size| size.is_finite() && *size > 0.0) {
        return Err(refusal("wfc.grid2d.import.extent", &[("limit", WFC_GRID2D_MAX_EXTENT.to_string())]));
    }
    document.pinned.sort_by_key(|cell| cell_key(cell.x, cell.y));
    document.masked.sort_by_key(|cell| cell_key(cell.x, cell.y));
    document.restricted.sort_by_key(|cell| cell_key(cell.x, cell.y));
    if let Some(id) = repeated(document.tiles.iter().map(|row| &row.id)) {
        return Err(refusal("wfc.grid2d.import.duplicate-tile", &[("id", id.clone())]));
    }
    if let Some(id) = repeated(document.rules.iter().map(|row| &row.id)) {
        return Err(refusal("wfc.grid2d.import.duplicate-rule", &[("id", id.clone())]));
    }
    let twice = repeated(document.pinned.iter().map(|cell| (cell.x, cell.y))).or_else(|| repeated(document.masked.iter().map(|cell| (cell.x, cell.y)))).or_else(|| repeated(document.restricted.iter().map(|cell| (cell.x, cell.y))));
    if let Some((x, y)) = twice {
        return Err(refusal("wfc.grid2d.import.duplicate-cell", &cell(x, y)));
    }
    let tiles: BTreeSet<&str> = document.tiles.iter().map(|row| row.id.as_str()).collect();
    let inside = |x: u32, y: u32| x < document.width && y < document.height;
    if let Some(rule) = document.rules.iter().find(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Err(refusal("wfc.grid2d.import.rule-tile", &[("id", rule.id.clone())]));
    }
    if let Some(pin) = document.pinned.iter().find(|pin| !inside(pin.x, pin.y) || !tiles.contains(pin.tile_id.as_str())) {
        return Err(refusal("wfc.grid2d.import.pin", &cell(pin.x, pin.y)));
    }
    if let Some(hole) = document.masked.iter().find(|hole| !inside(hole.x, hole.y)) {
        return Err(refusal("wfc.grid2d.import.mask", &cell(hole.x, hole.y)));
    }
    if let Some(row) = document.restricted.iter().find(|row| !inside(row.x, row.y) || !row.tile_ids.iter().all(|tile| tiles.contains(tile.as_str()))) {
        return Err(refusal("wfc.grid2d.import.restriction", &cell(row.x, row.y)));
    }
    Ok(document)
}

/// 📥️ The grid of a picked or dropped file; the extension of `name` selects json or the native text.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Grid2dSnapshot, Notice> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal("wfc.grid2d.import.encoding", &[]))?;
    let document = match extension_of(name).as_str() {
        "json" => semio_framework_pack_json::from_json_str::<Grid2dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refusal("wfc.grid2d.import.json", &[("detail", error.to_string())]))?,
        "txt" | "wfcgrid2d" => <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| refusal("wfc.grid2d.import.text", &[("line", error.span.line.to_string()), ("detail", error.message)]))?,
        _ => return Err(refusal("wfc.grid2d.import.extension", &[("file", name.to_string())])),
    };
    admitted(document)
}

/// 🔀️ One registry hop into a picture format: the authored pins are the whole solve a headless export holds, and every loss rides along as a warning.
pub fn serialized_picture(snapshot: &Grid2dSnapshot, format: &str) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
    use semio_framework_diagnostic::{Diagnostic, FaultScope, Severity, TextSpan};
    let file = export_file(snapshot, &Default::default(), format).map_err(|reason| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, refusal_data(&reason))))?;
    let diagnostics = file.notices.into_iter().map(|notice| Diagnostic { code: notice.code.clone(), severity: Severity::Warning, span: TextSpan::at(1, 1), message: refusal_data(&notice), expected: None, scope: FaultScope::default() }).collect();
    Ok(IoOutcome { value: IoPayload::Binary(file.bytes), diagnostics })
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

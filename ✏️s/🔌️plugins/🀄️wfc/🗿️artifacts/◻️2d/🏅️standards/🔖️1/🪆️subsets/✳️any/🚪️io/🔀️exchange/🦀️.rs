//! 🔀️ Files in and out of the wfc2d editor: the picture as svg, png, pdf, dxf and dwg, the problem as json and as its own text.
//! The problem is not recoverable from a picture, so svg, pdf, dxf, dwg and png are never read back.

use semio_framework_diagnostic::notice::{notices_value, Notice, Noticed};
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

/// 🚫️ Every reason a file is refused, by stable code: what is wrong and what to do, with `{name}` places filled from the notice.
pub const REFUSALS: [(&str, &str, &str); 22] = [
    ("wfc2d.export.format", "The format {format} cannot be written. Choose SVG, PNG, PDF, DXF, DWG, JSON or text.", "Das Format {format} lässt sich nicht schreiben. SVG, PNG, PDF, DXF, DWG, JSON oder Text wählen."),
    ("wfc2d.export.empty", "The board has no slot to draw. Add a slot, or export it as JSON or text.", "Das Brett hat keinen Slot zum Zeichnen. Einen Slot anlegen oder als JSON oder Text exportieren."),
    ("wfc2d.export.area", "The board has no finite area. Change the slot sizes, or export it as JSON or text.", "Das Brett hat keine endliche Fläche. Die Slotgrößen ändern oder als JSON oder Text exportieren."),
    ("wfc2d.export.encoder", "The picture cannot be written. Choose another format. Technical detail: {detail}", "Das Bild lässt sich nicht schreiben. Ein anderes Format wählen. Technische Einzelheit: {detail}"),
    ("wfc2d.import.encoding", "The file is not UTF-8 text. Open a JSON or wfc2d text file of a board.", "Die Datei ist kein UTF-8-Text. Eine JSON- oder wfc2d-Textdatei eines Bretts öffnen."),
    ("wfc2d.import.extension", "{file} cannot be read as a board. Open a JSON or wfc2d text file.", "{file} lässt sich nicht als Brett lesen. Eine JSON- oder wfc2d-Textdatei öffnen."),
    ("wfc2d.import.json", "The file is no valid board JSON. Open a JSON file of a board. Technical detail: {detail}", "Die Datei ist kein gültiges Brett-JSON. Eine JSON-Datei eines Bretts öffnen. Technische Einzelheit: {detail}"),
    ("wfc2d.import.text", "The file is no valid board text, line {line}. Correct that line. Technical detail: {detail}", "Die Datei ist kein gültiger Bretttext, Zeile {line}. Diese Zeile berichtigen. Technische Einzelheit: {detail}"),
    ("wfc2d.import.document", "The file holds a {schema} document, not a board. Open a board file.", "Die Datei enthält ein {schema}-Dokument, kein Brett. Eine Brettdatei öffnen."),
    ("wfc2d.import.solver-attempts", "The solver needs at least one attempt. Set maxAttempts to 1 or more.", "Der Löser braucht mindestens einen Versuch. maxAttempts auf 1 oder mehr setzen."),
    ("wfc2d.import.solver-never", "A solver that never restarts takes no base and no factor. Remove them.", "Ein Löser ohne Neustart nimmt weder Basis noch Faktor. Beide entfernen."),
    ("wfc2d.import.solver-base", "A fixed or Luby restart needs a base of at least 1 and no factor.", "Ein fester oder Luby-Neustart braucht eine Basis ab 1 und keinen Faktor."),
    ("wfc2d.import.solver-geometric", "A geometric restart needs a base of at least 1 and a factor above 1.", "Ein geometrischer Neustart braucht eine Basis ab 1 und einen Faktor über 1."),
    ("wfc2d.import.duplicate-slot", "Two slots share the id {id}. Give each slot its own id.", "Zwei Slots teilen sich die Id {id}. Jedem Slot eine eigene Id geben."),
    ("wfc2d.import.duplicate-edge", "Two edges share the id {id}. Give each edge its own id.", "Zwei Kanten teilen sich die Id {id}. Jeder Kante eine eigene Id geben."),
    ("wfc2d.import.duplicate-tile", "Two tiles share the id {id}. Give each tile its own id.", "Zwei Kacheln teilen sich die Id {id}. Jeder Kachel eine eigene Id geben."),
    ("wfc2d.import.duplicate-rule", "Two rules share the id {id}. Give each rule its own id.", "Zwei Regeln teilen sich die Id {id}. Jeder Regel eine eigene Id geben."),
    ("wfc2d.import.edge-slot", "Edge {id} names a slot that the file does not hold.", "Die Kante {id} nennt einen Slot, der in der Datei fehlt."),
    ("wfc2d.import.rule-tile", "Rule {id} names a tile that the file does not hold.", "Die Regel {id} nennt eine Kachel, die in der Datei fehlt."),
    ("wfc2d.import.slot-tile", "Slot {id} pins or allows a tile that the file does not hold.", "Der Slot {id} heftet eine Kachel an oder erlaubt eine, die in der Datei fehlt."),
    ("wfc2d.import.drawing", "The file is no readable drawing. Open a drawing of this program. Technical detail: {detail}", "Die Datei ist keine lesbare Zeichnung. Eine Zeichnung dieses Programms öffnen. Technische Einzelheit: {detail}"),
    ("wfc2d.import.drawing-blank", "The drawing holds no paths. Draw at least one closed outline per slot.", "Die Zeichnung enthält keine Pfade. Je Slot mindestens einen geschlossenen Umriss zeichnen."),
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
        "pdf" => return semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.4").map_err(|detail| refusal("wfc2d.export.encoder", &[("detail", detail.to_string())])),
        other => return Err(refusal("wfc2d.export.format", &[("format", other.to_string())])),
    };
    semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting(drawing, writer).map_err(|detail| refusal("wfc2d.export.encoder", &[("detail", detail.to_string())]))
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
use crate::schema::snapshot::{Wfc2dRestartKind, Wfc2dSnapshot, WFC_2D_DOCUMENT_SCHEMA};
use crate::schema::mutations::replace_content::Wfc2dContent;
use std::collections::{BTreeMap, BTreeSet};

/// 📤️ One file of the board in `format`; `assignments` is the solve the preview shows.
pub fn export_file(snapshot: &Wfc2dSnapshot, assignments: &BTreeMap<String, String>, format: &str) -> Result<ExportedFile, Notice> {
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

/// 🔁️ The first id that appears twice.
fn repeated<'a>(ids: impl Iterator<Item = &'a String>) -> Option<&'a String> {
    let mut seen = BTreeSet::new();
    ids.into_iter().find(|id| !seen.insert(*id))
}

fn named(code: &str, id: &str) -> Notice {
    refusal(code, &[("id", id.to_string())])
}

/// 🧹️ Refuses a document this artifact cannot hold and returns it in canonical order.
fn admitted(mut document: Wfc2dSnapshot) -> Result<Wfc2dSnapshot, Notice> {
    if document.schema != WFC_2D_DOCUMENT_SCHEMA {
        return Err(refusal("wfc2d.import.document", &[("schema", document.schema.clone())]));
    }
    if document.solver.validate().is_err() {
        let code = match document.solver.restart.kind {
            _ if document.solver.max_attempts == 0 => "wfc2d.import.solver-attempts",
            Wfc2dRestartKind::Never => "wfc2d.import.solver-never",
            Wfc2dRestartKind::Fixed | Wfc2dRestartKind::Luby => "wfc2d.import.solver-base",
            Wfc2dRestartKind::Geometric => "wfc2d.import.solver-geometric",
        };
        return Err(refusal(code, &[]));
    }
    let content = Wfc2dContent::of(&document);
    (document.slots, document.edges, document.tiles, document.rules) = (content.slots, content.edges, content.tiles, content.rules);
    if let Some(id) = repeated(document.slots.iter().map(|row| &row.id)) {
        return Err(named("wfc2d.import.duplicate-slot", id));
    }
    if let Some(id) = repeated(document.edges.iter().map(|row| &row.id)) {
        return Err(named("wfc2d.import.duplicate-edge", id));
    }
    if let Some(id) = repeated(document.tiles.iter().map(|row| &row.id)) {
        return Err(named("wfc2d.import.duplicate-tile", id));
    }
    if let Some(id) = repeated(document.rules.iter().map(|row| &row.id)) {
        return Err(named("wfc2d.import.duplicate-rule", id));
    }
    let slots: BTreeSet<&str> = document.slots.iter().map(|row| row.id.as_str()).collect();
    let tiles: BTreeSet<&str> = document.tiles.iter().map(|row| row.id.as_str()).collect();
    if let Some(edge) = document.edges.iter().find(|edge| !slots.contains(edge.from_slot_id.as_str()) || !slots.contains(edge.to_slot_id.as_str())) {
        return Err(named("wfc2d.import.edge-slot", &edge.id));
    }
    if let Some(rule) = document.rules.iter().find(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Err(named("wfc2d.import.rule-tile", &rule.id));
    }
    if let Some(slot) = document.slots.iter().find(|slot| !slot.pinned_tile_id.iter().chain(&slot.allowed_tile_ids).all(|tile| tiles.contains(tile.as_str()))) {
        return Err(named("wfc2d.import.slot-tile", &slot.id));
    }
    Ok(document)
}

/// 📥️ The board of a picked or dropped file; the extension of `name` selects json or the native text.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Wfc2dSnapshot, Notice> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal("wfc2d.import.encoding", &[]))?;
    let document = match extension_of(name).as_str() {
        "json" => semio_framework_pack_json::from_json_str::<Wfc2dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refusal("wfc2d.import.json", &[("detail", error.to_string())]))?,
        "txt" | "wfc2d" => <Wfc2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| refusal("wfc2d.import.text", &[("line", error.span.line.to_string()), ("detail", error.message)]))?,
        _ => return Err(refusal("wfc2d.import.extension", &[("file", name.to_string())])),
    };
    admitted(document)
}

/// 🔀️ One registry hop into a picture format: the authored pins are the whole solve a headless export holds, and every loss rides along as a warning.
pub fn serialized_picture(snapshot: &Wfc2dSnapshot, format: &str) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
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

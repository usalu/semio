//! 🔀️ Every file format an equation is read from and written to, with what each one could not hold.
//!
//! json holds the whole equation. md, docx, html, pdf and txt hold the readable document. LaTeX and MathML hold the
//! expression. csv holds the graph nodes. svg and png hold a picture and are export only.

use semio_s_artifact_mathematical_equation_snapshot::standards::v1::subsets::any::schema::snapshot::{EquationCarrierSnapshot, EquationExprSnapshot};
use semio_s_artifact_mathematical_equation_snapshot::{EquationGeometry, EquationGraph, EquationNode};
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::{decode_csv_with, encode_csv};
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_exchange_document::{export_document, import_document, DocumentFormat, Language as ExchangeLanguage};
use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};
use semio_s_artifact_stdio_semio_drawing_svg_export::svg_from_drawing;

#[path = "🧮️expression/🦀️.rs"]
pub mod expression;
#[path = "📐️latex/🦀️.rs"]
pub mod latex;
#[path = "📰️mathml/🦀️.rs"]
pub mod mathml;
#[path = "📄️document/🦀️.rs"]
pub mod document;
#[path = "🖼️drawing/🦀️.rs"]
pub mod drawing;

pub use document::Held;
use expression::{ExpressionError, Term};

/// 📏️ The largest file an import reads.
pub const MAXIMUM_IMPORT_BYTES: usize = 4 * 1024 * 1024;

//#region 🔖️Format
/// 🗂️ One file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Md,
    Docx,
    Html,
    Pdf,
    Txt,
    Latex,
    MathMl,
    Json,
    Csv,
    Svg,
    Png,
}

impl Format {
    /// 📚️ Every format, in the order a chooser offers them.
    pub const ALL: [Format; 11] = [Format::Md, Format::Docx, Format::Html, Format::Pdf, Format::Txt, Format::Latex, Format::MathMl, Format::Json, Format::Csv, Format::Svg, Format::Png];

    /// 🔤️ The stable id a command carries.
    pub fn id(self) -> &'static str {
        match self {
            Format::Md => "md",
            Format::Docx => "docx",
            Format::Html => "html",
            Format::Pdf => "pdf",
            Format::Txt => "txt",
            Format::Latex => "tex",
            Format::MathMl => "mml",
            Format::Json => "json",
            Format::Csv => "csv",
            Format::Svg => "svg",
            Format::Png => "png",
        }
    }

    /// 📎️ The format of a file extension or command id.
    pub fn from_extension(extension: &str) -> Option<Format> {
        let extension = extension.to_ascii_lowercase();
        Some(match extension.as_str() {
            "markdown" => Format::Md,
            "htm" => Format::Html,
            "latex" => Format::Latex,
            "mathml" | "xml" => Format::MathMl,
            other => return Format::ALL.into_iter().find(|format| format.id() == other),
        })
    }

    /// 📨️ The media type of the written file.
    pub fn media_type(self) -> &'static str {
        match self {
            Format::Md => "text/markdown",
            Format::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Format::Html => "text/html",
            Format::Pdf => "application/pdf",
            Format::Txt => "text/plain",
            Format::Latex => "application/x-tex",
            Format::MathMl => "application/mathml+xml",
            Format::Json => "application/json",
            Format::Csv => "text/csv",
            Format::Svg => "image/svg+xml",
            Format::Png => "image/png",
        }
    }

    /// 🌐️ The chooser label.
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Format::Md => ("Markdown", "Markdown"),
            Format::Docx => ("Word document", "Word-Dokument"),
            Format::Html => ("Web page (HTML)", "Webseite (HTML)"),
            Format::Pdf => ("PDF document", "PDF-Dokument"),
            Format::Txt => ("Plain text", "Reiner Text"),
            Format::Latex => ("LaTeX formula", "LaTeX-Formel"),
            Format::MathMl => ("MathML formula", "MathML-Formel"),
            Format::Json => ("JSON (complete)", "JSON (vollständig)"),
            Format::Csv => ("CSV (graph nodes)", "CSV (Graphknoten)"),
            Format::Svg => ("SVG picture", "SVG-Bild"),
            Format::Png => ("PNG picture", "PNG-Bild"),
        }
    }

    /// 📥️ Whether a file of this format can be read.
    pub fn imports(self) -> bool {
        !matches!(self, Format::Pdf | Format::Svg | Format::Png)
    }

    fn document(self) -> Option<DocumentFormat> {
        match self {
            Format::Md => Some(DocumentFormat::Md),
            Format::Docx => Some(DocumentFormat::Docx),
            Format::Html => Some(DocumentFormat::Html),
            Format::Pdf => Some(DocumentFormat::Pdf),
            Format::Txt => Some(DocumentFormat::Txt),
            _ => None,
        }
    }
}
//#endregion 🔖️Format

//#region 🔖️Loss
/// 🕳️ One thing a conversion could not hold, in every supported language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub code: String,
    pub english: String,
    pub german: String,
}

impl Loss {
    fn new(code: &str, english: impl Into<String>, german: impl Into<String>) -> Self {
        Self { code: format!("equation.io.{code}"), english: english.into(), german: german.into() }
    }

    pub(crate) fn expression_omitted(error: &ExpressionError) -> Self {
        Self::new("expression-omitted", format!("The expression was left out: {error}."), format!("Der Ausdruck wurde ausgelassen: {error}."))
    }

    pub(crate) fn expression_unreadable(error: &ExpressionError) -> Self {
        Self::new("expression-unreadable", format!("The expression could not be read: {error}."), format!("Der Ausdruck konnte nicht gelesen werden: {error}."))
    }

    pub(crate) fn expression_drift(written: &Term, read: Result<Term, ExpressionError>) -> Option<Self> {
        (read.as_ref() != Ok(written)).then(|| Self::new("expression-structure", "The expression reads back with a simpler structure.", "Der Ausdruck wird mit einer einfacheren Struktur zurückgelesen."))
    }

    pub(crate) fn relabelled(expression: &EquationExprSnapshot) -> Option<Self> {
        let preorder = Term::from_node(&expression.expr).ok()?.to_snapshot();
        (preorder != *expression).then(|| Self::new("expression-labels", "Internal node labels of the expression are renumbered on import.", "Interne Knotenkennungen des Ausdrucks werden beim Import neu nummeriert."))
    }

    pub(crate) fn relation_dropped() -> Self {
        Self::new("relation-dropped", "The trailing '= 0' is implied and was not stored.", "Das abschließende '= 0' ist implizit und wurde nicht gespeichert.")
    }

    pub(crate) fn content_ignored(count: usize) -> Self {
        Self::new("content-ignored", format!("{count} blocks or lines that are not part of an equation were ignored."), format!("{count} Blöcke oder Zeilen, die nicht zu einer Gleichung gehören, wurden ignoriert."))
    }

    pub(crate) fn rows_skipped(count: usize) -> Self {
        Self::new("rows-skipped", format!("{count} rows with missing or invalid values were skipped."), format!("{count} Zeilen mit fehlenden oder ungültigen Werten wurden übersprungen."))
    }

    pub(crate) fn picture_only() -> Self {
        Self::new("picture-only", "A picture shows the equation as linear text and drawing; it cannot be imported again.", "Ein Bild zeigt die Gleichung als Textzeile und Zeichnung; es kann nicht wieder importiert werden.")
    }

    pub(crate) fn unplaced(count: usize) -> Self {
        Self::new("unplaced", format!("{count} nodes or points with unusable coordinates are not drawn."), format!("{count} Knoten oder Punkte mit unbrauchbaren Koordinaten werden nicht gezeichnet."))
    }

    pub(crate) fn dangling_edge(id: &str) -> Self {
        Self::new("dangling-edge", format!("Edge '{id}' has a missing end and is not drawn."), format!("Kante '{id}' hat ein fehlendes Ende und wird nicht gezeichnet."))
    }

    fn parts_not_held(english: &str, german: &str) -> Self {
        Self::new("parts-not-held", english, german)
    }
}

fn exchange_losses(losses: Vec<semio_s_artifact_stdio_exchange_document::Loss>) -> impl Iterator<Item = Loss> {
    losses.into_iter().map(|loss| Loss { code: loss.code().to_string(), english: loss.message(ExchangeLanguage::En), german: loss.message(ExchangeLanguage::De) })
}
//#endregion 🔖️Loss

//#region 🔖️Exchange
/// 📦️ One written file.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    pub losses: Vec<Loss>,
}

/// 🚫️ Why a file could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EquationIoError {
    pub message: String,
}

impl std::fmt::Display for EquationIoError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EquationIoError {}

fn failed(error: impl std::fmt::Display) -> EquationIoError {
    EquationIoError { message: error.to_string() }
}

fn expression_only() -> Loss {
    Loss::parts_not_held("The graph and the points are not held by a formula file.", "Der Graph und die Punkte sind in einer Formeldatei nicht enthalten.")
}

/// 📤️ `carrier` as one file of `format`.
pub fn export_file(carrier: &EquationCarrierSnapshot, format: Format) -> Result<ExportedFile, EquationIoError> {
    let (bytes, losses) = match format {
        Format::Json => (semio_framework_pack_json::to_json_string(carrier).into_bytes(), Vec::new()),
        Format::Csv => {
            let (table, losses) = to_csv(carrier);
            (encode_csv(&table).into_bytes(), losses)
        }
        Format::Latex | Format::MathMl => {
            let term = Term::from_node(&carrier.equation.expr).map_err(failed)?;
            let (bytes, read) = if format == Format::Latex {
                let written = latex::write(&term).map_err(failed)?;
                let read = latex::read(&written).map(|parsed| parsed.term);
                (written.into_bytes(), read)
            } else {
                let written = mathml::write(&term).map_err(failed)?;
                let read = mathml::read(&written).map(|parsed| parsed.term);
                (written, read)
            };
            let mut losses = vec![expression_only()];
            losses.extend(Loss::expression_drift(&term, read));
            losses.extend(Loss::relabelled(&carrier.equation));
            (bytes, losses)
        }
        Format::Svg | Format::Png => {
            let (picture, mut losses) = drawing::drawing(carrier);
            let (bytes, notices) = if format == Format::Svg {
                let svg = svg_from_drawing(&picture).map_err(|error| failed(error.into_value_error().map_or_else(|transport| transport.to_string(), |value| value.to_string())))?;
                (svg.value.export_utf8().map_err(failed)?, svg.notices)
            } else {
                let mut rasterizer = DrawingRasterizer::new(&picture).map_err(failed)?;
                while rasterizer.step().map_err(failed)? {}
                let raster = rasterizer.finish();
                (encode_raster_png(raster.value).map_err(failed)?, raster.notices)
            };
            losses.extend(notices.into_iter().map(|notice| Loss::new("picture-adjusted", notice.text.en, notice.text.de)));
            (bytes, losses)
        }
        document_format => {
            let (document, mut losses) = document::to_document(carrier);
            let written = export_document(&document, document_format.document().ok_or_else(|| failed("not a document format"))?).map_err(failed)?;
            losses.extend(exchange_losses(written.losses));
            (written.bytes, losses)
        }
    };
    Ok(ExportedFile { name: format!("equation.{}", format.id()), media_type: format.media_type(), bytes, losses })
}

/// 📥️ What the file `name` holds of an equation; its extension chooses the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Held, EquationIoError> {
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    let format = Format::from_extension(extension).filter(|format| format.imports()).ok_or_else(|| failed(format!("'{name}' is not a format an equation can be read from")))?;
    read(format, bytes)
}

/// 📥️ What `bytes` of `format` hold of an equation.
pub fn read(format: Format, bytes: &[u8]) -> Result<Held, EquationIoError> {
    if bytes.len() > MAXIMUM_IMPORT_BYTES {
        return Err(failed("the file is larger than 4 MiB"));
    }
    let utf8 = || std::str::from_utf8(bytes).map(|text| text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(|_| failed("the file is not UTF-8 text"));
    let formula = |parsed: expression::Parsed| Held {
        expression: Some(parsed.term.to_snapshot()),
        losses: parsed.dropped_equals_zero.then(Loss::relation_dropped).into_iter().collect(),
        ..Held::default()
    };
    let held = match format {
        Format::Json => {
            let carrier: EquationCarrierSnapshot = semio_framework_pack_json::from_json_str(utf8()?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(failed)?;
            Held { graph: Some(carrier.graph), geometry: Some(carrier.geometry), expression: Some(carrier.equation), losses: Vec::new() }
        }
        Format::Csv => from_csv(&decode_csv_with(utf8()?, false))?,
        Format::Latex => formula(latex::read(utf8()?).map_err(failed)?),
        Format::MathMl => formula(mathml::read(bytes).map_err(failed)?),
        Format::Txt | Format::Md | Format::Docx | Format::Html => {
            let imported = import_document(bytes, format.document().ok_or_else(|| failed("not a document format"))?).map_err(failed)?;
            let mut held = document::from_document(&imported.document);
            held.losses.extend(exchange_losses(imported.losses));
            if format == Format::Txt && held.graph.is_none() && held.geometry.is_none() && held.expression.is_none() {
                formula(latex::read(utf8()?).map_err(failed)?)
            } else {
                held
            }
        }
        Format::Pdf | Format::Svg | Format::Png => return Err(failed("this format cannot be imported")),
    };
    if held.graph.is_none() && held.geometry.is_none() && held.expression.is_none() {
        let reason = held.losses.iter().map(|loss| loss.english.clone()).collect::<Vec<_>>().join(" ");
        return Err(failed(format!("the file holds no expression, graph or points. {reason}").trim()));
    }
    Ok(held)
}

/// 📊️ One `id,label,x,y` row per graph node.
pub fn to_csv(carrier: &EquationCarrierSnapshot) -> (CsvSnapshot, Vec<Loss>) {
    let field = |value: String, quoted: bool| CsvField { value, quoted };
    let records = carrier.graph.nodes.iter().map(|node| CsvRecord { fields: vec![field(node.id.clone(), false), field(node.label.clone(), true), field(node.x.to_string(), false), field(node.y.to_string(), false)] }).collect();
    let loss = Loss::parts_not_held("csv holds the graph nodes only; edges, points and the expression are not written.", "CSV enthält nur die Graphknoten; Kanten, Punkte und Ausdruck werden nicht geschrieben.");
    (CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: false, records }, vec![loss])
}

/// 📊️ Graph nodes of `id,label,x,y` rows; edges between them cannot be known.
pub fn from_csv(table: &CsvSnapshot) -> Result<Held, EquationIoError> {
    let mut nodes: Vec<EquationNode> = Vec::new();
    let mut skipped = 0;
    for (index, record) in table.records.iter().enumerate() {
        let value = |column: usize| record.fields.get(column).map(|field| field.value.clone()).unwrap_or_default();
        let coordinate = |column: usize| if value(column).trim().is_empty() { Some(0.0) } else { value(column).trim().parse::<f64>().ok().filter(|number| number.is_finite()) };
        let id = value(0);
        match (coordinate(2), coordinate(3)) {
            (Some(x), Some(y)) if !id.is_empty() && nodes.iter().all(|node| node.id != id) => nodes.push(EquationNode { id, label: value(1), x, y }),
            _ if index == 0 && id.eq_ignore_ascii_case("id") => {}
            _ => skipped += 1,
        }
    }
    let mut losses = vec![Loss::parts_not_held("csv holds graph nodes only; the graph has no edges after this import.", "CSV enthält nur Graphknoten; nach diesem Import hat der Graph keine Kanten.")];
    if skipped > 0 {
        losses.push(Loss::rows_skipped(skipped));
    }
    let graph = EquationGraph { directed: true, nodes, edges: Vec::new(), algorithm: "topo".into(), algorithm_seed: None };
    Ok(Held { graph: Some(graph), geometry: None, expression: None, losses })
}

/// 🧩️ The complete carrier a held import stands for, where a source says nothing using an empty graph, no points and `0`.
pub fn carrier(held: Held) -> EquationCarrierSnapshot {
    EquationCarrierSnapshot {
        graph: held.graph.unwrap_or_else(|| EquationGraph { directed: true, nodes: Vec::new(), edges: Vec::new(), algorithm: "topo".into(), algorithm_seed: None }),
        geometry: held.geometry.unwrap_or_else(|| EquationGeometry { points: Vec::new() }),
        equation: held.expression.unwrap_or_default(),
    }
}
//#endregion 🔖️Exchange

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

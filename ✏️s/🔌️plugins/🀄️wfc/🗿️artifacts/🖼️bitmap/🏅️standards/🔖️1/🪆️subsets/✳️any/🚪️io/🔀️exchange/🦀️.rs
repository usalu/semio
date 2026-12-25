//! 🔀️ Files in and out of the bitmap: picks the format leaf by extension or format id.

use crate::schema::snapshot::{repeated_pixel, BitmapInput, BitmapSnapshot};
use crate::standards::v1::subsets::any::io::raster::{self, Loss};
use crate::standards::v1::subsets::any::io::text::snapshot as text_codec;
use crate::standards::v1::subsets::any::io::{decode, encode};
use semio_framework_diagnostic::notice::{notices_value, Notice};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 10] = [".png", ".jpg", ".jpeg", ".gif", ".bmp", ".tif", ".tiff", ".json", ".txt", ".wfcbitmap"];
/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 9] = ["png", "jpg", "gif", "bmp", "tiff", "svg", "pdf", "json", "txt"];

/// 🚫️ Every reason a file is refused, by stable code: what is wrong and what to do, with `{name}` places filled from the notice.
pub const REFUSALS: [(&str, &str, &str); 13] = [
    ("wfc.bitmap.export.format", "The format {format} cannot be written. Choose PNG, JPEG, GIF, BMP, TIFF, SVG, PDF, JSON or text.", "Das Format {format} lässt sich nicht schreiben. PNG, JPEG, GIF, BMP, TIFF, SVG, PDF, JSON oder Text wählen."),
    ("wfc.bitmap.export.unsolved", "Solve the output before exporting it as a picture or drawing.", "Vor dem Export als Bild oder Zeichnung die Ausgabe lösen."),
    ("wfc.bitmap.export.unkept", "Solve the output and keep the result before exporting it from the document.", "Vor dem Export aus dem Dokument die Ausgabe lösen und das Ergebnis behalten."),
    ("wfc.bitmap.export.encoder", "The file cannot be written in this format. Choose another format. Technical detail: {detail}", "Die Datei lässt sich in diesem Format nicht schreiben. Ein anderes Format wählen. Technische Einzelheit: {detail}"),
    ("wfc.bitmap.import.extension", "{file} cannot be opened. Open a PNG, JPEG, GIF, BMP, TIFF, JSON or wfcbitmap text file.", "{file} lässt sich nicht öffnen. Eine PNG-, JPEG-, GIF-, BMP-, TIFF-, JSON- oder wfcbitmap-Textdatei öffnen."),
    ("wfc.bitmap.import.encoding", "The file is not UTF-8 text. Open a JSON or wfcbitmap text file of a bitmap.", "Die Datei ist kein UTF-8-Text. Eine JSON- oder wfcbitmap-Textdatei einer Bitmap öffnen."),
    ("wfc.bitmap.import.json", "The file is no valid bitmap JSON. Open a JSON file of a bitmap. Technical detail: {detail}", "Die Datei ist kein gültiges Bitmap-JSON. Eine JSON-Datei einer Bitmap öffnen. Technische Einzelheit: {detail}"),
    ("wfc.bitmap.import.text", "The file is no valid bitmap text, line {line}. Correct that line. Technical detail: {detail}", "Die Datei ist kein gültiger Bitmaptext, Zeile {line}. Diese Zeile berichtigen. Technische Einzelheit: {detail}"),
    ("wfc.bitmap.import.repeated", "{file} names pixel ({x}, {y}) more than once. Keep one entry for that pixel.", "{file} nennt das Pixel ({x}, {y}) mehrfach. Nur einen Eintrag für dieses Pixel behalten."),
    ("wfc.bitmap.import.picture", "The picture cannot be read. Check that it is not damaged, or save it again as PNG. Technical detail: {detail}", "Das Bild lässt sich nicht lesen. Prüfen, ob es beschädigt ist, oder neu als PNG speichern. Technische Einzelheit: {detail}"),
    ("wfc.bitmap.import.too-large", "The file is larger than {limit} MiB. Choose a smaller picture.", "Die Datei ist größer als {limit} MiB. Ein kleineres Bild wählen."),
    ("wfc.bitmap.import.payload", "The file did not arrive in a readable form. Open it again. Technical detail: {detail}", "Die Datei kam nicht lesbar an. Erneut öffnen. Technische Einzelheit: {detail}"),
    ("wfc.bitmap.import.bytes", "A picture arrives as bytes, not as text. Open the picture file itself.", "Ein Bild kommt als Bytes an, nicht als Text. Die Bilddatei selbst öffnen."),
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

/// 📥️ What a file holds: a picture for the sample, or a whole document.
#[derive(Clone, Debug, PartialEq)]
pub enum Imported {
    Sample(BitmapInput),
    Document(Box<BitmapSnapshot>),
}

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub losses: Vec<Loss>,
}

fn extension_of(name: &str) -> String {
    name.rsplit(['/', '\\']).next().and_then(|file| file.rsplit_once('.')).map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase())
}

/// 📥️ The content of a picked or dropped file; `name` supplies the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<(Imported, Vec<Loss>), Notice> {
    let extension = extension_of(name);
    let picture: fn(&[u8]) -> Result<SemioImageSnapshot, String> = match extension.as_str() {
        "png" => decode::png::image,
        "jpg" | "jpeg" => decode::jpg::image,
        "gif" => decode::gif::image,
        "bmp" => decode::bmp::image,
        "tif" | "tiff" => decode::tiff::image,
        "json" | "txt" | "wfcbitmap" => {
            let text = std::str::from_utf8(bytes).map_err(|_| refusal("wfc.bitmap.import.encoding", &[]))?;
            let document = if extension == "json" {
                crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize(text).map_err(|error| refusal("wfc.bitmap.import.json", &[("detail", error.to_string())]))?
            } else {
                crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize(text).map_err(|error| refusal("wfc.bitmap.import.text", &[("line", error.span.line.to_string()), ("detail", error.message)]))?
            };
            let rows = if extension == "json" { text_codec::listed_json_rows(text).ok() } else { text_codec::listed_rows(text).ok() };
            if let Some((x, y)) = rows.and_then(|(pins, restrictions)| repeated_pixel(&pins, &restrictions)) {
                return Err(refusal("wfc.bitmap.import.repeated", &[("file", name.to_string()), ("x", x.to_string()), ("y", y.to_string())]));
            }
            return Ok((Imported::Document(Box::new(document)), Vec::new()));
        }
        _ => return Err(refusal("wfc.bitmap.import.extension", &[("file", name.to_string())])),
    };
    let (input, losses) = picture(bytes).and_then(|picture| raster::sample_from_image(&picture)).map_err(|detail| refusal("wfc.bitmap.import.picture", &[("detail", detail)]))?;
    Ok((Imported::Sample(input), losses))
}

/// 📤️ One file in `format`: `json` and `txt` hold the document, every other format the `solved` output pixels.
pub fn export_file(document: &BitmapSnapshot, format: &str, solved: Option<&[u8]>) -> Result<ExportedFile, Notice> {
    let file = |extension: &str, mime: &'static str, bytes: Vec<u8>, losses: Vec<Loss>| Ok(ExportedFile { name: format!("bitmap.{extension}"), mime, bytes, losses });
    match format {
        "json" => return file("json", "application/json", crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize(document).into_bytes(), Vec::new()),
        "txt" => return file("wfcbitmap.txt", "text/plain", crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::serialize(document).into_bytes(), Vec::new()),
        _ if !EXPORT_FORMATS.contains(&format) => return Err(refusal("wfc.bitmap.export.format", &[("format", format.to_string())])),
        _ => {}
    }
    let solved = solved.ok_or_else(|| refusal("wfc.bitmap.export.unsolved", &[]))?;
    let unwritable = |detail: String| refusal("wfc.bitmap.export.encoder", &[("detail", detail)]);
    let (palette, output) = (&document.input.palette, &document.output);
    if format == "svg" || format == "pdf" {
        let drawing = raster::result_drawing(palette, output, solved).map_err(unwritable)?;
        return match format {
            "svg" => file("svg", "image/svg+xml", encode::svg::bytes(&drawing).map_err(unwritable)?, Vec::new()),
            _ => file("pdf", "application/pdf", encode::pdf::bytes(&drawing).map_err(unwritable)?, Vec::new()),
        };
    }
    let (picture, losses) = raster::result_image(palette, output, solved, format).map_err(unwritable)?;
    let (extension, mime, encoder): (&str, &'static str, fn(&SemioImageSnapshot) -> Result<Vec<u8>, String>) = match format {
        "png" => ("png", "image/png", encode::png::bytes),
        "jpg" => ("jpg", "image/jpeg", encode::jpg::bytes),
        "gif" => ("gif", "image/gif", encode::gif::bytes),
        "bmp" => ("bmp", "image/bmp", encode::bmp::bytes),
        _ => ("tiff", "image/tiff", encode::tiff::bytes),
    };
    file(extension, mime, encoder(&picture).map_err(unwritable)?, losses)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

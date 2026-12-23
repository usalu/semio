//! 🔀️ Files in and out of the bitmap: picks the format leaf by extension or format id.

use crate::schema::snapshot::{BitmapInput, BitmapSnapshot};
use crate::standards::v1::subsets::any::io::raster::{self, Loss};
use crate::standards::v1::subsets::any::io::{decode, encode};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 10] = [".png", ".jpg", ".jpeg", ".gif", ".bmp", ".tif", ".tiff", ".json", ".txt", ".wfcbitmap"];
/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 9] = ["png", "jpg", "gif", "bmp", "tiff", "svg", "pdf", "json", "txt"];

/// ⚠️ Why a file cannot be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExchangeError {
    Format(String),
    Unreadable(String),
    Unsolved,
    Write(String),
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(format) => write!(out, "wfc.bitmap: unknown format '{format}' / unbekanntes Format"),
            Self::Unreadable(detail) => write!(out, "wfc.bitmap: the file cannot be read / Die Datei lässt sich nicht lesen: {detail}"),
            Self::Unsolved => write!(out, "wfc.bitmap: there is no complete solved output / Es gibt keine vollständig gelöste Ausgabe"),
            Self::Write(detail) => write!(out, "wfc.bitmap: the file cannot be written / Die Datei lässt sich nicht schreiben: {detail}"),
        }
    }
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
pub fn import_file(name: &str, bytes: &[u8]) -> Result<(Imported, Vec<Loss>), ExchangeError> {
    let extension = extension_of(name);
    let picture: fn(&[u8]) -> Result<SemioImageSnapshot, String> = match extension.as_str() {
        "png" => decode::png::image,
        "jpg" | "jpeg" => decode::jpg::image,
        "gif" => decode::gif::image,
        "bmp" => decode::bmp::image,
        "tif" | "tiff" => decode::tiff::image,
        "json" | "txt" | "wfcbitmap" => {
            let text = std::str::from_utf8(bytes).map_err(|error| ExchangeError::Unreadable(error.to_string()))?;
            let document = if extension == "json" {
                crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize(text).map_err(|error| ExchangeError::Unreadable(error.to_string()))?
            } else {
                crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize(text).map_err(|error| ExchangeError::Unreadable(error.to_string()))?
            };
            return Ok((Imported::Document(Box::new(document)), Vec::new()));
        }
        _ => return Err(ExchangeError::Format(extension)),
    };
    let (input, losses) = raster::sample_from_image(&picture(bytes).map_err(ExchangeError::Unreadable)?).map_err(ExchangeError::Unreadable)?;
    Ok((Imported::Sample(input), losses))
}

/// 📤️ One file in `format`: `json` and `txt` hold the document, every other format the `solved` output pixels.
pub fn export_file(document: &BitmapSnapshot, format: &str, solved: Option<&[u8]>) -> Result<ExportedFile, ExchangeError> {
    let file = |extension: &str, mime: &'static str, bytes: Vec<u8>, losses: Vec<Loss>| Ok(ExportedFile { name: format!("bitmap.{extension}"), mime, bytes, losses });
    match format {
        "json" => return file("json", "application/json", crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize(document).into_bytes(), Vec::new()),
        "txt" => return file("wfcbitmap.txt", "text/plain", crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::serialize(document).into_bytes(), Vec::new()),
        _ if !EXPORT_FORMATS.contains(&format) => return Err(ExchangeError::Format(format.to_string())),
        _ => {}
    }
    let solved = solved.ok_or(ExchangeError::Unsolved)?;
    let (palette, output) = (&document.input.palette, &document.output);
    if format == "svg" || format == "pdf" {
        let drawing = raster::result_drawing(palette, output, solved).map_err(ExchangeError::Write)?;
        return match format {
            "svg" => file("svg", "image/svg+xml", encode::svg::bytes(&drawing).map_err(ExchangeError::Write)?, Vec::new()),
            _ => file("pdf", "application/pdf", encode::pdf::bytes(&drawing).map_err(ExchangeError::Write)?, Vec::new()),
        };
    }
    let (picture, losses) = raster::result_image(palette, output, solved, format).map_err(ExchangeError::Write)?;
    let (extension, mime, encoder): (&str, &'static str, fn(&SemioImageSnapshot) -> Result<Vec<u8>, String>) = match format {
        "png" => ("png", "image/png", encode::png::bytes),
        "jpg" => ("jpg", "image/jpeg", encode::jpg::bytes),
        "gif" => ("gif", "image/gif", encode::gif::bytes),
        "bmp" => ("bmp", "image/bmp", encode::bmp::bytes),
        _ => ("tiff", "image/tiff", encode::tiff::bytes),
    };
    file(extension, mime, encoder(&picture).map_err(ExchangeError::Write)?, losses)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

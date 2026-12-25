//! 🔁️ The editor's import and export actions over the interchange codecs: each import is one history entry.

use super::*;
use crate::io::export;
use crate::io::import::{self, ImportError, ImportOptions};
use crate::io::mesh_formats::Locale as Language;
use crate::schema::mutations::replace_content::ReplaceContent;

fn language(token: &str, locale: Option<Locale>) -> Result<Language, Fault> {
    match (token, locale) {
        ("en", _) | ("", Some(Locale::En)) => Ok(Language::En),
        ("de", _) | ("", Some(Locale::De)) => Ok(Language::De),
        _ => Err(refusal("nest3d.value.invalid", "name the language: en or de")),
    }
}

/// ♻️ One entry replacing the whole document, nothing when it already is `next`.
pub fn replace(document: &Nest3dSnapshot, next: Nest3dSnapshot) -> Vec<Nest3dMutation> {
    if next == *document {
        return Vec::new();
    }
    vec![Nest3dMutation::ReplaceContent(ReplaceContent { content: next })]
}

/// 📥️ `json` replaces the document; `stl` (text or base64 bytes) and `obj` add one part with `quantity` copies, `scale` millimetres per file unit.
pub fn import(document: &Nest3dSnapshot, format: &str, content: &str, id: &str, quantity: u64, scale: f64, locale: Option<Locale>) -> Result<Vec<Nest3dMutation>, Fault> {
    let decode: fn(&[u8], &ImportOptions) -> Result<Part3d, ImportError> = match format {
        "json" => {
            let next: Nest3dSnapshot = semio_framework_pack_json::from_json_str(content, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal("nest3d.import.refused", "the file is not a packing document"))?;
            next.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            return Ok(replace(document, next));
        }
        "stl" => import::stl::deserialize,
        "obj" => import::obj::deserialize,
        _ => return Err(refusal("nest3d.import.refused", "the format is json, stl or obj")),
    };
    let binary = (format == "stl").then(|| base64_codec::base64_standard_decode(content.trim()).ok()).flatten();
    let options = ImportOptions { id: import::free_part_id(document, id), label: None, quantity: u32::try_from(quantity).unwrap_or(u32::MAX), scale };
    let part = decode(binary.as_deref().unwrap_or(content.as_bytes()), &options).map_err(|error| refusal("nest3d.import.refused", language("", locale).map_or_else(|_| error.to_string(), |language| error.message(language))))?;
    Ok(vec![Nest3dMutation::CreatePart(CreatePart { part })])
}

/// 📤️ `(file name, media type, content, encoding)` of the layout as `json`, `stl`, `stl-ascii`, `obj`, `3mf`, `csv`, `report-json` or `txt`.
pub fn export_document(document: &Nest3dSnapshot, format: &str, token: &str, locale: Option<Locale>) -> Result<(String, &'static str, String, Option<String>), Fault> {
    let refused = |error: export::ExportError| refusal("nest3d.export.refused", language(token, locale).map_or_else(|_| error.to_string(), |language| error.message(language)));
    let binary = |bytes: Vec<u8>| (base64_codec::base64_standard_encode(bytes), Some("base64".to_string()));
    let plain = |data: String| (data, None);
    let (name, mime, (data, encoding)) = match format {
        "" | "json" => ("packing.json", "application/json", plain(semio_framework_pack_json::to_json_string(document))),
        "stl" => ("packing.stl", "model/stl", binary(export::stl::serialize(document).map_err(refused)?)),
        "stl-ascii" => ("packing.stl", "model/stl", plain(export::stl::serialize_ascii(document).map_err(refused)?)),
        "obj" => ("packing.obj", "model/obj", plain(export::obj::serialize(document).map_err(refused)?)),
        "3mf" => ("packing.3mf", "model/3mf", binary(export::threemf::serialize(document).map_err(refused)?)),
        "csv" => ("packing-list.csv", "text/csv", plain(export::csv::serialize(document, language(token, locale)?).map_err(refused)?)),
        "report-json" => ("packing-report.json", "application/json", plain(export::json::serialize(document).map_err(refused)?)),
        "txt" => ("packing-report.txt", "text/plain", plain(export::txt::serialize(document, language(token, locale)?).map_err(refused)?)),
        _ => return Err(refusal("nest3d.export.refused", "the format is json, stl, stl-ascii, obj, 3mf, csv, report-json or txt")),
    };
    Ok((name.into(), mime, data, encoding))
}

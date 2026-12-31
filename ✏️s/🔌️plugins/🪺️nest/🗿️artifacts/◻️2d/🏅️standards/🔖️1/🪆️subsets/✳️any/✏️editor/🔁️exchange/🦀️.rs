//! 🔁️ The editor's import and export actions over the interchange codecs: each import is one history entry.

use super::*;
use crate::io::interchange::assembly::{ImportOptions, Imported};
use crate::io::interchange::error::{InterchangeError, Language, Watch};
use crate::io::interchange::report::ReportViolation;
use crate::io::interchange::{csv_export, csv_import, dxf_export, dxf_import, report, report_json, report_text, svg_export, svg_import};

fn language(token: &str, locale: Option<Locale>) -> Result<Language, Fault> {
    match (token, locale) {
        ("en", _) | ("", Some(Locale::En)) => Ok(Language::En),
        ("de", _) | ("", Some(Locale::De)) => Ok(Language::De),
        _ => Err(refusal("nest2d.value.invalid", "name the language of the report: en or de")),
    }
}

/// ♻️ One entry replacing the whole document, nothing when it already is `next`.
pub fn replace(document: &Nest2dSnapshot, next: Nest2dSnapshot) -> Vec<Nest2dMutation> {
    if next == *document {
        return Vec::new();
    }
    vec![Nest2dMutation::ReplaceContent(ReplaceContent { snapshot: next })]
}

fn unused(id: &str, taken: &mut std::collections::BTreeSet<String>) -> String {
    let mut candidate = id.to_string();
    let mut n = 1;
    while !taken.insert(candidate.clone()) {
        n += 1;
        candidate = format!("{id}-{n}");
    }
    candidate
}

fn appended(document: &Nest2dSnapshot, imported: Imported) -> Vec<Nest2dMutation> {
    let mut parts: std::collections::BTreeSet<String> = document.parts.iter().map(|part| part.id.clone()).collect();
    let mut stocks: std::collections::BTreeSet<String> = document.stock.iter().map(|stock| stock.id.clone()).collect();
    let parts = imported.parts.into_iter().map(|mut part| {
        part.id = unused(&part.id, &mut parts);
        Nest2dMutation::CreatePart(CreatePart { part, placements: Vec::new(), reservations: Vec::new(), counterpart_sources: Vec::new() })
    });
    let stocks = imported.stock.into_iter().map(|mut stock| {
        stock.id = unused(&stock.id, &mut stocks);
        Nest2dMutation::CreateStock(CreateStock { stock, placements: Vec::new(), counterpart_sources: Vec::new() })
    });
    parts.chain(stocks).collect()
}

const IMPORT_FORMATS: [(&str, &str); 4] = [("json", ".json,application/json"), ("svg", ".svg,image/svg+xml"), ("dxf", ".dxf,image/vnd.dxf"), ("csv", ".csv,text/csv")];

/// 📂️ The file chooser that re-dispatches `import-document` with the picked file's text; blank `format` offers every importable one.
pub fn picker(format: &str) -> Result<semio_framework::kernel::Effect, Fault> {
    let accept = if format.is_empty() {
        IMPORT_FORMATS.iter().map(|(_, accept)| *accept).collect::<Vec<_>>().join(",")
    } else {
        IMPORT_FORMATS.iter().find(|(name, _)| *name == format).map(|(_, accept)| (*accept).to_string()).ok_or_else(|| refusal("nest2d.import.refused", "the format is json, svg, dxf or csv"))?
    };
    let args = (!format.is_empty()).then(|| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::object([("format".into(), semio_framework_pack_json::Value::String(format.into()))])));
    Ok(semio_framework::kernel::Effect::RequestFileOpen { req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0), accept, read_as: None, import_action: "import-document".into(), args, multiple: false, max_file_bytes: Some(u32::try_from(NEST_2D_RETAINED_RAW_BYTES / 2).unwrap_or(u32::MAX)) })
}

/// 🔎️ The named format, else the one the file name ends in.
pub fn format_of(format: &str, file_name: &str) -> String {
    if !format.is_empty() {
        return format.to_string();
    }
    file_name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default()
}

/// 📥️ `json` replaces the document; `svg`, `dxf` and `csv` add their parts and stock, renaming taken ids.
pub fn import(document: &Nest2dSnapshot, format: &str, content: &str, locale: Option<Locale>) -> Result<Vec<Nest2dMutation>, Fault> {
    let decode: fn(&str, &ImportOptions, Watch<'_>) -> Result<Imported, InterchangeError> = match format {
        "json" => {
            let next: Nest2dSnapshot = semio_framework_pack_json::from_json_str(content, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refusal("nest2d.import.refused", "the file is not a nesting document"))?;
            validate_snapshot(&next).map_err(|refused| refusal("nest2d.document.invalid", refused.message))?;
            return Ok(replace(document, next));
        }
        "svg" => svg_import::deserialize,
        "dxf" => dxf_import::deserialize,
        "csv" => csv_import::deserialize,
        _ => return Err(refusal("nest2d.import.refused", "the format is json, svg, dxf or csv")),
    };
    let imported = decode(content, &ImportOptions::default(), &mut |_, _| true).map_err(|error| refusal("nest2d.import.refused", language("", locale).map_or_else(|_| error.to_string(), |language| error.localized(language))))?;
    for part in &imported.parts {
        validate_part(part).map_err(|refused| refusal("nest2d.document.invalid", refused.message))?;
    }
    Ok(appended(document, imported))
}

/// 📤️ `(file name, media type, content)` of the document as `json`, `svg`, `dxf` or `csv`.
pub fn export_document(document: &Nest2dSnapshot, format: &str) -> Result<(String, &'static str, String), Fault> {
    let (extension, mime, data) = match format {
        "" | "json" => ("json", "application/json", semio_framework_pack_json::to_json_string(document)),
        "svg" => ("svg", "image/svg+xml", svg_export::serialize(document)),
        "dxf" => ("dxf", "image/vnd.dxf", dxf_export::serialize(document)),
        "csv" => ("csv", "text/csv", csv_export::serialize(document)),
        _ => return Err(refusal("nest2d.export.refused", "the format is json, svg, dxf or csv")),
    };
    Ok((format!("nesting.{extension}"), mime, data))
}

/// 📤️ `(file name, media type, content)` of the report as `json` or `txt` in the named or current language.
pub fn export_report(document: &Nest2dSnapshot, format: &str, token: &str, locale: Option<Locale>, linear_frame: Option<&crate::inferences::linear::Nest2dLinearResult>) -> Result<(String, &'static str, String), Fault> {
    let language = language(token, locale)?;
    if let Some(linear) = &document.rules.linear {
        let result = scene::linear_preview(document, linear_frame)
            .ok_or_else(|| refusal("nest2d.export.refused", "finish nesting before exporting the linear report"))?;
        let figures = report::linear_report_from_result(linear, &result).ok_or_else(|| refusal("nest2d.export.refused", "the linear result is incomplete or invalid"))?;
        let (extension, mime, data) = match format {
            "" | "txt" => ("txt", "text/plain", report_text::serialize_linear(&figures, language)),
            "json" => ("json", "application/json", report_json::serialize_linear(&figures, language)),
            _ => return Err(refusal("nest2d.export.refused", "the report format is json or txt")),
        };
        return Ok((format!("nesting-report.{extension}"), mime, data));
    }
    let broken: Vec<ReportViolation> = scene::violations(document).into_iter().map(|violation| ReportViolation { kind: violation.kind.id().to_string(), instances: violation.keys }).collect();
    let figures = report::report(document, &broken);
    let (extension, mime, data) = match format {
        "" | "txt" => ("txt", "text/plain", report_text::serialize(&figures, language)),
        "json" => ("json", "application/json", report_json::serialize(&figures, language)),
        _ => return Err(refusal("nest2d.export.refused", "the report format is json or txt")),
    };
    Ok((format!("nesting-report.{extension}"), mime, data))
}

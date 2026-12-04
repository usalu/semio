//! 📋️ Renders the project and target catalogues from a verified graph manifest.

use super::JsonValue;
pub use serde_json::Value;
use serde_json::json;
use std::collections::HashSet;

/// 🔠️ Orders catalogue names by their UTF-16 code units.
pub fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    names
}

/// 📇️ Sorts and deduplicates the names projected from admitted catalogue records.
pub fn catalogue_names<'a>(names: impl IntoIterator<Item = &'a str>, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let mut unique = HashSet::new();
    for (index, name) in names.into_iter().enumerate() {
        if index % 256 == 0 && cancelled() { return None; }
        unique.insert(name);
    }
    if cancelled() { return None; }
    Some(sorted(unique.into_iter().map(str::to_owned).collect()))
}

/// 📄️ Renders a projected list and carries the notices from the same manifest.
pub fn project(manifest: &JsonValue, subject: &str, presentation: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<Value, i32> {
    let notices=manifest.get("catalogueUnavailable").ok_or(75)?;
    let projects=manifest["owners"].as_object().ok_or(2)?.iter().filter(|(_,row)|row["kind"]=="project");
    let names=if subject=="projects"{
        catalogue_names(projects.map(|(name,_)|name),cancelled)
    }else{
        catalogue_names(projects.flat_map(|(_,row)|row["targets"].as_array().into_iter().flatten().filter_map(JsonValue::as_str)),cancelled)
    }.ok_or(130)?;
    let unavailable: Value = serde_json::from_str(&notices.to_string()).map_err(|_| 2)?;
    if cancelled() { return Err(130); }
    Ok(match presentation {
        Some("text") => json!({"document":names.join("\n"),"unavailable":unavailable}),
        Some("json") => json!({"document":serde_json::to_string_pretty(&names).map_err(|_| 2)?,"unavailable":unavailable}),
        _ => json!({"names":names,"unavailable":unavailable}),
    })
}

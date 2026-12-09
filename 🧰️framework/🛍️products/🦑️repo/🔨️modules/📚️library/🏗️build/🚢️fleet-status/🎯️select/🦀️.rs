//! 🎯️ Selections of the detail report: one origin, named sections, and the readable JSON layout of the summary.
//!
//! @see ../🟦️.ts `filterFleetReportV1`, `selectFleetSectionsV1`, `renderFleetJsonV1`

use crate::access::{compare, Q};
use crate::obj;
use crate::say;
use crate::text::policy;
use semio_framework_io_ordered_json::Json;

fn natural(left: &str, right: &str) -> std::cmp::Ordering {
    let split = |text: &str| {
        let digits = text.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (head, tail) = text.split_at(text.len() - digits);
        (digits > 0 && head.bytes().all(|byte| byte.is_ascii_lowercase())).then(|| (head.to_owned(), tail.parse::<f64>().unwrap_or(0.0)))
    };
    match (split(left), split(right)) { (Some(a), Some(b)) => compare(&a.0, &b.0).then(a.1.total_cmp(&b.1)), _ => compare(left, right) }
}

/// 🎯️ The origins a detail report knows (workers, machines, counters), sorted.
pub fn origins(report: &Json) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let all = report.at("workers").at("rows").list().iter().map(|row| row.at("origin").text().to_owned())
        .chain(report.at("fleet").at("machines").list().iter().map(|row| row.at("origin").text().to_owned()))
        .chain(report.at("rates").at("origins").entries().iter().map(|(name, _)| name.clone()));
    for name in all { if !names.contains(&name) { names.push(name); } }
    names.sort_by(|left, right| natural(left, right));
    names
}

/// 🎯️ Keeps of a detail report only what concerns one origin; an unknown origin is refused with the known ones in both languages.
pub fn filter(report: &Json, origin: &str) -> Result<Json, String> {
    let known = origins(report);
    if !known.iter().any(|name| name == origin) {
        let readers: Vec<&str> = policy()["summary"]["originReaders"].as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(|row| row.as_str()).collect());
        let failed: Vec<&str> = report.at("sources").list().iter().filter(|row| !row.at("ok").flag() && readers.contains(&row.at("id").text())).map(|row| row.at("id").text()).collect();
        let list = if failed.is_empty() { known.join(", ") } else { failed.join(", ") };
        let key = if failed.is_empty() { "error.origin" } else { "error.originIncomplete" };
        return Err(format!("{}\n{}", say!("en", key, origin = origin, list = list), say!("de", key, origin = origin, list = list)));
    }
    let mut view = report.clone();
    if report.is_defined("workers") {
        let mut workers = report.at("workers").clone();
        workers.set("rows", Json::arr(report.at("workers").at("rows").list().iter().filter(|row| row.at("origin").text() == origin).cloned()));
        view.set("workers", workers);
    }
    if report.is_defined("fleet") {
        let mut fleet = report.at("fleet").clone();
        fleet.set("machines", Json::arr(report.at("fleet").at("machines").list().iter().filter(|row| row.at("origin").text() == origin).cloned()));
        view.set("fleet", fleet);
    }
    if report.is_defined("rates") {
        let mut rates = report.at("rates").clone();
        rates.set("origins", Json::Obj(report.at("rates").at("origins").entries().iter().filter(|(name, _)| name == origin).cloned().collect()));
        view.set("rates", rates);
    }
    view.set("findings", Json::arr(report.at("findings").list().iter().filter(|finding| finding.at("subject").text() == origin || finding.at("values").at("origin").text() == origin).cloned()));
    Ok(view)
}

/// 🗂️ The named top level sections of a detail report as one document, with the origin when one was asked for.
pub fn select_sections(report: &Json, sections: &[&str], origin: Option<&str>) -> Json {
    let mut picked = Json::obj();
    for name in sections { if report.is_defined(name) { picked.set(name, report.at(name).clone()); } }
    let mut value = obj! {"version" => 1, "view" => "detail", "atMs" => report.at("atMs").clone(), "workspace" => report.at("workspace").clone()};
    if let Some(origin) = origin { value.set("origin", Json::from(origin)); }
    value.set("sections", picked);
    value
}

fn scalar(value: &Json) -> bool { !matches!(value, Json::Arr(_) | Json::Obj(_)) }

fn flat(value: &Json) -> bool {
    let plain = |entry: &Json| scalar(entry) || matches!(entry, Json::Arr(items) if items.iter().all(scalar));
    match value { Json::Arr(items) => items.iter().all(plain), Json::Obj(rows) => rows.iter().all(|(_, entry)| plain(entry)), _ => true }
}

/// 🖨️ Renders JSON for reading: objects expand down to `depth` levels, an object or array of plain values stays on one line when it is short.
pub fn render_json(value: &Json, depth: usize, width: usize) -> String {
    fn walk(item: &Json, level: usize, pad: &str, depth: usize, width: usize) -> String {
        let one = item.compact();
        if scalar(item) || level >= depth || flat(item) && one.encode_utf16().count() <= width { return one; }
        let inner = format!("{pad} ");
        let (open, close, rows): (&str, &str, Vec<String>) = match item {
            Json::Arr(items) => ("[", "]", items.iter().map(|entry| format!("{inner}{}", walk(entry, level + 1, &inner, depth, width))).collect()),
            Json::Obj(entries) => ("{", "}", entries.iter().map(|(key, entry)| format!("{inner}{}: {}", Json::from(key.as_str()).compact(), walk(entry, level + 1, &inner, depth, width))).collect()),
            _ => unreachable!(),
        };
        format!("{open}\n{}\n{pad}{close}", rows.join(",\n"))
    }
    walk(value, 0, "", depth, width)
}

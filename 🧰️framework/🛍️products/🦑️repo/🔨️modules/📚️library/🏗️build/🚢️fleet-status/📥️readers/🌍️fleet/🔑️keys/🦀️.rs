//! 🔑️ The comparison of the key samples the machines published as content-addressed blobs: which units two or more origins saw under different keys and in which key components.
//!
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts `readKeyComparisonV1`, `compareKeySamplesV1`

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_identity::primitives::{hex, sha256};
use semio_framework_repo_fleet_status::access::{n, Q};
use semio_framework_repo_fleet_status::obj;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json")).expect("unit cache fleet schema"));

/// 📏️ The most bytes of one sample blob.
pub fn maximum_bytes() -> usize { SCHEMA["definitions"]["KeySampleReadPolicy"]["const"]["maximumBytes"].as_u64().unwrap_or(1_048_576) as usize }

fn utf16(left: &str, right: &str) -> Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn shaped(document: &Json) -> bool {
    let document_schema = serde_json::json!({"$ref": "#/definitions/KeySamples", "definitions": SCHEMA["definitions"]});
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&document_schema.to_string()).is_ok_and(|checked| checked.is_valid_json(&document.compact()))
}

/// 📥️ Reads the document of one blob: bounded, equal to its digest, valid UTF-8 and of the closed shape.
pub fn document_of(blob: &str, bytes: &[u8]) -> Option<Json> {
    if bytes.len() > maximum_bytes() || hex(&sha256(bytes)) != blob { return None; }
    let document = Json::parse(std::str::from_utf8(bytes).ok()?)?;
    shaped(&document).then_some(document)
}

struct Group<'a> { crate_name: &'a str, slot: &'a str, rows: Vec<(&'a str, &'a Json)> }

/// 🔬️ Compares the samples of several origins (by origin, in the order given).
pub fn compare(samples: &[(String, Json)]) -> Json {
    let mut groups: Vec<Group<'_>> = Vec::new();
    for (origin, document) in samples {
        for sample in document.at("samples").list() {
            let (crate_name, slot) = (sample.at("crate").text(), sample.at("slot").text());
            let at = groups.iter().position(|group| group.crate_name == crate_name && group.slot == slot).unwrap_or_else(|| { groups.push(Group { crate_name, slot, rows: Vec::new() }); groups.len() - 1 });
            match groups[at].rows.iter_mut().find(|(name, _)| name == origin) { Some(row) => row.1 = sample, None => groups[at].rows.push((origin, sample)) }
        }
    }
    let mut diffs: Vec<(usize, &str, Json)> = Vec::new();
    let mut by_component: Vec<(String, f64)> = Vec::new();
    let mut units = 0.0;
    for group in &groups {
        if group.rows.len() < 2 { continue; }
        units += 1.0;
        let mut names: Vec<&str> = Vec::new();
        for (_, row) in &group.rows { for (name, _) in row.at("components").entries() { if !names.contains(&name.as_str()) { names.push(name); } } }
        let mut differs: Vec<&str> = names.into_iter().filter(|name| group.rows.iter().map(|(_, row)| row.at("components").get(name).map_or("", |value| value.text())).collect::<BTreeSet<_>>().len() > 1).collect();
        if differs.is_empty() { continue; }
        differs.sort_by(|left, right| utf16(left, right));
        for name in &differs {
            let key = match name.split_once(':') { Some((kind @ ("extern" | "env"), _)) => format!("{kind}:*"), _ => (*name).to_owned() };
            match by_component.iter_mut().find(|(known, _)| *known == key) { Some(slot) => slot.1 += 1.0, None => by_component.push((key, 1.0)) }
        }
        let mut shown: Vec<(String, Json)> = Vec::new();
        for name in &differs {
            let mut rows: Vec<(String, Json)> = Vec::new();
            for (origin, sample) in &group.rows { if let Some(value) = sample.at("values").get(name) { rows.push(((*origin).to_owned(), value.clone())); } }
            if !rows.is_empty() { shown.push(((*name).to_owned(), Json::Obj(rows))); }
        }
        let mut origins: Vec<&str> = group.rows.iter().map(|(origin, _)| *origin).collect();
        origins.sort_by(|left, right| utf16(left, right));
        let mut diff = obj! {"crate" => group.crate_name, "slot" => group.slot, "origins" => Json::Arr(origins.iter().map(|origin| Json::from(*origin)).collect()), "differs" => Json::Arr(differs.iter().map(|name| Json::from(*name)).collect()), "sameSource" => !differs.contains(&"source")};
        if !shown.is_empty() { diff.set("values", Json::Obj(shown)); }
        diffs.push((group.rows.len(), group.crate_name, diff));
    }
    diffs.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| utf16(left.1, right.1)));
    obj! {"origins" => samples.len(), "units" => n(units), "diffs" => Json::Arr(diffs.into_iter().map(|row| row.2).collect()), "byComponent" => Json::Obj(by_component.into_iter().map(|(name, count)| (name, n(count))).collect())}
}

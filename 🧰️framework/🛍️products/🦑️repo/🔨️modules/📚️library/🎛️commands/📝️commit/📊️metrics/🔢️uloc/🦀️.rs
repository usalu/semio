//! 🔢️ Unified lines of code: physical lines, with JSON counted in object keys.

use super::super::bundle_model::Delta;
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use std::collections::BTreeMap;

/// 🌳️ A parsed JSON value that keeps object key order, as the reference reader does.
pub enum Json {
    Scalar(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct JsonVisitor;

impl<'de> Visitor<'de> for JsonVisitor {
    type Value = Json;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON value")
    }
    fn visit_bool<E>(self, v: bool) -> Result<Json, E> { Ok(Json::Scalar(v.to_string())) }
    fn visit_i64<E>(self, v: i64) -> Result<Json, E> { Ok(Json::Scalar((v as f64).to_string())) }
    fn visit_u64<E>(self, v: u64) -> Result<Json, E> { Ok(Json::Scalar((v as f64).to_string())) }
    fn visit_f64<E>(self, v: f64) -> Result<Json, E> { Ok(Json::Scalar(v.to_string())) }
    fn visit_str<E>(self, v: &str) -> Result<Json, E> { Ok(Json::Scalar(format!("{v:?}"))) }
    fn visit_unit<E>(self) -> Result<Json, E> { Ok(Json::Scalar("null".to_owned())) }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? { items.push(item); }
        Ok(Json::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut members: Vec<(String, Json)> = Vec::new();
        while let Some((key, value)) = map.next_entry::<String, Json>()? {
            match members.iter_mut().find(|(name, _)| *name == key) {
                Some(slot) => slot.1 = value,
                None => members.push((key, value)),
            }
        }
        let index = |key: &str| key.parse::<u32>().ok().filter(|n| n.to_string() == key && *n != u32::MAX);
        members.sort_by_key(|(key, _)| index(key).map_or((1, 0), |n| (0, n)));
        Ok(Json::Object(members))
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Json, D::Error> {
        deserializer.deserialize_any(JsonVisitor)
    }
}

/// 🌳️ Parses a whole text as ordered JSON.
pub fn parse_json(text: &str) -> Option<Json> {
    serde_json::from_str(text).ok()
}

fn count_keys_value(value: &Json) -> usize {
    match value {
        Json::Scalar(_) => 0,
        Json::Array(items) => items.iter().map(count_keys_value).sum(),
        Json::Object(members) => members.len() + members.iter().map(|(_, item)| count_keys_value(item)).sum::<usize>(),
    }
}

/// 🧮️ Counts JSON object keys recursively.
pub fn count_json_keys(text: &str) -> usize {
    let trimmed = text.trim();
    if trimmed.is_empty() { return 0; }
    parse_json(trimmed).map_or(0, |value| count_keys_value(&value))
}

fn fingerprint(value: &Json) -> String {
    match value {
        Json::Scalar(text) => text.clone(),
        Json::Array(items) => format!("array:{}", items.iter().map(|item| match item { Json::Array(_) => "[]".to_owned(), Json::Object(_) => "{}".to_owned(), Json::Scalar(text) => text.clone() }).collect::<Vec<_>>().join("\\u0000")),
        Json::Object(members) => format!("object:{}", members.iter().map(|(key, _)| format!("{key:?}")).collect::<Vec<_>>().join("\\u0000")),
    }
}

fn collect_units(value: &Json, path: &str, units: &mut BTreeMap<String, String>) {
    match value {
        Json::Array(items) => items.iter().enumerate().for_each(|(index, item)| collect_units(item, &format!("{path}/{index}"), units)),
        Json::Scalar(_) => {}
        Json::Object(members) => {
            for (key, item) in members {
                let next = format!("{path}/{key:?}");
                units.insert(next.clone(), fingerprint(item));
                collect_units(item, &next, units);
            }
        }
    }
}

fn units(text: &str) -> Option<BTreeMap<String, String>> {
    let value = parse_json(text)?;
    let mut map = BTreeMap::new();
    collect_units(&value, "", &mut map);
    (!map.is_empty()).then_some(map)
}

/// 🔣️ Counts JSON additions, semantic edits and removals in the key based unit.
pub fn diff_json_uloc(before: Option<&str>, after: Option<&str>) -> Option<Delta> {
    let old = match before { None => BTreeMap::new(), Some(text) => units(text)? };
    let new = match after { None => BTreeMap::new(), Some(text) => units(text)? };
    let mut delta = Delta::default();
    for (path, print) in &new {
        match old.get(path) {
            None => delta.added += 1,
            Some(previous) if previous != print => delta.edited += 1,
            Some(_) => {}
        }
    }
    delta.removed = old.keys().filter(|path| !new.contains_key(*path)).count() as i64;
    Some(delta)
}

fn physical_line_count(text: &str) -> usize {
    if text.is_empty() { 0 } else { text.matches('\n').count() + 1 }
}

/// 📏️ Lines of code of one tracked file body.
pub fn count_unified_loc_for_file(rel: &str, data: &str) -> usize {
    let lower = rel.rfind('.').map(|index| rel[index..].to_lowercase());
    if matches!(lower.as_deref(), Some(".json" | ".jsonc")) {
        let keys = count_json_keys(data);
        if keys > 0 { return keys; }
        if data.trim().is_empty() { return 0; }
    }
    physical_line_count(data)
}

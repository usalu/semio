//! 📥️ Plans the same atomic catalog edit for file and media imports.

use std::collections::{HashMap, HashSet};
use semio_framework_pack_json::{to_dsl_value, Value};
use semio_framework_value::{FromValue, ValueError, ValueRefusalKind};
use semio_s_artifact_puzzle_3d_model::{Puzzle3dKindCompatibility, snapshot::Puzzle3dSnapshot};
use semio_s_artifact_puzzle_3d_mutations_catalog::{
    connect_kind_compatibility::mutation::connect_kind_compatibility,
    disconnect_kind_compatibility::mutation::disconnect_kind_compatibility,
    replace_kind_catalogs::mutation::replace_kind_catalogs,
};
use super::Puzzle3dMutation;

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn rows<'a>(fragment: &'a Value, section: &str) -> Result<&'a [Value], ValueError> {
    match fragment.get(section) {
        Some(table) => table.as_array().map(|rows| &rows[..]).ok_or_else(|| invalid("catalog section must be an array")),
        None => Ok(&[]),
    }
}

fn merge_rows<T: FromValue>(incoming: &[Value], current: &mut Vec<T>, id: impl Fn(&T) -> &str) -> Result<(), ValueError> {
    if incoming.is_empty() { return Ok(()); }
    let existing = current.iter().enumerate().map(|(index, row)| (id(row).to_owned(), index)).collect::<HashMap<_, _>>();
    let mut seen = HashSet::with_capacity(incoming.len());
    for row in incoming {
        let row_id = row.get("id").and_then(Value::as_str).filter(|id| !id.trim().is_empty())
            .ok_or_else(|| invalid("catalog row requires an id"))?;
        if !seen.insert(row_id) { return Err(invalid("duplicate catalog row id")); }
        let decoded = T::from_value(to_dsl_value(row))?;
        match existing.get(row_id).copied() {
            Some(index) => current[index] = decoded,
            None => current.push(decoded),
        }
    }
    Ok(())
}

/// 🧩️ Applies one valid catalog as an ordered, repeatable batch of document operations.
pub fn catalog_import_operations(document: &Puzzle3dSnapshot, fragment: &Value) -> Result<Vec<Puzzle3dMutation>, ValueError> {
    if fragment.as_object().is_none() {
        return Err(invalid("kit.catalog must be an object"));
    }
    if fragment.get("schema").is_some_and(|schema| schema.as_str() != Some("manifest")) {
        return Err(invalid("catalog schema is not manifest"));
    }
    let objects = rows(fragment, "objectKinds")?;
    let vortices = rows(fragment, "vortexKinds")?;
    let cables = rows(fragment, "cableKinds")?;
    let attractions = rows(fragment, "attractionKinds")?;
    let compatibility = rows(fragment, "kindCompatibility")?;
    for object in objects {
        if object.get("representations").and_then(Value::as_array).is_some_and(|rows| {
            rows.iter().any(|row| row.get("url").and_then(Value::as_str).is_some_and(|url| url.starts_with("semio-catalog:")))
        }) {
            return Err(invalid("catalog includes an unresolved archive asset"));
        }
        if object.get("meshUrl").is_some() || object.get("vortices").and_then(Value::as_array).is_some_and(|rows| rows.iter().any(|row| row.get("position").is_some())) {
            return Err(invalid("catalog objects require representations and vortex points"));
        }
    }

    let mut operations = Vec::new();
    if [objects, vortices, cables, attractions].iter().any(|rows| !rows.is_empty()) {
        let mut catalogs = document.meta.kind_catalogs.clone().unwrap_or_default();
        merge_rows(objects, &mut catalogs.objects, |row| &row.id)?;
        merge_rows(vortices, &mut catalogs.vortices, |row| &row.id)?;
        merge_rows(cables, &mut catalogs.cables, |row| &row.id)?;
        merge_rows(attractions, &mut catalogs.attractions, |row| &row.id)?;
        if document.meta.kind_catalogs.as_ref() != Some(&catalogs) {
            operations.push(replace_kind_catalogs(Some(catalogs)));
        }
    }

    let mut seen = HashSet::with_capacity(compatibility.len());
    for incoming in compatibility {
        let row = Puzzle3dKindCompatibility::from_value(to_dsl_value(incoming))?;
        let source = row.source.as_str();
        let target = row.target.as_str();
        if source.trim().is_empty() || target.trim().is_empty() {
            return Err(invalid("compatibility requires two kind ids"));
        }
        if !seen.insert((row.source.clone(), row.target.clone())) {
            return Err(invalid("duplicate compatibility pair"));
        }
        let existing = document.meta.kind_compatibility.iter().enumerate().find(|(_, rule)| rule.source == source && rule.target == target);
        let index = match existing {
            Some((_, rule)) if rule == &row => continue,
            Some((index, _)) => {
                operations.push(disconnect_kind_compatibility(row.source.clone(), row.target.clone()));
                Some(index)
            }
            None => None,
        };
        operations.push(connect_kind_compatibility(row, index));
    }
    Ok(operations)
}

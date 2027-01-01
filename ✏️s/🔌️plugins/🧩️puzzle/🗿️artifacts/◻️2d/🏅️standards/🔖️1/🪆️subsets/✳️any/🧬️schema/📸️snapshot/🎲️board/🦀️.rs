//! 🎲️ Shared board projection and glyph catalogs for Puzzle 2D.

use semio_framework_pack_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

pub fn board_snapshot_nodes(snapshot: &Value) -> &[Value] {
    snapshot.get("nodes").and_then(|value| value.as_array()).map_or(&[][..], |values| values.as_slice())
}

pub fn board_snapshot_edges(snapshot: &Value) -> &[Value] {
    snapshot.get("edges").and_then(|value| value.as_array()).map_or(&[][..], |values| values.as_slice())
}

pub fn set_member(target: &mut Value, key: &str, member: Value) {
    if let Some(object) = target.as_object_mut() {
        object.insert(key, member);
    }
}

/// 🎲️ Projects the Puzzle document onto the engine's closed `BoardSnapshot` wire schema.
pub fn puzzle2d_board_snapshot_json(snapshot: &Value) -> String {
    let mut board = snapshot.clone();
    if let Some(nodes) = board.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes.iter_mut().filter_map(Value::as_object_mut) {
            node.remove("anchor");
        }
    }
    if let Some(edges) = board.get_mut("edges").and_then(Value::as_array_mut) {
        for edge in edges.iter_mut().filter_map(Value::as_object_mut) {
            for field in ["gap", "shift", "rise", "rotation", "turn", "tilt", "x", "y"] {
                edge.remove(field);
            }
        }
    }
    board.to_string()
}

pub fn manifest_catalog_row(kind: &semio_framework_graph_manifest::KindDef) -> Value {
    let mut row = semio_framework_pack_json::Object::new();
    row.insert("id".to_string(), json!(kind.id));
    row.insert("name".to_string(), json!(kind.name));
    if let Some(semio_framework_value::DslValue::Object(presentation)) = kind.presentation.as_ref() {
        for (key, value) in presentation {
            row.insert(key.clone(), semio_framework_pack_json::from_dsl_value(value));
        }
    }
    Value::Object(row)
}

fn manifest_catalog_rows(kinds: &[semio_framework_graph_manifest::KindDef]) -> Value {
    Value::Array(kinds.iter().map(manifest_catalog_row).collect())
}

fn manifest_board_kind_catalogs(manifest_id: &str) -> Option<Value> {
    let manifest = semio_s_artifact_puzzle_2d_graph_manifest::manifest_by_id(manifest_id)?;
    let visual_port_kinds: Vec<semio_framework_graph_manifest::KindDef> = manifest.port_kinds.iter().filter(|kind| kind.presentation.as_ref().is_some_and(|p| p.get("color").is_some())).cloned().collect();
    Some(json!({
        "handleKinds": manifest_catalog_rows(&visual_port_kinds),
        "wireKinds": manifest_catalog_rows(&manifest.wire_kinds),
        "nodeKinds": manifest_catalog_rows(&manifest.node_kinds),
        "edgeKinds": manifest_catalog_rows(&manifest.edge_kinds),
    }))
}

pub fn manifest_board_kind_catalogs_json(manifest_id: &str) -> Option<String> {
    manifest_board_kind_catalogs(manifest_id).map(|catalogs| catalogs.to_string())
}

pub fn snapshot_manifest_catalogs(snapshot: &Value) -> Option<Value> {
    manifest_board_kind_catalogs(snapshot.get("meta")?.get("manifestId")?.as_str()?)
}

fn kind_overlay_key(row: &Value) -> Option<(Option<String>, String)> {
    let owner = row.get("nodeKind").and_then(Value::as_str).map(str::to_owned);
    Some((owner, row.get("id")?.as_str()?.to_owned()))
}

pub fn overlay_kind_rows(base: &mut Vec<Value>, authored: Vec<Value>) {
    if authored.is_empty() {
        return;
    }
    let mut positions: BTreeMap<_, _> = base.iter().enumerate().filter_map(|(index, row)| {
        Some((kind_overlay_key(row)?, index))
    }).collect();
    for row in authored {
        let Some(key) = kind_overlay_key(&row) else { continue };
        let index = *positions.entry(key).or_insert(base.len());
        if index == base.len() {
            base.push(row);
        } else {
            base[index] = row;
        }
    }
}

fn catalog_row_subset(row: &Value, keys: &[&str]) -> Value {
    let mut out = semio_framework_pack_json::Object::new();
    for key in keys {
        match row.get(*key) {
            Some(value) if !value.is_null() => {
                out.insert((*key).to_string(), value.clone());
            }
            _ => {}
        }
    }
    Value::Object(out)
}

fn catalog_rows_subset(catalogs: &Value, slice: &str, keys: &[&str]) -> Option<Value> {
    let rows = catalogs.get(slice).and_then(Value::as_array)?;
    Some(Value::Array(rows.iter().map(|row| catalog_row_subset(row, keys)).collect()))
}

fn resolved_board_kind_catalogs(snapshot: &Value) -> Option<Value> {
    let manifest = snapshot_manifest_catalogs(snapshot);
    let authored = snapshot.get("meta").and_then(|meta| meta.get("kindCatalogs")).and_then(document_board_kind_catalogs);
    let (mut manifest, mut authored) = match (manifest, authored) {
        (Some(Value::Object(manifest)), Some(Value::Object(authored))) => (manifest, authored),
        (manifest, authored) => return authored.or(manifest),
    };
    for key in ["nodeKinds", "handleKinds", "wireKinds", "edgeKinds"] {
        let Some(Value::Array(rows)) = authored.remove(key) else { continue };
        if let Some(Value::Array(base)) = manifest.get_mut(key) {
            overlay_kind_rows(base, rows);
        } else {
            manifest.insert(key, Value::Array(rows));
        }
    }
    Some(Value::Object(manifest))
}

/// 🗂️ Projects the shipped manifest and document overlays onto the engine's kind catalog contract.
pub fn board_kind_catalogs_json(snapshot: &Value) -> Option<String> {
    resolved_board_kind_catalogs(snapshot).map(|catalogs| catalogs.to_string())
}

fn document_handle_kind(row: &Value) -> Value {
    let mut projected = catalog_row_subset(row, &["id", "name", "color", "defaultWireKind", "scale"]);
    if let Some(owner) = row.get("catalogId").and_then(Value::as_str).filter(|id| !id.is_empty()) {
        set_member(&mut projected, "nodeKind", json!(owner));
    }
    if projected.get("name").and_then(Value::as_str).is_none_or(|name| name.trim().is_empty()) {
        if let Some(label) = row.get("label").and_then(Value::as_str) {
            set_member(&mut projected, "name", json!(label));
        }
    }
    projected
}

fn document_board_kind_catalogs(catalogs: &Value) -> Option<Value> {
    let node_kinds = catalogs.get("nodes").and_then(Value::as_array).map(|rows| {
        Value::Array(
            rows.iter()
                .map(|row| {
                    let mut node = catalog_row_subset(row, &["id", "name", "icon", "color", "shape", "scale"]);
                    if let Some(presentation) = row.get("presentation") {
                        for field in ["shape", "radius", "width", "height", "color"] {
                            if let Some(value) = presentation.get(field).filter(|value| !value.is_null()) {
                                set_member(&mut node, field, value.clone());
                            }
                        }
                        if let Some(icon) = presentation.get("iconKind").filter(|value| !value.is_null()) {
                            set_member(&mut node, "icon", icon.clone());
                        }
                    }
                    let handles: Vec<Value> = row.get("handles").and_then(Value::as_array).map_or_else(Vec::new, |templates| {
                        templates.iter().filter(|template| template.get("handleKind").and_then(Value::as_str).is_some_and(|kind| !kind.trim().is_empty())).map(|template| catalog_row_subset(template, &["handleKind", "angle", "radius"])).collect()
                    });
                    set_member(&mut node, "handles", Value::Array(handles));
                    node
                })
                .collect(),
        )
    });
    let handle_kinds = catalogs.get("handles").and_then(Value::as_array).map(|rows| Value::Array(rows.iter().map(document_handle_kind).collect()));
    let mut out = semio_framework_pack_json::Object::new();
    for (key, rows) in [
        ("handleKinds", handle_kinds),
        ("wireKinds", catalog_rows_subset(catalogs, "wires", &["id", "name", "defaultEdgeKind"])),
        ("nodeKinds", node_kinds),
        ("edgeKinds", catalog_rows_subset(catalogs, "edges", &["id", "name", "color", "stroke", "pattern", "sourceTip", "targetTip", "directed"])),
    ] {
        if let Some(rows) = rows {
            out.insert(key.to_string(), rows);
        }
    }
    let contributes_rows = out.iter().any(|(_, rows)| rows.as_array().is_some_and(|rows| !rows.is_empty()));
    contributes_rows.then_some(Value::Object(out))
}

/// 🧩️ Resolves placement kinds and supplies inferred templates when the catalog has none.
pub fn board_kind_catalogs_json_or_inferred(snapshot: &Value) -> Option<String> {
    board_kind_catalogs_or_inferred(snapshot).map(|catalogs| catalogs.to_string())
}

/// 🧮️ Supplies the same resolved rows to fill without serializing them through JSON.
pub fn board_kind_catalogs_or_inferred(snapshot: &Value) -> Option<Value> {
    let mut catalogs = resolved_board_kind_catalogs(snapshot).unwrap_or_else(|| json!({}));
    let object = catalogs.as_object_mut()?;
    let mut rows = match object.remove("nodeKinds") {
        Some(Value::Array(rows)) => rows,
        _ => Vec::new(),
    };
    if !rows.iter().any(|row| row.get("handles").and_then(Value::as_array).is_some_and(|handles| !handles.is_empty())) {
        let mut inferred = inferred_node_kind_rows(snapshot);
        let positions: BTreeMap<String, usize> = inferred.iter().enumerate().filter_map(|(index, row)| {
            Some((row.get("id")?.as_str()?.to_owned(), index))
        }).collect();
        for row in &mut rows {
            let Some(id) = row.get("id").and_then(Value::as_str) else { continue };
            let Some(&index) = positions.get(id) else { continue };
            let Value::Object(mut observed) = std::mem::replace(&mut inferred[index], Value::Null) else { continue };
            let Some(authored) = row.as_object() else { continue };
            for (field, value) in authored.iter() {
                if field != "handles" {
                    observed.insert(field, value.clone());
                }
            }
            *row = Value::Object(observed);
        }
        rows.extend(inferred.into_iter().filter(|row| !row.is_null()));
    }
    if !rows.is_empty() || !object.is_empty() {
        object.insert("nodeKinds", Value::Array(rows));
        Some(catalogs)
    } else {
        None
    }
}

/// 🗂️ The kind ids present in the document itself, used whenever the snapshot carries no explicit
/// `meta.kindCatalogs` slice.
pub fn inferred_kind_entries(snapshot: &Value, field: &str) -> Vec<Value> {
    let mut ids = BTreeSet::new();
    match field {
        "nodes" => return inferred_node_kind_rows(snapshot),
        "handles" => {
            for node in board_snapshot_nodes(snapshot) {
                if let Some(handles) = node.get("handles").and_then(|value| value.as_array()) {
                    for handle in handles {
                        if let Some(kind) = handle.get("handleKind").and_then(|value| value.as_str()) {
                            ids.insert(kind.to_string());
                        }
                    }
                }
            }
        }
        "edges" => {
            for edge in board_snapshot_edges(snapshot) {
                if let Some(kind) = edge.get("edgeKind").and_then(|value| value.as_str()) {
                    ids.insert(kind.to_string());
                }
            }
        }
        _ => {}
    }
    ids.into_iter().map(|id| json!({ "id": id, "name": id })).collect()
}

/// 🧬️ Infers kind rows from the first placed node of each kind, in document order.
pub fn inferred_node_kind_rows(snapshot: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for node in board_snapshot_nodes(snapshot) {
        let Some(kind) = node.get("nodeKind").and_then(Value::as_str).filter(|kind| !kind.is_empty()) else { continue };
        if !seen.insert(kind) {
            continue;
        }
        let rectangle = node.get("shape").and_then(Value::as_str) == Some("rectangle");
        let width = node.get("width").and_then(Value::as_f64).unwrap_or(48.0);
        let height = node.get("height").and_then(Value::as_f64).unwrap_or(48.0);
        let radius = node.get("radius").and_then(Value::as_f64).unwrap_or(24.0);
        let size = if rectangle { width.max(height) } else { radius * 2.0 };
        let handles: Vec<Value> = node
            .get("handles")
            .and_then(Value::as_array)
            .map(|handles| {
                handles
                    .iter()
                    .map(|handle| {
                        let mut template = json!({ "handleKind": handle.get("handleKind").and_then(Value::as_str).unwrap_or("port"), "angle": handle.get("angle").and_then(Value::as_f64).unwrap_or(0.0) });
                        if let Some(radius) = handle.get("radius").and_then(Value::as_f64) {
                            set_member(&mut template, "radius", json!(radius));
                        }
                        template
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut row = json!({ "id": kind, "name": kind, "shape": if rectangle { "rectangle" } else { "circle" }, "scale": size / 96.0, "radius": radius, "width": width, "height": height, "handles": handles });
        if let Some(icon) = node.get("iconKind").and_then(Value::as_str) {
            set_member(&mut row, "iconKind", json!(icon));
        }
        rows.push(row);
    }
    rows
}


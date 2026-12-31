//! 📇️ Kind catalogs and shipped kinds: the manifest and document kind catalogs, the inferred kind entries and the shipped node kinds with their options. See [`super`].

use super::*;
use semio_s_artifact_puzzle_2d_snapshot::editor::puzzle2d::terminology::puzzle2d_localized;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

fn manifest_catalog_row(kind: &semio_framework_graph_manifest::KindDef) -> Value {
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
    let manifest = crate::standards::v1::subsets::any::schema::graph_manifest::manifest_by_id(manifest_id)?;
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

fn snapshot_manifest_catalogs(snapshot: &Value) -> Option<Value> {
    manifest_board_kind_catalogs(snapshot.get("meta")?.get("manifestId")?.as_str()?)
}

fn kind_overlay_key(row: &Value) -> Option<(Option<String>, String)> {
    let owner = row.get("nodeKind").and_then(Value::as_str).map(str::to_owned);
    Some((owner, row.get("id")?.as_str()?.to_owned()))
}

fn overlay_kind_rows(base: &mut Vec<Value>, authored: Vec<Value>) {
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

/// 🧭️ Resolves the selected kind using the same precedence as the catalogue without materializing its other rows.
pub fn puzzle2d_node_kind_definition<'a>(snapshot: &'a Value, id: &str) -> Option<Cow<'a, Value>> {
    let authored = kind_catalog_entries(snapshot, "nodes").unwrap_or_default();
    if let Some(row) = authored.iter().find(|row| row.get("id").and_then(Value::as_str) == Some(id)) {
        return Some(Cow::Borrowed(row));
    }
    let manifest = snapshot.get("meta").and_then(|row| row.get("manifestId")).and_then(Value::as_str)
        .and_then(crate::standards::v1::subsets::any::schema::graph_manifest::manifest_by_id);
    if let Some(manifest) = manifest.as_ref().filter(|manifest| !manifest.node_kinds.is_empty()) {
        return manifest.node_kinds.iter().find(|kind| kind.id == id).map(|kind| Cow::Owned(manifest_catalog_row(kind)));
    }
    if !authored.is_empty() {
        return None;
    }
    board_snapshot_nodes(snapshot).iter().find(|node| node.get("nodeKind").and_then(Value::as_str) == Some(id))
        .map(Cow::Borrowed)
}

/// 🖼️ Reads one placement property from either an authored presentation or a projected kind definition.
pub fn puzzle2d_node_kind_field<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    row.get("presentation").and_then(|presentation| presentation.get(key)).filter(|value| !value.is_null())
        .or_else(|| row.get(key).filter(|value| !value.is_null()))
}

/// 🗂️ Lists shipped and authored kinds in the document catalogue order.
pub fn puzzle2d_node_kind_rows(snapshot: &Value) -> Vec<Value> {
    let mut rows = snapshot_manifest_catalogs(snapshot)
        .and_then(|catalogs| catalogs.get("nodeKinds").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    if let Some(authored) = kind_catalog_entries(snapshot, "nodes") {
        overlay_kind_rows(&mut rows, authored.to_vec());
    }
    if rows.is_empty() { inferred_kind_entries(snapshot, "nodes") } else { rows }
}

/// 🗂️ The `kind` options the `addNode` arg form and the Add Node dialog offer. `AppDefinition` is
/// minted once per process and never sees the live document, so the union of the SHIPPED examples'
/// own node kinds is the reachable kind set — never the literal `"node"` option this select used to
/// hardcode, which could not add a single real kind of either example (puzzle3d's own §23 bug).
///
/// 🖐️ Those rows are AUTHORED below rather than derived, in the two shipped examples' own catalog
/// order, and pinned to the documents by `shipped_node_kinds_are_the_two_examples_own_catalog_rows`.
///
/// 🐛️ Deriving it dereferenced `CONCRETE_FOREST_EXAMPLE_JSON` and `NAKAGIN_EXAMPLE_JSON`, i.e.
/// parsed 96 005 B of authored DSL, re-serialised it to JSON and parsed that back into two
/// `semio_framework_pack_json::Value`s — on the `AppDefinition` path, which is the `describe()` path AND every
/// actor boot. Measured natively on 2026-09-22 (slice PZ2,
/// `🗑️generated/pz2-native-profile-*.txt`): `create_puzzle2d_app()` cost 157 ms cold against ~1 ms
/// with those statics warm, so ALL of it was this one select.
pub const PUZZLE2D_SHIPPED_NODE_KINDS: &[(&str, &str)] = &[
    ("Hexagonal Cut Concrete Forest Left", "Hexagonal Cut Concrete Forest Left"),
    ("Balcony", "Balcony"),
    ("Base", "Base"),
    ("Base Blob", "Base Blob"),
    ("Bridge", "Bridge"),
    ("Capital", "Capital"),
    ("Capsule", "Capsule"),
    ("Capsule Backslash", "Capsule Backslash"),
    ("Capsule J", "Capsule J"),
    ("Capsule L", "Capsule L"),
    ("Capsule P", "Capsule P"),
    ("Capsule q", "Capsule q"),
    ("Capsule S", "Capsule S"),
    ("Capsule Slash", "Capsule Slash"),
    ("Capsule With Balcony Backslash", "Capsule With Balcony Backslash"),
    ("Capsule With Balcony J", "Capsule With Balcony J"),
    ("Capsule With Balcony L", "Capsule With Balcony L"),
    ("Capsule With Balcony P", "Capsule With Balcony P"),
    ("Capsule With Balcony Q", "Capsule With Balcony Q"),
    ("Capsule With Balcony S", "Capsule With Balcony S"),
    ("Capsule With Balcony Slash", "Capsule With Balcony Slash"),
    ("Capsule With Balcony Z", "Capsule With Balcony Z"),
    ("Capsule Z", "Capsule Z"),
    ("Cylindric Capital", "Cylindric Capital"),
    ("Cylindric First Storey Tambour", "Cylindric First Storey Tambour"),
    ("Cylindric Last Storey Tambour", "Cylindric Last Storey Tambour"),
    ("Cylindric Single Storey Tambour", "Cylindric Single Storey Tambour"),
    ("Cylindric Tambour", "Cylindric Tambour"),
    ("Ellipsoid", "Ellipsoid"),
    ("First Storey Tambour", "First Storey Tambour"),
    ("Last Storey Tambour", "Last Storey Tambour"),
    ("Single Storey Tambour", "Single Storey Tambour"),
    ("Tambour", "Tambour"),
    ("Trapezoid", "Trapezoid"),
    ("Trapezoid Capsule Backslash", "Trapezoid Capsule Backslash"),
    ("Trapezoid Capsule J", "Trapezoid Capsule J"),
    ("Trapezoid Capsule L", "Trapezoid Capsule L"),
    ("Trapezoid Capsule P", "Trapezoid Capsule P"),
    ("Trapezoid Capsule Q", "Trapezoid Capsule Q"),
    ("Trapezoid Capsule S", "Trapezoid Capsule S"),
    ("Trapezoid Capsule Slash", "Trapezoid Capsule Slash"),
    ("Trapezoid Capsule Z", "Trapezoid Capsule Z"),
    ("Piece", "Piece"),
];

/// 🗂️ The `kind` select's options, mapped from [`PUZZLE2D_SHIPPED_NODE_KINDS`].
pub fn puzzle2d_node_kind_options() -> Vec<ActionArgOption> {
    PUZZLE2D_SHIPPED_NODE_KINDS.iter().take(PUZZLE2D_NODE_KIND_OPTIONS_MAX).map(|(id, label)| ActionArgOption::new(*id, LocalizedLabel::data(*label))).collect()
}

/// 🗂️ The one `kind` select both the standalone `addNode` arg form and the Add Node dialog declare —
/// built twice from the same catalog so the two forms can never drift apart.
pub fn puzzle2d_node_kind_arg() -> ActionArgDef {
    let options = puzzle2d_node_kind_options();
    let default = options.first().map(|option| option.value.clone()).unwrap_or_default();
    ActionArgDef::select("kind", puzzle2d_localized(|l| l.kind), options).required().default_value(&default)
}

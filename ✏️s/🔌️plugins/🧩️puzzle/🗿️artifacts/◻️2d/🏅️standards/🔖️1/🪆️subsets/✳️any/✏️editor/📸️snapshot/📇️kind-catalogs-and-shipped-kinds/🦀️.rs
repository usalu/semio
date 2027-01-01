//! 📇️ Kind catalogs and shipped kinds: the manifest and document kind catalogs, the inferred kind entries and the shipped node kinds with their options. See [`super`].

use super::*;
use semio_s_artifact_puzzle_2d_snapshot::editor::puzzle2d::terminology::puzzle2d_localized;
use std::borrow::Cow;

pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::board::{board_kind_catalogs_json,board_kind_catalogs_json_or_inferred,board_kind_catalogs_or_inferred,inferred_kind_entries,inferred_node_kind_rows,manifest_board_kind_catalogs_json};
use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::board::{manifest_catalog_row,snapshot_manifest_catalogs,overlay_kind_rows};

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

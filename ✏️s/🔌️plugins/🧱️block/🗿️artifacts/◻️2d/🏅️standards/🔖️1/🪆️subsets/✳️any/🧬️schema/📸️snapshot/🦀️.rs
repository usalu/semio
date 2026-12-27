//! 🧬️ Block2d snapshot schema — artifact-lane fields only.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCamera2d, BlockCompatibilityRule, BlockKindIdentity, BlockMeta};
use ::semio_framework_schema::ArtifactSchema;

//#region 🔖️Snapshot
/// 📸️ Persisted block2d document snapshot (persistent fields of the artifact).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(id = "block.block2d", layout = "lines")]
#[artifact_schema(id = "s.block.block2d")]
pub struct Block2dSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[dsl(block)]
    #[state(artifact)]
    pub node_kind: BlockKindIdentity,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub presentation: Block2dPresentation,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub handle_kinds: Vec<Block2dHandleKind>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub handles: Vec<Block2dHandleTemplate>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub compatibility: Vec<BlockCompatibilityRule>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub attributes: Vec<BlockAttribute>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub authors: Vec<BlockAuthor>,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub camera2d: BlockCamera2d,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub meta: BlockMeta,
}
//#endregion 🔖️Snapshot

impl Default for Block2dSnapshot {
    fn default() -> Self {
        Self {
            schema: BLOCK_2D_SCHEMA.to_string(),
            node_kind: BlockKindIdentity::default(),
            presentation: Block2dPresentation::default(),
            handle_kinds: Vec::new(),
            handles: Vec::new(),
            compatibility: Vec::new(),
            attributes: Vec::new(),
            authors: Vec::new(),
            camera2d: BlockCamera2d::default(),
            meta: BlockMeta::default(),
        }
    }
}


/// 🗺️ Projects the authored kind and its handle templates into the shared canvas contract.
pub fn canvas_scene(document: &Block2dSnapshot, interactive: bool) -> semio_plugin::Canvas2dScene {
    use semio_framework_pack_json::{json, Value};
    fn color(value: Option<&str>, fallback: [f64; 4]) -> [f64; 4] {
        value.and_then(semio_ui_contract::parse_ui_color_hex).unwrap_or(fallback)
    }
    fn shape(id: &str, kind: &str, bounds: [f64; 4], rgba: [f64; 4], role: &str) -> Value {
        let [x, y, width, height] = bounds;
        let points: Vec<[f64; 2]> = if kind == "circle" {
            (0..32).map(|i| {
                let angle = std::f64::consts::TAU * f64::from(i) / 32.0;
                [x + width * (1.0 + angle.cos()) / 2.0, y + height * (1.0 + angle.sin()) / 2.0]
            }).collect()
        } else {
            vec![[x, y], [x + width, y], [x + width, y + height], [x, y + height]]
        };
        let mut segments: Vec<Value> = points.iter().enumerate().map(|(i, point)| json!({ "kind": if i == 0 { "move" } else { "line" }, "to": point })).collect();
        segments.push(json!({ "kind": "close" }));
        json!({ "id": id, "kind": kind, "role": role, "x": x, "y": y, "width": width, "height": height,
            "segments": segments, "fill": { "color": rgba }, "stroke": { "color": [0.85, 0.88, 0.92, 1.0], "width": 1.0 } })
    }
    let rectangle = document.presentation.shape.as_deref() == Some("rectangle");
    let radius = document.presentation.radius.filter(|n| n.is_finite() && *n > 0.0).unwrap_or(20.0);
    let width = if rectangle { document.presentation.width.filter(|n| n.is_finite() && *n > 0.0).unwrap_or(48.0) } else { radius * 2.0 };
    let height = if rectangle { document.presentation.height.filter(|n| n.is_finite() && *n > 0.0).unwrap_or(48.0) } else { radius * 2.0 };
    let mut layers = vec![shape("block2d-kind", if rectangle { "rectangle" } else { "circle" }, [-width / 2.0, -height / 2.0, width, height], color(document.presentation.color.as_deref(), [0.3, 0.5, 0.7, 1.0]), "overlay")];
    for handle in &document.handles {
        let (sin, cos) = handle.angle.sin_cos();
        let distance = handle.radius;
        let size = 4.0;
        let tint = document.handle_kinds.iter().find(|kind| kind.id == handle.handle_kind).map(|kind| kind.color.as_str());
        layers.push(shape(&format!("handle:{}", handle.id), "circle", [distance * cos - size, distance * sin - size, size * 2.0, size * 2.0], color(tint, [0.8, 0.8, 0.8, 1.0]), "handle"));
    }
    if !document.node_kind.label.is_empty() {
        layers.push(json!({ "id": "block2d-label", "role": "overlay", "x": -width / 2.0 + 4.0, "y": -5.0,
            "text": { "content": document.node_kind.label, "size": 10.0, "fontFamily": "Share Tech Mono" }, "fill": { "color": [1.0, 1.0, 1.0, 1.0] } }));
    }
    if interactive {
        layers.push(json!({ "id": "block2d-interaction", "role": "meta", "hover": false, "leftDragPans": true, "pickSelect": true, "localSelect": true, "pick": { "domainId": "handle", "granularity": "handle" } }));
    } else {
        layers.push(json!({ "id": "block2d-interaction", "role": "meta", "hover": false, "leftDragPans": true }));
    }
    semio_plugin::Canvas2dScene::base(document.camera2d.x, document.camera2d.y, document.camera2d.zoom, json!(layers).to_string())
}

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

use semio_plugin::ArtifactKindSpec;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaType;
use semio_plugin::OsMediaCapability;

pub const BLOCK_2D_SCHEMA: &str = "block.2d";

/// 🔵️ The node's own rim presentation — mirrors `Puzzle2dNode`'s shape fields, minus placement (a
/// kind definition has no x/y — those belong to the puzzle assembly, not the definition).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block2dPresentation {
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub shape: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub radius: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub width: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub height: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub color: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub icon_kind: Option<String>,
}

/// 🔘️ One handle-kind catalog row this node kind ships with.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block2dHandleKind {
    #[dsl(defines = "handle_kind")]
    pub id: String,
    pub name: String,
    pub label: String,
    pub color: String,
    pub default_wire_kind: String,
}

/// 🌱️ One rim-handle template — where a handle of `handle_kind` sits on the node's rim.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block2dHandleTemplate {
    pub id: String,
    #[dsl(refs = "handle_kind")]
    pub handle_kind: String,
    #[dsl(angle = "rad")]
    pub angle: f64,
    pub radius: f64,
}

/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: the one `Dialect` coordinate every
/// surface (`✏️editor`, `👁️viewer`) of the `✳️any` subset binds `ArtifactEditor::DIALECT`/
/// `ArtifactViewer::DIALECT` to — `"s.block.block2d"` matches this file's own `definition()` row
/// (`"s.block2d.schema.artifact"`, descriptor `"s.block.block2d"`), standard `"1"` and subset `"*"`
/// match this file's own `🏅️standards/🔖️1/🪆️subsets/✳️any` location. Lives at the artifact level
/// (not under `editor`/`viewer`) so `policyViewerPurityBreaches` never sees a viewer file importing
/// through the sibling editor module just to read this constant.
pub const BLOCK2D_DIALECT: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.block.block2d", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };

/// 📥️ The stdio kinds this artifact reads, one leaf per format family.
pub const BLOCK2D_IMPORT_STDIO_KINDS: [&str; 7] = ["stdio.json", "stdio.txt", "stdio.zip", "stdio.svg", "stdio.dxf", "stdio.dwg", "stdio.pdf"];
/// 📤️ The stdio kinds this artifact writes.
pub const BLOCK2D_EXPORT_STDIO_KINDS: [&str; 8] = ["stdio.json", "stdio.txt", "stdio.zip", "stdio.svg", "stdio.dxf", "stdio.dwg", "stdio.pdf", "stdio.png"];

/// 📥️ The advertised import kinds.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &BLOCK2D_IMPORT_STDIO_KINDS
}

/// 📤️ The advertised export kinds.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &BLOCK2D_EXPORT_STDIO_KINDS
}

/// 🗂️ This artifact's `ArtifactKindSpec` — the canonical `2d.block` declaration, stitched into
/// `crate::editor::block2d::create_block2d_app`.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "2d.block".into(),
        label: semio_ui_locale::LocalizedLabel::native("Node Kind", "Knotentyp"),
        source_format: BLOCK_2D_SCHEMA.into(),
        component_kind: "block2d".into(),
        dimension: "2d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        schema: BLOCK_2D_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: export_stdio_kinds().iter().map(|kind| (*kind).to_string()).collect(),
        import_stdio_kinds: import_stdio_kinds().iter().map(|kind| (*kind).to_string()).collect(),
    }
}

extern crate self as semio_s_artifact_block_2d_model;
extern crate pack;
#[path = "../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
pub mod binary_snapshot;
#[path = "../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
pub mod text_snapshot;
#[path = "../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
pub mod sqlite_snapshot;

#[path = "../♻️retirement/🦀️.rs"]
pub mod retirement;

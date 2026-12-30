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


/// 📏️ Canvas units per document unit; the page exports draw at the same scale.
pub const BLOCK2D_CANVAS_SCALE: f64 = 100.0;
/// 🎯️ The handle distance of a node kind that states neither a shape nor a handle.
pub const BLOCK2D_DEFAULT_HANDLE_RADIUS: f64 = 0.36;
/// 🪟️ Screen pixels the opening fit keeps free around the drawing.
pub const BLOCK2D_FRAMING_PADDING: f64 = 48.0;

/// 🔲️ Whether the node kind is drawn as a rectangle.
pub fn block2d_is_rectangle(presentation: &Block2dPresentation) -> bool {
    presentation.shape.as_deref() == Some("rectangle") || (presentation.shape.is_none() && presentation.width.is_some())
}

/// 📐️ Half width and half height of the node kind's shape in document units: the stated size, else the farthest handle.
pub fn block2d_half_extent(document: &Block2dSnapshot) -> [f64; 2] {
    let positive = |value: Option<f64>| value.filter(|n| n.is_finite() && *n > 0.0);
    let reach = document.handles.iter().map(|handle| handle.radius.abs()).filter(|n| n.is_finite()).fold(0.0, f64::max);
    let reach = if reach > 0.0 { reach } else { BLOCK2D_DEFAULT_HANDLE_RADIUS };
    let presentation = &document.presentation;
    if block2d_is_rectangle(presentation) {
        [positive(presentation.width).map_or(reach, |width| width / 2.0), positive(presentation.height).map_or(reach, |height| height / 2.0)]
    } else {
        let radius = positive(presentation.radius).unwrap_or(reach);
        [radius, radius]
    }
}

/// ⭕️ The distance from the centre to the shape's outline at `angle`, in document units.
pub fn block2d_rim(document: &Block2dSnapshot, angle: f64) -> f64 {
    let [half_width, half_height] = block2d_half_extent(document);
    if !block2d_is_rectangle(&document.presentation) {
        return half_width;
    }
    let (sin, cos) = angle.sin_cos();
    (half_width / cos.abs().max(f64::EPSILON)).min(half_height / sin.abs().max(f64::EPSILON))
}

/// 🎨️ An authored colour, `#rgb[a]`, `#rrggbb[aa]` or `hsl(h s% l%)`, as linear channel fractions.
pub fn block2d_color(text: &str) -> Option<[f64; 4]> {
    let Some(body) = text.trim().strip_prefix("hsl(").and_then(|rest| rest.strip_suffix(')')) else {
        return semio_ui_contract::parse_ui_color_hex(text);
    };
    let mut parts = body.split(|c: char| c == ' ' || c == ',').filter(|part| !part.is_empty()).map(|part| part.trim_end_matches('%').parse::<f64>().ok().filter(|n| n.is_finite()));
    let (hue, saturation, lightness) = (parts.next()??, parts.next()?? / 100.0, parts.next()?? / 100.0);
    let channel = |offset: f64| {
        let k = (offset + hue / 30.0).rem_euclid(12.0);
        lightness - saturation * lightness.min(1.0 - lightness) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Some([channel(0.0), channel(8.0), channel(4.0), 1.0])
}

/// 🔘️ The handle marker radius in canvas units: one fixed share of the shape, so that no edit or selection resizes a handle.
pub fn block2d_marker_radius(document: &Block2dSnapshot) -> f64 {
    let [half_width, half_height] = block2d_half_extent(document);
    half_width.max(half_height) * 2.0 * BLOCK2D_CANVAS_SCALE * 0.04
}

/// 🔑️ The framing revision: it changes when another node kind is opened, never on an edit of shape or handles.
pub fn block2d_framing_revision(document: &Block2dSnapshot) -> u32 {
    document.node_kind.id.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

/// 🗺️ Projects the authored kind and its handle templates into the shared canvas contract.
pub fn canvas_scene(document: &Block2dSnapshot, interactive: bool) -> semio_plugin::Canvas2dScene {
    canvas_scene_selected(document, interactive, &[], None)
}

/// 🎯️ [`canvas_scene`] with the selected targets (`handle:{id}` and `handleKind:{id}`) highlighted and draggable, and the
/// message and start an empty node kind shows.
pub fn canvas_scene_selected(document: &Block2dSnapshot, interactive: bool, selected: &[String], empty: Option<(&str, &str)>) -> semio_plugin::Canvas2dScene {
    use semio_framework_pack_json::{json, Value};
    fn shape(id: &str, kind: &str, bounds: [f64; 4], rgba: [f64; 4], role: &str, ink: &str, stroke: f64) -> Value {
        let [x, y, width, height] = bounds;
        let segments: Vec<Value> = if kind == "circle" {
            const ARC: f64 = 0.552_284_749_830_793_4;
            let (half_width, half_height) = (width / 2.0, height / 2.0);
            let at = |across: f64, down: f64| [x + half_width * (1.0 + across), y + half_height * (1.0 + down)];
            let quarters = [[(1.0, ARC), (ARC, 1.0), (0.0, 1.0)], [(-ARC, 1.0), (-1.0, ARC), (-1.0, 0.0)], [(-1.0, -ARC), (-ARC, -1.0), (0.0, -1.0)], [(ARC, -1.0), (1.0, -ARC), (1.0, 0.0)]];
            std::iter::once(json!({ "kind": "move", "to": at(1.0, 0.0) }))
                .chain(quarters.map(|[first, second, to]| json!({ "kind": "cubic", "ctrl1": at(first.0, first.1), "ctrl2": at(second.0, second.1), "to": at(to.0, to.1) })))
                .chain(std::iter::once(json!({ "kind": "close" })))
                .collect()
        } else {
            [("move", [x, y]), ("line", [x + width, y]), ("line", [x + width, y + height]), ("line", [x, y + height])].into_iter().map(|(kind, to)| json!({ "kind": kind, "to": to })).chain(std::iter::once(json!({ "kind": "close" }))).collect()
        };
        json!({ "id": id, "kind": kind, "role": role, "x": x, "y": y, "width": width, "height": height,
            "segments": segments, "fill": { "color": rgba }, "stroke": { "ink": { "role": ink }, "width": stroke, "screenSpace": true } })
    }
    let rectangle = block2d_is_rectangle(&document.presentation);
    let [half_width, half_height] = block2d_half_extent(document).map(|half| half * BLOCK2D_CANVAS_SCALE);
    let marker = block2d_marker_radius(document);
    let color = |value: Option<&str>, fallback: [f64; 4]| value.and_then(block2d_color).unwrap_or(fallback);
    let mut layers = vec![shape("block2d-kind", if rectangle { "rectangle" } else { "circle" }, [-half_width, -half_height, half_width * 2.0, half_height * 2.0], color(document.presentation.color.as_deref(), [0.3, 0.5, 0.7, 1.0]), "overlay", "muted", 1.0)];
    let kinds: std::collections::BTreeMap<&str, &str> = document.handle_kinds.iter().map(|kind| (kind.id.as_str(), kind.color.as_str())).collect();
    let picked: std::collections::BTreeSet<&str> = selected.iter().map(String::as_str).collect();
    let mut bounds = [-half_width - marker, -half_height - marker, half_width + marker, half_height + marker];
    let mut bodies: Vec<[f64; 4]> = Vec::new();
    let mut moving: Vec<String> = Vec::new();
    for handle in &document.handles {
        let (sin, cos) = handle.angle.sin_cos();
        let distance = handle.radius * BLOCK2D_CANVAS_SCALE;
        let (x, y) = (distance * cos, distance * sin);
        let id = format!("handle:{}", handle.id);
        let chosen = picked.contains(id.as_str()) || picked.contains(format!("handleKind:{}", handle.handle_kind).as_str());
        let body = [x - marker, y - marker, marker * 2.0, marker * 2.0];
        layers.push(shape(&id, "circle", body, color(kinds.get(handle.handle_kind.as_str()).copied(), [0.8, 0.8, 0.8, 1.0]), "handle", if chosen { "accent" } else { "foreground" }, if chosen { 4.0 } else { 1.0 }));
        bounds = [bounds[0].min(x - marker), bounds[1].min(y - marker), bounds[2].max(x + marker), bounds[3].max(y + marker)];
        if chosen {
            bodies.push(body);
            moving.push(id);
        }
    }
    let label = if document.node_kind.label.is_empty() { document.node_kind.name.as_str() } else { document.node_kind.label.as_str() };
    if !label.is_empty() {
        let extent = half_width.max(half_height) * 2.0;
        let advance = label.chars().count() as f64 * 0.55;
        let size = (extent / 10.0).min(extent * 1.6 / advance);
        let (width, top) = (advance * size, bounds[3] + size * 0.5);
        layers.push(json!({ "id": "block2d-label", "role": "overlay", "x": -width / 2.0, "y": top,
            "text": { "content": label, "size": size, "fontFamily": "Share Tech Mono" }, "fill": { "ink": { "role": "foreground" } } }));
        bounds = [bounds[0].min(-width / 2.0), bounds[1], bounds[2].max(width / 2.0), top + size * 1.25];
    }
    if !interactive {
        layers.push(json!({ "id": "block2d-interaction", "role": "meta", "hover": false, "leftDragPans": true, "textFraming": true }));
    } else {
        layers.push(json!({ "id": "block2d-interaction", "role": "meta", "hover": false, "rightDragPans": true, "textFraming": true, "pickSelect": true, "localSelect": true, "localDrag": "rectangle", "pickDrag": "translateSelection", "nudge": { "step": 1, "large": 10 }, "pick": { "domainId": "handle", "granularity": "handle" } }));
        if !moving.is_empty() {
            layers.push(json!({ "id": "block2d-gumball", "role": "meta", "utility": "transform", "gumball": {
                "active": true, "pivotLayer": [0.0, 0.0], "bodies": bodies, "selectionIds": moving,
                "config": { "moveAxes": true, "rotate": true, "scaleAxes": false, "scaleUniform": false } } }));
        }
        if let Some((message, start)) = empty.filter(|_| document.handles.is_empty()) {
            layers.push(json!({ "id": "block2d-empty", "role": "meta", "emptyState": { "message": message, "actions": [{ "action": "addHandle", "label": start }] } }));
        }
    }
    let mut scene = semio_plugin::Canvas2dScene::base(document.camera2d.x, document.camera2d.y, document.camera2d.zoom, json!(layers).to_string());
    scene.framing = Some(semio_plugin::Canvas2dFraming { revision: block2d_framing_revision(document), bounds, padding: BLOCK2D_FRAMING_PADDING });
    scene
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

//! 🧬️ Block5d snapshot schema — artifact-lane fields only.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCamera2d, BlockCamera3d, BlockCompatibilityRule, BlockKindIdentity, BlockMeta, BlockRepresentation};
use ::semio_framework_schema::ArtifactSchema;

//#region 🔖️Snapshot
/// 📸️ Persisted block5d document snapshot (persistent fields of the artifact).
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(id = "block.block5d", layout = "lines")]
#[artifact_schema(id = "s.block.block5d")]
pub struct Block5dSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[dsl(block)]
    #[state(artifact)]
    pub part_kind: BlockKindIdentity,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub part_2d: Block5dPart2d,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub part_3d: Block5dPart3d,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub representations: Vec<BlockRepresentation>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub grip_kinds: Vec<Block5dGripKind>,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(table)]
    #[state(artifact)]
    pub grips: Vec<Block5dGripTemplate>,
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
    pub camera3d: BlockCamera3d,
    #[dsl(block)]
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[state(artifact)]
    pub meta: BlockMeta,
}
//#endregion 🔖️Snapshot

impl Default for Block5dSnapshot {
    fn default() -> Self {
        Self {
            schema: BLOCK_5D_SCHEMA.to_string(),
            part_kind: BlockKindIdentity::default(),
            part_2d: Block5dPart2d::default(),
            part_3d: Block5dPart3d::default(),
            representations: Vec::new(),
            grip_kinds: Vec::new(),
            grips: Vec::new(),
            compatibility: Vec::new(),
            attributes: Vec::new(),
            authors: Vec::new(),
            camera2d: BlockCamera2d::default(),
            camera3d: BlockCamera3d::default(),
            meta: BlockMeta::default(),
        }
    }
}

impl Block5dSnapshot {
    /// 🎞️ Packs both source cameras with authored source context such as a view, description, variant or compatibility rule.
    pub fn source_preview(&self) -> Option<([f64; 3], [f64; 7])> {
        let view2 = &self.camera2d;
        let view3 = &self.camera3d;
        let [x, y, z] = view3.position;
        let [tx, ty, tz] = view3.target;
        let planar = [view2.x, view2.y, view2.zoom];
        let spatial = [x, y, z, tx, ty, tz, view3.zoom];
        (planar.map(f64::to_bits) != [0.0, 0.0, 1.0].map(f64::to_bits)
            || spatial.map(f64::to_bits) != [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0].map(f64::to_bits)
            || !self.meta.description.is_empty() || self.part_kind.variant.is_some() || !self.compatibility.is_empty()).then_some((planar, spatial))
    }
}

use semio_framework_pack_json::json;

/// 🗺️ Projects authored planar geometry into the generic, locally navigable canvas.
pub fn canvas_scene(document: &Block5dSnapshot, interactive: bool) -> semio_plugin::Canvas2dScene {
    let part = &document.part_2d;
    let rectangle = part.shape.as_deref() == Some("rectangle");
    let positive = |value: Option<f64>, fallback| value.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(fallback);
    let diameter = 2.0 * positive(part.radius, 20.0);
    let (width, height) = if rectangle { (positive(part.width, 48.0), positive(part.height, 48.0)) } else { (diameter, diameter) };
    let meta = if interactive {
        json!({ "role": "meta", "utility": "select", "leftDragPans": true, "rightDragPans": true, "hover": false, "grid": { "spacing": 10 }, "pickSelect": true, "localSelect": true, "pick": { "domainId": "grip", "granularity": "grip" } })
    } else {
        json!({ "role": "meta", "leftDragPans": true, "rightDragPans": true, "hover": false, "grid": { "spacing": 10 } })
    };
    let mut layers = vec![
        meta,
        layer("part", &document.part_kind.label, [-width / 2.0, -height / 2.0, width, height], if rectangle { "rectangle" } else { "circle" }, "overlay", part.color.as_deref(), [0.24, 0.44, 0.58, 1.0]),
    ];
    let kinds: std::collections::HashMap<_, _> = document.grip_kinds.iter().map(|kind| (kind.id.as_str(), kind)).collect();
    for grip in &document.grips {
        if !grip.radius_2d.is_finite() || !grip.angle.is_finite() { continue; }
        let (sin, cos) = grip.angle.sin_cos();
        let (x, y) = (grip.radius_2d * cos, grip.radius_2d * sin);
        let kind = kinds.get(grip.grip_kind.as_str());
        let color = kind.map(|kind| kind.color.as_str());
        layers.push(layer(&format!("grip:{}", grip.id), &grip.id, [x - 4.0, y - 4.0, 8.0, 8.0], "circle", "handle", color, [0.9, 0.62, 0.21, 1.0]));
    }
    let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
    semio_plugin::Canvas2dScene::base(finite(document.camera2d.x), finite(document.camera2d.y), positive(Some(document.camera2d.zoom), 1.0), json!(layers).to_string())
}

/// 🎨️ Resolves authored colours once for the planar and spatial scene projections.
fn scene_color(color: Option<&str>, fallback: [f64; 4]) -> [f64; 4] {
    color.and_then(|text| semio_ui_contract::parse_ui_color_hex(text).or_else(|| {
        semio_ui_contract_colour::spaces::parse_colour(text).ok().map(|parsed| [parsed.rgb[0], parsed.rgb[1], parsed.rgb[2], parsed.alpha])
    })).unwrap_or(fallback)
}

/// 🎨️ Encodes a bounds layer with colors for both canvas renderers.
fn layer(id: &str, name: &str, [x, y, width, height]: [f64; 4], kind: &str, role: &str, color: Option<&str>, fallback: [f64; 4]) -> semio_framework_pack_json::Value {
    let fill = scene_color(color, fallback);
    let color = semio_ui_contract::ui_color_hex(&fill, fill[3] < 1.0);
    json!({ "id": id, "name": name, "kind": kind, "role": role, "x": x, "y": y, "width": width, "height": height,
        "color": color, "fill": { "kind": "solid", "color": fill }, "visible": true })
}


#[cfg(test)]
mod colour_projection_tests {
    use super::*;

    #[test]
    fn authored_colors_reach_both_scene_payloads_without_changing_the_document() {
        use semio_framework_pack_json::{parse, JsonMemberPolicy};
        for row in include_str!("🧪️tests/🔣️scene-colors.tsv").lines() {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), 3);
            let mut document = Block5dSnapshot::default();
            document.grip_kinds.push(Block5dGripKind { id: "kind".into(), name: "kind".into(), label: "Kind".into(), color: fields[0].into(), default_rope_kind: String::new() });
            document.grips.push(Block5dGripTemplate { id: "g0".into(), grip_kind: "kind".into(), angle: 0.0, radius_2d: 10.0, position: [0.0; 3], direction: [0.0, 0.0, 1.0], radius_3d: 1.0 });
            let before = document.clone();
            let plan = parse(&canvas_scene(&document, true).layers_json, JsonMemberPolicy::Reject).unwrap();
            let world = parse(world_scene(&document, true).vortices_json.as_deref().unwrap(), JsonMemberPolicy::Reject).unwrap();
            let handle = &plan.as_array().unwrap()[2];
            let marker = &world.as_array().unwrap()[0];
            assert_eq!(handle.get("color").and_then(|value| value.as_str()), Some(fields[1]));
            assert_eq!(marker.get("color").and_then(|value| value.as_str()), Some(fields[2]));
            let expected = semio_ui_contract::parse_ui_color_hex(fields[1]).unwrap();
            let actual = handle.get("fill").and_then(|fill| fill.get("color")).and_then(|color| color.as_array()).unwrap();
            assert!((actual[3].as_f64().unwrap() - expected[3]).abs() < 1e-12);
            assert_eq!(document, before);
        }
    }
}

/// 🌐️ Projects all authored meshes and stable part-owned grips into a shared world scene.
pub fn world_scene(document: &Block5dSnapshot, interactive: bool) -> semio_plugin::World3dScene {
    world_scene_with_selection(document, interactive, &[])
}

/// 🎯️ Projects the current grip selection into the interactive world.
pub fn world_scene_with_selection(document: &Block5dSnapshot, interactive: bool, selected_ids: &[String]) -> semio_plugin::World3dScene {
    use semio_framework_pack_json::Value;
    use std::hash::{Hash, Hasher};
    let mut groups = std::collections::BTreeMap::<u64, std::collections::BTreeSet<&str>>::new();
    for representation in &document.representations {
        let Some(url) = representation.mesh_url.as_deref().filter(|url| !url.trim().is_empty()) else { continue };
        let hash = url.as_bytes().iter().fold(0xcbf29ce484222325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3));
        groups.entry(hash).or_default().insert(url);
    }
    let mut mesh_ids = std::collections::BTreeMap::new();
    let mut meshes = Vec::new();
    for (hash, urls) in groups {
        let collision = urls.len() > 1;
        for (rank, url) in urls.into_iter().enumerate() {
            let id = if collision { format!("mesh:{hash:016x}:{rank}") } else { format!("mesh:{hash:016x}") };
            meshes.push(json!({ "id": id, "url": url }));
            mesh_ids.insert(url, id);
        }
    }
    let mut instances = Vec::new();
    let mut fit_items = Vec::new();
    let rotation = document.part_3d.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let scale = document.part_3d.scale.unwrap_or([1.0, 1.0, 1.0]);
    for representation in &document.representations {
        let Some(url) = representation.mesh_url.as_deref().filter(|url| !url.trim().is_empty()) else { continue };
        let Some(mesh_id) = mesh_ids.get(url) else { continue };
        instances.push(json!({ "id": representation.id, "meshId": mesh_id, "position": [0.0, 0.0, 0.0], "rotation": rotation, "scale": scale, "label": document.part_kind.label, "objectKind": document.part_kind.id }));
        fit_items.push((representation.id.as_str(), url));
    }
    let object_id = if document.part_kind.id.is_empty() { "block5d-part" } else { &document.part_kind.id };
    let grips: Vec<Value> = document.grips.iter().map(|grip| {
        let color = document.grip_kinds.iter().find(|kind| kind.id == grip.grip_kind).map(|kind| kind.color.as_str());
        let fill = scene_color(color, [136.0 / 255.0, 136.0 / 255.0, 136.0 / 255.0, 1.0]);
        let color = semio_ui_contract::ui_color_hex(&fill, false);
        let mut marker = json!({ "fullId": format!("{object_id}:{}", grip.id), "objectId": object_id, "vortexKind": grip.grip_kind, "position": grip.position, "direction": grip.direction, "radius": grip.radius_3d, "color": color });
        if interactive {
            if let Some(fields) = marker.as_object_mut() {
                fields.insert("interactionGranularityId", json!("grip"));
                let interaction_id = format!("grip:{}", grip.id);
                fields.insert("selected", json!(selected_ids.contains(&interaction_id)));
                fields.insert("interactionId", json!(interaction_id));
            }
        }
        marker
    }).collect();
    let camera = &document.camera3d;
    let mut scene = semio_plugin::World3dScene::base(semio_plugin::world3d_camera_projection_json(camera.position, camera.target, None, camera.zoom, &semio_plugin::WorldProjectionConfig::default()), Value::from(meshes).to_string(), Value::from(instances).to_string(), semio_plugin::world3d_selection_json("rectangle", if interactive { selected_ids } else { &[] }, None));
    scene.vortices_json = Some(Value::from(grips).to_string());
    if interactive {
        scene.domain_id = Some("grip".into());
    } else {
        scene.selection_json = json!({ "method": "rectangle", "mode": "replace", "ids": [], "interactive": false }).to_string();
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    document.part_kind.id.hash(&mut hasher);
    for value in rotation.into_iter().chain(scale) { value.to_bits().hash(&mut hasher); }
    fit_items.sort_unstable();
    fit_items.hash(&mut hasher);
    scene.fit_json = Some(semio_plugin::world3d_fit_json((hasher.finish() >> 32) as u32, 1.2, None));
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

pub const BLOCK_5D_SCHEMA: &str = "block.5d";

/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: the one `Dialect` coordinate every
/// surface (`✏️editor`, `👁️viewer`) of the `✳️any` subset binds `ArtifactEditor::DIALECT`/
/// `ArtifactViewer::DIALECT` to — `"s.block.block5d"` matches this file's own `definition()`'s
/// `"s.block5d.schema.artifact"` row descriptor, standard `"1"` and subset `"*"` match this file's
/// own `🏅️standards/🔖️1/🪆️subsets/✳️any` location. Lives at the ARTIFACT level (not under
/// `editor`/`viewer`) so a viewer file can read it without ever importing through the sibling editor
/// module.
pub const BLOCK5D_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.block.block5d", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

/// 🔵️ The part's 2D-projection presentation (board node).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block5dPart2d {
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

/// 🧱️ The part's 3D-projection presentation (world object) — pose defaults only; the mesh itself
/// comes from `representations`.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block5dPart3d {
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub orientation: Option<[f64; 4]>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub scale: Option<[f64; 3]>,
}

/// 🔘️ One grip-kind catalog row this part kind ships with.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block5dGripKind {
    #[dsl(defines = "grip_kind")]
    pub id: String,
    pub name: String,
    pub label: String,
    pub color: String,
    pub default_rope_kind: String,
}

/// 🌱️ One rim-grip template, unified across both projections — flat scalar fields (no nested 2d/3d
/// sub-records) to dodge the pack table-column bug noted on `Block5dPart3d` above.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block5dGripTemplate {
    pub id: String,
    #[dsl(refs = "grip_kind")]
    pub grip_kind: String,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(angle = "rad")]
    pub angle: f64,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    pub radius_2d: f64,
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(coord)]
    pub position: [f64; 3],
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    #[dsl(dir)]
    pub direction: [f64; 3],
    #[value(default)]
    #[cfg_attr(test, serde(default))]
    pub radius_3d: f64,
}

/// 📥️ The stdio kinds this artifact reads, one leaf per format family.
pub const BLOCK5D_IMPORT_STDIO_KINDS: [&str; 7] = ["stdio.json", "stdio.txt", "stdio.zip", "stdio.gltf", "stdio.obj", "stdio.stl", "stdio.ply"];
/// 📤️ The stdio kinds this artifact writes.
pub const BLOCK5D_EXPORT_STDIO_KINDS: [&str; 8] = ["stdio.json", "stdio.txt", "stdio.zip", "stdio.gltf", "stdio.obj", "stdio.stl", "stdio.ply", "stdio.png"];

/// 📥️ The advertised import kinds.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &BLOCK5D_IMPORT_STDIO_KINDS
}

/// 📤️ The advertised export kinds.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &BLOCK5D_EXPORT_STDIO_KINDS
}

/// 🗂️ This artifact's `ArtifactKindSpec` — the canonical `5d.block` declaration, stitched into
/// `crate::editor::block5d::create_block5d_app`.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "5d.block".into(),
        label: semio_ui_locale::LocalizedLabel::native("Part Kind", "Bauteiltyp"),
        source_format: BLOCK_5D_SCHEMA.into(),
        component_kind: "block5d".into(),
        dimension: "5d".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
        schema: BLOCK_5D_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: export_stdio_kinds().iter().map(|kind| (*kind).to_string()).collect(),
        import_stdio_kinds: import_stdio_kinds().iter().map(|kind| (*kind).to_string()).collect(),
    }
}

extern crate self as semio_s_artifact_block_5d_model;
extern crate pack;
#[path = "../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
pub mod binary_snapshot;
#[path = "../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
pub mod text_snapshot;
#[path = "../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
pub mod sqlite_snapshot;

#[path = "../♻️retirement/🦀️.rs"]
pub mod retirement;

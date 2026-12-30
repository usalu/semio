//! 🌐️ Block 3D play app — world-scene compute that needs both the document (`Block3dSnapshot`) and
//! this app's view state (`Block3dConfig`/`Block3dWindowView`). Kept out of
//! `crate::standards::v1::subsets::any::schema`/`crate::standards::v1::subsets::any::schema::inferences` on purpose: an
//! artifact must never depend on an app, and every function here takes at least one app-only type.

use semio_s_artifact_block_3d_model::Block3dWindowView;
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexKind};
use semio_s_artifact_block_3d_editor_config::Block3dConfig;
use crate::edit::windows::world::transient::Block3dBrushPreview;
use semio_s_plugin_block::BlockRepresentation;
use semio_plugin::{world3d_camera_projection_json, world3d_selection_json, WorldProjectionConfig};

use semio_framework_pack_json::{json, parse, Value};

fn vec3(v: [f64; 3]) -> Value {
    Value::from(v.iter().map(|c| Value::from(*c)).collect::<Vec<Value>>())
}

//#region 🔖️Marks
/// 🕹️ What the shell's selection and hover name, as `vortex:{id}` and `surface:{id}` targets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block3dMarks {
    pub selected: Vec<String>,
    pub hovered: Vec<String>,
}
//#endregion 🔖️Marks

//#region 🔖️Visibility
pub fn visible_representations<'a>(definition: &'a Block3dSnapshot, view: &Block3dWindowView) -> Vec<&'a BlockRepresentation> {
    let hidden: std::collections::HashSet<&str> = view.hidden_representation_ids.iter().map(String::as_str).collect();
    definition.representations.iter().filter(|representation| !hidden.contains(representation.id.as_str())).collect()
}

pub fn representation_control_value(id: &str) -> String {
    format!("representation:{id}")
}

pub fn arrangement_offset(arrangement: &str, index: usize, spacing: f64) -> [f64; 3] {
    let step = index as f64 * spacing;
    match arrangement {
        "x" => [step, 0.0, 0.0],
        "y" => [0.0, step, 0.0],
        "z" => [0.0, 0.0, step],
        _ => [0.0, 0.0, 0.0],
    }
}

pub fn instance_offset_for_representation(definition: &Block3dSnapshot, view: &Block3dWindowView, representation_id: &str) -> [f64; 3] {
    let visible = visible_representations(definition, view);
    visible.iter().position(|representation| representation.id == representation_id).map_or([0.0, 0.0, 0.0], |index| arrangement_offset(&view.arrangement, index, view.spacing))
}
//#endregion 🔖️Visibility

//#region 🔖️Scene
pub fn effective_camera<'a>(definition: &'a Block3dSnapshot, config: &'a Block3dConfig) -> &'a semio_s_plugin_block::BlockCamera3d {
    config.camera.as_ref().unwrap_or(&definition.camera3d)
}

pub fn world_meshes_json(definition: &Block3dSnapshot, visible: &[&BlockRepresentation]) -> String {
    meshes_json(definition, visible, &semio_s_artifact_block_3d_model::block3d_mesh_ids(definition))
}

fn meshes_json(definition: &Block3dSnapshot, visible: &[&BlockRepresentation], ids: &[Option<String>]) -> String {
    let selected: std::collections::HashSet<*const BlockRepresentation> = visible.iter().map(|representation| *representation as *const _).collect();
    let mut seen = std::collections::HashSet::new();
    let meshes: Vec<Value> = definition.representations.iter().zip(ids).filter(|(representation, _)| selected.contains(&(*representation as *const _))).filter_map(|(representation, id)| {
        let url = representation.mesh_url.as_deref()?;
        let id = id.as_deref()?;
        seen.insert(id).then(|| json!({ "id": id, "url": url }))
    }).collect();
    Value::from(meshes).to_string()
}

pub fn world_instances_json(definition: &Block3dSnapshot, visible: &[&BlockRepresentation], view: &Block3dWindowView) -> String {
    instances_json(definition, visible, view, &semio_s_artifact_block_3d_model::block3d_mesh_ids(definition))
}

fn instances_json(definition: &Block3dSnapshot, visible: &[&BlockRepresentation], view: &Block3dWindowView, ids: &[Option<String>]) -> String {
    let label = if definition.object_kind.label.is_empty() { definition.object_kind.name.clone() } else { definition.object_kind.label.clone() };
    let indices: std::collections::HashMap<*const BlockRepresentation, usize> = definition.representations.iter().enumerate().map(|(index, representation)| (representation as *const _, index)).collect();
    let instances: Vec<Value> = visible.iter().enumerate().filter_map(|(index, representation)| {
        let document_index = *indices.get(&(*representation as *const _))?;
        let mesh_id = ids[document_index].as_deref()?;
        Some(json!({
            "id": representation.id.as_str(), "meshId": mesh_id, "position": vec3(arrangement_offset(&view.arrangement, index, view.spacing)),
            "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0],
            "label": format!("{} — {}", label, representation.name), "objectKind": definition.object_kind.id.as_str(),
            "interactionId": format!("surface:{}", representation.id), "interactionGranularityId": "surface",
        }))
    }).collect();
    Value::from(instances).to_string()
}

//#region 🔖️Geometry
/// 🗝️ Everything the geometry lanes depend on: the committed document (instance, content revision, provisional generation) and what one window shows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Block3dGeometryKey {
    pub instance: u32,
    pub revision: [u8; 32],
    pub provisional: u64,
    pub hidden: Vec<String>,
    pub arrangement: String,
    pub spacing: u64,
}

impl Block3dGeometryKey {
    pub fn new(instance: u32, revision: [u8; 32], provisional: u64, view: &Block3dWindowView) -> Self {
        Self { instance, revision, provisional, hidden: view.hidden_representation_ids.clone(), arrangement: view.arrangement.clone(), spacing: view.spacing.to_bits() }
    }
}

/// 🧊️ The scene lanes that read whole mesh URLs: they change with the document and the window's visibility, never with the pointer.
#[derive(Debug, PartialEq)]
pub struct Block3dGeometry {
    pub meshes_json: String,
    pub instances_json: String,
    pub fit_revision: u32,
}

/// 🗃️ The last few built geometries, one per window view; `builds` counts the passes over the mesh URLs.
#[derive(Default)]
pub struct Block3dGeometryCache {
    held: Vec<(Block3dGeometryKey, std::rc::Rc<Block3dGeometry>)>,
    pub builds: u64,
}

pub const BLOCK3D_GEOMETRY_CACHE_VIEWS: usize = 4;

impl Block3dGeometryCache {
    /// 🧊️ The geometry of `key`, built when it is not held; without a key nothing is held.
    pub fn geometry(&mut self, key: Option<Block3dGeometryKey>, definition: &Block3dSnapshot, view: &Block3dWindowView) -> std::rc::Rc<Block3dGeometry> {
        if let Some(found) = key.as_ref().and_then(|key| self.held.iter().find(|(held, _)| held == key)) {
            return found.1.clone();
        }
        self.builds += 1;
        let visible = visible_representations(definition, view);
        let ids = semio_s_artifact_block_3d_model::block3d_mesh_ids(definition);
        let geometry = std::rc::Rc::new(Block3dGeometry {
            meshes_json: meshes_json(definition, &visible, &ids),
            instances_json: instances_json(definition, &visible, view, &ids),
            fit_revision: semio_s_artifact_block_3d_model::block3d_world_fit_revision(definition),
        });
        if let Some(key) = key {
            if self.held.len() >= BLOCK3D_GEOMETRY_CACHE_VIEWS {
                self.held.remove(0);
            }
            self.held.push((key, geometry.clone()));
        }
        geometry
    }
}
//#endregion 🔖️Geometry

pub fn block3d_vortex_full_id(object_id: &str, vortex_id: &str) -> String {
    format!("{object_id}:{vortex_id}")
}

pub fn world_vortices_json(definition: &Block3dSnapshot, config: &Block3dConfig, visible: &[&BlockRepresentation], view: &Block3dWindowView, active_utility: &str, brush_preview: Option<&Block3dBrushPreview>, marks: &Block3dMarks) -> String {
    let surface_drop = (active_utility == BLOCK3D_SELECT_UTILITY).then_some("dropVortex");
    let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(definition);
    let selected: std::collections::HashSet<&str> = marks.selected.iter().map(String::as_str).collect();
    let hovered: std::collections::HashSet<&str> = marks.hovered.iter().map(String::as_str).collect();
    let mut records = Vec::new();
    for (index, representation) in visible.iter().enumerate() {
        let offset = arrangement_offset(&view.arrangement, index, view.spacing);
        for vortex in &definition.vortices {
            let position = [vortex.position[0] + offset[0], vortex.position[1] + offset[1], vortex.position[2] + offset[2]];
            let target = format!("vortex:{}", vortex.id);
            records.push(json!({
                "fullId": block3d_vortex_full_id(&representation.id, &vortex.id),
                "objectId": representation.id.as_str(),
                "vortexKind": vortex.vortex_kind.as_str(),
                "position": vec3(position),
                "direction": vec3(vortex.direction),
                "radius": vortex.radius,
                "color": kinds.iter().find(|kind| kind.id == vortex.vortex_kind).map_or("#888888", |kind| kind.color.as_str()),
                "selected": selected.contains(target.as_str()),
                "hovered": hovered.contains(target.as_str()),
                "interactionId": target.as_str(),
                "interactionGranularityId": "vortex",
            }));
            if let (Some(action), Some(record)) = (surface_drop, records.last_mut().and_then(Value::as_object_mut)) {
                record.insert("surfaceDropAction", Value::from(action));
            }
        }
    }
    if let Some(preview) = brush_preview {
        let direction = if config.brush_flip { [-preview.direction[0], -preview.direction[1], -preview.direction[2]] } else { preview.direction };
        records.push(json!({
            "fullId": "__brush_preview__",
            "objectId": visible.first().map_or(crate::BLOCK3D_WORLD_OBJECT_ID, |r| r.id.as_str()),
            "vortexKind": config.brush_vortex_kind_id.clone().unwrap_or_else(|| "brush".into()),
            "position": vec3(preview.position),
            "direction": vec3(direction),
            "radius": config.brush_radius,
            "color": "#60a5fa88",
        }));
    }
    Value::from(records).to_string()
}

/// 📷️ The published pose; a pose that looks from its own target (a new, empty block) opens on an isometric one instead.
pub fn world_camera_json(definition: &Block3dSnapshot, config: &Block3dConfig) -> String {
    let camera = effective_camera(definition, config);
    let position = if camera.position == camera.target { [0, 1, 2].map(|axis| camera.target[axis] + [4.0, -4.0, 3.0][axis]) } else { camera.position };
    world3d_camera_projection_json(position, camera.target, None, camera.zoom, &WorldProjectionConfig::default())
}

/// 🖐️ The one utility that shows the transform handles and lets a connection point be dragged over the surface.
pub const BLOCK3D_SELECT_UTILITY: &str = "select";

/// 📍️ Where the transform handles sit: the mean of the selected connection points, on the first shown representation, which is never offset.
pub fn gumball_target(definition: &Block3dSnapshot, marks: &Block3dMarks) -> Option<[f64; 3]> {
    let selected: std::collections::HashSet<&str> = marks.selected.iter().filter_map(|id| id.strip_prefix("vortex:")).collect();
    let positions: Vec<[f64; 3]> = definition.vortices.iter().filter(|vortex| selected.contains(vortex.id.as_str())).map(|vortex| vortex.position).collect();
    (!positions.is_empty()).then(|| [0, 1, 2].map(|axis| positions.iter().map(|position| position[axis]).sum::<f64>() / positions.len() as f64))
}

/// 🕹️ The selection lane: picked representations, then picked connection points, which arm the viewport's arrow-key moves and its gumball.
pub fn world_selection_json(definition: &Block3dSnapshot, visible: &[&BlockRepresentation], marks: &Block3dMarks, active_utility: &str) -> String {
    let mut value: Value = parse(&world3d_selection_json("replace", &[], None), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| json!({}));
    if let Some(object) = value.as_object_mut() {
        let ids: Vec<Value> = marks.selected.iter().map(|id| Value::from(id.strip_prefix("surface:").unwrap_or(id))).collect();
        object.insert("ids", Value::from(ids));
        if let Some(hovered) = marks.hovered.iter().find_map(|id| id.strip_prefix("surface:")) {
            object.insert("hoveredId", json!(hovered));
        }
        object.insert("granularity", json!("mesh"));
        object.insert("selectionMode", json!("mesh"));
        object.insert("nudgeStep", json!(0.05));
        if let Some(target) = gumball_target(definition, marks).filter(|_| active_utility == BLOCK3D_SELECT_UTILITY && !visible.is_empty()) {
            object.insert("transformMode", json!("transform"));
            object.insert("gumballActive", json!(true));
            object.insert("gumballTarget", vec3(target));
            object.insert("gumballConfig", json!({ "moveAxes": true, "movePlanes": true, "rotate": true, "scaleAxes": false, "scalePlanes": false, "scaleUniform": false }));
        }
    }
    value.to_string()
}

pub fn world_interaction_json(active_utility: &str) -> String {
    json!({ "activeUtility": active_utility }).to_string()
}
//#endregion 🔖️Scene

//#region 🔖️Brush
pub fn world_hit_to_local_vortex(position: [f64; 3], normal: [f64; 3], instance_offset: [f64; 3], brush_flip: bool) -> (Block3dBrushPreview, [f64; 3]) {
    let local_position = [position[0] - instance_offset[0], position[1] - instance_offset[1], position[2] - instance_offset[2]];
    let direction = if brush_flip { [-normal[0], -normal[1], -normal[2]] } else { normal };
    (Block3dBrushPreview { position: local_position, direction }, local_position)
}

pub fn default_vortex_kind() -> Block3dVortexKind {
    Block3dVortexKind { id: "vortex-kind-0".into(), name: "connector".into(), label: "Connector".into(), color: "#60a5fa".into(), default_cable_kind: "cable.link".into() }
}

pub fn resolve_brush_vortex_kind_id(definition: &Block3dSnapshot, config: &Block3dConfig) -> String {
    config.brush_vortex_kind_id.clone().or_else(|| semio_s_artifact_block_3d_model::vortex_kinds_of(definition).first().map(|kind| kind.id.clone())).unwrap_or_else(|| "vortex-kind-0".into())
}
//#endregion 🔖️Brush

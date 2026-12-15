//! 🧊️ WFC `wfc-3d-preview` window — the SOLVED assembly, on `SurfaceKind::World3d`.
//!
//! The window projects authored pins and revision-bound `Wfc3dTransient` assignments through the pane's persisted orbit
//! camera, and a pick on a solved instance selects its slot.
//! The fill job publishes live progress and commits the completed transient for the current source;
//! rendering never starts a solve. See [`crate::editor::wfc3d::transient::Wfc3dTransient`].
//!
//! Instancing contract (`📓️explore-editor-window-and-media-patterns.md` §6.4): `meshes_json` is the
//! SMALL catalogue — one entry per distinct TILE, whatever the slot count — and `instances_json` is
//! the many-record lane, one record per SOLVED slot referencing its tile's `meshId`. Every instance
//! sharing a mesh key is drawn with ONE hardware instanced draw call, so a hundred slots over three
//! tiles costs three draws, not a hundred.
//!
//! An UNSOLVED slot is OMITTED, never drawn as a placeholder box — the same strict contract the
//! sibling `grid3d` preview keeps, and the honest one: this window paints the SOLUTION, so a slot the
//! solve did not reach has nothing to show and the `status_json` verdict is what says why. The shared
//! `tile:__placeholder` mesh survives for a different case: a SOLVED slot whose tile's media resolves
//! to no geometry (an unhydrated `MeshChild`) still gets a body rather than vanishing.
//!
//! Tile space is the unit box `0..1` on every axis; a slot's `x`/`y`/`z` is its box's MINIMUM corner
//! and `width`/`height`/`depth` its extent, so an instance is `position = slot origin`,
//! `scale = slot extent`. That is what lets `tower-stack`'s differently-sized storeys share one mesh.

use crate::editor::wfc3d::modes::edit::tools::fill::{self, Wfc3dFillTickPayload};
use crate::editor::wfc3d::transient::{assignment_index, Wfc3dTransient};
use crate::schema::snapshot::{Slot3d, Tile, TileMedia3d, Wfc3dSnapshot};
use semio_plugin::scene_surface;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::World3dScene;
use semio_plugin::world3d_camera_projection_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::WorldProjectionConfig;
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

//#region 🔖️Constants
pub const WFC_3D_PREVIEW_WINDOW: &str = "wfc-3d-preview";
pub const WFC_3D_PREVIEW_BODY: &str = "wfc.3d.preview";
const WFC_3D_PREVIEW_SURFACE: &str = "wfc.3d.preview";
/// 🥽️ The mesh id one tile resolves to in the scene catalogue.
pub fn tile_mesh_id(tile_id: &str) -> String {
    format!("tile:{tile_id}")
}
/// 📦️ The mesh a SOLVED slot borrows when its own tile's media resolves to no geometry, so an
/// unhydrated `MeshChild` still has a body on screen instead of silently disappearing.
pub const WFC_3D_PLACEHOLDER_MESH: &str = "tile:__placeholder";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the editor manifest by `crate::editor::wfc3d::create_wfc3d_editor`. The window
/// declares no actions: it paints a derived value and authors nothing.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_3D_PREVIEW_WINDOW.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: WFC_3D_PREVIEW_BODY.into(),
        surface_kind: SurfaceKind::World3d,
        icon_id: "box".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Meshes
/// 🥽️ One tile's resolved geometry: flat xyz `positions`, triangle `indices`, and the straight RGBA
/// tint its media declared, if any.
pub struct TileGeometry {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
    pub color: Option<[f64; 4]>,
}

/// 🥽️ One tile's geometry, whatever its media says: inline `Mesh` verbatim, a `MeshChild` through its
/// HYDRATED local owner (a wire-decoded child the host has not materialized yet resolves to nothing
/// and falls soft), and nothing at all otherwise.
fn tile_geometry(tile: &Tile) -> Option<TileGeometry> {
    match &tile.media {
        TileMedia3d::Mesh { positions, indices, color } => {
            if positions.len() < 9 || indices.is_empty() {
                return None;
            }
            Some(TileGeometry {
                positions: positions.clone(),
                indices: indices.clone(),
                color: color.map(|color| [f64::from(color.r) / 255.0, f64::from(color.g) / 255.0, f64::from(color.b) / 255.0, f64::from(color.a) / 255.0]),
            })
        }
        TileMedia3d::MeshChild { child } => {
            let owner = child.local_owner::<semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot>()?;
            let mut positions = Vec::new();
            let mut indices = Vec::new();
            for mesh in &owner.meshes {
                for primitive in &mesh.primitives {
                    let base = u32::try_from(positions.len() / 3).ok()?;
                    for point in &primitive.positions {
                        positions.push(point.x);
                        positions.push(point.y);
                        positions.push(point.z);
                    }
                    for index in &primitive.indices {
                        indices.push(base + index);
                    }
                }
            }
            (positions.len() >= 9 && !indices.is_empty()).then_some(TileGeometry { positions, indices, color: None })
        }
    }
}

/// 🔎️ Whether [`tile_geometry`] would resolve — answered without copying inline geometry.
fn tile_has_geometry(tile: &Tile) -> bool {
    match &tile.media {
        TileMedia3d::Mesh { positions, indices, .. } => positions.len() >= 9 && !indices.is_empty(),
        TileMedia3d::MeshChild { .. } => tile_geometry(tile).is_some(),
    }
}

/// 📦️ The unit box every unresolvable tile borrows, so the catalogue always has something to place.
fn placeholder_geometry() -> (Vec<f64>, Vec<u32>) {
    match crate::unit_box_media(None) {
        TileMedia3d::Mesh { positions, indices, .. } => (positions, indices),
        TileMedia3d::MeshChild { .. } => (Vec::new(), Vec::new()),
    }
}

/// 📐️ Area-weighted vertex normals over the triangle list — ONE per position, so the buffer the host
/// binds has the same vertex count as `positions`.
///
/// 🩹 A catalogue entry that shipped an EMPTY `normals` array bound a zero-length `normal` attribute
/// at item size 3, and every instanced draw of that mesh died in the GL with
/// `glDrawElements: Vertex buffer is not big enough for the draw call` — the solved boxes reached the
/// pane as bare edges and never as bodies. A degenerate mesh (all triangles collinear) falls back to
/// `+Z` rather than to zeros, because a zero normal is the same crash with a different cause.
pub fn vertex_normals(positions: &[f64], indices: &[u32]) -> Vec<f64> {
    let vertices = positions.len() / 3;
    let mut normals = vec![0.0f64; vertices * 3];
    for triangle in indices.chunks(3) {
        let (Some(a), Some(b), Some(c)) = (triangle.first(), triangle.get(1), triangle.get(2)) else { continue };
        let corner = |index: &u32| -> Option<[f64; 3]> {
            let base = (*index as usize).checked_mul(3)?;
            Some([*positions.get(base)?, *positions.get(base + 1)?, *positions.get(base + 2)?])
        };
        let (Some(pa), Some(pb), Some(pc)) = (corner(a), corner(b), corner(c)) else { continue };
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        for index in [a, b, c] {
            let base = (*index as usize) * 3;
            if base + 2 < normals.len() {
                normals[base] += face[0];
                normals[base + 1] += face[1];
                normals[base + 2] += face[2];
            }
        }
    }
    for normal in normals.chunks_mut(3) {
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if length > f64::EPSILON {
            normal[0] /= length;
            normal[1] /= length;
            normal[2] /= length;
        } else {
            normal[2] = 1.0;
        }
    }
    normals
}

/// 🥽️ One catalogue entry. `colors` is RGBA, four floats per vertex: the host binds the `color`
/// attribute at item size 4 and refuses a buffer whose length is not four times the vertex count.
fn mesh_entry(id: &str, positions: &[f64], indices: &[u32], color: Option<[f64; 4]>) -> Value {
    let colors: Vec<f64> = match color {
        Some(rgba) => positions.chunks(3).flat_map(|_| rgba).collect(),
        None => Vec::new(),
    };
    json!({ "id": id, "data": { "positions": positions, "normals": vertex_normals(positions, indices), "colors": colors, "indices": indices, "uvs": Vec::<f64>::new() } })
}

/// 🥽️ The SMALL mesh catalogue: one entry per distinct tile plus the shared placeholder. Never one
/// entry per slot — that is what `instances_json` is for.
pub fn meshes_json(document: &Wfc3dSnapshot) -> String {
    let (placeholder_positions, placeholder_indices) = placeholder_geometry();
    let mut meshes = vec![mesh_entry(WFC_3D_PLACEHOLDER_MESH, &placeholder_positions, &placeholder_indices, None)];
    for tile in &document.tiles {
        if let Some(geometry) = tile_geometry(tile) {
            meshes.push(mesh_entry(&tile_mesh_id(&tile.id), &geometry.positions, &geometry.indices, geometry.color));
        }
    }
    serde_json::to_string(&meshes).unwrap_or_else(|_| "[]".into())
}

/// 🔑️ A digest of everything the catalogue is built from: the tile ids and their resolved geometry, nothing else. A fill
/// tick changes assignments only, so the digest — and therefore the catalogue — is stable across a whole run.
fn catalogue_digest(document: &Wfc3dSnapshot) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for tile in &document.tiles {
        tile.id.hash(&mut hasher);
        match &tile.media {
            TileMedia3d::Mesh { positions, indices, color } => {
                positions.iter().for_each(|value| value.to_bits().hash(&mut hasher));
                indices.hash(&mut hasher);
                color.map(|color| [color.r, color.g, color.b, color.a]).hash(&mut hasher);
            }
            TileMedia3d::MeshChild { .. } => match tile_geometry(tile) {
                Some(geometry) => {
                    geometry.positions.iter().for_each(|value| value.to_bits().hash(&mut hasher));
                    geometry.indices.hash(&mut hasher);
                }
                None => 0u8.hash(&mut hasher),
            },
        }
    }
    hasher.finish()
}

/// 🧊️ [`meshes_json`] reused while the tile geometry is unchanged, so a fill tick re-encodes instances only and never the
/// catalogue's positions and normals.
pub fn cached_meshes_json(document: &Wfc3dSnapshot) -> String {
    static CATALOGUE: std::sync::Mutex<Option<(u64, String)>> = std::sync::Mutex::new(None);
    let digest = catalogue_digest(document);
    if let Ok(cache) = CATALOGUE.lock() {
        if let Some((cached, json)) = cache.as_ref() {
            if *cached == digest {
                return json.clone();
            }
        }
    }
    let json = meshes_json(document);
    if let Ok(mut cache) = CATALOGUE.lock() {
        *cache = Some((digest, json.clone()));
    }
    json
}
//#endregion 🔖️Meshes

//#region 🔖️Instances
/// 🧱️ ONE instance record for one solved slot: the tile's mesh placed at the slot's own box.
fn instance_record(slot: &Slot3d, mesh_id: &str, label: &str) -> Value {
    json!({
        "id": slot.id,
        "meshId": mesh_id,
        "position": [slot.x, slot.y, slot.z],
        "rotation": [0.0, 0.0, 0.0, 1.0],
        "scale": [slot.width.max(f64::EPSILON), slot.height.max(f64::EPSILON), slot.depth.max(f64::EPSILON)],
        "label": label,
    })
}

/// 🪪️ Every record the solve contributes, in document order — one per SOLVED slot, an unsolved slot is omitted, not drawn
/// as a placeholder. A contradiction places nothing, authored pins included: the verdict says no assignment exists. A solved
/// slot whose tile has no resolvable geometry borrows the shared placeholder mesh so it still has a body. The assignment and
/// tile lookups are indexed once per call, so the pass is linear in slots.
fn solved_instances(document: &Wfc3dSnapshot, transient: &Wfc3dTransient) -> Vec<Value> {
    if transient.contradiction {
        return Vec::new();
    }
    let assigned = assignment_index(transient);
    let tiles: HashMap<&str, (&Tile, bool)> = document.tiles.iter().map(|tile| (tile.id.as_str(), (tile, tile_has_geometry(tile)))).collect();
    document
        .slots
        .iter()
        .filter_map(|slot| {
            let tile_id = assigned.get(slot.id.as_str()).copied().or(slot.pinned_tile_id.as_deref())?;
            let (tile, has_geometry) = tiles.get(tile_id)?;
            let mesh_id = if *has_geometry { tile_mesh_id(&tile.id) } else { WFC_3D_PLACEHOLDER_MESH.to_string() };
            Some(instance_record(slot, &mesh_id, &format!("{} · {}", slot.id, tile.id)))
        })
        .collect()
}

/// 🚚️ The lane of a full generation: every record changed, none removed.
fn full_lane(records: &[Value], revision: u64) -> String {
    serde_json::to_string(&json!({ "base": 0, "revision": revision, "count": records.len(), "changed": records, "removed": Vec::<String>::new() })).unwrap_or_else(|_| "{}".into())
}

/// 🚚️ The lane of one folded tick: the records of the slots it changed, chained on the lane `base` it extends. A slot the fill reopened that an authored pin still places is a change to the pin, not a removal. Without a chained lane, or under a contradiction that places nothing, the lane is one full generation.
fn delta_lane(records: &[Value], contradiction: bool, lane: Option<&fill::Wfc3dFillLane>) -> String {
    let Some(lane) = lane.filter(|lane| lane.base != 0 && !contradiction) else { return full_lane(records, lane.map_or(1, |lane| lane.revision)) };
    let by_id: HashMap<&str, &Value> = records.iter().filter_map(|record| Some((record["id"].as_str()?, record))).collect();
    let mut changed: Vec<&Value> = lane.changed.iter().filter_map(|(slot, _)| by_id.get(slot.as_str()).copied()).collect();
    let mut removed: Vec<&str> = Vec::new();
    for slot in &lane.removed {
        match by_id.get(slot.as_str()) {
            Some(record) => changed.push(record),
            None => removed.push(slot.as_str()),
        }
    }
    serde_json::to_string(&json!({ "base": lane.base, "revision": lane.revision, "count": records.len(), "changed": changed, "removed": removed })).unwrap_or_else(|_| "{}".into())
}

/// 🚚️ The AUTHORITATIVE instance set — one record per SOLVED slot, in document order.
pub fn instances_json(document: &Wfc3dSnapshot, transient: &Wfc3dTransient) -> String {
    serde_json::to_string(&solved_instances(document, transient)).unwrap_or_else(|_| "[]".into())
}

/// 🚚️ The delta lane that rides ALONGSIDE the authoritative set. While a fill runs, `lane` is the lane its local fold last
/// applied, so the publication is a revision-chained delta: `base` is the lane revision it extends, `changed` the records the
/// tick placed or retiled, `removed` the slots it reopened. A keyframe, a missing fold or a contradiction publishes one full
/// generation (`base` 0, `changed` the whole set). A consumer that ignores the lane reads `instances_json`, which is authoritative.
pub fn instances_delta_json(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, lane: Option<&fill::Wfc3dFillLane>) -> String {
    delta_lane(&solved_instances(document, transient), transient.contradiction, lane)
}

/// 🚚️ Both lanes from ONE solved-slot pass.
pub fn instance_lanes(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, lane: Option<&fill::Wfc3dFillLane>) -> (String, String) {
    let records = solved_instances(document, transient);
    (serde_json::to_string(&records).unwrap_or_else(|_| "[]".into()), delta_lane(&records, transient.contradiction, lane))
}
//#endregion 🔖️Instances

//#region 🔖️Camera
/// 📷️ The axis-aligned centre and largest span of every slot box — what the opening pose frames.
fn framing_bounds(document: &Wfc3dSnapshot) -> ([f64; 3], f64) {
    let mut minimum = [f64::INFINITY; 3];
    let mut maximum = [f64::NEG_INFINITY; 3];
    for slot in &document.slots {
        let low = [slot.x, slot.y, slot.z];
        let high = [slot.x + slot.width, slot.y + slot.height, slot.z + slot.depth];
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(low[axis]);
            maximum[axis] = maximum[axis].max(high[axis]);
        }
    }
    if document.slots.is_empty() {
        return ([0.0, 0.0, 0.0], 1.0);
    }
    let centre = [(minimum[0] + maximum[0]) * 0.5, (minimum[1] + maximum[1]) * 0.5, (minimum[2] + maximum[2]) * 0.5];
    let span = (maximum[0] - minimum[0]).max(maximum[1] - minimum[1]).max(maximum[2] - minimum[2]).max(1.0);
    (centre, span)
}

/// 📷️ The pose this pane opens on before any user gesture, framed on what the document holds. Without
/// it the published camera sits at all zeros and the world lane carries no view direction at boot.
pub fn camera_json(document: &Wfc3dSnapshot, zoom: f64) -> String {
    let (target, span) = framing_bounds(document);
    let projection = WorldProjectionConfig::default();
    let distance = (span * 2.2).max(1.4);
    let (position, up) = semio_plugin::world3d_projection_pose(&projection, target, distance);
    world3d_camera_projection_json(position, target, Some(up), if zoom > 0.0 { zoom } else { 1.0 }, &projection)
}
/// 🎥️ The persisted orbit pose of this pane: the point it looks at, the heading (`yaw`, radians about +z, `0` looks along
/// +y) and elevation (`pitch`, radians above the xy plane) it looks from, and the `distance` to the target. A `distance`
/// of `0` means "no pose authored yet": the pane frames the document.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrbitPose {
    pub target: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
}

/// 🎥️ The camera of an authored orbit — position on the sphere of `distance` around `target`, +z up — or the framing pose
/// while no orbit is authored. Pitch is held short of the poles so the up vector never degenerates.
pub fn orbit_camera_json(document: &Wfc3dSnapshot, orbit: &OrbitPose) -> String {
    if !(orbit.distance.is_finite() && orbit.distance > 0.0) {
        return camera_json(document, 1.0);
    }
    let pitch = orbit.pitch.clamp(-1.5, 1.5);
    let direction = [pitch.cos() * orbit.yaw.sin(), -pitch.cos() * orbit.yaw.cos(), pitch.sin()];
    let position = [orbit.target[0] + direction[0] * orbit.distance, orbit.target[1] + direction[1] * orbit.distance, orbit.target[2] + direction[2] * orbit.distance];
    world3d_camera_projection_json(position, orbit.target, Some([0.0, 0.0, 1.0]), 1.0, &WorldProjectionConfig::default())
}

/// 🖱️ The picked ids this pane may highlight: slots the document still declares, in the order picked.
pub fn selectable_ids(document: &Wfc3dSnapshot, picked: &[String]) -> Vec<String> {
    let known: std::collections::HashSet<&str> = document.slots.iter().map(|slot| slot.id.as_str()).collect();
    picked.iter().filter(|id| known.contains(id.as_str())).cloned().collect()
}
//#endregion 🔖️Camera

//#region 🔖️Render
/// 🧊️ Renders the solved assembly. Picking a solved instance selects the slot that holds it, a document row.
/// 🏃️ The live fill tick while the run is non-terminal and carries a decodable payload.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FillWire { source_revision: Vec<u8>, #[serde(deserialize_with = "unique_assignments")] assignments: std::collections::BTreeMap<String, Option<String>>, contradiction: bool, done: bool, #[serde(default)] trace: Vec<FillTraceWire>, #[serde(default)] delta: bool, #[serde(default)] run: u64, #[serde(default)] revision: u64, #[serde(default)] base: u64, #[serde(default)] removed: Vec<String>, #[serde(default)] decided: u32 }
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FillTraceWire { slot_id: String, tile_id: String, discarded: bool }
fn unique_assignments<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<std::collections::BTreeMap<String, Option<String>>, D::Error> {
    struct Visitor;
    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = std::collections::BTreeMap<String, Option<String>>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str("unique slot assignments") }
        fn visit_map<M: serde::de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut rows = std::collections::BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, Option<String>>()? {
                if rows.insert(key, value).is_some() { return Err(serde::de::Error::custom("duplicate slot assignment")); }
            }
            Ok(rows)
        }
    }
    deserializer.deserialize_map(Visitor)
}
pub fn decode_original_fill<R: std::io::Read>(reader: R) -> Option<Wfc3dFillTickPayload> {
    let wire: FillWire = serde_json::from_reader(reader).ok()?;
    Some(Wfc3dFillTickPayload { source_revision: wire.source_revision, assignments: wire.assignments, contradiction: wire.contradiction, done: wire.done, trace: wire.trace.into_iter().map(|event| fill::Wfc3dFillTraceEvent { slot_id: event.slot_id, tile_id: event.tile_id, discarded: event.discarded }).collect(), delta: wire.delta, run: wire.run, revision: wire.revision, base: wire.base, removed: wire.removed, decided: wire.decided })
}
pub fn select_fill_payload<R:std::io::Read>(tool_id:&str,state:semio_framework_tool_run::ToolRunState,base_revision:&[u8;32],reader:R)->Option<Wfc3dFillTickPayload> {
    if tool_id!=fill::TOOL_ID || matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted|semio_framework_tool_run::ToolRunState::Faulted){return None;}
    let payload=decode_original_fill(reader)?;
    ((state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done)&&crate::editor::wfc3d::transient::source_matches(&payload.source_revision,Some(base_revision))).then_some(payload)
}
/// 🪣️ The live tick with its instance lane: a delta is resolved through the run's local fold and carries the lane that fold last applied; a keyframe carries one only when the fold sits at that very tick. A delta with no matching fold paints nothing until the next keyframe.
pub fn live_fill(tool_run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<(Wfc3dFillTickPayload, Option<fill::Wfc3dFillLane>)> {
    let run=tool_run?;
    let tick=select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?)?;
    fill::Wfc3dFillFolds::resolve(run.identity.id,tick)
}
pub fn live_fill_payload(tool_run: Option<semio_plugin::OriginalToolRunView<'_>>) -> Option<Wfc3dFillTickPayload> {
    live_fill(tool_run).map(|(payload,_)|payload)
}

pub fn render(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, zoom: f64, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let _ = zoom;
    render_picked(document, transient, &OrbitPose::default(), &[], None, locale)
}

/// 🧊️ Renders the assembly through the pane's own orbit and with the slots picked in it highlighted. Every instance id is
/// its slot id, so a pick in the World3d surface selects the slot in the shared `slot` interaction domain.
pub fn render_picked(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, orbit: &OrbitPose, picked: &[String], lane: Option<&fill::Wfc3dFillLane>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let (instances, delta) = instance_lanes(document, transient, lane);
    let scene = World3dScene {
        instances_delta_json: Some(delta),
        status_json: Some(status_json(document, transient, locale)),
        ..World3dScene::base(orbit_camera_json(document, orbit), cached_meshes_json(document), instances, world3d_selection_json("pick", &selectable_ids(document, picked), None))
    };
    scene_surface(WFC_3D_PREVIEW_SURFACE, ContractSurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)
}

/// 🩺 The one-line verdict the preview banner shows. Deliberately short: a window body's owned text
/// is capacity-bounded, and one oversized admission fails the WHOLE surface refresh.
pub fn status_json(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, locale: semio_ui_locale::Locale) -> String {
    use semio_ui_locale::Locale;
    let cells = document.slots.len();
    let solved = if transient.contradiction { 0 } else { transient.assignments.len() };
    let message = if cells == 0 {
        semio_plugin::surface_name(locale, "No slots authored yet.", "Noch keine Slots angelegt.").to_owned()
    } else if transient.contradiction {
        semio_plugin::surface_name(locale, "Contradiction: no assignment satisfies these rules.", "Widerspruch: Keine Belegung erfüllt diese Regeln.").to_owned()
    } else if solved == 0 {
        semio_plugin::surface_name(locale, "Not solved yet.", "Noch nicht gelöst.").to_owned()
    } else {
        match locale {
            Locale::En => format!("Solved {solved} of {cells} {}.", if cells == 1 { "slot" } else { "slots" }),
            Locale::De => format!("{solved} von {cells} {} gelöst.", if cells == 1 { "Slot" } else { "Slots" }),
        }
    };
    serde_json::to_string(&json!({ "message": message, "solved": solved, "cells": cells })).unwrap_or_else(|_| "{}".into())
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests

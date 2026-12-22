//! 🧊️ Shared World3d scene of the BIM surfaces: one inline mesh per `element-solids` entry keyed by the element id, one instance per element
//! (the solid placement is the instance transform) carrying that id as its interaction id, vertex colours from the materials of the solid
//! groups, the projection preset bank as the camera projection and the storey visibility filter. Editor and viewer call `scene` with their
//! own window configuration.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{ElementSolid, SolidFamily, SolidGroup};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{world3d_camera_projection_json, world3d_scene, world3d_selection_json_with_granularity, MeshData, SceneContent, UiAssemblyResult, World3dScene, WorldProjectionConfig, WorldSunConfig};
use semio_framework_value::{DslValue, ToValue};
use std::collections::BTreeMap;

//#region 🔖️Constants
/// 🕹️ The interaction domain of drawn elements: one granularity, the element, addressed by element id.
pub const ELEMENT_DOMAIN: &str = "elements";
pub const ELEMENT_GRANULARITY: &str = "element";
const GLASS_COLOR: [f32; 4] = [0.62, 0.78, 0.9, 0.35];
//#endregion 🔖️Constants

//#region 🔖️View
/// 👁️ What a window contributes to the scene: its stored orbit (none until the user moved the camera), its projection bank, the storeys and
/// elements it hides or isolates and the framework selection and hover marks.
#[derive(Clone, Copy, Debug)]
pub struct WorldView<'a> {
    pub orbit: Option<&'a store::Viewport3dOrbit>,
    pub projection: &'a WorldProjectionConfig,
    pub hidden_storeys: &'a [String],
    pub hidden_elements: &'a [String],
    pub isolated_elements: &'a [String],
    pub selected: &'a [String],
    pub hovered: &'a [String],
}
//#endregion 🔖️View

//#region 🔖️Mesh
/// 🎨️ Colour of a family when a solid group names no known material.
pub fn family_color(family: SolidFamily) -> [f32; 4] {
    match family {
        SolidFamily::Wall | SolidFamily::CurtainWall => [0.82, 0.8, 0.76, 1.0],
        SolidFamily::Window => [0.35, 0.4, 0.45, 1.0],
        SolidFamily::Door => [0.55, 0.38, 0.24, 1.0],
        SolidFamily::Column | SolidFamily::Beam => [0.6, 0.6, 0.62, 1.0],
        SolidFamily::Slab => [0.72, 0.72, 0.7, 1.0],
        SolidFamily::Ceiling => [0.9, 0.9, 0.88, 1.0],
        SolidFamily::WallSweep => [0.88, 0.86, 0.8, 1.0],
        SolidFamily::Roof => [0.62, 0.3, 0.26, 1.0],
        SolidFamily::Stair | SolidFamily::Railing => [0.5, 0.5, 0.52, 1.0],
        SolidFamily::Ramp => [0.66, 0.66, 0.64, 1.0],
        SolidFamily::Component => [0.74, 0.66, 0.54, 1.0],
        SolidFamily::Mep => [0.5, 0.56, 0.62, 1.0],
    }
}

/// 🎨️ The vertex colour of one solid group: the material colour, glass for glazing, otherwise the family colour.
pub fn group_color(snapshot: &ModelSnapshot, family: SolidFamily, group: &SolidGroup) -> [f32; 4] {
    match snapshot.materials.get(&group.material) {
        Some(material) => [material.color.r as f32, material.color.g as f32, material.color.b as f32, 1.0],
        None if group.part == semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::parts::GLASS => GLASS_COLOR,
        None if family == SolidFamily::Mep => semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::mep::part_colour(&group.part).map_or_else(|| family_color(family), |rgb| [rgb[0], rgb[1], rgb[2], 1.0]),
        None => family_color(family),
    }
}

/// 🥽️ The framework mesh of one solid: positions, normals, indices and face ids as authored, colours per vertex from the group materials.
pub fn mesh_data(snapshot: &ModelSnapshot, solid: &ElementSolid) -> MeshData {
    MeshData {
        positions: solid.positions_f32(),
        normals: solid.normals_f32(),
        colors: solid.vertex_colors(|group| group_color(snapshot, solid.family, group)),
        indices: solid.indices.clone(),
        face_ids: solid.face_ids(),
        ..MeshData::default()
    }
}

/// 🧾️ The JSON text of one solid's mesh data, the value [`meshes_json`] nests under `data`: what a content-addressed scene keeps and names once per solid.
pub fn mesh_text(snapshot: &ModelSnapshot, solid: &ElementSolid) -> String {
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(mesh_data(snapshot, solid)))
}

/// 🫆️ A fingerprint of everything [`mesh_text`] reads: the colour of every face group, the vertices, normals, triangles and face groups. The placement is not part of it, so a moved element keeps its mesh.
pub fn mesh_fingerprint(snapshot: &ModelSnapshot, solid: &ElementSolid) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for group in &solid.groups {
        group_color(snapshot, solid.family, group).map(f32::to_bits).hash(&mut hasher);
    }
    for values in [&solid.positions, &solid.normals] {
        values.len().hash(&mut hasher);
        values.iter().for_each(|value| value.to_bits().hash(&mut hasher));
    }
    solid.indices.hash(&mut hasher);
    solid.face_groups.hash(&mut hasher);
    hasher.finish()
}

/// 🧵️ The scene's mesh array: every solid serialised on its own, then `extras`, joined into one string of exact capacity, so no value tree of the whole model ever exists.
pub fn meshes_json<'a>(snapshot: &ModelSnapshot, solids: impl IntoIterator<Item = (&'a String, &'a ElementSolid)>, extras: &[DslValue]) -> String {
    let entries: Vec<String> = solids
        .into_iter()
        .map(|(id, solid)| {
            let mut entry = semio_framework_pack_json::Object::new();
            entry.insert("id", semio_framework_pack_json::Value::from(id.clone()));
            entry.insert("data", semio_framework_pack_json::Value::from(mesh_data(snapshot, solid)));
            semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(entry))
        })
        .chain(extras.iter().map(semio_framework_pack_json::to_json_string))
        .collect();
    let mut array = String::with_capacity(entries.iter().map(|entry| entry.len() + 1).sum::<usize>() + 2);
    array.push('[');
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            array.push(',');
        }
        array.push_str(entry);
    }
    array.push(']');
    array
}
//#endregion 🔖️Mesh

//#region 🔖️Cache
/// 🧮️ How many solid meshes a cache serialised and how many it took from what it held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SolidCensus {
    pub built: u64,
    pub reused: u64,
}

struct CachedMesh {
    revision: Option<[u8; 32]>,
    fingerprint: u64,
    key: String,
    text: std::sync::Arc<str>,
}

/// 🗃️ The mesh text of every solid the 3D windows of one app instance drew, held once and shared with the prepared scenes that name it. Within one committed revision a solid is not even compared; after an edit only a solid whose [`mesh_fingerprint`] changed is serialised again.
#[derive(Default)]
pub struct SolidCache {
    entries: BTreeMap<String, CachedMesh>,
    census: SolidCensus,
}

impl SolidCache {
    pub fn census(&self) -> SolidCensus {
        self.census
    }

    /// 📖️ The mesh text a lane entry names.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.entries.values().find(|cached| cached.key == key).map(|cached| &*cached.text)
    }

    /// ♻️ Forgets the solids the model no longer has.
    pub fn retain(&mut self, solids: &BTreeMap<String, ElementSolid>) {
        self.entries.retain(|id, _| solids.contains_key(id));
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 🔑️ The content key of one solid's mesh, whose text is added to `content`.
    pub fn named(&mut self, snapshot: &ModelSnapshot, id: &str, solid: &ElementSolid, committed: Option<[u8; 32]>, content: &mut SceneContent) -> UiAssemblyResult<String> {
        let mut fingerprint = None;
        if let Some(cached) = self.entries.get_mut(id) {
            let unchanged = (committed.is_some() && cached.revision == committed) || *fingerprint.insert(mesh_fingerprint(snapshot, solid)) == cached.fingerprint;
            if unchanged {
                cached.revision = committed;
                self.census.reused += 1;
                content.insert_keyed(cached.key.clone(), cached.text.clone())?;
                return Ok(cached.key.clone());
            }
        }
        let text: std::sync::Arc<str> = mesh_text(snapshot, solid).into();
        let key = content.insert(text.clone())?;
        let fingerprint = fingerprint.unwrap_or_else(|| mesh_fingerprint(snapshot, solid));
        self.entries.insert(id.to_string(), CachedMesh { revision: committed, fingerprint, key: key.clone(), text });
        self.census.built += 1;
        Ok(key)
    }
}

/// 🧵️ One entry of a mesh lane that names its mesh by content key.
pub fn content_entry(id: &str, key: String) -> String {
    semio_framework_pack_json::to_json_string(&DslValue::object([("id".to_string(), DslValue::String(id.to_string())), ("content".to_string(), DslValue::String(key))]))
}
//#endregion 🔖️Cache

//#region 🔖️Camera
type Bounds = ([f64; 3], [f64; 3]);

/// 🧭️ The corners of the solid bounds in world coordinates: rotated about `+Z` by the placement, then translated.
fn world_corners(solid: &ElementSolid) -> impl Iterator<Item = [f64; 3]> {
    let (placement, bounds) = (solid.placement, solid.bounds);
    let (sin, cos) = placement.rotation.sin_cos();
    (0..8).map(move |corner| {
        let (x, y, z) = (if corner & 1 == 0 { bounds.min.x } else { bounds.max.x }, if corner & 2 == 0 { bounds.min.y } else { bounds.max.y }, if corner & 4 == 0 { bounds.min.z } else { bounds.max.z });
        [placement.x + cos * x - sin * y, placement.y + sin * x + cos * y, placement.z + z]
    })
}

/// 📦️ World-space bounds of the drawn solids, `None` when nothing is drawn.
pub fn world_bounds<'a>(solids: impl IntoIterator<Item = &'a ElementSolid>) -> Option<Bounds> {
    solids.into_iter().flat_map(world_corners).fold(None, |bounds: Option<Bounds>, corner| {
        Some(match bounds {
            None => (corner, corner),
            Some((lo, hi)) => ([lo[0].min(corner[0]), lo[1].min(corner[1]), lo[2].min(corner[2])], [hi[0].max(corner[0]), hi[1].max(corner[1]), hi[2].max(corner[2])]),
        })
    })
}

/// 🎥️ The overview pose that frames the bounds of the drawn solids from the south-east above; the default when no pose is stored.
pub fn overview_orbit(bounds: Option<Bounds>) -> store::Viewport3dOrbit {
    let (min, max) = bounds.unwrap_or(([-5.0; 3], [5.0; 3]));
    let target = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0, (min[2] + max[2]) / 2.0];
    let extent = (max[0] - min[0]).hypot(max[1] - min[1]).hypot(max[2] - min[2]).max(1.0);
    store::Viewport3dOrbit { position: [target[0] + 0.9 * extent, target[1] - 1.1 * extent, target[2] + 0.8 * extent], target, zoom: 1.0, up: None }
}
//#endregion 🔖️Camera

//#region 🔖️Scene
/// 🧭️ The instance of one solid. It carries no selection or hover flag: the hosts paint both from the selection lane, so this lane moves only with the geometry.
pub fn instance(snapshot: &ModelSnapshot, id: &str, solid: &ElementSolid) -> DslValue {
    let half = solid.placement.rotation / 2.0;
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("meshId".to_string(), DslValue::String(id.to_string())),
        ("position".to_string(), [solid.placement.x, solid.placement.y, solid.placement.z].to_value()),
        ("rotation".to_string(), [0.0, 0.0, half.sin(), half.cos()].to_value()),
        ("scale".to_string(), [1.0_f64; 3].to_value()),
        ("label".to_string(), DslValue::String(crate::render::element_name(snapshot, id).to_string())),
        ("interactionId".to_string(), DslValue::String(id.to_string())),
        ("interactionGranularityId".to_string(), DslValue::String(ELEMENT_GRANULARITY.to_string())),
    ])
}

/// 🧊️ The solids a view draws, in element id order: empty solids and solids on hidden storeys are left out.
pub fn visible<'a>(solids: &'a BTreeMap<String, ElementSolid>, hidden_storeys: &[String]) -> Vec<(&'a String, &'a ElementSolid)> {
    solids.iter().filter(|(_, solid)| !solid.is_empty() && !hidden_storeys.iter().any(|hidden| *hidden == solid.storey)).collect()
}

/// 🧊️ The World3d scene of a model: meshes and instances of the visible solids, camera, projection, selection marks, the element
/// interaction domain and a one-shot fit while no orbit is stored.
pub fn scene(snapshot: &ModelSnapshot, solids: &BTreeMap<String, ElementSolid>, view: &WorldView<'_>) -> World3dScene {
    let drawn = drawn(snapshot, solids, view);
    let mut scene = framed(snapshot, &drawn, view);
    scene.meshes_json = meshes_json(snapshot, drawn.iter().copied(), &[]);
    scene
}

/// 🧊️ [`scene`] with the mesh lane naming each solid by content key instead of carrying it: the text comes from `cache` and is only built when it changed, and the returned content holds it for the pages.
pub fn scene_cached(snapshot: &ModelSnapshot, solids: &BTreeMap<String, ElementSolid>, view: &WorldView<'_>, committed: Option<[u8; 32]>, cache: &mut SolidCache) -> UiAssemblyResult<(World3dScene, SceneContent)> {
    let drawn = drawn(snapshot, solids, view);
    let mut scene = framed(snapshot, &drawn, view);
    cache.retain(solids);
    let mut content = SceneContent::default();
    let mut entries = Vec::with_capacity(drawn.len());
    for (id, solid) in drawn {
        entries.push(content_entry(id, cache.named(snapshot, id, solid, committed, &mut content)?));
    }
    scene.meshes_json = format!("[{}]", entries.join(","));
    Ok((scene, content))
}

/// 🧊️ The solids of `view`: those of the shown storeys that the hide and isolate lists leave in.
fn drawn<'a>(snapshot: &ModelSnapshot, solids: &'a BTreeMap<String, ElementSolid>, view: &WorldView<'_>) -> Vec<(&'a String, &'a ElementSolid)> {
    let shown = crate::render::Shown::of(snapshot, view.hidden_elements, view.isolated_elements);
    let mut drawn = visible(solids, view.hidden_storeys);
    drawn.retain(|(id, _)| shown.element(id));
    drawn
}

/// 🎥️ Every lane of the scene but the meshes.
fn framed(snapshot: &ModelSnapshot, drawn: &[(&String, &ElementSolid)], view: &WorldView<'_>) -> World3dScene {
    let instances: Vec<DslValue> = drawn.iter().map(|(id, solid)| instance(snapshot, id, solid)).collect();
    let orbit = view.orbit.copied().unwrap_or_else(|| overview_orbit(world_bounds(drawn.iter().map(|(_, solid)| *solid))));
    let camera = world3d_camera_projection_json(orbit.position, orbit.target, Some(orbit.up.unwrap_or([0.0, 0.0, 1.0])), orbit.zoom, view.projection);
    let selection = world3d_selection_json_with_granularity("pick", view.selected, view.hovered.first().map(String::as_str), Some(ELEMENT_GRANULARITY));
    let mut scene = world3d_scene(camera, String::new(), semio_framework_pack_json::to_json_string(&DslValue::Array(instances)), selection, &WorldSunConfig::default());
    scene.fit_json = Some(semio_framework_pack_json::to_json_string(&DslValue::object([("enabled".to_string(), DslValue::Bool(view.orbit.is_none())), ("revision".to_string(), DslValue::int(0)), ("padding".to_string(), DslValue::float(1.25))])));
    scene.domain_id = Some(ELEMENT_DOMAIN.into());
    scene.domain_granularity_id = Some(ELEMENT_GRANULARITY.into());
    scene
}
//#endregion 🔖️Scene



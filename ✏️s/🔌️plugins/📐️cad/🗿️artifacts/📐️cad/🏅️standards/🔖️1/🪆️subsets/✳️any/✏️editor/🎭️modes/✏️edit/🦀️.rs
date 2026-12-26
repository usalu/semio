//! ✏️ CAD play app — the `edit` mode: the quad world-3d layout (shape/building over
//! energy/structure-classic) plus the world-scene, selection-overlay and engagement-HUD builders its
//! four windows share. Each window binds these to its own pane; nothing here is pane-specific.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod options {
    #[path = "☑️options/🕹️dislocate/🦀️.rs"]
    pub mod dislocate;
    #[path = "☑️options/🎥️projection/🦀️.rs"]
    pub mod projection;
    #[path = "☑️options/🌞️sun/🦀️.rs"]
    pub mod sun;
    #[path = "☑️options/👁️view/🦀️.rs"]
    pub mod view;
}
#[path = "🗒️annotations/🦀️.rs"]
pub mod annotations;
#[path = "🗂️catalogue/🦀️.rs"]
pub mod catalogue;
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🎚️config/🦀️.rs"]
    pub mod config;
    #[path = "🪟️windows/🏢️building/🦀️.rs"]
    pub mod building;
    #[path = "🪟️windows/🔥️energy/🦀️.rs"]
    pub mod energy;
    #[path = "🪟️windows/📐️shape/🦀️.rs"]
    pub mod shape;
    #[path = "🪟️windows/🏛️structure-classic/🦀️.rs"]
    pub mod structure_classic;
}
//#endregion 🧩️Modules

use semio_s_artifact_cad_cad_config::CadDislocateOptions;
use semio_s_artifact_cad_cad_interaction::{accepts_selection, computing_text, ignored_hint, line, keyed_transitions, list_interactions_for_model_definition, offered_values, preview_to_world, preview_viewport, operand_groups, readout_rows, state_prompt, takes_release, tool_pick, Mark, PreviewAnnotation, Tone};
use semio_s_artifact_cad_cad_picking as picking;
use semio_s_artifact_cad_cad_typology::{presented_model_definition_ids, resolve_typology_style};
use crate::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::{object_name, CadLabels};
use semio_s_artifact_cad_cad_kit::CadComposedPane;
use semio_s_artifact_cad_cad_kit::{cad_pane_camera_runtime, cad_pane_suffix, camera_json, CadPlayRuntime, CadPlayView, CadStep, CAD_DISLOCATE_UTILITY_ID, CAD_FALLBACK_MESH_KIND, CAD_INTERACTION_DOMAIN, CAD_PLAY_APP_ID};
use semio_s_artifact_cad_cad_model::{geometry::cad_presented_objects, snapshot::CadLayer};
use semio_s_artifact_cad_cad_model::{geometry::CadGeometry, geometry::CadObject};
use semio_s_artifact_cad_cad_model::{snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CadWorkingScene};
use semio_framework_value::DslValue;
use semio_plugin::scene_surface;
use semio_plugin::{prepare_scene_pages_with_content, scene_surface_from_pages, SceneContent, WindowResourceRequests};
use semio_plugin::world3d_environment_json;
use semio_plugin::world3d_fit_json;
use semio_plugin::world3d_selection_json;
use semio_plugin::ActionDescriptor;
use semio_plugin::BuiltNode;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use semio_plugin::ModeDefinition;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementOption;
use semio_plugin::WindowEngagementPossible;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowLayout;
use semio_plugin::{World3dAnnotation, World3dAnnotationLayer, World3dMarker, World3dMarkerShape, World3dText, World3dTone, WORLD3D_ANNOTATIONS_MAX};
use semio_plugin::{WindowLayoutNode, Axis};
use semio_plugin::World3dScene;
use semio_plugin::World3dModellingOptions;
use std::hash::{Hash, Hasher};

pub const CAD_PLAY_MODE_EDIT: &str = "edit";

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::cad::create_cad_app`.
pub fn definition() -> ModeDefinition {
    ModeDefinition { id: CAD_PLAY_MODE_EDIT.into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() }
}

/// 🪟️ One quadrant of the quad layout: a stack holding a single window kind, titled by the kind's own localized label.
fn cad_window_stack(window_kind_id: &str, size: Option<f64>) -> WindowLayoutNode {
    WindowLayoutNode::Stack { size,
        active_window_id: None,
        children: vec![WindowLayoutNode::Window { window_kind_id: window_kind_id.into(), title: None, instance_id: None, template_id: None, corner: None }],
    }
}

/// 🪟️ Quad play layout: shape/building left column, energy/structure classic right column.
pub fn layout() -> WindowLayout {
    WindowLayout {
        root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None,
            children: vec![
                WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.5), children: vec![cad_window_stack(shape::WINDOW_KIND_ID, Some(0.5)), cad_window_stack(building::WINDOW_KIND_ID, Some(0.5))] },
                WindowLayoutNode::Split { axis: Axis::Vertical, size: Some(0.5),
                    children: vec![cad_window_stack(energy::WINDOW_KIND_ID, Some(0.5)), cad_window_stack(structure_classic::WINDOW_KIND_ID, Some(0.5))],
                },
            ],
        },
    }
}
//#endregion 🔖️Definition

//#region 🔖️WorldScene
/// 🐁️ Whether the `"cad"` domain's `"pointer"` hover names this object (`CadPlayView::interaction`,
/// resolved per render by `CadPlayApp::render_with_request_context`).
pub fn instance_is_component_hovered(view: &CadPlayView, object_id: &str) -> bool {
    view.interaction.is_hovered(object_id)
}

/// 🎨️ The paint of each operand group of a boolean tool with its name in English and German: a blue and an orange that stay
/// apart under every common colour vision deficiency; the prompt names the objects of each group beside the colour.
pub const CAD_OPERAND_GROUP_PAINTS: [(&str, &str, &str); 2] = [("#0072b2", "blue", "blau"), ("#d55e00", "orange", "orange")];

/// 🗂️ `engagement` with one row per filled operand group of the running boolean tool: what the group is for, its colour and
/// the names of its objects.
pub fn with_group_rows(mut engagement: WindowEngagement, runtime: &CadPlayRuntime, objects: &[CadObject], pane: CadPaneId, terminology: Terminology, locale: Locale) -> WindowEngagement {
    let Some(session) = runtime.engagement_session.as_ref().filter(|session| session.pane == pane) else { return engagement };
    let Some(groups) = operand_groups(session) else { return engagement };
    let roles = if session.interaction_id == "solid.booleanDifference" { [("Keep", "Behalten"), ("Subtract", "Abziehen")] } else { [("Group 1", "Gruppe 1"), ("Group 2", "Gruppe 2")] };
    let text = |english, german| semio_ui_locale::LocalizedLabel::native(english, german).resolve(terminology, locale).to_string();
    let rows = groups.iter().zip(roles).zip(CAD_OPERAND_GROUP_PAINTS).enumerate().filter_map(|(at, ((ids, (role_en, role_de)), (_, paint_en, paint_de)))| {
        let names: Vec<String> = ids.iter().filter_map(|id| objects.iter().find(|object| &object.id == id)).map(|object| object_name(object, Some((terminology, locale)))).collect();
        (!names.is_empty()).then(|| WindowEngagementStatus { id: format!("cad-group-{}", at + 1), text: format!("{} ({}): {}", text(role_en, role_de), text(paint_en, paint_de), names.join(", ")) })
    });
    engagement.status.get_or_insert_with(Vec::new).extend(rows);
    engagement
}

/// 🌉️ `f64_array_value` — small local helper turning a fixed-size point/vector array into a
/// `DslValue::Array` of floats (mirrors `vec3_json` in `⚙️engine/🕹️interaction/🦀️.rs`).
fn f64_array_value(values: &[f64]) -> DslValue {
    DslValue::Array(values.iter().map(|v| DslValue::float(*v)).collect())
}

/// 🎯️ Framing margin around the pane's content on the first delivery of a document (`world3d_fit_json`).
pub const CAD_FIT_PADDING: f64 = 1.25;

/// 🥽️ The granularity a world-3d pane pick selects under in the `"cad"` interaction domain.
pub const CAD_WORLD_PICK_GRANULARITY: &str = "object";

pub fn world_instances_json(objects: &[CadObject], geometry: Option<&CadGeometry>, view: &CadPlayView) -> String {
    let groups = view.runtime.engagement_session.as_ref().and_then(operand_groups);
    let group_paint = |object: &CadObject| groups.as_ref()?.iter().position(|group| group.contains(&object.id)).map(|at| CAD_OPERAND_GROUP_PAINTS[at].0.to_string());
    semio_s_artifact_cad_cad_kit::world_scene::instances(objects, geometry, |object| object_name(object, view.axes), |object| object.styling.color.clone().unwrap_or_else(|| resolve_typology_style(&object.typology).color), |_| false, |_| false, |object| view.runtime.engagement_session.as_ref().is_some_and(|session| session.result.consumed().contains(&object.id)), group_paint, picking::WORLD_LOCKED_OPACITY_SCALE)
}

/// 🥽️ The pane's mesh roster: one `{ id, url }` reference per URL-backed asset and one inline
/// `{ id, data }` tessellation per kernel-backed object — a CAD solid is authored geometry no
/// renderer can derive from a kind, so its triangles ride the paged `meshes` lane (bounded by carrier
/// pages, not by the 32 KiB surface spine). An empty pane keeps the fallback kind so the viewport
/// still has a mesh to frame.
pub fn world_meshes_json(objects: &[CadObject], geometry: Option<&CadGeometry>) -> String {
    semio_s_artifact_cad_cad_kit::world_scene::meshes(objects, geometry, CAD_FALLBACK_MESH_KIND)
}

//#region 🔖️MeshLaneCache
/// 🗄️ One roster entry and what it was tessellated from. Holding the owned mesh keeps its address from being reused, so
/// the same address means the same mesh.
#[derive(Clone)]
struct MeshRow {
    digest: u64,
    owned: Option<semio_framework_value::retirement::arc_custody::ArcLease<semio_plugin::MeshData>>,
    text: std::sync::Arc<str>,
    key: String,
}

impl MeshRow {
    fn holds(&self, digest: u64, owned: Option<&semio_framework_value::retirement::arc_custody::ArcLease<semio_plugin::MeshData>>) -> bool {
        self.digest == digest && self.owned.as_ref().map(|lease| lease.addr()) == owned.map(|lease| lease.addr())
    }
}

/// 🗄️ The pane's mesh lane with its rows. The `Weak` genesis keeps that allocation's address from being reused, so a stale
/// hit is impossible; a row is rebuilt only when the object fields it reads, its owned mesh or — for a primitive read out of
/// the raw geometry — the genesis or the edited topology (`stamp`) changed.
struct MeshLaneCacheEntry {
    pane: CadPaneId,
    genesis: Option<std::sync::Weak<CadWorkingScene>>,
    stamp: u64,
    objects_digest: u64,
    rows: std::collections::HashMap<String, MeshRow>,
    lane: std::rc::Rc<MeshLane>,
}

/// 🧊️ One pane's mesh lane, naming every mesh an object renders itself by its content key.
pub struct MeshLane {
    pub entries: String,
    pub content: SceneContent,
}

/// 🗄️ Four panes, each with the object set it shows plus the one it just left (an edit changes the digest and the old
/// lane may still be rendered once by a lagging refresh).
const MESH_LANE_CACHE_CAPACITY: usize = 8;

thread_local! {
    static MESH_LANE_CACHE: std::cell::RefCell<Vec<MeshLaneCacheEntry>> = const { std::cell::RefCell::new(Vec::new()) };
    static MESH_ROWS_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ How many mesh roster entries this thread tessellated.
pub fn cad_mesh_rows_built() -> usize {
    MESH_ROWS_BUILT.get()
}

/// 🔏️ Every object field `object_mesh_data` reads.
fn mesh_row_digest(object: &CadObject) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    object.typology.hash(&mut hasher);
    object.mesh_url.hash(&mut hasher);
    object.solid_handle.hash(&mut hasher);
    object.extent.map(|extent| extent.map(f64::to_bits)).hash(&mut hasher);
    for primitive in &object.primitives {
        primitive.slot.hash(&mut hasher);
        primitive.primitive_id.hash(&mut hasher);
        primitive.kind.hash(&mut hasher);
    }
    hasher.finish()
}

fn owned_mesh<'a>(object: &CadObject, geometry: Option<&'a CadGeometry>) -> Option<&'a semio_framework_value::retirement::arc_custody::ArcLease<semio_plugin::MeshData>> {
    object.solid_handle.as_ref().and_then(|handle| geometry?.owned_meshes.get(handle))
}

/// 🗄️ The mesh lane of the pane composed over `genesis` whose edited topology `stamp` names, from the cache: only the mesh of
/// an object that changed is tessellated and hashed again, and equal meshes are held once.
pub fn world_mesh_lane(pane: CadPaneId, genesis: Option<&std::sync::Arc<CadWorkingScene>>, objects: &[CadObject], geometry: Option<&CadGeometry>, stamp: u64) -> UiAssemblyResult<std::rc::Rc<MeshLane>> {
    if objects.is_empty() {
        return Ok(std::rc::Rc::new(MeshLane { entries: world_meshes_json(objects, geometry), content: SceneContent::default() }));
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let digests: Vec<u64> = objects.iter().map(mesh_row_digest).collect();
    for (object, digest) in objects.iter().zip(&digests) {
        (&object.id, object.visible, digest, owned_mesh(object, geometry).map(|lease| lease.addr())).hash(&mut hasher);
    }
    let objects_digest = hasher.finish();
    let same_genesis = |entry: &MeshLaneCacheEntry| match (&entry.genesis, genesis) {
        (Some(held), Some(scene)) => std::ptr::eq(held.as_ptr(), std::sync::Arc::as_ptr(scene)),
        (None, None) => true,
        _ => false,
    };
    MESH_LANE_CACHE.with_borrow_mut(|cache| {
        if let Some(entry) = cache.iter().find(|entry| entry.pane == pane && entry.stamp == stamp && entry.objects_digest == objects_digest && same_genesis(entry)) {
            return Ok(entry.lane.clone());
        }
        let previous = cache.iter().rev().find(|entry| entry.pane == pane && same_genesis(entry));
        let mut rows = std::collections::HashMap::with_capacity(objects.len());
        let mut host = semio_s_artifact_cad_cad_model::geometry::CadHostImport::default();
        let positions: std::collections::HashMap<&str, usize> = objects.iter().enumerate().map(|(at, object)| (object.id.as_str(), at)).collect();
        let mut content = SceneContent::default();
        let mut refused = None;
        let entries = semio_s_artifact_cad_cad_kit::world_scene::mesh_roster(objects, CAD_FALLBACK_MESH_KIND, |object| {
            let owned = owned_mesh(object, geometry);
            let mut digest = positions.get(object.id.as_str()).map_or_else(|| mesh_row_digest(object), |at| digests[*at]);
            if owned.is_none() && !object.primitives.is_empty() {
                digest ^= stamp;
            }
            let held = previous.and_then(|entry| entry.rows.get(&object.id)).filter(|row| row.holds(digest, owned)).cloned();
            let admitted = match held {
                Some(row) => content.insert_keyed(row.key.clone(), row.text.clone()).map(|()| row),
                None => {
                    MESH_ROWS_BUILT.set(MESH_ROWS_BUILT.get() + 1);
                    let text: std::sync::Arc<str> = semio_s_artifact_cad_cad_kit::world_scene::mesh_text(object, geometry, &mut host).into();
                    content.insert(text.clone()).map(|key| MeshRow { digest, owned: owned.cloned(), text, key })
                }
            };
            match admitted {
                Ok(row) => {
                    let entry = semio_s_artifact_cad_cad_kit::world_scene::mesh_entry(&object.id, "content", &format!("\"{}\"", row.key));
                    rows.insert(object.id.clone(), row);
                    entry
                }
                Err(error) => {
                    refused = Some(error);
                    String::new()
                }
            }
        });
        if let Some(error) = refused {
            return Err(error);
        }
        let lane = std::rc::Rc::new(MeshLane { entries, content });
        cache.retain(|entry| entry.pane != pane || entry.genesis.as_ref().is_none_or(|scene| scene.strong_count() > 0));
        if cache.len() >= MESH_LANE_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push(MeshLaneCacheEntry { pane, genesis: genesis.map(std::sync::Arc::downgrade), stamp, objects_digest, rows, lane: lane.clone() });
        Ok(lane)
    })
}

/// 🫳️ [`world_mesh_lane`] with every mesh inline, for a receiver that asks for no content.
pub fn world_meshes_json_cached(pane: CadPaneId, genesis: Option<&std::sync::Arc<CadWorkingScene>>, objects: &[CadObject], geometry: Option<&CadGeometry>, stamp: u64) -> String {
    let Ok(lane) = world_mesh_lane(pane, genesis, objects, geometry, stamp) else { return world_meshes_json(objects, geometry) };
    if objects.is_empty() {
        return lane.entries.clone();
    }
    MESH_LANE_CACHE.with_borrow(|cache| {
        let rows = cache.iter().rev().find(|entry| std::rc::Rc::ptr_eq(&entry.lane, &lane)).map(|entry| &entry.rows);
        semio_s_artifact_cad_cad_kit::world_scene::mesh_roster(objects, CAD_FALLBACK_MESH_KIND, |object| match rows.and_then(|rows| rows.get(&object.id)) {
            Some(row) => semio_s_artifact_cad_cad_kit::world_scene::mesh_entry(&object.id, "data", &row.text),
            None => String::new(),
        })
    })
}
//#endregion 🔖️MeshLaneCache

/// 🎯️ Document identity for the pane's auto-fit: the host frames the content once per revision, so the view moves by
/// itself only when another document or example opens — never after an object is created, deleted, hidden or moved.
pub fn world_fit_revision(document: &CadSnapshot, pane: CadPaneId) -> u32 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    document.id.hash(&mut hasher);
    pane.model_definition_id().hash(&mut hasher);
    (hasher.finish() >> 32) as u32
}

/// 🌉️ Insert-or-overwrite into a `DslValue::Object`'s entry list — `DslValue::Object` is a plain
/// `Vec<(String, DslValue)>` (no `Map`-like `.insert`), so this is the mutable-upsert primitive
/// every JSON-mutation site in this file shares.
fn dsl_object_upsert(entries: &mut Vec<(String, DslValue)>, key: &str, value: DslValue) {
    if let Some(existing) = entries.iter_mut().find(|(k, _)| k == key) {
        existing.1 = value;
    } else {
        entries.push((key.to_string(), value));
    }
}

/// 🧩️ The object a selected id belongs to: the id itself, or the owner of a component id
/// `<object>.<vertex|edge|face>.<index>[~…]`.
fn owner_id<'a>(id: &'a str, objects: &[CadObject]) -> &'a str {
    let stem = id.split('~').next().unwrap_or(id);
    let Some((stem, _)) = stem.rsplit_once('.') else { return id };
    match stem.rsplit_once('.') {
        Some((object_id, "vertex" | "edge" | "face")) if !objects.iter().any(|object| object.id == id) => object_id,
        _ => id,
    }
}

/// 🕹️ The scene's selection lane: the `"cad"` domain's selected/hovered ids RESTRICTED TO THIS PANE's
/// objects, plus the dislocate gumball and engagement flags. The four panes share one domain, but
/// `World3dHost` reads the lane's `hoveredId` as "the target THIS pane is publishing" (its
/// background click re-picks it instead of clearing), so a hover that lives in another pane must not
/// leak into this one's lane.
pub fn world_selection_json(view: &CadPlayView, pane: CadPaneId, objects: &[CadObject], active_utility: Option<&str>, options: CadDislocateOptions) -> String {
    let runtime = &view.runtime;
    let wanted: std::collections::HashSet<&str> = view.interaction.ids.iter().chain(&view.interaction.hovered_ids).map(String::as_str).collect();
    let owners: std::collections::HashSet<&str> = wanted.iter().map(|id| owner_id(id, objects)).collect();
    let held: std::collections::HashMap<&str, &CadObject> = if owners.is_empty() { Default::default() } else { objects.iter().filter(|object| owners.contains(object.id.as_str())).map(|object| (object.id.as_str(), object)).collect() };
    let owned = |id: &String| held.contains_key(owner_id(id, objects));
    let ids: Vec<String> = view.interaction.ids.iter().filter(|id| owned(id) && runtime.view.shows(owner_id(id, objects))).cloned().collect();
    let hovered = view.interaction.hovered_ids.iter().find(|id| owned(id)).map(String::as_str);
    let mut value: DslValue = semio_framework_pack_json::from_json_str(&world3d_selection_json("rectangle", &ids, hovered), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| DslValue::object(Vec::new()));
    if let DslValue::Object(entries) = &mut value {
        let mut gumball_objects = Vec::new();
        if active_utility == Some(CAD_DISLOCATE_UTILITY_ID) {
            if options.move_enabled || options.rotate_enabled {
                gumball_objects.extend(ids.iter().filter_map(|id| held.get(id.as_str()).copied().filter(|object| object.is_pickable(&view.document.layers))));
            }
            dsl_object_upsert(entries, "transformMode", DslValue::String("transform".into()));
            dsl_object_upsert(
                entries,
                "gumballConfig",
                DslValue::object([
                    ("moveAxes".to_string(), DslValue::Bool(options.move_enabled)),
                    ("movePlanes".to_string(), DslValue::Bool(options.move_enabled)),
                    ("rotate".to_string(), DslValue::Bool(options.rotate_enabled)),
                    ("scaleAxes".to_string(), DslValue::Bool(false)),
                    ("scalePlanes".to_string(), DslValue::Bool(false)),
                    ("scaleUniform".to_string(), DslValue::Bool(false)),
                ]),
            );
        }
        dsl_object_upsert(entries, "gumballActive", DslValue::Bool(!gumball_objects.is_empty()));
        if let Some(target) = gumball_objects.first() {
            dsl_object_upsert(entries, "gumballTarget", f64_array_value(&target.origin));
            if gumball_objects.len() != ids.len() {
                dsl_object_upsert(entries, "gumballSelectionIds", DslValue::Array(gumball_objects.iter().map(|object| DslValue::String(object.id.clone())).collect()));
            }
        }
        dsl_object_upsert(entries, "engagementSessionActive", DslValue::Bool(runtime.engagement_session.as_ref().is_some_and(|session| session.pane == pane)));
        dsl_object_upsert(entries, "engagementDrag", DslValue::Bool(runtime.engagement_session.as_ref().is_some_and(|session| session.pane == pane && takes_release(session))));
        let plane = semio_s_artifact_cad_cad_kit::cad_active_plane(runtime, &view.document);
        if !plane.is_ground() {
            dsl_object_upsert(entries, "gumballFrame", f64_array_value(&plane.quaternion()));
            dsl_object_upsert(entries, "engagementPlane", DslValue::object([("origin".to_string(), f64_array_value(&plane.origin)), ("xAxis".to_string(), f64_array_value(&plane.x_axis)), ("yAxis".to_string(), f64_array_value(&plane.y_axis))]));
        }
        dsl_object_upsert(entries, "showEdges", DslValue::Bool(runtime.view.show_edges()));
        if let Some(shading) = runtime.view.shading() {
            dsl_object_upsert(entries, "shading", DslValue::String(shading.into()));
        }
        if let Some((accept, picked)) = runtime.engagement_session.as_ref().filter(|session| session.pane == pane).and_then(tool_pick) {
            let strings = |values: Vec<String>| DslValue::Array(values.into_iter().map(DslValue::String).collect());
            dsl_object_upsert(entries, "toolPick", DslValue::object([("accept".to_string(), strings(accept)), ("picked".to_string(), strings(picked))]));
        }
        if let (Some(model_definition_id), Some(reference_id)) = (runtime.selected_reference_model_definition_id.as_deref(), runtime.selected_reference_id.as_deref()) {
            if model_definition_id == pane.model_definition_id() {
                dsl_object_upsert(entries, "referenceSelectedId", DslValue::String(reference_id.to_string()));
            }
        }
    }
    semio_framework_pack_json::to_json_string(&value)
}

pub fn world_references_json(document: &CadSnapshot, pane: CadPaneId) -> Option<String> {
    semio_s_artifact_cad_cad_kit::world_scene::references(document, pane)
}

/// 🧲️ How many pick-target rows one pane publishes on the `pickTargets` lane, and how many points
/// one row carries. The lane is BOUNDED on the wire: a Concrete-Forest pane offers thousands of
/// kernel targets and a sampled circle is 64 points, so both ends are capped here and the consumer
/// caps them again (`WORLD_PICK_TARGET_CAPACITY` / `WORLD_PICK_TARGET_POINT_CAPACITY`).
pub const CAD_PICK_TARGET_LANE_BUDGET: usize = 192;
pub const CAD_PICK_TARGET_LANE_POINT_BUDGET: usize = 64;

fn pick_target_style_color_value(color: &picking::SpatialColorRef) -> DslValue {
    match color {
        picking::SpatialColorRef::Token(token) => DslValue::String((*token).to_string()),
        picking::SpatialColorRef::Hex(hex) => DslValue::String(hex.clone()),
    }
}

/// 🧲️ The `pickTargets` lane — the hit-testable geometry of a pane.
///
/// ⚖️ The viewports outline the element a click would take themselves; this lane is what a renderer raycasts, so
/// a click resolves to a `vertex`/`edge`/`face`/`object` instead of to the whole instance. The set
/// is React's own `resolveSpatialPickTargetsToRender` (so a hidden/locked target still RENDERS,
/// dimmed) and each row carries `selectable` from its entity flags, so only React's
/// `selectableTargets` subset is ever hit — the exact split between `SpatialPickTargetNode` and
/// `SpatialPickHitTarget`.
pub(crate) fn pick_target_lane_items(view: &CadPlayView, objects: &[CadObject], geometry: Option<&CadGeometry>, pane: CadPaneId) -> Vec<DslValue> {
    let Some(geometry) = geometry else { return Vec::new() };
    let model_definition_id = pane.model_definition_id();
    let targets = picking::create_spatial_pick_targets(objects, Some(geometry), Some(model_definition_id));
    let view_targets = picking::filter_spatial_pick_targets_for_active_view(targets, Some(model_definition_id));
    let visibility = picking::spatial_scene_kind_toggles_for_model_definition(Some(model_definition_id), &picking::default_spatial_primitive_toggles());
    let flags = |entity_id: &str| picking::resolve_spatial_entity_flags(objects, geometry, model_definition_id, entity_id);
    let pinned: std::collections::BTreeSet<String> = view
        .interaction
        .ids
        .iter()
        .chain(view.interaction.hovered_ids.iter())
        .flat_map(|id| picking::spatial_hover_key_aliases(Some(id.as_str())))
        .collect();
    let mut rendered = picking::resolve_spatial_pick_targets_to_render(&view_targets, visibility, &pinned, &flags, None);
    rendered.sort_by_key(|target| target.kind.generality());
    rendered.truncate(CAD_PICK_TARGET_LANE_BUDGET);
    let typology_index = picking::build_geometry_typology_index(objects, geometry, model_definition_id);
    let buckets = picking::geometry_buckets(geometry);
    rendered
        .iter()
        .map(|target| {
            let selected = view.interaction.ids.iter().any(|id| id == &target.id);
            let hovered = view.interaction.hovered_ids.iter().any(|id| id == &target.id);
            let entity_flags = flags(&target.id);
            let typology_style = typology_index.get(&picking::spatial_pick_target_member_key(target)).map(|typology| resolve_typology_style(typology));
            let style = picking::target_style(target, hovered, selected, typology_style.as_ref(), entity_flags.locked);
            let mut points: Vec<[f64; 3]> = match picking::pick_target_primitive_kind(target) {
                Some(kind) => buckets.entity_points(kind, &target.id),
                None => target.points.clone(),
            };
            if points.is_empty() {
                points = target.points.clone();
            }
            points.truncate(CAD_PICK_TARGET_LANE_POINT_BUDGET);
            DslValue::object([
                ("kind".to_string(), DslValue::String(target.kind.as_str().to_string())),
                ("id".to_string(), DslValue::String(target.id.clone())),
                ("point".to_string(), f64_array_value(&target.point)),
                ("points".to_string(), DslValue::Array(points.iter().map(|point| f64_array_value(point)).collect())),
                ("typology".to_string(), target.typology_id.clone().map_or(DslValue::Null, DslValue::String)),
                ("selectable".to_string(), DslValue::Bool(entity_flags.selectable())),
                (
                    "style".to_string(),
                    DslValue::object([
                        ("color".to_string(), pick_target_style_color_value(&style.color)),
                        ("emissive".to_string(), pick_target_style_color_value(&style.emissive)),
                        ("opacity".to_string(), DslValue::float(style.opacity)),
                        ("lineWidth".to_string(), DslValue::float(style.line_width)),
                    ]),
                ),
            ])
        })
        .collect()
}

//#region 🔖️SceneLaneCache
/// 🗄️ The lanes of one pane's scene that depend only on the composed pane and on who selects and hovers what — everything
/// a pointer move leaves alone. Holding the composed pane keeps its address from being reused.
struct SceneLanes {
    pane: CadPaneId,
    composed: std::sync::Arc<CadComposedPane>,
    layers: Vec<CadLayer>,
    shown: Vec<CadObject>,
    selected: Vec<String>,
    hovered: Vec<String>,
    isolated: Vec<String>,
    consumed: Vec<String>,
    groups: Option<[Vec<String>; 2]>,
    axes: Option<(Terminology, Locale)>,
    meshes: std::rc::Rc<MeshLane>,
    instances: String,
    fit: u32,
    pick_targets: std::cell::OnceCell<String>,
}

/// 📏️ Four panes, each as shown and as it was before the latest selection or edit.
const SCENE_LANE_CACHE_CAPACITY: usize = 8;

thread_local! {
    static SCENE_LANES: std::cell::RefCell<Vec<std::rc::Rc<SceneLanes>>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCENE_LANES_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ How often this thread built the static lanes of a pane.
pub fn cad_scene_lanes_built() -> usize {
    SCENE_LANES_BUILT.get()
}

fn scene_lanes(view: &CadPlayView, pane: CadPaneId) -> UiAssemblyResult<std::rc::Rc<SceneLanes>> {
    let composed = view.panes.shared(pane);
    let consumed = view.runtime.engagement_session.as_ref().map_or(&[][..], |session| session.result.consumed());
    let groups = view.runtime.engagement_session.as_ref().and_then(operand_groups);
    let picks = view.runtime.engagement_session.as_ref().is_some_and(|session| session.pane == pane && accepts_selection(session));
    let (selected, hovered) = if picks { (view.interaction.ids.clone(), view.interaction.hovered_ids.clone()) } else { Default::default() };
    let hit = SCENE_LANES.with_borrow(|cache| cache.iter().find(|lanes| lanes.pane == pane && std::sync::Arc::ptr_eq(&lanes.composed, composed) && lanes.layers == view.document.layers && lanes.selected == selected && lanes.hovered == hovered && lanes.isolated == view.runtime.view.isolation_hidden_ids && lanes.consumed == consumed && lanes.groups == groups && lanes.axes == view.axes).cloned());
    if let Some(lanes) = hit {
        return Ok(lanes);
    }
    SCENE_LANES_BUILT.set(SCENE_LANES_BUILT.get() + 1);
    let mut shown = cad_presented_objects(&composed.objects, &view.document.layers);
    let fit = world_fit_revision(&view.document, pane);
    shown.retain(|object| view.runtime.view.shows(&object.id));
    let (objects, geometry) = (shown.as_slice(), composed.geometry(pane));
    let meshes = world_mesh_lane(pane, composed.genesis.as_ref(), objects, geometry, composed.geometry_stamp())?;
    let mut lanes = SceneLanes {
        pane,
        composed: composed.clone(),
        layers: view.document.layers.clone(),
        shown: Vec::new(),
        selected,
        hovered,
        isolated: view.runtime.view.isolation_hidden_ids.clone(),
        consumed: consumed.to_vec(),
        groups,
        axes: view.axes,
        meshes,
        instances: world_instances_json(objects, geometry, view),
        fit,
        pick_targets: std::cell::OnceCell::new(),
    };
    lanes.shown = shown;
    let lanes = std::rc::Rc::new(lanes);
    SCENE_LANES.with_borrow_mut(|cache| {
        if cache.len() >= SCENE_LANE_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push(lanes.clone());
    });
    Ok(lanes)
}
//#endregion 🔖️SceneLaneCache

/// 📌️ The camera lane of a guest-framed view: the renderers keep this camera and fit it to the delivered bounds instead of
/// reframing the whole content.
fn preserving_camera(camera: &str) -> String {
    let mut value: DslValue = semio_framework_pack_json::from_json_str(camera, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| DslValue::object(Vec::new()));
    if let DslValue::Object(entries) = &mut value {
        dsl_object_upsert(entries, "projectionFrame", DslValue::String("preserveCamera".into()));
    }
    semio_framework_pack_json::to_json_string(&value)
}

/// 🌍️ One pane's world scene: its objects as the pane's composed `s.stdio.semio@v1/model` child holds them now and the
/// raw geometry of the genesis scene its stable child id names (`envelope.panes`, design §20.15) — a pane without a
/// handle renders empty, never a fabricated one.
pub fn build_world_scene_for_pane(envelope: &CadPlayView, pane: CadPaneId, surface_id: &str, active_utility: Option<&str>, options: CadDislocateOptions, terminology: Terminology, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let (scene, _, handled) = world_scene_for_pane(envelope, pane, active_utility, options, terminology, true)?;
    let surface = scene_surface(surface_id, semio_plugin::plugin_app_close_prelude::SurfaceKind::World3d, &scene, world_surface_name(pane, locale), None)?;
    bound_surface(surface, handled, pane)
}

/// 🚚️ [`build_world_scene_for_pane`] through the window's scene resources: the lanes leave the surface in pages the renderer
/// asks for, and every mesh is named by content, so the number of objects a window shows is not bounded by its UI tree and
/// an unchanged mesh is sent once.
#[allow(clippy::too_many_arguments)]
pub fn publish_world_scene_for_pane(envelope: &CadPlayView, pane: CadPaneId, surface_id: &str, active_utility: Option<&str>, options: CadDislocateOptions, terminology: Terminology, locale: Locale, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let (scene, content, handled) = world_scene_for_pane(envelope, pane, active_utility, options, terminology, false)?;
    let asked = requests.with_content_pushed(surface_id, newly_named(requests.window_id, surface_id, &content).iter().map(String::as_str));
    let pushed = WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: &asked };
    let pages = prepare_scene_pages_with_content(surface_id, scene, content, requests.window_id)?;
    let surface = scene_surface_from_pages(surface_id, semio_plugin::plugin_app_close_prelude::SurfaceKind::World3d, &pages, world_surface_name(pane, locale), None, &pushed)?;
    bound_surface(surface, handled, pane)
}

thread_local! {
    static NAMED_CONTENT: std::cell::RefCell<std::collections::HashMap<(String, String), std::collections::HashSet<String>>> = Default::default();
}

/// 🆕️ The content of `content` that the previous publication of this surface in `window` did not name; a first publication
/// and every new mesh arrive with the scene that names them, without a second turn.
fn newly_named(window: &str, surface: &str, content: &SceneContent) -> Vec<String> {
    let named: std::collections::HashSet<String> = content.references().map(str::to_string).collect();
    NAMED_CONTENT.with_borrow_mut(|held| {
        let previous = held.insert((window.to_string(), surface.to_string()), named.clone()).unwrap_or_default();
        named.difference(&previous).cloned().collect()
    })
}

fn world_surface_name(pane: CadPaneId, locale: Locale) -> &'static str {
    match pane {
        CadPaneId::Shape => semio_plugin::surface_name(locale, "Shape view", "Formansicht"),
        CadPaneId::Building => semio_plugin::surface_name(locale, "Building view", "Gebäudeansicht"),
        CadPaneId::Energy => semio_plugin::surface_name(locale, "Energy view", "Energieansicht"),
        CadPaneId::StructureClassic => semio_plugin::surface_name(locale, "Structure view", "Tragwerkansicht"),
    }
}

fn bound_surface(surface: BuiltNode, handled: bool, pane: CadPaneId) -> UiAssemblyResult<BuiltNode> {
    if handled {
        annotations::bind_handles(surface, pane)
    } else {
        Ok(surface)
    }
}

/// 🌍️ The scene of `pane` with the mesh content it names (none when `inline`) and whether its annotations have handles.
fn world_scene_for_pane(envelope: &CadPlayView, pane: CadPaneId, active_utility: Option<&str>, options: CadDislocateOptions, terminology: Terminology, inline: bool) -> UiAssemblyResult<(World3dScene, SceneContent, bool)> {
    let composed = envelope.panes.pane(pane);
    let lanes = scene_lanes(envelope, pane)?;
    let (objects, geometry) = (lanes.shown.as_slice(), composed.geometry(pane));
    let camera = camera_json(cad_pane_camera_runtime(&envelope.runtime, pane));
    let window = &envelope.runtime.view;
    let framing = window.framing(lanes.fit);
    let mut scene = World3dScene::base(
        match framing {
            Some(_) => preserving_camera(&camera),
            None => camera,
        },
        if inline { world_meshes_json_cached(pane, composed.genesis.as_ref(), objects, geometry, composed.geometry_stamp()) } else { lanes.meshes.entries.clone() },
        lanes.instances.clone(),
        world_selection_json(envelope, pane, objects, active_utility, options),
    );
    scene.references_json = world_references_json(&envelope.document, pane);
    let plane = semio_s_artifact_cad_cad_kit::cad_active_plane(&envelope.runtime, &envelope.document);
    let preview = envelope.runtime.engagement_session.as_ref().filter(|session| session.pane == pane).map(|session| preview_to_world(preview_viewport(session, terminology), &plane));
    let marks = annotations::persisted_marks(envelope, pane);
    let handled = !marks.handles.is_empty();
    scene.annotations = annotation_layer(preview.as_ref().map_or(&[][..], |preview| &preview.annotations), marks.handles.into_iter().chain(marks.annotations).chain(semio_s_artifact_cad_cad_kit::world_scene::peer_annotations(objects, &envelope.interaction.peers)).collect());
    if !plane.is_ground() {
        scene.lod_json = Some("{\"showGrid\":false,\"showLodGrid\":false}".into());
    }
    scene.engagement_preview_json = (preview.is_some() || !marks.witnesses.is_empty()).then(|| {
        let mut items = preview.map(|preview| preview.items).unwrap_or_default();
        items.extend(marks.witnesses);
        semio_framework_pack_json::to_json_string(&DslValue::Array(items))
    });
    scene.pick_targets_json = envelope
        .runtime
        .engagement_session
        .as_ref()
        .filter(|session| session.pane == pane && accepts_selection(session))
        .map(|_| lanes.pick_targets.get_or_init(|| semio_framework_pack_json::to_json_string(&DslValue::Array(pick_target_lane_items(envelope, objects, geometry, pane)))).clone());
    scene.environment_json = Some(world3d_environment_json(&envelope.runtime.sun));
    scene.fit_json = Some(match framing {
        Some((revision, bounds)) => world3d_fit_json(revision, CAD_FIT_PADDING, Some(bounds)),
        None => world3d_fit_json(lanes.fit, CAD_FIT_PADDING, None),
    });
    let (section, pick_filter) = (window.section(), window.pick_granularity());
    scene.modelling_options = (section.is_some() || pick_filter.is_some()).then(|| World3dModellingOptions { pick_filter, section, highlight: None });
    scene.domain_id = Some(CAD_INTERACTION_DOMAIN.into());
    scene.domain_granularity_id = Some(window.pick_component().unwrap_or(CAD_WORLD_PICK_GRANULARITY).into());
    let content = if inline { SceneContent::default() } else { lanes.meshes.content.clone() };
    Ok((scene, content, handled))
}
/// 🔤️ How far a text label stands off its anchor on screen, pixels.
const CAD_LABEL_OFFSET_PX: [f64; 2] = [16.0, -16.0];

fn annotation_tone(tone: Tone) -> World3dTone {
    match tone {
        Tone::Neutral => World3dTone::Neutral,
        Tone::Good => World3dTone::Success,
        Tone::Warning => World3dTone::Warning,
        Tone::Error => World3dTone::Danger,
    }
}

/// 📏️ The dimension, angle, label and snap annotations of a preview as the viewport's annotation lane; an entry the lane
/// would refuse (a zero span or arm, a blank text) is left out rather than dropping the lane.
fn annotation_layer(annotations: &[PreviewAnnotation], persisted: Vec<World3dAnnotation>) -> Option<World3dAnnotationLayer> {
    let words = |text: &[String; 2]| World3dText::new(text[0].clone(), text[1].clone());
    let items: Vec<World3dAnnotation> = annotations
        .iter()
        .enumerate()
        .map(|(index, annotation)| {
            let key = |id: &str| format!("cad-{index}-{id}");
            match annotation {
                PreviewAnnotation::Label { id, anchor, text, tone } => World3dAnnotation::leader(key(id), *anchor, CAD_LABEL_OFFSET_PX, words(text)).with_tone(annotation_tone(*tone)),
                PreviewAnnotation::Dimension { id, from, to, offset, text } => World3dAnnotation::dimension(key(id), *from, *to, *offset, words(text)),
                PreviewAnnotation::Angle { id, vertex, direction_a, direction_b, text } => World3dAnnotation::angle(key(id), *vertex, *direction_a, *direction_b, words(text)),
                PreviewAnnotation::Snap { id, position, mark, text } => {
                    let shape = match mark {
                        Mark::Dot => World3dMarkerShape::Dot,
                        Mark::Cross => World3dMarkerShape::Cross,
                        Mark::Ring => World3dMarkerShape::Ring,
                    };
                    World3dAnnotation::Marker(World3dMarker { id: key(id), position: *position, shape, axis: None, text: words(text), tone: World3dTone::Primary, color: None })
                }
            }
        })
        .chain(persisted)
        .filter(|annotation| annotation.validate().is_ok())
        .take(WORLD3D_ANNOTATIONS_MAX)
        .collect();
    (!items.is_empty()).then(|| World3dAnnotationLayer::new(items))
}
//#endregion 🔖️WorldScene

//#region 🔖️Engagement
fn cad_action(action: &str, args: Option<DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: CAD_PLAY_APP_ID.into(), action: action.into(), args }
}

pub fn cad_window_engagement(runtime: &CadPlayRuntime, selected_count: usize, pane: CadPaneId, labels: &CadLabels, terminology: Terminology, locale: Locale) -> WindowEngagement {
    let model_definition_id = pane.model_definition_id();
    let pane_session = runtime.engagement_session.as_ref().filter(|session| session.pane == pane);
    let session_active = pane_session.is_some();
    let values = pane_session.map(offered_values).unwrap_or_default();
    let mut possible_engagements: Vec<WindowEngagementPossible> = if let Some(session) = pane_session {
        keyed_transitions(session)
            .into_iter()
            .map(|transition| WindowEngagementPossible {
                id: transition.event_kind.clone(),
                label: transition.label.resolve(terminology, locale).to_string(),
                shortcut: line::shortcut(&transition.key),
                detail: Some(transition.key),
                action: Some(cad_action("engagementPossibleSelect", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string())), ("possibleId".to_string(), DslValue::String(transition.event_kind))])))),
            })
            .collect()
    } else {
        presented_model_definition_ids(model_definition_id)
            .into_iter()
            .flat_map(list_interactions_for_model_definition)
            .map(|entry| WindowEngagementPossible {
                id: entry.id.clone(),
                label: entry.label.resolve(terminology, locale).to_string(),
                detail: Some(entry.key.clone()),
                shortcut: None,
                action: Some(cad_action("engagementPossibleSelect", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string())), ("possibleId".to_string(), DslValue::String(entry.id.clone()))])))),
            })
            .collect()
    };
    if values.len() > 1 {
        possible_engagements.extend([("value.previous", "↑", "arrowup", "Previous value", "Vorheriger Wert"), ("value.next", "↓", "arrowdown", "Next value", "Nächster Wert")].map(|(id, key, chord, english, german)| WindowEngagementPossible {
            id: id.into(),
            label: semio_ui_locale::LocalizedLabel::native(english, german).resolve(terminology, locale).to_string(),
            shortcut: Some(chord.into()),
            detail: Some(key.into()),
            action: Some(cad_action("engagementPossibleSelect", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string())), ("possibleId".to_string(), DslValue::String(id.into()))])))),
        }));
    }
    let value_rows: Vec<WindowEngagementOption> = values
        .iter()
        .map(|value| WindowEngagementOption {
            id: format!("cad-value-{}", value.event),
            label: Some(value.text(terminology, locale)),
            icon_id: None,
            pressed: Some(value.marked),
            disabled: None,
            action: Some(cad_action("engagementPossibleSelect", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string())), ("possibleId".to_string(), DslValue::String(format!("value.mark:{}", value.event)))])))),
        })
        .collect();
    let report = pane_session.and_then(semio_s_artifact_cad_cad_interaction::step_refusal).map(CadStep::Refused).or_else(|| CadStep::parse(&runtime.engagement_step).filter(|step| *step != CadStep::Idle));
    let words = report.as_ref().map(|step| step.words(labels, terminology, locale));
    let complaint = report.as_ref().filter(|step| step.is_complaint()).and(words.as_ref()).map(|words| format!("✗ {words}"));
    let response = words.map(|words| WindowEngagementStatus { id: if complaint.is_some() { "engagement-result" } else { "cad-response" }.into(), text: complaint.clone().unwrap_or(words) });
    let picked = pane_session.and_then(tool_pick).map(|(_, picked)| WindowEngagementStatus { id: "cad-picked".into(), text: format!("{}: {}", labels.picked.as_str(), picked.len()) });
    let key_hints = pane_session.map(|_| WindowEngagementStatus { id: "cad-keys".into(), text: possible_engagements.iter().filter_map(|possible| Some(format!("{} {}", line::key_caps(possible.detail.as_deref()?), possible.label))).collect::<Vec<_>>().join(" · ") }).filter(|hint| !hint.text.is_empty());
    let step_text = pane_session.map_or_else(|| CadStep::parse(&runtime.engagement_step).unwrap_or(CadStep::Idle).words(labels, terminology, locale), |session| state_prompt(session, terminology, locale));
    WindowEngagement {
        session_active: Some(session_active),
        options: (!value_rows.is_empty()).then_some(value_rows),
        input: Some(WindowEngagementInput {
            id: Some("engagement-input".into()),
            value: Some(runtime.engagement_input.clone()),
            placeholder: Some(labels.action_placeholder.into()),
            disabled: None,
            on_change: Some(cad_action("engagementInput", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string()))])))),
            on_submit: Some(cad_action("engagementSubmit", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string()))])))),
            on_repeat_last: Some(cad_action("engagementRepeatLast", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string()))])))),
            on_abort: Some(cad_action("engagementAbort", Some(DslValue::object([("pane".to_string(), DslValue::String(cad_pane_suffix(pane).to_string()))])))),
        }),
        control: None,
        controls: Some(vec![catalogue::cad_window_catalogue_state(pane_session.map(|session| session.interaction_id.as_str()), selected_count, terminology, locale)]),
        status: Some(
            (!session_active)
                .then(|| WindowEngagementStatus { id: "cad-status".into(), text: format!("{selected_count} {}", labels.selected.as_str()) })
                .into_iter()
            .chain([WindowEngagementStatus { id: "engagement-step".into(), text: format!("{}: {step_text}", labels.step.as_str()) }])
            .chain(response)
            .chain(picked)
            .chain(pane_session.and_then(|session| ignored_hint(session, locale)).map(|text| WindowEngagementStatus { id: "cad-ignored".into(), text }))
            .chain(pane_session.and_then(|session| computing_text(session, locale)).map(|text| WindowEngagementStatus { id: "cad-computing".into(), text }))
            .chain(pane_session.into_iter().flat_map(|session| readout_rows(session, terminology, locale)).map(|row| {
                let mark = match row.tone {
                    Tone::Neutral => "",
                    Tone::Good => "✓ ",
                    Tone::Warning => "! ",
                    Tone::Error => "✗ ",
                };
                WindowEngagementStatus { id: format!("cad-readout-{}", row.id), text: format!("{mark}{}: {}", row.label, row.value) }
            }))
            .chain(key_hints)
            .collect(),
        ),
        possible_engagements: Some(possible_engagements),
        requested_utility: None,
    }
}
//#endregion 🔖️Engagement

//#region 🫧️WindowTransientOwners
/// 🫧️ The engagement-transient owner of every CAD world window kind (design §17.4), with its registration and the
/// per-window read and write of the window's engagement transient.
pub mod window_transient {
    use semio_s_artifact_cad_cad_transient::{CadWorldWindowTransient, CadWorldWindowTransientMutation};
    use crate::{windows::building, windows::energy, windows::shape, windows::structure_classic};

    semio_plugin::window_transient_registry! {
        state: CadWorldWindowTransient,
        mutation: CadWorldWindowTransientMutation,
        windows: {
            CadShapeWindowTransientOwner => shape::WINDOW_KIND_ID,
            CadBuildingWindowTransientOwner => building::WINDOW_KIND_ID,
            CadEnergyWindowTransientOwner => energy::WINDOW_KIND_ID,
            CadStructureClassicWindowTransientOwner => structure_classic::WINDOW_KIND_ID,
        },
    }
}
//#endregion 🫧️WindowTransientOwners

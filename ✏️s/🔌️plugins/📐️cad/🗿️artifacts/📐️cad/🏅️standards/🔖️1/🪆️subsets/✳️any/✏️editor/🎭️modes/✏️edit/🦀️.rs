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
}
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
use semio_s_artifact_cad_cad_interaction::{accepts_selection, line, keyed_transitions, list_interactions_for_model_definition, offered_values, preview_viewport, readout_rows, state_prompt, tool_pick, Mark, PreviewAnnotation, Tone};
use semio_s_artifact_cad_cad_picking as picking;
use semio_s_artifact_cad_cad_typology::{presented_model_definition_ids, resolve_typology_style};
use crate::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::{object_name, CadLabels};
use semio_s_artifact_cad_cad_kit::{cad_pane_camera_runtime, cad_pane_suffix, camera_json, CadPlayRuntime, CadPlayView, CadStep, CAD_DISLOCATE_UTILITY_ID, CAD_FALLBACK_MESH_KIND, CAD_INTERACTION_DOMAIN, CAD_PLAY_APP_ID};
use semio_s_artifact_cad_cad_model::{geometry::CadGeometry, geometry::CadObject};
use semio_s_artifact_cad_cad_model::{snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CadWorkingScene};
use semio_framework_value::DslValue;
use semio_plugin::scene_surface;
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
    semio_s_artifact_cad_cad_kit::world_scene::instances(objects, geometry, |object| object_name(object, view.axes), |object| resolve_typology_style(&object.typology).color, |object| view.interaction.is_selected(&object.id), |object| instance_is_component_hovered(view, &object.id), picking::WORLD_LOCKED_OPACITY_SCALE)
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
/// 🗄️ The pane's mesh lane, remembered per genesis geometry and tessellated object set. `world_meshes_json`
/// re-tessellates every kernel-backed object from the host snapshot on EVERY render — and a hover
/// renders all four panes (the four scenes share one interaction domain), so one pointer move cost
/// four full re-tessellations of the Concrete Forest (≈40–80 ms per pane inside the guest) for a
/// lane whose bytes had not changed. The lane is a function of two things only: the pane's raw geometry, which lives in
/// the immutable genesis `Arc<CadWorkingScene>` its stable child id names (`crate::cad_bundled_pane_scene`), and the
/// object fields the tessellation reads, which live in the composed child and change with every child-lane edit. The
/// entry therefore holds a `Weak` to the genesis allocation — an `Arc` allocation is not freed while a `Weak` points at
/// it, so its address cannot be reused by a later scene and a stale hit is impossible; a pane without a genesis scene
/// has no raw geometry and is keyed by `None` — plus a digest of every object field the tessellation reads.
struct MeshLaneCacheEntry {
    pane: CadPaneId,
    genesis: Option<std::sync::Weak<CadWorkingScene>>,
    objects_digest: u64,
    json: String,
}

/// 🗄️ Four panes, each with the object set it shows plus the one it just left (an edit changes the digest and the old
/// lane may still be rendered once by a lagging refresh).
const MESH_LANE_CACHE_CAPACITY: usize = 8;

static MESH_LANE_CACHE: std::sync::Mutex<Vec<MeshLaneCacheEntry>> = std::sync::Mutex::new(Vec::new());

/// 🔏️ Every object field `object_mesh_data` reads (plus visibility, which decides membership).
fn mesh_lane_objects_digest(objects: &[CadObject]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for object in objects {
        object.id.hash(&mut hasher);
        object.visible.hash(&mut hasher);
        object.typology.hash(&mut hasher);
        object.mesh_url.hash(&mut hasher);
        object.solid_handle.hash(&mut hasher);
        object.extent.map(|extent| extent.map(f64::to_bits)).hash(&mut hasher);
        for primitive in &object.primitives {
            primitive.slot.hash(&mut hasher);
            primitive.primitive_id.hash(&mut hasher);
            primitive.kind.hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// 🗄️ `world_meshes_json` behind the cache, for the pane composed over `genesis`. A pane with no objects renders the
/// fallback roster directly (it is one built-in mesh and never worth an entry).
pub fn world_meshes_json_cached(pane: CadPaneId, genesis: Option<&std::sync::Arc<CadWorkingScene>>, objects: &[CadObject], geometry: Option<&CadGeometry>) -> String {
    if objects.is_empty() {
        return world_meshes_json(objects, geometry);
    }
    let objects_digest = mesh_lane_objects_digest(objects);
    let same_genesis = |entry: &MeshLaneCacheEntry| match (&entry.genesis, genesis) {
        (Some(held), Some(scene)) => std::ptr::eq(held.as_ptr(), std::sync::Arc::as_ptr(scene)),
        (None, None) => true,
        _ => false,
    };
    if let Ok(cache) = MESH_LANE_CACHE.lock() {
        if let Some(entry) = cache.iter().find(|entry| entry.pane == pane && entry.objects_digest == objects_digest && same_genesis(entry)) {
            return entry.json.clone();
        }
    }
    let json = world_meshes_json(objects, geometry);
    if let Ok(mut cache) = MESH_LANE_CACHE.lock() {
        cache.retain(|entry| entry.pane != pane || entry.genesis.as_ref().is_none_or(|scene| scene.strong_count() > 0));
        if cache.len() >= MESH_LANE_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push(MeshLaneCacheEntry { pane, genesis: genesis.map(std::sync::Arc::downgrade), objects_digest, json: json.clone() });
    }
    json
}
//#endregion 🔖️MeshLaneCache

/// 🎯️ Document identity for the pane's auto-fit: the host frames the content once per revision and
/// never takes a user-moved camera back, so this must follow the DOCUMENT (which example is open and
/// which objects its pane holds), not the object poses a transform edits.
pub fn world_fit_revision(document: &CadSnapshot, pane: CadPaneId, objects: &[CadObject]) -> u32 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    document.id.hash(&mut hasher);
    pane.model_definition_id().hash(&mut hasher);
    for object in objects {
        object.id.hash(&mut hasher);
    }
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

/// 🕹️ The scene's selection lane: the `"cad"` domain's selected/hovered ids RESTRICTED TO THIS PANE's
/// objects, plus the dislocate gumball and engagement flags. The four panes share one domain, but
/// `World3dHost` reads the lane's `hoveredId` as "the target THIS pane is publishing" (its
/// background click re-picks it instead of clearing), so a hover that lives in another pane must not
/// leak into this one's lane.
pub fn world_selection_json(view: &CadPlayView, pane: CadPaneId, objects: &[CadObject], active_utility: Option<&str>, options: CadDislocateOptions) -> String {
    let runtime = &view.runtime;
    let owned = |id: &String| objects.iter().any(|object| &object.id == id);
    let ids: Vec<String> = view.interaction.ids.iter().filter(|id| owned(id)).cloned().collect();
    let hovered = view.interaction.hovered_ids.iter().find(|id| owned(id)).map(String::as_str);
    let mut value: DslValue = semio_framework_pack_json::from_json_str(&world3d_selection_json("rectangle", &ids, hovered), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| DslValue::object(Vec::new()));
    if let DslValue::Object(entries) = &mut value {
        let mut gumball_objects = Vec::new();
        if active_utility == Some(CAD_DISLOCATE_UTILITY_ID) {
            if options.move_enabled || options.rotate_enabled {
                gumball_objects.extend(ids.iter().filter_map(|id| objects.iter().find(|object| object.id == *id && object.visible && !object.locked)));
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
        dsl_object_upsert(entries, "showEdges", DslValue::Bool(true));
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

/// 🧲️ How many pick-target preview items one pane may publish per frame. The `engagementPreview`
/// lane is a bounded scene payload, and a Concrete-Forest pane offers thousands of kernel targets,
/// so the overlay is capped and the coarsest kinds (object → face → edge → vertex, the pick
/// generality order both hosts sort by) are kept first.
pub const CAD_PICK_OVERLAY_ITEM_BUDGET: usize = 192;

/// 🧲️ The geometry pick overlay as `engagementPreview` items — the wire-level equivalent of React's
/// `SpatialPickGeometryLayer`, which has no counterpart on the OS-shell path on either target.
/// Vertex targets become preview `point`s, every other kind becomes `segment`s along the entity's
/// own straight edges (a face/solid therefore draws as its wireframe, exactly as React does).
pub fn pick_target_preview_items(objects: &[CadObject], geometry: Option<&CadGeometry>, pane: CadPaneId) -> Vec<DslValue> {
    let Some(geometry) = geometry else { return Vec::new() };
    let model_definition_id = pane.model_definition_id();
    let targets = picking::create_spatial_pick_targets(objects, Some(geometry), Some(model_definition_id));
    let targets = picking::filter_spatial_pick_targets_for_active_view(targets, Some(model_definition_id));
    let visibility = picking::spatial_scene_kind_toggles_for_model_definition(Some(model_definition_id), &picking::default_spatial_primitive_toggles());
    let mut targets = picking::filter_spatial_pick_targets_for_visibility(targets, visibility);
    let flags = |entity_id: &str| picking::resolve_spatial_entity_flags(objects, geometry, model_definition_id, entity_id);
    targets = picking::filter_spatial_pick_targets_for_entity_flags(targets, &flags);
    targets.sort_by_key(|target| target.kind.generality());
    let buckets = picking::geometry_buckets(geometry);
    let mut items: Vec<DslValue> = Vec::new();
    for target in targets {
        if items.len() >= CAD_PICK_OVERLAY_ITEM_BUDGET {
            break;
        }
        let role = DslValue::String(picking::spatial_pick_target_key(&target));
        if target.kind == picking::SpatialPickTargetKind::Vertex {
            items.push(DslValue::object([("kind".to_string(), DslValue::String("point".into())), ("role".to_string(), role), ("position".to_string(), f64_array_value(&target.point))]));
            continue;
        }
        let Some(geometry_kind) = picking::pick_target_primitive_kind(&target) else {
            items.push(DslValue::object([("kind".to_string(), DslValue::String("point".into())), ("role".to_string(), role), ("position".to_string(), f64_array_value(&target.point))]));
            continue;
        };
        for (from, to) in buckets.entity_wire_segments(geometry_kind, &target.id) {
            if items.len() >= CAD_PICK_OVERLAY_ITEM_BUDGET {
                break;
            }
            items.push(DslValue::object([("kind".to_string(), DslValue::String("segment".into())), ("role".to_string(), role.clone()), ("from".to_string(), f64_array_value(&from)), ("to".to_string(), f64_array_value(&to))]));
        }
    }
    items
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

/// 🧲️ The `pickTargets` lane — the HIT-TESTABLE half of the geometry pick overlay.
///
/// ⚖️ `engagementPreview` (packet W2f) paints the overlay; this lane is what a renderer raycasts, so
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

/// 🌍️ One pane's world scene: its objects as the pane's composed `s.stdio.semio@v1/model` child holds them now and the
/// raw geometry of the genesis scene its stable child id names (`envelope.panes`, design §20.15) — a pane without a
/// handle renders empty, never a fabricated one.
pub fn build_world_scene_for_pane(envelope: &CadPlayView, pane: CadPaneId, surface_id: &str, active_utility: Option<&str>, options: CadDislocateOptions, terminology: Terminology, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let composed = envelope.panes.pane(pane);
    let (objects, geometry) = (composed.objects.as_slice(), composed.geometry(pane));
    let mut scene = World3dScene::base(
        camera_json(cad_pane_camera_runtime(&envelope.runtime, pane)),
        world_meshes_json_cached(pane, composed.genesis.as_ref(), objects, geometry),
        world_instances_json(objects, geometry, envelope),
        world_selection_json(envelope, pane, objects, active_utility, options),
    );
    scene.references_json = world_references_json(&envelope.document, pane);
    let preview = envelope.runtime.engagement_session.as_ref().filter(|session| session.pane == pane).map(|session| (session, preview_viewport(session, terminology)));
    scene.annotations = preview.as_ref().and_then(|(_, preview)| annotation_layer(&preview.annotations));
    scene.engagement_preview_json = preview.map(|(session, preview)| {
        let mut items = preview.items;
        if accepts_selection(session) {
            items.extend(pick_target_preview_items(objects, geometry, pane));
        }
        semio_framework_pack_json::to_json_string(&DslValue::Array(items))
    });
    scene.pick_targets_json = envelope
        .runtime
        .engagement_session
        .as_ref()
        .filter(|session| session.pane == pane && accepts_selection(session))
        .map(|_| semio_framework_pack_json::to_json_string(&DslValue::Array(pick_target_lane_items(envelope, objects, geometry, pane))));
    scene.environment_json = Some(world3d_environment_json(&envelope.runtime.sun));
    scene.fit_json = Some(world3d_fit_json(world_fit_revision(&envelope.document, pane, objects), CAD_FIT_PADDING, None));
    scene.domain_id = Some(CAD_INTERACTION_DOMAIN.into());
    scene.domain_granularity_id = Some(CAD_WORLD_PICK_GRANULARITY.into());
    let name = match pane {
        CadPaneId::Shape => semio_plugin::surface_name(locale, "Shape view", "Formansicht"),
        CadPaneId::Building => semio_plugin::surface_name(locale, "Building view", "Gebäudeansicht"),
        CadPaneId::Energy => semio_plugin::surface_name(locale, "Energy view", "Energieansicht"),
        CadPaneId::StructureClassic => semio_plugin::surface_name(locale, "Structure view", "Tragwerkansicht"),
    };
    scene_surface(surface_id, semio_plugin::plugin_app_close_prelude::SurfaceKind::World3d, &scene, name, None)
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
fn annotation_layer(annotations: &[PreviewAnnotation]) -> Option<World3dAnnotationLayer> {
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
                    World3dAnnotation::Marker(World3dMarker { id: key(id), position: *position, shape, axis: None, text: words(text), tone: World3dTone::Primary })
                }
            }
        })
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
    let complaint = pane_session.and_then(|_| CadStep::parse(&runtime.engagement_step)).filter(|step| matches!(step, CadStep::Ambiguous(_) | CadStep::Unknown(_))).map(|step| step.words(labels, terminology, locale));
    let key_hints = pane_session.map(|_| WindowEngagementStatus { id: "cad-keys".into(), text: possible_engagements.iter().filter_map(|possible| Some(format!("{} {}", line::key_caps(possible.detail.as_deref()?), possible.label))).collect::<Vec<_>>().join(" · ") }).filter(|hint| !hint.text.is_empty());
    let step_text = pane_session.map_or_else(|| CadStep::parse(&runtime.engagement_step).map_or_else(|| runtime.engagement_step.clone(), |step| step.words(labels, terminology, locale)), |session| state_prompt(session, terminology, locale));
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
        controls: None,
        status: Some(
            [
                WindowEngagementStatus { id: "cad-status".into(), text: format!("{selected_count} {}", labels.selected.as_str()) },
                WindowEngagementStatus { id: "engagement-step".into(), text: format!("{}: {step_text}", labels.step.as_str()) },
                WindowEngagementStatus { id: if complaint.is_some() { "engagement-result" } else { "cad-response" }.into(), text: complaint.or_else(|| runtime.engagement_session.as_ref().and_then(|session| session.last_response.clone())).unwrap_or_else(|| labels.ok.into()) },
            ]
            .into_iter()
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

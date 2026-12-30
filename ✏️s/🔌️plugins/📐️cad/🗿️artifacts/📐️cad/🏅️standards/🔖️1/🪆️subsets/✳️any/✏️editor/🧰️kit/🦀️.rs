//! 🧰️ CAD editor kit: the play runtime and view, the dispatch context, the shared object/engagement helpers and the
//! ui-value plumbing every command, mode and panel builds on.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod cad {
        #[path = "../🗣️terminology/🦀️.rs"]
        pub mod terminology;
    }
}
#[path = "../🔧️config-store-preparation/🦀️.rs"]
pub mod config_store_preparation;
#[path = "../🗄️artifact-store-preparation/🦀️.rs"]
pub mod artifact_store_preparation;
#[path = "../📣️fault-notices/🦀️.rs"]
pub mod fault_notices;
//#endregion 🧩️Modules

use semio_s_artifact_cad_cad_model::{snapshot::CadCamera, snapshot::CadNode, snapshot::CadPaneId, snapshot::CadSnapshot, geometry::CAD_OBJECT_PSET, geometry::CAD_PRIMITIVE_PSET, geometry::CadObject, geometry::CadObjectName, geometry::CadStyling, geometry::cad_presented_objects, snapshot::cad_color, snapshot::cad_material, geometry::cad_object_from_model_element, geometry::model_element_from_cad_object, geometry::objects_from_model_snapshot};
pub use semio_s_artifact_cad_cad_play::{cad_unreadable_child, world_scene, CadComposedPane, CadComposedPanes, CadPaneFault};
use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation, CadDislocateOptions, CadWindowView, SetEdit, cad_sun_config_to_world};
use semio_s_artifact_cad_cad_interaction::{self, CadEngagementScratch, apply_event, can_commit, keyed_transitions, resolve_interaction_key, start_session};
use semio_s_artifact_cad_cad_transform::{CadPaneModels, CadToolEntry, CadToolLeaf, CadTransformRecord};
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_s_artifact_cad_cad_io::{CadSolidExport, export_styled_solids_as};
use semio_s_artifact_cad_cad_inferences::{CAD_MODEL_DEFINITION_BUILDING, CAD_MODEL_DEFINITION_ENERGY, CAD_MODEL_DEFINITION_SHAPE, CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC, cad_brep_kernel, cad_camera_projection_config, ensure_object_solid_handle, next_cad_id};
use semio_s_artifact_stdio_semio_model::{schema::mutations::SemioModelMutation, schema::mutations::remove_element::RemoveElement, schema::mutations::set_element::SetElement, schema::snapshot::{Property, PropertySet, PsetValue, SemioModelElement, SemioModelSnapshot}};
use semio_framework::kernel::Effect;
use semio_plugin::{ActionArgDef, CommandDefinition, ActionDescriptor, ActionKind, ChildContentView, ConfigView, Fault, MediaClass, MediaForm, MediaType, PluginAssemblyError, UiText, UiValue, ViewModel, WorldSunConfig, tree_item as framework_tree_item, tree_item_with_action, world3d_camera_projection_json};
use semio_ui_locale::{Label, Locale, LocalizedLabel, Terminology};
use semio_framework_3d_brep_engine::{Brep, GeometryHandle};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::HashMap;
use semio_s_artifact_cad_cad_interaction as interaction;
use semio_s_artifact_cad_cad_typology::presented_model_definition_ids;

//#region 🔖️Constants
pub const CAD_PLAY_APP_ID: &str = "cad-play";
pub const CAD_PLAY_CONTROLLER_ID: &str = "cad-play";
pub const CAD_DISLOCATE_UTILITY_ID: &str = "dislocate";
pub const CAD_FALLBACK_MESH_KIND: &str = "box";
pub struct CadTypologyEntry {
    pub typology: &'static str,
    pub icon: &'static str,
    pub model_definition_id: &'static str,
}
pub const TYPOLOGY_CATALOG: &[CadTypologyEntry] = &[
    CadTypologyEntry { typology: "spatial.shape.primitive.box", icon: "box", model_definition_id: CAD_MODEL_DEFINITION_SHAPE },
    CadTypologyEntry { typology: "building.building.slab", icon: "square", model_definition_id: CAD_MODEL_DEFINITION_BUILDING },
    CadTypologyEntry { typology: "building.building.column", icon: "columns", model_definition_id: CAD_MODEL_DEFINITION_BUILDING },
    CadTypologyEntry { typology: "building.building.beam", icon: "minus", model_definition_id: CAD_MODEL_DEFINITION_BUILDING },
    CadTypologyEntry { typology: "building.building.wall", icon: "panel-top", model_definition_id: CAD_MODEL_DEFINITION_BUILDING },
    CadTypologyEntry { typology: "energy.energy.externalwall", icon: "panel-top", model_definition_id: CAD_MODEL_DEFINITION_ENERGY },
    CadTypologyEntry { typology: "structure.structure.onewayreinforcedconcreteslab", icon: "square", model_definition_id: CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC },
    CadTypologyEntry { typology: "structure.structure.reinforcedconcretecolumn", icon: "columns", model_definition_id: CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC },
];
pub struct CadTransformationSpec {
    pub id: &'static str,
    pub source_model_definition_id: &'static str,
    pub target_model_definition_id: &'static str,
    pub mode: TransformationMode,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformationMode {
    DeriveFromGeometry,
    FromBuilding,
    TypologyFallback,
}
pub const CAD_TRANSFORMATION_SPECS: &[CadTransformationSpec] = &[
    CadTransformationSpec { id: "from_geometry", source_model_definition_id: CAD_MODEL_DEFINITION_SHAPE, target_model_definition_id: CAD_MODEL_DEFINITION_ENERGY, mode: TransformationMode::DeriveFromGeometry },
    CadTransformationSpec { id: "from_building", source_model_definition_id: CAD_MODEL_DEFINITION_BUILDING, target_model_definition_id: CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC, mode: TransformationMode::FromBuilding },
    CadTransformationSpec { id: "classic", source_model_definition_id: CAD_MODEL_DEFINITION_BUILDING, target_model_definition_id: CAD_MODEL_DEFINITION_STRUCTURE_CLASSIC, mode: TransformationMode::TypologyFallback },
];
//#endregion 🔖️Constants
//#region 🔖️Runtime
/// 🕹️ `"cad"` — the single FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM interaction domain this app
/// declares (granularities object/vertex/edge/face, `HierarchyProvider::Flat`).
pub const CAD_INTERACTION_DOMAIN: &str = "cad";
/// 🕹️ Owned snapshot of the framework's `"cad"` domain — `InteractionView::selection` plus the
/// `"pointer"` hover — read once per dispatch by `ArtifactApp::handle` (threaded through
/// `CadDispatchCtx` to every command handler) and once per render by
/// `ArtifactApp::render_with_request_context` (threaded through [`CadPlayView`] to the world scene,
/// the engagement HUD, the inspection panel and the document tree). Decouples both from
/// `semio_plugin::app::InteractionView` itself — whose fields are `pub(crate)` to that
/// crate, so this crate's own tests cannot construct one — tests build this plain, cad-owned struct
/// directly instead (see `🎮️commands/🔄️transform`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CadInteractionSnapshot {
    pub granularity: String,
    pub ids: Vec<String>,
    pub anchor_id: Option<String>,
    pub hovered_ids: Vec<String>,
    /// 👥️ What the other people working on the document select and point at.
    pub peers: Vec<semio_s_artifact_cad_cad_play::world_scene::CadPeer>,
}
impl CadInteractionSnapshot {
    /// 🐁️ The hover channel `World3dHost` publishes instance hover on (`world3dHoverActionArgs`).
    pub const POINTER_CHANNEL: &'static str = "pointer";

    pub fn from_interaction(interaction: &semio_plugin::app::InteractionView<'_>) -> Self {
        let selection = interaction.selection(CAD_INTERACTION_DOMAIN);
        Self {
            granularity: selection.granularity.clone(),
            ids: selection.ids.clone(),
            anchor_id: selection.anchor_id.clone(),
            hovered_ids: interaction.hover(CAD_INTERACTION_DOMAIN, Self::POINTER_CHANNEL).ids.clone(),
            peers: semio_s_artifact_cad_cad_play::world_scene::peers(interaction, CAD_INTERACTION_DOMAIN),
        }
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.ids.iter().any(|selected| selected == id)
    }

    pub fn is_hovered(&self, id: &str) -> bool {
        self.hovered_ids.iter().any(|hovered| hovered == id)
    }
}
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadPlayRuntime {
    /// 👁️ Document-tree node selection — app-owned (not a mesh-geometry granularity).
    #[value(default)]
    pub selected_node_ids: Vec<String>,
    /// 🧭️ The construction plane of the addressed window; empty is the ground plane.
    #[value(default)]
    pub active_plane_id: String,
    /// 🐁️ Hovered reference-overlay id — app-owned, distinct from the framework `"cad"` domain hover.
    #[value(default)]
    pub hovered_reference_id: Option<String>,
    #[value(default)]
    pub engagement_input: String,
    #[value(default)]
    pub engagement_step: String,
    #[value(default)]
    pub active_example_id: Option<String>,
    #[value(default)]
    pub selected_reference_model_definition_id: Option<String>,
    #[value(default)]
    pub selected_reference_id: Option<String>,
    #[value(default)]
    pub engagement_pane: Option<String>,
    #[value(default)]
    pub engagement_session: Option<CadEngagementScratch>,
    #[value(default)]
    pub last_finalized_interaction_id: Option<String>,
    #[value(default)]
    pub sun: WorldSunConfig,
    /// 🎥️ Per-pane camera pose — session-only view state (never a VCS-tracked document field): see
    /// `"setCamera"`/`"setProjection"`/`"setProjectionParam"` in `handle_action` below.
    #[value(default)]
    pub camera: CadCamera,
    #[value(default)]
    pub camera_building: CadCamera,
    #[value(default)]
    pub camera_energy: CadCamera,
    #[value(default)]
    pub camera_structure_classic: CadCamera,
    #[value(default)]
    pub dislocate_options_by_window_id: HashMap<String, CadDislocateOptions>,
    /// 👁️ The addressed window's local view state.
    #[value(default)]
    pub view: CadWindowView,
    /// 🧯️ What this dispatch has to tell the user at once, besides the HUD; never stored.
    #[value(skip)]
    pub notice: Option<CadStep>,
}
impl Default for CadPlayRuntime {
    fn default() -> Self {
        Self {
            selected_node_ids: Vec::new(),
            active_plane_id: String::new(),
            hovered_reference_id: None,
            engagement_input: String::new(),
            engagement_step: "Idle".into(),
            active_example_id: None,
            selected_reference_model_definition_id: None,
            selected_reference_id: None,
            engagement_pane: None,
            engagement_session: None,
            last_finalized_interaction_id: None,
            sun: WorldSunConfig::default(),
            camera: CadCamera::default(),
            camera_building: CadCamera::default(),
            camera_energy: CadCamera::default(),
            camera_structure_classic: CadCamera::default(),
            dislocate_options_by_window_id: HashMap::new(),
            view: CadWindowView::default(),
            notice: None,
        }
    }
}
impl CadPlayRuntime {
    /// 🪟️ Reads the Dislocate handle configuration for one window instance without sharing it with siblings.
    pub fn dislocate_options(&self, window_id: &str) -> CadDislocateOptions {
        self.dislocate_options_by_window_id.get(window_id).copied().unwrap_or_default()
    }
}
/// 🔁️ Encodes any `ToValue` type to its JSON-text wire form via `protocol::json` — the window transient's
/// `engagement_session_json` carries real JSON text (not a `DslValue`, which never touches the wire directly).
fn json_string_of(value: &impl semio_framework_value::ToValue) -> String {
    semio_framework_pack_json::to_json_string(value)
}
/// 🔁️ The `json_string_of` inverse: parses JSON text straight into `T` via `protocol::json`.
/// `None` on either a JSON syntax error or a shape mismatch — callers already treat a
/// missing/invalid persisted session as "no session".
fn json_string_to<T: semio_framework_value::FromValue>(json: &str) -> Option<T> {
    semio_framework_pack_json::from_json_str::<T>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}
/// 📏️ The sessions of the four windows, each before and after its latest step.
const SESSION_CACHE_CAPACITY: usize = 8;

thread_local! {
    static SESSIONS: std::cell::RefCell<Vec<(String, std::sync::Arc<CadEngagementScratch>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static SESSIONS_DECODED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SESSIONS_ENCODED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ How many whole engagement sessions this thread decoded and encoded.
pub fn cad_session_codec_counts() -> (usize, usize) {
    (SESSIONS_DECODED.get(), SESSIONS_ENCODED.get())
}

/// 🗄️ The session `json` persists, decoded once per distinct text.
fn decoded_session(json: &str) -> Option<std::sync::Arc<CadEngagementScratch>> {
    if let Some(session) = SESSIONS.with_borrow(|cache| cache.iter().find(|(held, _)| held == json).map(|(_, session)| session.clone())) {
        return Some(session);
    }
    let session = std::sync::Arc::new(json_string_to::<CadEngagementScratch>(json)?);
    SESSIONS_DECODED.set(SESSIONS_DECODED.get() + 1);
    SESSIONS.with_borrow_mut(|cache| {
        if cache.len() >= SESSION_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push((json.to_string(), session.clone()));
    });
    Some(session)
}

fn encoded_session(session: &CadEngagementScratch) -> String {
    SESSIONS_ENCODED.set(SESSIONS_ENCODED.get() + 1);
    json_string_of(session)
}

/// 🖱️ The context entries pointer moves changed since the session was persisted whole: what each holds now and which left.
fn pointer_patch(base: &CadEngagementScratch, live: &CadEngagementScratch) -> Option<String> {
    use semio_framework_value::DslValue;
    let mut set: Vec<(String, DslValue)> = live.context.iter().filter(|(key, value)| base.context.get(key.as_str()) != Some(*value)).map(|(key, value)| (key.clone(), value.clone())).collect();
    let mut removed: Vec<String> = base.context.keys().filter(|key| !live.context.contains_key(key.as_str())).cloned().collect();
    if set.is_empty() && removed.is_empty() {
        return None;
    }
    set.sort_by(|a, b| a.0.cmp(&b.0));
    removed.sort_unstable();
    Some(json_string_of(&DslValue::object([("set".to_string(), DslValue::object(set)), ("removed".to_string(), DslValue::Array(removed.into_iter().map(DslValue::String).collect()))])))
}

/// 🪡️ The persisted session with the pointer's later context entries laid over it.
fn live_session(transient: &CadWorldWindowTransient) -> Option<CadEngagementScratch> {
    use semio_framework_value::DslValue;
    let mut session = (*decoded_session(transient.engagement_session_json.as_deref()?)?).clone();
    if let Some(patch) = transient.engagement_pointer_json.as_deref().and_then(json_string_to::<DslValue>) {
        for key in patch.get("removed").and_then(DslValue::as_array).into_iter().flatten().filter_map(DslValue::as_str) {
            session.context.0.remove(key);
        }
        if let Some(DslValue::Object(set)) = patch.get("set") {
            session.context.0.extend(set.iter().map(|(key, value)| (key.clone(), value.clone())));
        }
    }
    Some(session)
}

/// 🔀️ Unpacks artifact-wide `CadConfig` and the addressed window's engagement transient (design §17.4) into the
/// ergonomic runtime scratch record. Exact window-owned camera, sun, and Dislocate state is overlaid by `runtime_of`.
pub fn cad_runtime_from(cfg: &CadConfig, transient: &CadWorldWindowTransient) -> CadPlayRuntime {
    CadPlayRuntime {
        selected_node_ids: cfg.selected_node_ids.clone(),
        active_plane_id: String::new(),
        hovered_reference_id: cfg.hovered_reference_id.clone(),
        engagement_input: transient.engagement_input.clone(),
        engagement_step: transient.engagement_step.clone(),
        active_example_id: cfg.active_example_id.clone(),
        selected_reference_model_definition_id: cfg.selected_reference_model_definition_id.clone(),
        selected_reference_id: cfg.selected_reference_id.clone(),
        engagement_pane: transient.engagement_pane.clone(),
        engagement_session: live_session(transient),
        last_finalized_interaction_id: transient.last_finalized_interaction_id.clone(),
        sun: WorldSunConfig::default(),
        camera: CadCamera::default(),
        camera_building: CadCamera::default(),
        camera_energy: CadCamera::default(),
        camera_structure_classic: CadCamera::default(),
        dislocate_options_by_window_id: HashMap::new(),
        view: CadWindowView::default(),
        notice: None,
    }
}
/// 🔀️ The `cad_runtime_from` boundary's outbound twin: repacks the (possibly mutated)
/// `CadPlayRuntime` scratch struct back into a real `CadConfig` snapshot. Kept private so production
/// command modules cannot bypass the checked snapshot authorities below.
fn cad_config_from_runtime(runtime: &CadPlayRuntime, base: &CadConfig) -> CadConfig {
    CadConfig {
        contributions_json: base.contributions_json.clone(),
        selected_node_ids: runtime.selected_node_ids.clone(),
        hovered_reference_id: runtime.hovered_reference_id.clone(),
        active_example_id: runtime.active_example_id.clone(),
        selected_reference_model_definition_id: runtime.selected_reference_model_definition_id.clone(),
        selected_reference_id: runtime.selected_reference_id.clone(),
    }
}
/// 🫧️ The engagement state of the (possibly mutated) runtime, as the addressed window's transient (design §17.4).
pub fn cad_transient_from_runtime(runtime: &CadPlayRuntime) -> CadWorldWindowTransient {
    CadWorldWindowTransient {
        engagement_input: runtime.engagement_input.clone(),
        engagement_step: runtime.engagement_step.clone(),
        engagement_pane: runtime.engagement_pane.clone(),
        engagement_session_json: runtime.engagement_session.as_ref().map(encoded_session),
        engagement_pointer_json: None,
        last_finalized_interaction_id: runtime.last_finalized_interaction_id.clone(),
    }
}
/// 🎥️ Reads the runtime-owned camera for `pane` — the session-only replacement for the old
/// document-backed `cad_pane_camera`.
pub fn cad_pane_camera_runtime(runtime: &CadPlayRuntime, pane: CadPaneId) -> &CadCamera {
    match pane {
        CadPaneId::Shape => &runtime.camera,
        CadPaneId::Building => &runtime.camera_building,
        CadPaneId::Energy => &runtime.camera_energy,
        CadPaneId::StructureClassic => &runtime.camera_structure_classic,
    }
}
/// 🎥️ Mutable counterpart of `cad_pane_camera_runtime`.
pub fn cad_pane_camera_runtime_mut(runtime: &mut CadPlayRuntime, pane: CadPaneId) -> &mut CadCamera {
    match pane {
        CadPaneId::Shape => &mut runtime.camera,
        CadPaneId::Building => &mut runtime.camera_building,
        CadPaneId::Energy => &mut runtime.camera_energy,
        CadPaneId::StructureClassic => &mut runtime.camera_structure_classic,
    }
}
thread_local! {
    static CAD_AUTHORED_SHAPES_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🧮️ Counts inspector reads of authored shape parameters on this render thread.
pub fn cad_authored_shapes_built() -> usize {
    CAD_AUTHORED_SHAPES_BUILT.get()
}

/// 🎛️ Ephemeral read/render view assembled per call from the store's `CadSnapshot` projection, the panes its composed
/// model children hold now ([`CadComposedPanes`], design §20.15) and the app's `CadPlayRuntime` view-state. Its history
/// lives in the wrapping `VcsArtifactApp`'s stores, its runtime view-state in config and the window transient.
pub struct CadPlayView {
    pub document: CadSnapshot,
    pub panes: CadComposedPanes,
    pub runtime: CadPlayRuntime,
    /// 🧩️ The child snapshot read by the pane and its inspection.
    pub children: ChildContentView,
    /// 🕹️ The live `"cad"` domain at this render — empty on the interaction-less `render` path
    /// (exports, tests) and on every `handle`-side view.
    pub interaction: CadInteractionSnapshot,
    /// 🗣️ The viewer's `(terminology, locale)` when the view is built to be read (`render`, window chrome); `None` for headless uses (exports), where a generated object name reads as its language-neutral key.
    pub axes: Option<(Terminology, Locale)>,
}
impl CadPlayView {
    /// 🎛️ The view over `document` composed with its live `children`. The running tool reads the scene it is drawn in, since
    /// window state carries a session without its scene.
    pub fn of(document: &CadSnapshot, children: &ChildContentView, mut runtime: CadPlayRuntime, interaction: CadInteractionSnapshot) -> Self {
        let plane = cad_active_plane(&runtime, document);
        if let Some(session) = runtime.engagement_session.as_mut() {
            cad_attach_scene_on(session, document, children, plane);
        }
        Self { document: document.clone(), panes: CadComposedPanes::compose(document, children), runtime, children: children.clone(), interaction, axes: None }
    }

    /// 🎛️ Reads the recorded tool parameters when the inspector needs them.
    pub fn authored_shapes(&self) -> std::collections::HashMap<String, String> {
        CAD_AUTHORED_SHAPES_BUILT.set(CAD_AUTHORED_SHAPES_BUILT.get().saturating_add(1));
        semio_s_artifact_cad_cad_transform::cad_pane_models(&self.document, &self.children).0
            .iter()
            .flat_map(|(_, _, model)| model.elements.iter().filter_map(|element| element_shape(element).map(|shape| (element.id.clone(), shape))))
            .collect()
    }
    /// 🗣️ This view read by a viewer in `terminology` and `locale`.
    pub fn with_axes(self, terminology: Terminology, locale: Locale) -> Self {
        Self { axes: Some((terminology, locale)), ..self }
    }
}
pub fn cad_action(action: &str, args: Option<UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<UiValue>)> {
    semio_plugin::ActionFactory::new(CAD_PLAY_CONTROLLER_ID).action(action, args)
}
/// 🪟️ Bridges window chrome, which still carries the retained WGPU action descriptor.
pub fn cad_window_action(action: &str, args: Option<semio_framework_value::DslValue>) -> ActionDescriptor {
    ActionDescriptor { controller_id: CAD_PLAY_CONTROLLER_ID.into(), action: action.into(), args }
}
/// 🧱️ Admits one fixed CAD UI text value.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<UiValue> {
    UiText::try_from_str(value.as_ref()).map(UiValue::Text).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad UI text admission failed"))
}
/// 🔘️ Admits one CAD boolean action value.
pub fn ui_value_bool(value: bool) -> UiValue {
    UiValue::Bool(value)
}
/// 📚️ Admits one fixed CAD UI list value.
pub fn ui_value_list(values: impl IntoIterator<Item = UiValue>) -> semio_plugin::UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad UI list item admission failed"))?;
    }
    Ok(UiValue::List(builder.finish()))
}
/// 🗺️ Admits one fixed CAD UI map value. 🔑️ `UiMapBuilder::push` admits keys in strictly ascending
/// order only — a later key that does not exceed the previous one is refused — so callers list
/// entries sorted by key.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, UiValue)>) -> semio_plugin::UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad UI map entry admission failed"))?;
    }
    Ok(UiValue::Map(builder.finish()))
}
/// 🏷️ Admits resolved CAD text into the semantic UI contract.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "cad UI label admission failed"))
}
pub fn camera_json(camera: &CadCamera) -> String {
    if camera.is_free_orthographic() {
        return semio_framework_pack_json::json!({
            "position": camera.position,
            "target": camera.target,
            "up": camera.up,
            "zoom": camera.zoom,
            "projection": { "mode": { "kind": "orthographic" }, "orientation": { "type": "free" } },
            "projectionFrame": "preserveCamera",
        })
        .to_string();
    }
    world3d_camera_projection_json(camera.position, camera.target, None, camera.zoom, &cad_camera_projection_config(camera))
}
pub fn cad_pane_suffix(pane: CadPaneId) -> &'static str {
    match pane {
        CadPaneId::Shape => "shape",
        CadPaneId::Building => "building",
        CadPaneId::Energy => "energy",
        CadPaneId::StructureClassic => "structure-classic",
    }
}
/// 🌳️ Cad's tree items carry an icon rather than the SDK `tree_item_with_action`'s description slot, so
/// this stays a thin app-specific wrapper — built on the SDK's bare `tree_item` rather than hand-rolling
/// the full `UiTreeItemNode` struct literal.
/// 🙈️ A reference set-verb's definition: the `{modelDefinitionId, referenceId}` a row names and the REQUIRED boolean `flag`
/// it sets — a missing value is refused, never defaulted.
pub fn cad_reference_flag_command(id: &str, flag: &str, label: LocalizedLabel, value: LocalizedLabel) -> CommandDefinition {
    CommandDefinition::bounded_catalog(id, label, "document", ActionKind::Mutation)
        .with_args([
            ActionArgDef::text("modelDefinitionId", LocalizedLabel::native("Model Definition", "Modelldefinition")).required(),
            ActionArgDef::text("referenceId", LocalizedLabel::native("Reference", "Referenz")).required(),
            ActionArgDef::toggle(flag, value).required(),
        ])
        .with_in_palette(false)
}
pub fn cad_tree_item(id: impl Into<String>, label: impl AsRef<str>, icon_id: Option<&str>, action: (semio_plugin::ActionId, Option<UiValue>)) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut item = tree_item_with_action(id.into(), ui_label(label)?, None, action)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = match icon_id {
            Some(value) => Some(UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad tree icon admission failed"))?),
            None => None,
        };
    }
    Ok(item)
}
/// 🌳️ Builds a presentational CAD tree item without inventing a plugin focus command.
pub fn cad_tree_item_static(id: impl Into<String>, label: impl AsRef<str>, icon_id: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut item = framework_tree_item(id.into(), ui_label(label)?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = match icon_id {
            Some(value) => Some(UiText::try_from_str(value).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "cad tree icon admission failed"))?),
            None => None,
        };
    }
    Ok(item)
}



/// 🔀️ The artifact-wide config snapshot of the (possibly mutated) runtime.
pub fn snapshot_of(runtime: &CadPlayRuntime, base: &CadConfig) -> Result<CadConfigMutation, Fault> {
    Ok(CadConfigMutation::Set(SetEdit { config: Box::new(cad_config_from_runtime(runtime, base)) }))
}
/// 🫧️ Hands the runtime's engagement state to the addressed window's transient when it changed (design §17.4): an
/// action line, a REPL step, a pointer move or a possible-select is per-frame window state — never config, never history.
pub fn publish_engagement(runtime: &CadPlayRuntime, ctx: &mut CadDispatchCtx) {
    let next = match runtime.engagement_session.as_ref().filter(|session| interaction::is_dormant(session)) {
        Some(_) => {
            let step = CadStep::parse(&runtime.engagement_step).unwrap_or(CadStep::Idle).key();
            cad_transient_from_runtime(&CadPlayRuntime { engagement_session: None, engagement_step: step, ..runtime.clone() })
        }
        None => cad_transient_from_runtime(runtime),
    };
    if next != ctx.window_transient {
        ctx.next_window_transient = Some(next);
    }
}
/// 🖱️ [`publish_engagement`] for a pointer move: while only context entries differ from the persisted session, only they are
/// written, so a move neither decodes nor encodes the whole session.
pub fn publish_pointer(runtime: &CadPlayRuntime, ctx: &mut CadDispatchCtx) {
    let base = ctx.window_transient.engagement_session_json.as_deref().and_then(decoded_session);
    let patch = match (base, runtime.engagement_session.as_ref()) {
        (Some(base), Some(live)) if base.interaction_id == live.interaction_id && base.state == live.state && base.pane == live.pane && base.last_response == live.last_response && base.confirmed_in == live.confirmed_in && base.frames == live.frames => pointer_patch(&base, live),
        _ => return publish_engagement(runtime, ctx),
    };
    if patch != ctx.window_transient.engagement_pointer_json {
        ctx.next_window_transient = Some(CadWorldWindowTransient { engagement_pointer_json: patch, ..ctx.window_transient.clone() });
    }
}
/// 🚨️ The fault a command raises while a live pane child cannot be read.
pub fn cad_unreadable_fault(fault: &CadPaneFault) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("cad.pane.unreadable"), format!("cad.pane.unreadable: the {} child {} cannot be read", fault.slot, fault.child_id)).with_param("pane", fault.pane.model_definition_id())
}
/// ⛔️ `emit`, unless it writes a child or exports while a live pane child cannot be read: an edit or a file built over a
/// partly read document would be built over content that is not there.
pub fn cad_admit_emit<M, C, D>(snapshot: &CadSnapshot, children: &ChildContentView, emit: semio_plugin::Emit<M, C, D>) -> Result<semio_plugin::Emit<M, C, D>, Fault> {
    let guarded = !emit.child_preparations.is_empty() || !emit.child_emits.is_empty() || emit.effects.iter().any(|effect| matches!(effect, Effect::DownloadMediaExport { .. } | Effect::IconRenderExport { .. }));
    match guarded.then(|| cad_unreadable_child(snapshot, children)).flatten() {
        Some(fault) => {
            cad_release_emit(emit);
            Err(cad_unreadable_fault(&fault))
        }
        None => Ok(emit),
    }
}

/// ♻️ Retires the child preparations of an emit that is not published: dropping one that still owns its edits asserts.
fn cad_release_emit<M, C, D>(mut emit: semio_plugin::Emit<M, C, D>) {
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
    let mut wallet = semio_framework_value::AuthoringWallet::self_funded();
    while wallet.run(grant, u64::MAX, |effect| emit.close_child_original(effect)).ok().flatten().is_some_and(|run| matches!(run.output, Ok(Some(_)))) {}
}
//#endregion 🔖️Runtime
//#region 🔖️Helpers
/// 🧱️ `pane`'s objects read losslessly out of its composed model child — what every object writer decides against; a
/// pane without a composed model has none.
pub(crate) fn cad_model_objects(models: &CadPaneModels, pane: CadPaneId) -> Vec<CadObject> {
    models.model(pane).map(objects_from_model_snapshot).unwrap_or_default()
}
/// 🆕️ The entry that lands `object` in `pane`'s model child: one `insert-element` the transform tool yields.
pub fn create_object_entry(pane: CadPaneId, object: &CadObject) -> CadToolEntry {
    CadToolEntry::Create { pane, element: model_element_from_cad_object(object) }
}
/// 📄️ `source` under a fresh id and a `copy` label, offset by `offset` so the copy is visibly its own instance.
pub(crate) fn cad_object_copy(source: &CadObject, offset: [f64; 3]) -> CadObject {
    CadObject { id: next_cad_id("object"), label: source.label.clone(), origin: [source.origin[0] + offset[0], source.origin[1] + offset[1], source.origin[2] + offset[2]], ..source.clone() }
}
/// ❌️ `deleteObject`'s leaf: one `remove-element` on the pane child holding `object_id` — an id no pane holds produces
/// nothing rather than a fabricated target.
pub fn delete_object_leaves(models: &CadPaneModels, object_id: &str) -> Vec<CadToolLeaf> {
    models.pane_of(object_id).map_or_else(Vec::new, |pane| vec![CadToolLeaf { pane, leaf: SemioModelMutation::RemoveElement(RemoveElement { id: object_id.to_string() }) }])
}
/// 🗂️ The node `element` hangs on.
pub fn cad_element_node(element: &SemioModelElement) -> Option<String> {
    cad_object_from_model_element(element).styling.node
}
/// 🔗️ Hangs `element` on `node`, or on none.
pub fn cad_element_set_node(element: &mut SemioModelElement, node: Option<&str>) {
    set_element_facet(element, "node", node);
}
/// 🗂️ Puts `element` on `layer`, or on none.
pub fn cad_element_set_layer(element: &mut SemioModelElement, layer: Option<&str>) {
    set_element_facet(element, "layer", layer);
}
/// 🏷️ Writes down the name `element` reads from its identity, so that it keeps the name under another identity.
pub fn cad_element_keep_name(element: &mut SemioModelElement) {
    let named = |set: &PropertySet| set.name == CAD_OBJECT_PSET && set.properties.iter().any(|property| property.key == "label" || property.key == "nameKind");
    if element.psets.iter().any(named) {
        return;
    }
    let CadObjectName::Literal { text } = cad_object_from_model_element(element).label else { return };
    let property = Property { key: "label".into(), value: PsetValue::Text { value: text } };
    match element.psets.iter_mut().find(|set| set.name == CAD_OBJECT_PSET) {
        Some(set) => set.properties.push(property),
        None => element.psets.push(PropertySet { name: CAD_OBJECT_PSET.into(), properties: vec![property] }),
    }
}
fn set_element_facet(element: &mut SemioModelElement, key: &str, value: Option<&str>) {
    for set in element.psets.iter_mut().filter(|set| set.name == CAD_OBJECT_PSET) {
        let at = set.properties.iter().position(|property| property.key == key);
        let property = value.map(|value| Property { key: key.into(), value: PsetValue::Text { value: value.into() } });
        match (at, property) {
            (Some(at), Some(property)) => set.properties[at] = property,
            (Some(at), None) => {
                set.properties.remove(at);
            }
            (None, property) => set.properties.extend(property),
        }
    }
}
/// 🪦️ Those of `ids` that name an object of a pane or a component of one; `None` while no pane composes a model.
pub fn cad_live_ids(models: &CadPaneModels, ids: &[String]) -> Option<Vec<String>> {
    if models.0.is_empty() {
        return None;
    }
    let held: std::collections::HashSet<&str> = models.0.iter().flat_map(|(_, _, model)| &model.elements).map(|element| element.id.as_str()).collect();
    Some(ids.iter().filter(|id| held.contains(id.as_str()) || id.match_indices('.').any(|(at, _)| held.contains(&id[..at]))).cloned().collect())
}

/// 🎯️ The named objects, or else the selected ones, that the document holds; with none there is nothing selected to act on.
pub fn cad_targets(models: &CadPaneModels, named: &[String], selection: &[String]) -> Result<Vec<String>, Fault> {
    let ids = ids_or_selection(named, selection);
    let ids = cad_live_ids(models, &ids).unwrap_or(ids);
    if ids.is_empty() {
        return Err(Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new("cad.edit.nothing-selected"), "no object is named or selected"));
    }
    Ok(ids)
}

/// 🖱️ Whether a click in a window can take `object`: it is shown and on no hidden layer. A lock does not matter.
fn cad_selectable(snapshot: &CadSnapshot, object: &CadObject) -> bool {
    object.visible && !snapshot.layers.iter().any(|layer| layer.hidden && object.styling.layer.as_ref() == Some(&layer.id))
}

/// 🪟️ Whether the addressed window presents any of the selected objects.
pub fn cad_has_visible_selection(snapshot: &CadSnapshot, objects: &[CadObject], view: &CadWindowView, ids: &[String]) -> bool {
    if ids.is_empty() {
        return false;
    }
    let selected: std::collections::HashSet<&str> = ids.iter().map(String::as_str).collect();
    objects.iter().any(|object| selected.contains(object.id.as_str()) && cad_selectable(snapshot, object) && view.shows(&object.id))
}

/// ✅️ Every object a click could take in `pane`, or in any pane without one.
pub fn cad_select_all(snapshot: &CadSnapshot, models: &CadPaneModels, pane: Option<CadPaneId>) -> Vec<String> {
    models.0.iter().filter(|(held, _, _)| pane.is_none_or(|pane| *held == pane)).flat_map(|(_, _, model)| &model.elements).map(cad_object_from_model_element).filter(|object| cad_selectable(snapshot, object)).map(|object| object.id).collect()
}

/// 👥️ The shown members of every group of the model tree (object id → node id), across all panes; hidden objects and those
/// on a hidden layer are left out, locked ones stay.
pub fn cad_group_members(snapshot: &CadSnapshot, models: &CadPaneModels) -> std::collections::BTreeMap<String, String> {
    let groups: std::collections::HashSet<&str> = snapshot.nodes.iter().filter(|node| node.kind == "group").map(|node| node.id.as_str()).collect();
    models.0.iter().flat_map(|(_, _, model)| &model.elements).map(cad_object_from_model_element).filter(|object| cad_selectable(snapshot, object)).filter_map(|object| Some((object.id, object.styling.node.filter(|node| groups.contains(node.as_str()))?))).collect()
}
/// 🫂️ The groups of the model tree a copy of `ids` takes whole: every member of each is among them.
pub fn cad_whole_groups(nodes: &[CadNode], models: &CadPaneModels, ids: &[String]) -> Vec<CadNode> {
    let elements: Vec<(&str, String)> = models.0.iter().flat_map(|(_, _, model)| &model.elements).filter_map(|element| Some((element.id.as_str(), cad_element_node(element)?))).collect();
    nodes.iter().filter(|node| node.kind == "group").filter(|node| elements.iter().any(|(_, held)| *held == node.id) && elements.iter().filter(|(_, held)| *held == node.id).all(|(member, _)| ids.iter().any(|id| id == member))).cloned().collect()
}
/// 📄️ `duplicateObject`'s entry: the source object re-inserted in its own pane as [`cad_object_copy`].
pub fn duplicate_object_entries(models: &CadPaneModels, object_id: &str) -> Vec<CadToolEntry> {
    let Some(pane) = models.pane_of(object_id) else {
        return Vec::new();
    };
    cad_model_objects(models, pane).iter().find(|object| object.id == object_id).map_or_else(Vec::new, |source| vec![copy_entry(models, pane, source, [CAD_DUPLICATE_OFFSET, 0.0, 0.0])])
}
/// 📄️ World-space offset a duplicate is placed at so it never hides inside its source.
pub const CAD_DUPLICATE_OFFSET: f64 = 1.0;
/// 🔁️ The entries that bake the bundled transformation `qid` into its target pane's model child: the target's objects are removed and the derived ones inserted, every one interpreted from the transformation asset by [`semio_s_artifact_cad_cad_transformation::transformation_apply::apply_transformation`] over the source pane's composed geometry, which stays untouched so primitive hashes link both panes. Yields nothing for an unknown `qid` or a source or target definition that no pane holds.
pub fn apply_transformation_entries(snapshot: &CadSnapshot, children: &ChildContentView, qid: &str) -> Vec<CadToolEntry> {
    use semio_s_artifact_cad_cad_transformation::transformation_apply::{apply_transformation, bundled_transformation, CadFaceFields};
    let Some(spec) = bundled_transformation(qid) else {
        return Vec::new();
    };
    let pane_of = |definition: &str| CadPaneId::all().into_iter().find(|pane| pane.model_definition_id() == definition).or_else(|| CadPaneId::all().into_iter().find(|pane| pane.model_definition_id().starts_with(&format!("{definition}."))));
    let (Some(source), Some(target)) = (pane_of(&spec.source_model_definition), pane_of(&spec.target_model_definition)) else {
        return Vec::new();
    };
    let models = semio_s_artifact_cad_cad_transform::cad_pane_models(snapshot, children);
    let composed = CadComposedPanes::compose(snapshot, children);
    let state = composed.pane(source);
    let empty = semio_s_artifact_cad_cad_model::geometry::CadGeometry::default();
    let outcome = apply_transformation(&spec, &state.objects, state.geometry(source).unwrap_or(&empty), &CadFaceFields::new());
    let derived = spec.derive.is_some();
    let removals = cad_model_objects(&models, target).into_iter().map(|object| CadToolEntry::Remove { id: object.id });
    let topology = state.objects.iter().find_map(|object| object.solid_handle.clone()).or_else(|| semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(snapshot, source).map(|child| semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id(&child.child_id))).filter(|handle| snapshot.breps.iter().any(|child| child.child_id == *handle));
    let creations = outcome.objects.into_iter().map(|object| create_object_entry(target, &CadObject { id: if derived { object.id } else { format!("{}.{}", spec.id, object.id) }, solid_handle: object.solid_handle.or_else(|| topology.clone()), ..object }));
    removals.chain(creations).collect()
}
/// 📣️ One `cad.notice` app event per distinct unlink warning, its panes named by the model definition id the topology child is bound to (the child id when no pane binds it); en+de texts resolve from `code` in the editor's fault notices.
pub fn cad_unlink_notice_events(warnings: &[semio_s_artifact_cad_cad_inferences::linked_edit::CadUnlinkWarning], label_of: &dyn Fn(&str) -> String) -> Vec<semio_framework::kernel::AppEvent> {
    use semio_s_artifact_cad_cad_inferences::notice::{cad_unlink_notice, CAD_NOTICE_EVENT_KIND};
    let mut seen: Vec<(String, String)> = Vec::new();
    warnings
        .iter()
        .filter(|warning| {
            let key = (warning.origin_model_id.clone(), warning.model_id.clone());
            let fresh = !seen.contains(&key);
            seen.push(key);
            fresh
        })
        .map(|warning| {
            let labelled = semio_s_artifact_cad_cad_inferences::linked_edit::CadUnlinkWarning { origin_model_id: label_of(&warning.origin_model_id), model_id: label_of(&warning.model_id), ..warning.clone() };
            semio_framework::kernel::AppEvent { kind: CAD_NOTICE_EVENT_KIND.into(), payload: cad_unlink_notice(&labelled).payload() }
        })
        .collect()
}
/// 🔗️ Resolves every [`CadToolEntry::MovePrimitives`] against the document's topology children: the move is carried to every same-hash primitive of every child through [`semio_s_artifact_cad_cad_transformation::brep_bridge::linked_brep_move`] and lands as one [`CadToolEntry::BrepLeaves`] per changed child, in the same entries (hence the same transaction) as the rest. Answers the entries and the `cad.notice` events of the edit's unlink warnings; a move naming a primitive no child holds is refused as `cad.link.edit-refused`.
pub fn cad_resolve_primitive_moves(snapshot: &CadSnapshot, children: &ChildContentView, entries: Vec<CadToolEntry>) -> Result<(Vec<CadToolEntry>, Vec<semio_framework::kernel::AppEvent>), Fault> {
    use semio_s_artifact_cad_cad_inferences::linked_edit::CadPrimitiveMove;
    use semio_s_artifact_cad_cad_transformation::brep_bridge::linked_brep_move;
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
    if !entries.iter().any(|entry| matches!(entry, CadToolEntry::MovePrimitives { .. })) {
        return Ok((entries, Vec::new()));
    }
    let breps: Vec<(String, SemioBrepSnapshot)> = snapshot.breps.iter().filter_map(|child| children.typed_read::<SemioBrepSnapshot>("breps", &child.child_id).ok().map(|content| (child.child_id.clone(), (*content).clone()))).collect();
    let composed = CadComposedPanes::compose(snapshot, children);
    let label_of = |child_id: &str| CadPaneId::all().into_iter().find(|pane| semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(snapshot, *pane).is_some_and(|model| semio_s_artifact_cad_cad_model::snapshot::cad_pane_topology_child_id(&model.child_id) == child_id) || composed.pane(*pane).objects.iter().any(|object| object.solid_handle.as_deref() == Some(child_id))).map_or_else(|| child_id.to_string(), |pane| pane.model_definition_id().to_string());
    let mut resolved: Vec<CadToolEntry> = Vec::new();
    let mut events: Vec<semio_framework::kernel::AppEvent> = Vec::new();
    for entry in entries {
        let CadToolEntry::MovePrimitives { moves, .. } = entry else {
            resolved.push(entry);
            continue;
        };
        let moves: Vec<CadPrimitiveMove> = moves.into_iter().map(|(primitive_id, delta)| CadPrimitiveMove { primitive_id, delta }).collect();
        let linked = linked_brep_move(&breps, &moves).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("cad.link.edit-refused"), format!("cad.link.edit-refused: {error:?}")))?;
        resolved.extend(linked.children.into_iter().map(|child| CadToolEntry::BrepLeaves { child_id: child.child_id, leaves: child.leaves }));
        events.extend(cad_unlink_notice_events(&linked.outcome.warnings, &label_of));
    }
    Ok((resolved, events))
}
/// 📦️ The pane's visible objects as world-space kernel solids, read from the composed pane ([`CadComposedPanes`]) and
/// 📦️ The pane's shown objects as world-space kernel solids, read from the composed pane ([`CadComposedPanes`]) under the
/// document's layers, each with the colour and material it is shown in.
pub fn collect_styled_pane_solids(kernel: &mut Brep, envelope: &CadPlayView, pane: CadPaneId) -> Vec<(GeometryHandle, CadStyling)> {
    let composed = envelope.panes.pane(pane);
    let shown = cad_presented_objects(&composed.objects, &envelope.document.layers);
    semio_s_artifact_cad_cad_inferences::pane_world_solids_of(kernel, &shown, composed.geometry(pane)).into_iter().map(|(index, solid)| (solid, shown[index].styling.clone())).collect()
}
pub fn collect_pane_solids(kernel: &mut Brep, envelope: &CadPlayView, pane: CadPaneId) -> Vec<GeometryHandle> {
    collect_styled_pane_solids(kernel, envelope, pane).into_iter().map(|(solid, _)| solid).collect()
}
pub fn collect_modelspace_solids(kernel: &mut Brep, envelope: &CadPlayView) -> Vec<GeometryHandle> {
    CadPaneId::all().into_iter().flat_map(|pane| collect_pane_solids(kernel, envelope, pane)).collect()
}
pub fn export_solid_for_pane(envelope: &CadPlayView, pane: CadPaneId, format: &str) -> Option<CadSolidExport> {
    let mut kernel = cad_brep_kernel();
    let (solids, stylings): (Vec<_>, Vec<_>) = collect_styled_pane_solids(&mut kernel, envelope, pane).into_iter().unzip();
    if solids.is_empty() {
        return None;
    }
    let stem = format!("cad-{}", pane.model_definition_id().replace('.', "-"));
    export_styled_solids_as(&mut kernel, &solids, &stylings, format, &stem)
}
pub fn export_solid_modelspace(envelope: &CadPlayView, format: &str) -> Option<CadSolidExport> {
    let mut kernel = cad_brep_kernel();
    let (solids, stylings): (Vec<_>, Vec<_>) = CadPaneId::all().into_iter().flat_map(|pane| collect_styled_pane_solids(&mut kernel, envelope, pane)).collect::<Vec<_>>().into_iter().unzip();
    if solids.is_empty() {
        return None;
    }
    export_styled_solids_as(&mut kernel, &solids, &stylings, format, "cad.modelspace")
}
/// ⬇️ Converts a staged native-geometry export into a download host effect emitted directly
/// to the shell (no document mutation, no pending-export runtime slot).
pub fn cad_solid_export_effect(export: CadSolidExport) -> Effect {
    let data = match export.data {
        semio_framework_value::DslValue::String(text) => text,
        other => semio_framework_pack_json::to_json_string(&other),
    };
    Effect::DownloadMediaExport { filename: export.filename, mime_type: export.mime_type, data, encoding: export.encoding }
}
/// ⬇️ Wraps a spatial-JSON export document into a download host effect.
pub fn cad_spatial_export_effect(value: &semio_framework_value::DslValue, filename: &str) -> Effect {
    Effect::DownloadMediaExport { filename: filename.into(), mime_type: "application/json".into(), data: semio_framework_pack_json::to_json_string(value), encoding: None }
}
/// 🗺️ The spatial modelspace file of the document. `modelspace` is a complete copy: the objects of every pane with their
/// topology, and every layer, group, construction plane, annotation, reference and drawing. `selected` is a partial file of
/// the selected objects of `pane` with the layers, groups and annotations they name.
pub fn export_spatial_json(envelope: &CadPlayView, children: &ChildContentView, mode: &str, pane: Option<CadPaneId>) -> Result<semio_framework_value::DslValue, Fault> {
    use semio_framework_value::{DslValue, ToValue};
    use semio_s_artifact_cad_cad_model::{geometry::semio_model_snapshot_from_objects, snapshot::{cad_pane_model, cad_pane_model_slot, cad_pane_topology_child_id, CAD_DRAWINGS_SLOT}};
    use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
    use semio_s_artifact_cad_cad_transformation::brep_bridge::brep_of_geometry;
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
    use semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef;
    use std::collections::{BTreeMap, HashSet};

    let panes = match mode {
        "selected" => vec![pane.ok_or_else(|| Fault::from("cad.window.invalid: export requires an addressed CAD pane"))?],
        "modelspace" => CadPaneId::all().into_iter().collect(),
        _ => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("cad.export.invalid-mode"), "This CAD export mode is unavailable.")),
    };
    let fault = |message| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("cad.export.spatial-unsupported"), message);
    let pane_of_selection = panes[0];
    let mut models = Vec::new();
    let mut breps = BTreeMap::new();
    for pane in panes {
        let Some(handle) = cad_pane_model(&envelope.document, pane) else { continue; };
        let composed = envelope.panes.pane(pane);
        let mut model = match children.typed_read::<SemioModelSnapshot>(cad_pane_model_slot(pane), &handle.child_id) {
            Ok(content) => (*content).clone(),
            Err(_) if composed.genesis.is_some() => semio_model_snapshot_from_objects(&composed.objects),
            Err(_) => return Err(fault("A CAD pane's model is unavailable for export.")),
        };
        if mode == "selected" {
            model.elements.retain(|element| envelope.interaction.is_selected(&element.id));
            if model.elements.is_empty() { continue; }
            retain_selected_model_references(&mut model);
        }
        let topology_id = cad_pane_topology_child_id(&handle.child_id);
        let mut roots = HashSet::new();
        for element in &mut model.elements {
            if let GeometryRef::Brep { brep_id } = &element.geometry {
                if envelope.document.breps.iter().any(|child| child.child_id == *brep_id) {
                    if !breps.contains_key(brep_id) {
                        let brep = children.typed_read::<SemioBrepSnapshot>("breps", brep_id).map_err(|_| fault("An owned CAD boundary representation is unavailable for export."))?;
                        breps.insert(brep_id.clone(), (*brep).to_value());
                    }
                    continue;
                }
            }
            let object = cad_object_from_model_element(element);
            if object.mesh_url.is_some() || matches!(element.geometry, GeometryRef::Mesh { .. }) {
                return Err(fault("The CAD model refers to a mesh outside the export."));
            }
            if remove_kernel_local_spatial_primitive(element, &object, composed.geometry(pane)) {
                continue;
            }
            if !matches!(element.geometry, GeometryRef::None) {
                if object.primitives.is_empty() && object.extent.is_none() {
                    return Err(fault("The CAD model has no portable geometry for an authored element."));
                }
                element.geometry = GeometryRef::None;
            }
            roots.extend(object.primitives.into_iter().map(|primitive| primitive.primitive_id));
        }
        if !roots.is_empty() && !breps.contains_key(&topology_id) {
            let existing = children.typed_read::<SemioBrepSnapshot>("breps", &topology_id).ok();
            let topology = existing.as_deref().cloned()
                .or_else(|| composed.geometry(pane).map(brep_of_geometry))
                .ok_or_else(|| fault("The CAD pane's shared topology is unavailable for export."))?;
            let subset = selected_spatial_topology(topology, &roots)
                .ok_or_else(|| fault("The CAD pane's topology is missing an authored primitive."))?;
            breps.insert(topology_id, subset.to_value());
        }
        models.push(DslValue::object([
            ("id".into(), DslValue::String(pane.model_definition_id().into())),
            ("childId".into(), DslValue::String(handle.child_id.clone())),
            ("semioModel".into(), model.to_value()),
        ]));
    }
    let member = |child_id: String, snapshot: DslValue| DslValue::object([("childId".into(), DslValue::String(child_id)), ("snapshot".into(), snapshot)]);
    let members = breps.into_iter().map(|(child_id, snapshot)| member(child_id, snapshot)).collect();
    let document = &envelope.document;
    let whole = mode == "modelspace";
    let selected = |id: &str| envelope.interaction.is_selected(id);
    let exported: Vec<&str> = if whole { Vec::new() } else { envelope.panes.pane(pane_of_selection).objects.iter().filter(|object| selected(&object.id)).map(|object| object.id.as_str()).collect() };
    let annotations: Vec<_> = document.annotations.iter().filter(|annotation| whole || {
        let mut anchored = annotation.anchors.iter().filter(|anchor| !anchor.object_id.is_empty()).peekable();
        anchored.peek().is_some() && anchored.all(|anchor| exported.contains(&anchor.object_id.as_str()))
    }).collect();
    let written: Vec<_> = envelope.panes.pane(pane_of_selection).objects.iter().filter(|object| exported.contains(&object.id.as_str())).collect();
    let named_layers: HashSet<&str> = written.iter().filter_map(|object| object.styling.layer.as_deref()).collect();
    let named_nodes: HashSet<&str> = written.iter().filter_map(|object| object.styling.node.as_deref()).collect();
    let layers = document.layers.iter().filter(|layer| whole || named_layers.contains(layer.id.as_str()) || annotations.iter().any(|annotation| annotation.layer == layer.id)).map(ToValue::to_value).collect();
    let nodes = document.nodes.iter().filter(|node| whole || named_nodes.contains(node.id.as_str())).map(ToValue::to_value).collect();
    let mut drawings = Vec::new();
    let mut references: Vec<(String, DslValue)> = Vec::new();
    let mut planes = Vec::new();
    if whole {
        for child in &document.drawings {
            let drawing = children.typed_read::<SemioDrawingSnapshot>(CAD_DRAWINGS_SLOT, &child.child_id).map_err(|_| fault("A drawing of the document is unavailable for export."))?;
            drawings.push(member(child.child_id.clone(), (*drawing).to_value()));
        }
        references = document.references_by_model_definition_id.iter().map(|(definition, rows)| (definition.clone(), DslValue::Array(rows.iter().map(ToValue::to_value).collect()))).collect();
        planes = document.construction_planes.iter().map(ToValue::to_value).collect();
    }
    Ok(DslValue::object([
        ("schema".into(), DslValue::String("spatial.modelspace".into())),
        ("revision".into(), DslValue::uint(semio_s_artifact_cad_cad_io::spatial::SPATIAL_MODELSPACE_REVISION)),
        ("models".into(), DslValue::Array(models)),
        ("breps".into(), DslValue::Array(members)),
        ("drawings".into(), DslValue::Array(drawings)),
        ("layers".into(), DslValue::Array(layers)),
        ("nodes".into(), DslValue::Array(nodes)),
        ("constructionPlanes".into(), DslValue::Array(planes)),
        ("annotations".into(), DslValue::Array(annotations.into_iter().map(ToValue::to_value).collect())),
        ("references".into(), DslValue::object(references)),
    ]))
}

fn remove_kernel_local_spatial_primitive(
    element: &mut SemioModelElement,
    object: &CadObject,
    geometry: Option<&semio_s_artifact_cad_cad_model::geometry::CadGeometry>,
) -> bool {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef;
    let (GeometryRef::Brep { brep_id }, [primitive], Some(_)) = (&element.geometry, object.primitives.as_slice(), object.extent) else { return false; };
    if primitive.kind != "solid" || primitive.slot != "solid" || primitive.primitive_id != *brep_id
        || geometry.is_some_and(|geometry| geometry.solids.iter().any(|solid| solid.id == *brep_id))
    {
        return false;
    }
    element.geometry = GeometryRef::None;
    element.psets.retain(|set| set.name != CAD_PRIMITIVE_PSET);
    true
}

fn retain_selected_model_references(model: &mut SemioModelSnapshot) {
    use std::collections::HashSet;
    let parent_by_id = model.spatial.iter().map(|node| (node.id.as_str(), node.parent_id.as_deref())).collect::<HashMap<_, _>>();
    let mut spatial = HashSet::new();
    for element in &model.elements {
        let mut next = element.spatial_id.as_deref();
        while let Some(id) = next {
            if !spatial.insert(id.to_owned()) { break; }
            next = parent_by_id.get(id).copied().flatten();
        }
    }
    model.spatial.retain(|node| spatial.contains(&node.id));
    let element_ids = model.elements.iter().map(|element| element.id.as_str()).collect::<HashSet<_>>();
    let retained = |id: &str| spatial.contains(id) || element_ids.contains(id);
    model.relations.retain(|relation| retained(&relation.from) && retained(&relation.to));
}

pub(crate) fn selected_spatial_topology(
    mut topology: semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot,
    roots: &std::collections::HashSet<String>,
) -> Option<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot> {
    let mut ids = roots.clone();
    topology.solids.retain(|solid| {
        if !ids.contains(&solid.id) { return false; }
        ids.extend(solid.shells.iter().map(|member| member.shell.clone()));
        true
    });
    topology.shells.retain(|shell| {
        if !ids.contains(&shell.id) { return false; }
        ids.extend(shell.faces.iter().map(|member| member.face.clone()));
        true
    });
    topology.faces.retain(|face| {
        if !ids.contains(&face.id) { return false; }
        ids.insert(face.outer_loop.clone());
        ids.extend(face.inner_loops.iter().cloned());
        true
    });
    topology.loops.retain(|path| {
        if !ids.contains(&path.id) { return false; }
        ids.extend(path.edges.iter().map(|member| member.edge.clone()));
        true
    });
    topology.coedges.retain(|edge| ids.contains(&edge.loop_id));
    topology.edges.retain(|edge| {
        if !ids.contains(&edge.id) { return false; }
        ids.extend([edge.start_vertex.clone(), edge.end_vertex.clone()]);
        true
    });
    topology.vertices.retain(|vertex| ids.contains(&vertex.id));
    let retained = topology.solids.iter().map(|solid| solid.id.as_str())
        .chain(topology.shells.iter().map(|shell| shell.id.as_str()))
        .chain(topology.faces.iter().map(|face| face.id.as_str()))
        .chain(topology.loops.iter().map(|path| path.id.as_str()))
        .chain(topology.edges.iter().map(|edge| edge.id.as_str()))
        .chain(topology.vertices.iter().map(|vertex| vertex.id.as_str()))
        .collect::<std::collections::HashSet<_>>();
    ids.iter().all(|id| retained.contains(id.as_str())).then_some(topology)
}
/// 🌱️ Builds a `Effect::LoadDocument` that swaps the live document to `scene` OUTSIDE history —
/// the sanctioned non-mutation path for a whole-document replace (file import, load-example). Per
/// `📓️taxonomy.md`, whole-document replace has NO mutation-enum representative (`SetSnapshot` is
/// banned outright); every former "replace the whole document" gesture builds this effect instead
/// of an `Emit::mutations([...])`. The spr is a fresh, edit-free op-log for `scene`'s own
/// `schema`/`id` — a genesis envelope with no history to encode.
pub fn reset_document_effect(scene: &CadSnapshot) -> Effect {
    let pack = <CadSnapshot as pack::snapshot::ArtifactPack>::encode_pack(scene);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr(&scene.id, &scene.schema));
    Effect::LoadDocument { pack, spr }
}
pub fn resolve_number_edit(current: f64, value: Option<&semio_framework_value::DslValue>, delta: Option<&semio_framework_value::DslValue>) -> Option<f64> {
    if let Some(absolute) = value.and_then(semio_framework_value::DslValue::as_f64) {
        return Some(absolute);
    }
    delta.and_then(semio_framework_value::DslValue::as_f64).map(|delta| current + delta)
}
pub fn axis3_index(field: &str, base: &str) -> Option<usize> {
    match field.strip_prefix(base)?.strip_prefix('.')? {
        "x" => Some(0),
        "y" => Some(1),
        "z" => Some(2),
        _ => None,
    }
}
pub fn axis4_index(field: &str, base: &str) -> Option<usize> {
    match field.strip_prefix(base)?.strip_prefix('.')? {
        "x" => Some(0),
        "y" => Some(1),
        "z" => Some(2),
        "w" => Some(3),
        _ => None,
    }
}
/// 🔢️ A number as the inspection panel shows it: `decimals` places, the decimal mark of the language, then the unit.
pub fn entry_text(value: f64, decimals: usize, unit: &str, locale: Locale) -> String {
    let written = format!("{value:.decimals$}");
    let written = if written.starts_with('-') && written.chars().all(|digit| matches!(digit, '-' | '0' | '.')) { written[1..].to_string() } else { written };
    let written = if locale == Locale::De { written.replace('.', ",") } else { written };
    match unit {
        "" => written,
        "°" => format!("{written}{unit}"),
        _ => format!("{written} {unit}"),
    }
}
/// 🔢️ The number an entry names: with a decimal point or comma, the shown unit allowed behind it.
pub fn entry_number(text: &str) -> Option<f64> {
    let bare = ["m³", "m²", "m", "°"].iter().find_map(|unit| text.trim().strip_suffix(unit)).unwrap_or_else(|| text.trim());
    bare.trim().replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite())
}
/// ⚖️ Whether `entered` shows as `held` at `decimals` places: the entry then leaves the exact stored value alone.
pub fn entry_unchanged(held: f64, entered: f64, decimals: usize) -> bool {
    (held - entered).abs() <= 0.5 * 10f64.powi(-i32::try_from(decimals).unwrap_or(3))
}
/// 🧭️ The angles in degrees about the fixed X, then Y, then Z axis that turn like the unit quaternion `[x, y, z, w]`.
pub fn euler_degrees([x, y, z, w]: [f64; 4]) -> [f64; 3] {
    let about_y = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    if about_y.abs() > 1.0 - 1e-9 {
        return [0.0, about_y.signum() * 90.0, (-about_y.signum() * 2.0 * x.atan2(w)).to_degrees()];
    }
    [(2.0 * (w * x + y * z)).atan2(1.0 - 2.0 * (x * x + y * y)).to_degrees(), about_y.asin().to_degrees(), (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)).to_degrees()]
}
/// 🧭️ The unit quaternion of [`euler_degrees`] angles.
pub fn quat_of_euler(degrees: [f64; 3]) -> [f64; 4] {
    let [(sx, cx), (sy, cy), (sz, cz)] = degrees.map(|angle| (angle.to_radians() * 0.5).sin_cos());
    [sx * cy * cz - cx * sy * sz, cx * sy * cz + sx * cy * sz, cx * cy * sz - sx * sy * cz, cx * cy * cz + sx * sy * sz]
}
pub fn quat_normalize(q: [f64; 4]) -> [f64; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len < 1e-9 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
}
/// 🎛️ The `set-element` that brings `element` to `next`'s authoring state: only the facets that differ — the class for a
/// typology, the placement for an origin/orientation/scale, the [`CAD_OBJECT_PSET`] property set (replaced in place,
/// every foreign set kept) for a label/visibility/lock — `None` when nothing differs.
pub(crate) fn cad_set_element_leaf(element: &SemioModelElement, next: &CadObject) -> Option<SemioModelMutation> {
    let current = cad_object_from_model_element(element);
    let target = model_element_from_cad_object(next);
    let placed = next.origin != current.origin || next.orientation != current.orientation || next.scale != current.scale;
    let authored = placed || next.label != current.label || next.visible != current.visible || next.locked != current.locked || next.styling != current.styling;
    let psets = authored.then(|| {
        let set = target.psets.iter().find(|set| set.name == CAD_OBJECT_PSET).cloned();
        let mut psets = element.psets.clone();
        match (psets.iter_mut().find(|candidate| candidate.name == CAD_OBJECT_PSET), set) {
            (Some(slot), Some(set)) => *slot = set,
            (None, Some(set)) => psets.push(set),
            (_, None) => {}
        }
        psets
    });
    let leaf = SetElement { id: element.id.clone(), class: (next.typology != current.typology).then_some(target.class), placement: placed.then_some(target.placement), geometry: None, spatial_id: None, psets: psets.filter(|psets| *psets != element.psets) };
    (leaf.class.is_some() || leaf.placement.is_some() || leaf.psets.is_some()).then_some(SemioModelMutation::SetElement(leaf))
}
/// 🔀️ The value a picker of a mixed selection shows; choosing it changes nothing.
pub const CAD_MIXED: &str = "mixed";
/// 🚫️ The value a picker sends to clear a layer, node, colour or material of an object or layer.
pub const CAD_UNASSIGNED: &str = "none";
/// 🏷️ `value` as an assignment, `None` when it clears.
pub fn assigned(value: &str) -> Option<String> {
    (!value.is_empty() && value != CAD_UNASSIGNED).then(|| value.to_string())
}
/// 🎯️ The child leaves that apply `field`'s edit across `object_ids`: one `set-element` per object that changes, on the
/// pane child holding it. Pose fields (`origin.<axis>`, `scale.<axis>`, `orientation.<axis>`) read each object's own
/// current component, so `value` (absolute) or `delta` (relative) applies per object and keeps the other axes across a
/// multi-select; whole-value fields (`label`, `typology`, `visible`/`hidden`, `locked`) replace that facet. An inspector
/// origin DELTA never reaches here: it is the transform tool's relative `drag-elements`.
pub fn patch_objects_leaves(models: &CadPaneModels, object_ids: &[String], field: &str, value: Option<&semio_framework_value::DslValue>, delta: Option<&semio_framework_value::DslValue>) -> Vec<CadToolLeaf> {
    let patched = |object: &CadObject| -> Option<CadObject> {
        let mut next = object.clone();
        if let Some(axis) = axis3_index(field, "origin") {
            next.origin[axis] = resolve_number_edit(object.origin[axis], value, delta)?;
        } else if let Some(axis) = axis3_index(field, "scale") {
            let mut scale = object.scale.unwrap_or([1.0, 1.0, 1.0]);
            scale[axis] = resolve_number_edit(scale[axis], value, delta)?;
            next.scale = Some(scale);
        } else if let Some(axis) = axis3_index(field, "rotation") {
            let mut angles = euler_degrees(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]));
            angles[axis] = resolve_number_edit(angles[axis], value, delta)?;
            next.orientation = Some(quat_of_euler(angles));
        } else if let Some(axis) = axis4_index(field, "orientation") {
            let mut orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
            orientation[axis] = resolve_number_edit(orientation[axis], value, delta)?;
            next.orientation = Some(quat_normalize(orientation));
        } else {
            match field {
                "label" => next.label = CadObjectName::literal(value.and_then(semio_framework_value::DslValue::as_str)?),
                "typology" => next.typology = value.and_then(semio_framework_value::DslValue::as_str)?.to_string(),
                "visible" => next.visible = value.and_then(semio_framework_value::DslValue::as_bool)?,
                "hidden" => next.visible = !value.and_then(semio_framework_value::DslValue::as_bool)?,
                "locked" => next.locked = value.and_then(semio_framework_value::DslValue::as_bool)?,
                "layer" => next.styling.layer = assigned(value.and_then(semio_framework_value::DslValue::as_str)?),
                "node" => next.styling.node = assigned(value.and_then(semio_framework_value::DslValue::as_str)?),
                "color" => next.styling.color = match assigned(value.and_then(semio_framework_value::DslValue::as_str)?) { Some(color) => Some(cad_color(&color)?), None => None },
                "material" => next.styling.material = match assigned(value.and_then(semio_framework_value::DslValue::as_str)?) { Some(id) => Some(cad_material(&id)?.id.to_string()), None => None },
                _ => return None,
            }
        }
        Some(next)
    };
    models
        .0
        .iter()
        .flat_map(|(pane, _, model)| {
            model.elements.iter().filter(|element| object_ids.contains(&element.id)).filter_map(move |element| {
                let next = patched(&cad_object_from_model_element(element))?;
                Some(CadToolLeaf { pane: *pane, leaf: cad_set_element_leaf(element, &next)? })
            })
        })
        .collect()
}
pub fn make_object_for_typology(typology: &str, label_count: usize, pane: CadPaneId) -> CadObject {
    let extent = match typology {
        t if t.contains("column") => Some([0.5, 0.5, 3.0]),
        t if t.contains("slab") => Some([4.0, 4.0, 0.25]),
        t if t.contains("wall") => Some([4.0, 0.2, 3.0]),
        _ => Some([1.0, 1.0, 1.0]),
    };
    let mut object = CadObject {
        id: next_cad_id("object"),
        label: CadObjectName::Typology { ordinal: Some(u32::try_from(label_count).unwrap_or(u32::MAX).saturating_add(1)) },
        typology: typology.into(),
        visible: true,
        locked: false,
        origin: [0.0, 0.0, 0.0],
        orientation: Some([0.0, 0.0, 0.0, 1.0]),
        scale: None,
        mesh_url: None,
        extent,
        solid_handle: None,
        primitives: Vec::new(),
        styling: Default::default(),
    };
    let mut kernel = cad_brep_kernel();
    ensure_object_solid_handle(&mut kernel, &mut object);
    let _ = pane;
    object
}
/// 📏️ One scene per pane, each as it is and as it was one edit ago.
const COMMIT_SCENE_CACHE_CAPACITY: usize = 8;

thread_local! {
    static COMMIT_SCENES: std::cell::RefCell<Vec<(u64, std::sync::Arc<interaction::CommitScene>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 🧭️ The pane's objects and the owned topology their breps name, as the commit runner reads them: built once per composed
/// pane and shared by every reader of one click.
pub fn cad_commit_scene(snapshot: &CadSnapshot, children: &ChildContentView, pane: CadPaneId) -> std::sync::Arc<interaction::CommitScene> {
    let revision = semio_s_artifact_cad_cad_play::cad_pane_revision_key(snapshot, children, pane);
    let hit = COMMIT_SCENES.with_borrow(|cache| cache.iter().find(|(held, _)| *held == revision).map(|(_, scene)| scene.clone()));
    if let Some(scene) = hit {
        return scene;
    }
    let composed = CadComposedPane::compose_cached(snapshot, children, pane);
    let models = semio_s_artifact_cad_cad_transform::cad_pane_models(snapshot, children);
    let openings = models.model(pane).map(|model| model.elements.iter().filter_map(|element| Some((element.id.clone(), element_openings(element)?))).collect()).unwrap_or_default();
    let scene = std::sync::Arc::new(interaction::CommitScene::new(composed.objects.clone(), composed.geometry(pane).cloned()).with_openings(openings));
    COMMIT_SCENES.with_borrow_mut(|cache| {
        if cache.len() >= COMMIT_SCENE_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push((revision, scene.clone()));
    });
    scene
}
/// 🧲️ The scene a session snaps to: the pane's commit scene without the objects a hidden layer hides.
fn cad_snap_scene(snapshot: &CadSnapshot, children: &ChildContentView, pane: CadPaneId) -> std::sync::Arc<interaction::CommitScene> {
    let scene = cad_commit_scene(snapshot, children, pane);
    let hidden = |object: &CadObject| snapshot.layers.iter().any(|layer| layer.hidden && object.styling.layer.as_ref() == Some(&layer.id));
    if !scene.objects.iter().any(hidden) {
        return scene;
    }
    let mut shown = interaction::CommitScene::clone(&scene);
    shown.objects.retain(|object| !hidden(object));
    std::sync::Arc::new(shown)
}
/// 🎛️ The tool parameters `element` records among its domain attributes.
pub fn element_shape(element: &SemioModelElement) -> Option<String> {
    let set = element.psets.iter().find(|set| set.name == CAD_ATTRIBUTE_PSET)?;
    set.properties.iter().find_map(|property| match &property.value {
        PsetValue::Text { value } if property.key == interaction::SHAPE_ATTRIBUTE => Some(value.clone()),
        _ => None,
    })
}
/// 🕳️ The openings `element` records among its domain attributes.
fn element_openings(element: &SemioModelElement) -> Option<Vec<interaction::scene::Opening>> {
    let set = element.psets.iter().find(|set| set.name == CAD_ATTRIBUTE_PSET)?;
    set.properties.iter().find_map(|property| match &property.value {
        PsetValue::Text { value } if property.key == interaction::scene::OPENINGS_ATTRIBUTE => Some(interaction::scene::openings_from_text(value)),
        _ => None,
    })
}
/// 📄️ The copy of `source` offset by `offset`, keeping the domain attributes its element in `pane` records.
fn copy_entry(models: &CadPaneModels, pane: CadPaneId, source: &CadObject, offset: [f64; 3]) -> CadToolEntry {
    let mut element = model_element_from_cad_object(&cad_object_copy(source, offset));
    if let Some(set) = models.model(pane).and_then(|model| model.elements.iter().find(|known| known.id == source.id)).and_then(|known| known.psets.iter().find(|set| set.name == CAD_ATTRIBUTE_PSET)) {
        element.psets.retain(|existing| existing.name != set.name);
        element.psets.push(set.clone());
    }
    CadToolEntry::Create { pane, element }
}
/// 🔮️ The name of the slot that holds the live result `window` shows of `document`.
pub fn result_slot(document: &CadSnapshot, window: &str) -> String {
    format!("{}/{window}", document.id)
}
/// 🔎️ Attaches the scene index of the session's pane to a session that snaps or finds hosts. The index is built once per
/// revision of what the pane is composed from, so a pointer move neither composes nor scans the scene.
pub fn cad_attach_scene(session: &mut CadEngagementScratch, snapshot: &CadSnapshot, children: &ChildContentView) {
    cad_attach_scene_on(session, snapshot, children, Default::default());
}
/// 🧭️ The construction plane the addressed window draws on.
pub fn cad_active_plane(runtime: &CadPlayRuntime, snapshot: &CadSnapshot) -> interaction::work_plane::WorkPlane {
    interaction::work_plane::WorkPlane::resolve(&runtime.active_plane_id, &snapshot.construction_planes)
}
/// 🧭️ [`cad_commit_scene`] as seen from the construction plane `plane`.
pub fn cad_commit_scene_on(snapshot: &CadSnapshot, children: &ChildContentView, pane: CadPaneId, plane: interaction::work_plane::WorkPlane) -> std::sync::Arc<interaction::CommitScene> {
    let scene = cad_commit_scene(snapshot, children, pane);
    if plane.is_ground() {
        return scene;
    }
    std::sync::Arc::new(interaction::CommitScene::clone(&scene).on_plane(plane))
}
/// 🧭️ [`cad_attach_scene`] for a session drawing on `plane`: the index it snaps to is built in the plane's frame.
pub fn cad_attach_scene_on(session: &mut CadEngagementScratch, snapshot: &CadSnapshot, children: &ChildContentView, plane: interaction::work_plane::WorkPlane) {
    if !interaction::uses_scene(session) {
        return;
    }
    let pane = session.pane;
    if semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(snapshot, pane).is_none() {
        return;
    }
    let turned = if plane.is_ground() {
        0
    } else {
        [plane.origin, plane.x_axis, plane.y_axis].iter().flatten().fold(0xcbf2_9ce4_8422_2325_u64, |stamp, side| (stamp ^ (side + 0.0).to_bits()).wrapping_mul(0x0100_0000_01b3))
    };
    let mut hidden = std::collections::hash_map::DefaultHasher::new();
    snapshot.layers.iter().filter(|layer| layer.hidden).for_each(|layer| std::hash::Hash::hash(&layer.id, &mut hidden));
    let key = semio_s_artifact_cad_cad_play::cad_pane_revision_key(snapshot, children, pane) ^ turned ^ std::hash::Hasher::finish(&hidden);
    let index = interaction::scene_index(key, || {
        let scene = cad_snap_scene(snapshot, children, pane);
        if plane.is_ground() {
            scene
        } else {
            std::sync::Arc::new(interaction::CommitScene::clone(&scene).on_plane(plane))
        }
    });
    interaction::attach_scene(session, index);
    interaction::refresh_picks(session, || cad_commit_scene_on(snapshot, children, pane, plane));
}
/// 🧱️ The tool entries a replacement lands as: its consumed objects removed, then its created ones inserted (a derived
/// ♻️ The tool entries of one replacement: consumed elements are removed and created ones inserted, while an element
/// created under a consumed id is reshaped where it stands, keeping its class, spatial containment, place in the model,
/// relations and every foreign property set.
pub fn replacement_entries(models: &CadPaneModels, pane: CadPaneId, replacement: &interaction::Replacement) -> Vec<CadToolEntry> {
    let kept = |id: &str| replacement.created.iter().any(|created| created.object.id == id);
    let removals = replacement.consumed.iter().filter(|id| !kept(id)).map(|id| CadToolEntry::Remove { id: id.clone() });
    let creations = replacement.created.iter().map(|created| {
        let mut object = created.object.clone();
        if object.styling == CadStyling::default() && replacement.consumed.contains(&object.id) {
            let standing = models.0.iter().flat_map(|(_, _, model)| model.elements.iter()).find(|element| element.id == object.id);
            object.styling = standing.map(|element| cad_object_from_model_element(element).styling).unwrap_or_default();
        }
        let mut element = model_element_from_cad_object(&object);
        if let Some(set) = attribute_property_set(&created.attributes) {
            element.psets.retain(|existing| existing.name != set.name);
            element.psets.push(set);
        }
        if let Some(copy) = replacement.copies.iter().find(|copy| copy.id == created.object.id) {
            carry_attributes(models, copy, &mut element);
        }
        let geometry = created.geometry.clone();
        if replacement.consumed.contains(&created.object.id) {
            let pane = models.pane_of(&element.id).unwrap_or(pane);
            keep_foreign_property_sets(models, pane, &mut element);
            return CadToolEntry::Reshape { pane, element, geometry };
        }
        match geometry {
            Some(geometry) => CadToolEntry::CreateDerived { pane, element, geometry },
            None => CadToolEntry::Create { pane, element },
        }
    });
    removals.chain(creations).collect()
}
/// 🧬️ Gives the copy `element` the domain attributes of the element it repeats, those it writes itself first.
fn carry_attributes(models: &CadPaneModels, copy: &interaction::Copied, element: &mut SemioModelElement) {
    let source = models.0.iter().flat_map(|(_, _, model)| model.elements.iter()).find(|known| known.id == copy.source);
    let Some(mut set) = source.and_then(|known| known.psets.iter().find(|set| set.name == CAD_ATTRIBUTE_PSET)).cloned() else { return };
    if copy.reflected {
        set.properties.retain(|property| property.key != interaction::SHAPE_ATTRIBUTE);
    }
    if let Some(at) = element.psets.iter().position(|own| own.name == CAD_ATTRIBUTE_PSET) {
        let own = element.psets.remove(at);
        set.properties.retain(|property| own.properties.iter().all(|written| written.key != property.key));
        set.properties.extend(own.properties);
    }
    if !set.properties.is_empty() {
        element.psets.push(set);
    }
}
/// 🪪️ Adds to `element` the property sets its standing element in `pane` holds and `element` does not rewrite.
fn keep_foreign_property_sets(models: &CadPaneModels, pane: CadPaneId, element: &mut SemioModelElement) {
    let Some(previous) = models.model(pane).and_then(|model| model.elements.iter().find(|previous| previous.id == element.id)) else { return };
    let foreign: Vec<PropertySet> = previous.psets.iter().filter(|set| set.name != CAD_OBJECT_PSET && set.name != CAD_PRIMITIVE_PSET && element.psets.iter().all(|own| own.name != set.name)).cloned().map(|mut set| {
        if set.name == CAD_ATTRIBUTE_PSET {
            set.properties.retain(|property| property.key != interaction::SHAPE_ATTRIBUTE);
        }
        set
    }).filter(|set| set.name != CAD_ATTRIBUTE_PSET || !set.properties.is_empty()).collect();
    element.psets.extend(foreign);
    if let Some(known) = previous.psets.iter().find(|set| set.name == CAD_ATTRIBUTE_PSET) {
        if let Some(own) = element.psets.iter_mut().find(|set| set.name == CAD_ATTRIBUTE_PSET) {
            let kept: Vec<Property> = known.properties.iter().filter(|property| property.key != interaction::SHAPE_ATTRIBUTE && own.properties.iter().all(|written| written.key != property.key)).cloned().collect();
            own.properties.extend(kept);
        }
    }
}
/// 🏷️ The property set a construction's domain attributes persist in.
pub const CAD_ATTRIBUTE_PSET: &str = "cad.attributes";
fn attribute_property_set(attributes: &[(String, semio_framework_value::DslValue)]) -> Option<PropertySet> {
    let properties: Vec<Property> = attributes
        .iter()
        .filter_map(|(key, value)| {
            let value = match value {
                semio_framework_value::DslValue::Null => return None,
                semio_framework_value::DslValue::Bool(value) => PsetValue::Boolean { value: *value },
                semio_framework_value::DslValue::Number(_) => PsetValue::Number { value: value.as_f64()? },
                semio_framework_value::DslValue::String(value) => PsetValue::Text { value: value.clone() },
                other => PsetValue::Text { value: semio_framework_pack_json::to_json_string(other) },
            };
            Some(Property { key: key.clone(), value })
        })
        .collect();
    (!properties.is_empty()).then(|| PropertySet { name: CAD_ATTRIBUTE_PSET.into(), properties })
}
/// 🏷️ The HUD step a commit run leaves: what landed, what was measured or why nothing did.
fn commit_step(outcomes: &[interaction::CommitOutcome], entries: &[CadToolEntry]) -> CadStep {
    use interaction::CommitOutcome;
    if let Some(refusal) = outcomes.iter().find_map(|outcome| if let CommitOutcome::Rejected(refusal) = outcome { Some(refusal) } else { None }) {
        return CadStep::Refused(refusal.clone());
    }
    if let Some(measure) = outcomes.iter().find_map(|outcome| if let CommitOutcome::Measured(measure) = outcome { Some(measure) } else { None }) {
        return CadStep::Measured(measure.quantity, measure.value);
    }
    if outcomes.iter().any(|outcome| matches!(outcome, CommitOutcome::Plane(_))) {
        return CadStep::PlaneSet;
    }
    if outcomes.iter().any(|outcome| matches!(outcome, CommitOutcome::Annotate(_))) {
        return CadStep::Annotated;
    }
    let created: usize = outcomes.iter().map(|outcome| match outcome {
        CommitOutcome::Objects(objects) => objects.len(),
        CommitOutcome::Replace(replacement) => replacement.created.len(),
        CommitOutcome::Curves(created) => created.len(),
        _ => 0,
    }).sum();
    let verb = outcomes.iter().rev().find_map(|outcome| match outcome {
        CommitOutcome::Move { .. } => Some(CadStep::Moved),
        CommitOutcome::Copy { .. } => Some(CadStep::Copied),
        CommitOutcome::Rotate { .. } => Some(CadStep::Rotated),
        CommitOutcome::Scale { .. } => Some(CadStep::Scaled),
        _ => None,
    });
    match (created, verb, entries.is_empty()) {
        (0, Some(verb), false) => verb,
        (count, _, false) => CadStep::Committed(count),
        _ => CadStep::Nothing,
    }
}
/// 🧭️ Commits `session` if it satisfies `can_commit`: clears the session runtime state and answers what the
/// transform tool yields for it on the panes' composed `models` — a construction's created elements, an edit's created and
/// removed ones, a copy's duplicated objects, or the relative transform of `transform.move`/`rotate`/`scale*` — as ONE tool
/// request (empty when no commit happened). A caller whose callee committed commits right after it, in the same request;
/// a caller left waiting in a state of its own stays the engagement's session. Used by both the direct-event and
/// keyed-transition REPL paths in `engagement_submit_entries` (a state reached via either path can be commit-ready,
/// e.g. box's explicit `confirm` step reachable via a keyed transition). `scene` reads the pane once, at the commit.
pub fn try_commit_session_entries(models: &CadPaneModels, scene: &dyn Fn() -> std::sync::Arc<interaction::CommitScene>, runtime: &mut CadPlayRuntime, pane: CadPaneId, session: &CadEngagementScratch) -> Vec<CadToolEntry> {
    use semio_s_artifact_cad_cad_interaction::CommitOutcome;
    if !can_commit(session) {
        return Vec::new();
    }
    let mut session = session.clone();
    if !interaction::result::settle(&mut session, scene, &next_cad_id) {
        return Vec::new();
    }
    let session = &session;
    let mut kernel = cad_brep_kernel();
    let label_count = models.model(session.pane).map_or(0, |model| model.elements.len());
    let read = scene();
    let run = interaction::commit_run(&mut kernel, session, &read, label_count, next_cad_id);
    let placed: Vec<CommitOutcome> = run.outcomes.iter().map(|outcome| read.plane.outcome_to_world(outcome.clone())).collect();
    let interaction_id = session.interaction_id.clone();
    let pane = if session.pane == pane { pane } else { session.pane };
    runtime.engagement_input.clear();
    runtime.last_finalized_interaction_id = Some(interaction_id);
    runtime.engagement_session = run.resumed.clone();
    if let Some(refusal) = run.outcomes.iter().find_map(|outcome| if let CommitOutcome::Rejected(refusal) = outcome { Some(refusal) } else { None }) {
        runtime.engagement_session.get_or_insert_with(|| interaction::reopen(session));
        runtime.notice = Some(CadStep::Refused(refusal.clone()));
    }
    let mut entries: Vec<CadToolEntry> = Vec::new();
    for outcome in &placed {
        match outcome {
            CommitOutcome::Annotate(annotation) => {
                let mut annotation = annotation.clone();
                annotation.model_definition_id = pane.model_definition_id().to_string();
                entries.push(CadToolEntry::Annotate(annotation));
            }
            CommitOutcome::Plane(plane) => {
                runtime.active_plane_id = plane.id.clone();
                entries.push(CadToolEntry::Plane(plane.clone()));
            }
            CommitOutcome::Objects(objects) => entries.extend(objects.iter().map(|object| create_object_entry(pane, object))),
            CommitOutcome::Replace(replacement) => entries.extend(replacement_entries(models, pane, replacement)),
            CommitOutcome::Curves(created) => entries.extend(replacement_entries(models, pane, &interaction::Replacement::new(created.clone(), Vec::new()))),
            CommitOutcome::Move { targets, delta } => {
                let owners = models.owners();
                let (objects, primitives): (Vec<String>, Vec<String>) = targets.iter().cloned().partition(|target| owners.contains_key(target.as_str()));
                if !objects.is_empty() {
                    entries.push(CadToolEntry::Transform(CadTransformRecord::drag(objects, *delta)));
                }
                if !primitives.is_empty() {
                    entries.push(CadToolEntry::MovePrimitives { pane, moves: primitives.into_iter().map(|id| (id, *delta)).collect() });
                }
            }
            CommitOutcome::Copy { targets, delta, count } => {
                let read: [std::cell::OnceCell<HashMap<String, CadObject>>; 4] = Default::default();
                let owners = models.owners();
                for step in 1..=*count {
                    let offset = delta.map(|component| component * f64::from(step));
                    entries.extend(targets.iter().filter_map(|target| {
                        let source_pane = *owners.get(target.as_str())?;
                        let source = read[source_pane.index()].get_or_init(|| cad_model_objects(models, source_pane).into_iter().map(|object| (object.id.clone(), object)).collect()).get(target)?;
                        Some(copy_entry(models, source_pane, source, offset))
                    }));
                }
            }
            CommitOutcome::Rotate { targets, axis, angle, offsets } => {
                entries.push(CadToolEntry::Transform(CadTransformRecord::rotate(targets.clone(), *axis, *angle)));
                entries.extend(offsets.iter().map(|(target, offset)| CadToolEntry::Transform(CadTransformRecord::drag([target.clone()], *offset))));
            }
            CommitOutcome::Scale { targets, factors, offsets } => {
                entries.push(CadToolEntry::Transform(CadTransformRecord::scale(targets.clone(), *factors)));
                entries.extend(offsets.iter().map(|(target, offset)| CadToolEntry::Transform(CadTransformRecord::drag([target.clone()], *offset))));
            }
            CommitOutcome::Measured(_) | CommitOutcome::Delegated | CommitOutcome::Rejected(_) => {}
        }
    }
    let refused = run.outcomes.iter().any(|outcome| matches!(outcome, CommitOutcome::Rejected(_)));
    if refused {
        entries.clear();
    }
    runtime.engagement_step = match &run.resumed {
        Some(resumed) if entries.is_empty() && !run.restarted && !refused => resumed.state.clone(),
        _ => commit_step(&run.outcomes, &entries).key(),
    };
    entries
}
/// ⌨️ Advances the engagement REPL for the current `engagement_input`, mutating runtime
/// session state and returning the transform-tool entries its commit yields on `models` (empty without one).
/// An empty line confirms through the state's `f` transition; a number is always a value; any other line is
/// first a transition key, then an event id, then a command line.
pub fn engagement_submit_entries(models: &CadPaneModels, scene: &dyn Fn() -> std::sync::Arc<interaction::CommitScene>, runtime: &mut CadPlayRuntime, pane: CadPaneId) -> Vec<CadToolEntry> {
    let input = runtime.engagement_input.trim().to_string();
    if let Some(session) = runtime.engagement_session.clone().filter(|session| interaction::at_end(session) && can_commit(session)) {
        if input.eq_ignore_ascii_case("x") {
            runtime.engagement_session = None;
            runtime.engagement_input.clear();
            runtime.engagement_step = "Idle".into();
            return Vec::new();
        }
        return try_commit_session_entries(models, scene, runtime, pane, &session);
    }
    if let Some(session) = runtime.engagement_session.as_mut().filter(|session| session.interaction_id == "annotate.note" && session.state == "write") {
        if !input.is_empty() && !keyed_transitions(session).iter().any(|transition| transition.key.eq_ignore_ascii_case(&input)) {
            apply_event(session, "set.text", Some(&semio_framework_value::DslValue::String(input)));
            runtime.engagement_step = session.state.clone();
            runtime.engagement_input.clear();
            let session_snapshot = session.clone();
            return try_commit_session_entries(models, scene, runtime, pane, &session_snapshot);
        }
    }
    if let Some(session) = runtime.engagement_session.as_ref() {
        let transitions = keyed_transitions(session);
        let keyed = if input.is_empty() {
            transitions.iter().find(|transition| transition.key.eq_ignore_ascii_case("f"))
        } else if interaction::line::parse_number(&input).is_some() {
            None
        } else {
            interaction::line::keyed(&transitions, &input)
        };
        if let Some(event_kind) = keyed.map(|transition| transition.event_kind.clone()) {
            let before = (session.state.clone(), session.context.clone());
            let entries = apply_engagement_transition(models, scene, runtime, pane, &event_kind);
            let unmoved = runtime.engagement_session.as_ref().is_some_and(|session| session.state == before.0 && session.context == before.1);
            if (input.is_empty() || input.eq_ignore_ascii_case("f")) && (entries.is_none() || (unmoved && entries.as_ref().is_some_and(Vec::is_empty) && runtime.notice.is_none())) {
                runtime.engagement_step = CadStep::NotYet.key();
            }
            return entries.unwrap_or_default();
        }
    }
    if input.is_empty() {
        let Some(session) = runtime.engagement_session.clone() else {
            runtime.engagement_step = CadStep::NoTool.key();
            return Vec::new();
        };
        if can_commit(&session) {
            return try_commit_session_entries(models, scene, runtime, pane, &session);
        }
        runtime.engagement_step = CadStep::NotYet.key();
        return Vec::new();
    }
    if let Some(interaction::TypedValue::Ambiguous(events)) = runtime.engagement_session.as_ref().and_then(|session| interaction::typed_value(session, &input)) {
        runtime.engagement_step = CadStep::Ambiguous(events).key();
        return Vec::new();
    }
    if let Some((event_kind, payload)) = interaction::parse_repl_line_for(&input, runtime.engagement_session.as_ref()) {
        if event_kind == CANCEL_EVENT {
            cancel_tool(runtime);
            return Vec::new();
        }
        if let Some(session) = runtime.engagement_session.as_mut() {
            if apply_event(session, &event_kind, payload.as_ref()) {
                if event_kind.starts_with("set.") {
                    interaction::remember_value(session, &event_kind);
                }
                runtime.engagement_step = session.state.clone();
                runtime.engagement_input.clear();
                let session_snapshot = session.clone();
                return try_commit_session_entries(models, scene, runtime, pane, &session_snapshot);
            }
        } else if let Some(entry) = resolve_interaction_key(&event_kind, &presented_model_definition_ids(pane.model_definition_id())) {
            start_interaction_session(runtime, pane, &entry.id);
            runtime.engagement_input.clear();
            return Vec::new();
        }
    }
    runtime.engagement_step = CadStep::Unknown(input).key();
    Vec::new()
}
/// 🚪️ The event that leaves a tool, whatever step it is in.
const CANCEL_EVENT: &str = "cancel";
/// 🚪️ Ends the running tool completely: no session, no prompt, nothing held.
pub fn cancel_tool(runtime: &mut CadPlayRuntime) {
    runtime.engagement_session = None;
    runtime.engagement_input.clear();
    runtime.engagement_step = CadStep::Idle.key();
}
/// 🔑️ Runs the session's keyed transition `event_kind`, or `None` without a session or when it does not apply.
/// A `set.*` key and `value.*` move the mark to the value a typed number sets; a cancel ends the tool.
pub fn apply_engagement_transition(models: &CadPaneModels, scene: &dyn Fn() -> std::sync::Arc<interaction::CommitScene>, runtime: &mut CadPlayRuntime, pane: CadPaneId, event_kind: &str) -> Option<Vec<CadToolEntry>> {
    if event_kind == CANCEL_EVENT {
        runtime.engagement_session.as_ref()?;
        cancel_tool(runtime);
        return Some(Vec::new());
    }
    let session = runtime.engagement_session.as_mut()?;
    if let Some(step) = match event_kind {
        "value.previous" => Some(-1),
        "value.next" => Some(1),
        _ => None,
    } {
        interaction::step_value(session, step);
        return Some(Vec::new());
    }
    if let Some(event) = event_kind.strip_prefix("value.mark:") {
        interaction::mark_value(session, event);
        return Some(Vec::new());
    }
    if event_kind.starts_with("set.") {
        interaction::mark_value(session, event_kind);
        runtime.engagement_input.clear();
        return Some(Vec::new());
    }
    let before = (session.state.clone(), session.context.clone());
    if !apply_event(session, event_kind, None) {
        return None;
    }
    runtime.engagement_input.clear();
    runtime.engagement_step = session.state.clone();
    let session_snapshot = session.clone();
    Some(try_commit_session_entries(models, scene, runtime, pane, &session_snapshot))
}
/// 🧰️ Every tool any pane offers, in catalogue order: what a palette can start.
pub fn cad_tools() -> Vec<&'static interaction::InteractionCatalogEntry> {
    let mut tools: Vec<&'static interaction::InteractionCatalogEntry> = Vec::new();
    for pane in CadPaneId::all() {
        for entry in presented_model_definition_ids(pane.model_definition_id()).into_iter().flat_map(interaction::list_interactions_for_model_definition) {
            if tools.iter().all(|known| known.id != entry.id) {
                tools.push(entry);
            }
        }
    }
    tools
}
/// 🪟️ Whether the view of `pane` offers the tool `interaction_id`.
pub fn cad_pane_offers_tool(pane: CadPaneId, interaction_id: &str) -> bool {
    interaction::interaction_by_id(interaction_id).is_some_and(|entry| presented_model_definition_ids(pane.model_definition_id()).contains(&entry.model_definition_id.as_str()))
}
/// 🧱️ The tool that draws an object of `typology` in `pane`.
pub fn cad_typology_tool(pane: CadPaneId, typology: &str) -> Option<&'static interaction::InteractionCatalogEntry> {
    presented_model_definition_ids(pane.model_definition_id()).into_iter().flat_map(interaction::list_interactions_for_model_definition).find(|entry| entry.produces_typology == typology)
}
/// 🏁️ Starts a fresh engagement session for `interaction_id` in `pane` (used by
/// `engagementPossibleSelect`'s start-by-id path and `engagementRepeatLast`).
pub fn start_interaction_session(runtime: &mut CadPlayRuntime, pane: CadPaneId, interaction_id: &str) -> bool {
    let Some(entry) = interaction::interaction_by_id(interaction_id) else {
        return false;
    };
    runtime.engagement_session = start_session(&entry.id, pane);
    if let Some(session) = runtime.engagement_session.as_mut() {
        let _ = apply_event(session, "start", None);
    }
    runtime.engagement_step = runtime.engagement_session.as_ref().map_or_else(|| "Idle".into(), |session| session.state.clone());
    true
}
/// 🔀️ WORKFLOWS-END-TO-END-TYPED-PORTS: the typed-command counterpart of the pre-B1
/// `mesh_selection_ids` (JSON-args) helper — falls back to the current selection when the command
/// carries no explicit ids.
pub fn ids_or_selection(ids: &[String], fallback: &[String]) -> Vec<String> {
    if ids.is_empty() {
        fallback.to_vec()
    } else {
        ids.to_vec()
    }
}
/// 🩹️ Typed-command counterpart of a raw JSON patch value: `CadCommand::PatchObject`/
/// `PatchSelection`/`PatchCadPlayReference` all carry `value: Option<String>` (the typed channel has no
/// single Rust type spanning "maybe a string, maybe a number, maybe a bool") — this recovers the
/// `DslValue` shape `object_patch_from_field`/`resolve_number_edit` already expect, dispatching
/// on the same field-name vocabulary those helpers use (bool fields by name, everything else tried as a
/// number first, falling back to a string).
pub fn command_value_json(field: &str, value: &str) -> semio_framework_value::DslValue {
    match field {
        "hidden" | "locked" => value.parse::<bool>().map_or(semio_framework_value::DslValue::Null, semio_framework_value::DslValue::Bool),
        "label" | "layer" | "node" | "color" | "material" => semio_framework_value::DslValue::String(value.into()),
        _ => value.parse::<f64>().map_or_else(|_| semio_framework_value::DslValue::String(value.into()), semio_framework_value::DslValue::float),
    }
}
//#endregion 🔖️Helpers
//#region 🔖️Io
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — the implicit document ports (`3d.cad`,
/// `ThreeD×Brep`) plus `spatial:in` for typed modelspace archives, `geometry:in` for incoming 3D
/// geometry, and `brep:out` for independent downstream exports.
pub fn cad_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: "cad.scene".into(),
        artifact_media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "spatial:in".into(),
                label: LocalizedLabel::native("Spatial modelspace", "Raummodell"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Value },
                kind_id: None,
                required: false,
                multiplicity: semio_framework::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "geometry:in".into(),
                label: LocalizedLabel::native("Geometry", "Geometrie"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Any },
                kind_id: None,
                required: false,
                multiplicity: semio_framework::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "brep:out".into(),
                label: LocalizedLabel::native("Brep", "B-Rep"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep },
                kind_id: Some("3d.cad".into()),
                required: false,
                multiplicity: semio_framework::PortMultiplicity::Many,
            },
        ],
        export_formats: vec![],
        import_formats: vec!["spatial.modelspace".into()],
        artifact: semio_plugin::ArtifactPresentation { id: "3d.cad".into(), name: "3D CAD".into(), dimension: "3d".into(), component_kind: "cad".into() },
    }
}
//#endregion 🔖️Io
//#region 🔖️Commands
/// 🧵️ Per-dispatch app-struct state: a read-only [`CadInteractionSnapshot`] of the framework's `"cad"` domain — the
/// `semio_plugin::app_commands!`-generated `dispatch` has no way to thread `InteractionView` itself (see that
/// macro's own doc comment on `ctx`), so the dispatch builds the snapshot once and hands it down through this app-owned
/// context — the addressed view, and the addressed window's engagement transient in (`window_transient`) and out
/// (`next_window_transient`, design §17.4).
pub struct CadDispatchCtx {
    pub interaction: CadInteractionSnapshot,
    pub view_state: Option<ViewModel>,
    pub window_transient: CadWorldWindowTransient,
    pub next_window_transient: Option<CadWorldWindowTransient>,
}
impl CadDispatchCtx {
    /// 🧵️ A dispatch over `interaction` from `view_state`, whose window holds `window_transient`.
    pub fn new(interaction: CadInteractionSnapshot, view_state: Option<ViewModel>, window_transient: CadWorldWindowTransient) -> Self {
        Self { interaction, view_state, window_transient, next_window_transient: None }
    }
}
/// 🧹️ The dispatch owns a clone of the host view; its ordered window maps must be retired explicitly before the clone dies,
/// on every path (success, refusal, cancel, panic-free early return).
impl Drop for CadDispatchCtx {
    fn drop(&mut self) {
        if let Some(mut view) = self.view_state.take() {
            std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
            std::mem::take(&mut view.tool_run_trace_cursor_by_window_id).retire_cold();
        }
    }
}
//#endregion 🔖️Commands

#[path = "📋️clipboard/🦀️.rs"]
pub mod clipboard;

#[path = "🪧️step/🦀️.rs"]
pub mod step;
pub use step::CadStep;

#[cfg(test)]
include!("🧪️tests/🔬️notice-unit/🦀️.rs");

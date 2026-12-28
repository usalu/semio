//! 🧭️ Lowpoly play app — the borrowed read view (projection + config) and the pure config/selection
//! helpers threaded through commands, panels and window renders. Every helper here takes `LowpolyConfig`
//! (an app-only view-state type) as a parameter, so per the DocumentHelpers placement rule these stay at
//! app level no matter how many taxonomy nodes consume them — artifacts must never depend on apps.
//!
//! 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the mesh domain's selection/hover now
//! lives in the framework's `InteractionState`, never in `LowpolyConfig` — see `🔖️MeshDomain` below for
//! the target-id scheme (`"lowpoly-document.<objectId>[.<granularity>.<id>]"`, the SAME ids the Document
//! panel tree (`📌️panels/🗿️artifact`) already renders, so a click there and the framework's `UiTree`
//! presence auto-stamp share one id space) and `selection_from_interaction`, the boundary that turns a
//! resolved `InteractionView` into the engine's `LowpolySelection`.

extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

//#region 🧩️Modules
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod lowpoly {
        #[path = "../🖌️session/🦀️.rs"]
        pub mod session;
        #[path = "../🗣️terminology/🦀️.rs"]
        pub mod terminology;
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument;
pub use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument as LowpolyComputeDocument;
use crate::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolySelection, snapshot::LowpolySelectionTargets, snapshot::LowpolySnapshot};
use semio_plugin::app::InteractionView;

//#region 🔖️View
/// 🧭️ A borrowed read view — the document projection plus the config — threaded into the
/// render/panel/utility/scene builders.
#[derive(Clone, Copy)]
pub struct LowpolyView<'a> {
    pub snapshot: &'a LowpolySnapshot,
    pub config: &'a LowpolyConfig,
}
//#endregion 🔖️View

//#region 🔖️ActiveObject
pub fn resolve_active_object_id(snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> String {
    if snapshot.objects.iter().any(|object| object.id == config.active_object_id) {
        config.active_object_id.clone()
    } else {
        snapshot.objects.first().map(|object| object.id.clone()).unwrap_or_default()
    }
}

pub fn active_object<'a>(view: LowpolyView<'a>) -> Option<&'a LowpolyObject> {
    let id = resolve_active_object_id(view.snapshot, view.config);
    view.snapshot.objects.iter().find(|object| object.id == id)
}
//#endregion 🔖️ActiveObject

//#region 🔖️Selection
/// 🕸️ The read session of a render ([`LowpolyDocument::view`]), its active object and selection those of `ctx`; `None`
/// when a mesh does not decode. Render call sites carry no selection, which geometry and textures never read.
pub fn build_doc(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Option<LowpolyDocument> {
    LowpolyDocument::view(snapshot, session_object_id(snapshot, config, ctx), ctx.current_selection().clone()).ok()
}

/// 🎯️ Resolves the gesture's object from transient selection and the current snapshot.
pub fn session_object_id(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> String {
    ctx.selection_object_id().filter(|id| snapshot.objects.iter().any(|object| object.id == *id)).map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string)
}

/// 🔊️ `build_doc` with the engine's own refusal (no managed mesh, a damaged mesh) kept, for the command path that must
/// report WHY a compute session could not be built.
pub fn try_build_doc(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<LowpolyDocument, String> {
    let active = session_object_id(snapshot, config, ctx);
    let objects = snapshot.objects.iter().map(|object| LowpolyObject { id: object.id.clone(), name: object.name.clone(), transform: object.transform.clone(), smooth_shading: object.smooth_shading, mesh: object.mesh.clone(), paint_layers: Vec::new(), texture_size: object.texture_size, mesh_content: String::new(), mesh_state: object.mesh_state.clone() }).collect();
    LowpolyDocument::with_context(LowpolySnapshot { schema: snapshot.schema.clone(), objects, groups: snapshot.groups.clone() }, active, ctx.current_selection().clone()).map_err(|error| error.to_string())
}

pub fn document_target_row_id(object_id: &str, mode: &str, id: u32) -> String {
    format!("lowpoly-document.{object_id}.{mode}.{id}")
}

pub fn document_object_row_id(object_id: &str) -> String {
    format!("lowpoly-document.{object_id}")
}

pub fn object_index_for(snapshot: &LowpolySnapshot, object_id: &str) -> usize {
    snapshot.objects.iter().position(|object| object.id == object_id).unwrap_or(0)
}
//#endregion 🔖️Selection

//#region 🔖️MeshDomain
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the "mesh" interaction domain's own
/// id/granularity vocabulary. `InteractionTarget.id` reuses the Document panel tree's own row ids
/// (`document_object_row_id`/`document_target_row_id`) verbatim — a click there and the framework's
/// `UiTree` presence auto-stamp (`PanelTreeBuilder::interaction_domain`) then share one id namespace,
/// no separate translation table. u32 component ids stringify into that row-id shape at this boundary;
/// `parse_mesh_target_id`/`selection_from_interaction` own the round-trip back.
pub const MESH_INTERACTION_DOMAIN: &str = "mesh";
pub const MESH_GRANULARITY_OBJECT: &str = "object";

/// 🔎️ Parses a mesh-domain target id back into `(objectId, Option<(granularity, numericId)>)` — the
/// second slot is `None` for an object-granularity row (`"lowpoly-document.<objectId>"`).
pub fn parse_mesh_target_id(id: &str) -> Option<(String, Option<(String, u32)>)> {
    let rest = id.strip_prefix("lowpoly-document.")?;
    let mut parts = rest.splitn(3, '.');
    let object_id = parts.next()?.to_string();
    match (parts.next(), parts.next()) {
        (Some(mode), Some(raw_id)) => raw_id.parse::<u32>().ok().map(|numeric| (object_id, Some((mode.to_string(), numeric)))),
        _ => Some((object_id, None)),
    }
}

/// 🕹️ Builds the engine-facing `LowpolySelection` for `active_object_id` from the framework's CURRENT
/// mesh-domain selection — the boundary where `interaction.selection("mesh")` (`String` ids) crosses
/// into `LowpolyDocument`'s per-object `u32` component ids. The active object's numeric ids are
/// accompanied by all original target keys for commands that operate on several objects.
///
/// 🎯️ Reads the granularity off `DomainSelection.granularity` itself — `next_selection` (the
/// framework's own pure machine) stamps this from the LAST picked target's granularity on every
/// `interactionSelect`, whereas `InteractionView::active_granularity` only changes on an explicit
/// `setInteractionGranularity` dispatch (a separate "what the NEXT pick defaults to" concern) and would
/// silently stay "object" for a plain face pick that never touched it.
pub fn selection_from_interaction(active_object_id: &str, interaction: &InteractionView<'_>) -> LowpolySelection {
    selection_from_state(active_object_id, interaction.selection(MESH_INTERACTION_DOMAIN))
}

/// 🧬️ Typed retained reducers read the same immutable domain selection directly from their
/// scheduler-owned request context, without manufacturing a host-only `InteractionView`.
pub fn selection_from_state(active_object_id: &str, selected: &protocol::DomainSelection) -> LowpolySelection {
    let granularity = if selected.granularity.is_empty() { MESH_GRANULARITY_OBJECT } else { selected.granularity.as_str() };
    let mode = LowpolyDocument::normalize_selection_mode(granularity);
    let ids: Vec<u32> = selected.ids.iter().filter_map(|raw| parse_mesh_target_id(raw)).filter(|(object_id, _)| object_id == active_object_id).filter_map(|(_, component)| component.map(|(_, numeric)| numeric)).collect();
    LowpolySelection { targets: LowpolySelectionTargets::default(), keys: selected.ids.clone(), mode, ids }
}

/// 🎯️ The object the live mesh-domain selection addresses — the LAST selected target's object, so a
/// pick on another object's face makes that object the edit target. `None` for an empty selection.
pub fn selection_object_id(snapshot: &LowpolySnapshot, selected: &protocol::DomainSelection) -> Option<String> {
    selected.ids.iter().rev().filter_map(|raw| parse_mesh_target_id(raw)).map(|(object_id, _)| object_id).find(|object_id| snapshot.objects.iter().any(|object| &object.id == object_id))
}

/// 🎯️ The object every command and the Model window edit: the selection's object, else the config's.
pub fn active_object_for_selection(snapshot: &LowpolySnapshot, config: &LowpolyConfig, selected: &protocol::DomainSelection) -> String {
    selection_object_id(snapshot, selected).unwrap_or_else(|| resolve_active_object_id(snapshot, config))
}

/// 🕹️ What the Model window's World3d scene needs of the live mesh domain: the granularity the next
/// pick targets, the selected object ids and the selected component ids on the active object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LowpolyWorldSelection {
    pub granularity: String,
    pub active_object_id: String,
    pub object_ids: Vec<String>,
    pub component_ids: Vec<u32>,
    /// 🎨️ Object-qualified selected components across the mesh domain.
    pub component_selection_ids: Vec<String>,
    /// 🖱️ The object the pointer is over (an instance id), and the component under it when the hover
    /// addressed one — what `World3dHost` paints as `hoveredId` / `hoveredComponent`.
    pub hovered_object_id: Option<String>,
    pub hovered_component: Option<LowpolyHoveredComponent>,
}

/// 🖱️ One hovered mesh component: `(object, granularity, id)` off the mesh domain's pointer channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LowpolyHoveredComponent {
    pub object_id: String,
    pub mode: String,
    pub id: u32,
}

/// 🖱️ The mesh domain's live pointer hover, parsed back into object/component terms. The host's hover
/// verb carries the same `lowpoly-document.<object>[.<granularity>.<n>]` ids its picks do.
pub fn hovered_from_state(hover: Option<&protocol::DomainHover>) -> (Option<String>, Option<LowpolyHoveredComponent>) {
    let Some((object_id, component)) = hover.and_then(|hover| hover.ids.first()).and_then(|raw| parse_mesh_target_id(raw)) else { return (None, None) };
    let component = component.map(|(mode, id)| LowpolyHoveredComponent { object_id: object_id.clone(), mode, id });
    (Some(object_id), component)
}

pub fn world_selection_from_state(snapshot: &LowpolySnapshot, config: &LowpolyConfig, selected: &protocol::DomainSelection, active_granularity: Option<&str>) -> LowpolyWorldSelection {
    world_selection_with_hover(snapshot, config, selected, active_granularity, None)
}

/// 🖱️ `world_selection_from_state` plus the pointer hover of the same domain.
pub fn world_selection_with_hover(snapshot: &LowpolySnapshot, config: &LowpolyConfig, selected: &protocol::DomainSelection, active_granularity: Option<&str>, hover: Option<&protocol::DomainHover>) -> LowpolyWorldSelection {
    let (hovered_object_id, hovered_component) = hovered_from_state(hover);
    let active_object_id = active_object_for_selection(snapshot, config, selected);
    let granularity = active_granularity.filter(|granularity| !granularity.is_empty()).or((!selected.granularity.is_empty()).then_some(selected.granularity.as_str())).unwrap_or(MESH_GRANULARITY_OBJECT).to_string();
    let mut object_ids = Vec::new();
    let mut component_ids = Vec::new();
    let mut component_selection_ids = Vec::new();
    for (raw, (object_id, component)) in selected.ids.iter().filter_map(|raw| parse_mesh_target_id(raw).map(|target| (raw, target))) {
        match component {
            None => {
                if !object_ids.contains(&object_id) {
                    object_ids.push(object_id);
                }
            }
            Some((mode, id)) if mode == granularity => {
                component_selection_ids.push(raw.clone());
                if object_id == active_object_id { component_ids.push(id); }
            },
            Some(_) => {}
        }
    }
    LowpolyWorldSelection { granularity, active_object_id, object_ids, component_ids, component_selection_ids, hovered_object_id, hovered_component }
}
//#endregion 🔖️MeshDomain

//#region 🔖️Utility
pub fn is_paint_tool(tool_id: &str) -> bool {
    matches!(tool_id, "brush" | "eraser" | "fill" | "eyedropper")
}

pub fn primitive_kind(kind: &str) -> &str {
    match kind {
        "sphere" | "ico" => "ico_sphere",
        other => other,
    }
}

pub fn mirror_axis_from_param(params: &serde_json::Value) -> semio_framework_3d::mesh::MirrorAxis {
    match utility_param_u32(params, "mirrorAxis", 0) {
        1 => semio_framework_3d::mesh::MirrorAxis::Y,
        2 => semio_framework_3d::mesh::MirrorAxis::Z,
        _ => semio_framework_3d::mesh::MirrorAxis::X,
    }
}

pub fn utility_param_f32(params: &serde_json::Value, key: &str, default: f32) -> f32 {
    params.get(key).and_then(|value| value.as_f64()).map(|v| v as f32).filter(|v| v.is_finite()).unwrap_or(default)
}

/// 🎛️ A boolean utility param (the gumball handle-group switches live here, beside the snap grid).
pub fn utility_param_bool(params: &serde_json::Value, key: &str, default: bool) -> bool {
    params.get(key).and_then(|value| value.as_bool()).unwrap_or(default)
}

/// 🎛️ The composable gumball's three handle groups, every one on unless a toggle turned it off.
pub const GUMBALL_MOVE_PARAM: &str = "gumballMove";
pub const GUMBALL_ROTATE_PARAM: &str = "gumballRotate";
pub const GUMBALL_SCALE_PARAM: &str = "gumballScale";

pub fn utility_param_u32(params: &serde_json::Value, key: &str, default: u32) -> u32 {
    params.get(key).and_then(|value| value.as_u64()).map_or(default, |v| v as u32)
}

pub fn utility_param_f64(params: &serde_json::Value, key: &str, default: f64) -> f64 {
    utility_param_f32(params, key, default as f32) as f64
}

/// 🧮️ Parses `config.utility_params_json` back into a `serde_json::Value` — the flattened
/// `LowpolyConfig` field carries it as canonical JSON text since a raw `Value` field has no direct
/// DSL binding. The return type stays `serde_json::Value` (fully qualified, no `use`): every
/// consumer of this fn's output outside this ticket's 7-file slice (`🎮️commands/🔷️mesh-edit`,
/// `🖌️session`, `🛠️options/🧲️snap`/`🖌️paint-params-brush`/`🧽️paint-params-eraser`) still expects
/// that exact type, so only the parse itself routes off `serde_json::from_str` — through
/// `semio_framework_pack_json::from_json_str` (the first-party JSON-text parser, ticket
/// `26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS`) into a `DslValue`, bridged
/// to `serde_json::Value` at this one boundary.
pub fn utility_params_value(config: &LowpolyConfig) -> serde_json::Value {
    semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&config.utility_params_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| (&value).into()).unwrap_or_default()
}


//#endregion 🔖️Utility

//#region 🔖️ObjectFlags
/// 🙈️ Utility-param key of the objects this user hid: local view state, persisted on this device and never shared.
pub const HIDDEN_OBJECTS_PARAM: &str = "hiddenObjects";
/// 🔒️ Utility-param key of the objects this user locked against own edits: local view state, never shared.
pub const LOCKED_OBJECTS_PARAM: &str = "lockedObjects";

/// 📋️ The object ids listed under a utility param.
pub fn flagged_objects(config: &LowpolyConfig, key: &str) -> Vec<String> {
    utility_params_value(config).get(key).and_then(serde_json::Value::as_array).map(|ids| ids.iter().filter_map(serde_json::Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

/// 🔒️ Refuses an edit of any locked object among `ids`.
pub fn ensure_objects_unlocked(config: &LowpolyConfig, ids: &[String]) -> Result<(), semio_plugin::Fault> {
    let locked = flagged_objects(config, LOCKED_OBJECTS_PARAM);
    ids.iter().find(|id| locked.contains(id)).map_or(Ok(()), |id| Err(semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind::ObjectLocked.fault(id.clone())))
}

/// 👁️ The document without the hidden objects — what is drawn, picked, framed and exported as geometry.
pub fn visible_snapshot<'a>(snapshot: &'a LowpolySnapshot, config: &LowpolyConfig) -> std::borrow::Cow<'a, LowpolySnapshot> {
    let hidden = flagged_objects(config, HIDDEN_OBJECTS_PARAM);
    if !snapshot.objects.iter().any(|object| hidden.contains(&object.id)) {
        return std::borrow::Cow::Borrowed(snapshot);
    }
    std::borrow::Cow::Owned(LowpolySnapshot { schema: snapshot.schema.clone(), objects: snapshot.objects.iter().filter(|object| !hidden.contains(&object.id)).cloned().collect(), groups: snapshot.groups.clone() })
}
//#endregion 🔖️ObjectFlags

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn component_highlight_lane_preserves_instance_identity() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🎯️component-highlights/🔣️.json")).unwrap();
        let objects = ["a", "b"].into_iter().map(|id| LowpolyObject { id: id.into(), name: id.into(), transform: Default::default(), smooth_shading: false, mesh: None, paint_layers: Vec::new(), texture_size: None, mesh_content: String::new(), mesh_state: None }).collect();
        let snapshot = LowpolySnapshot { objects, ..Default::default() };
        for case in fixture["cases"].as_array().unwrap() {
            let mut selected = protocol::DomainSelection::default();
            selected.granularity = case["mode"].as_str().unwrap().into();
            selected.ids = case["targets"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
            let result = world_selection_from_state(&snapshot, &LowpolyConfig::default(), &selected, None);
            assert_eq!(result.component_selection_ids, selected.ids);
            assert_eq!(result.active_object_id, "b");
            assert_eq!(result.component_ids, vec![0]);
            assert!(result.object_ids.is_empty());
        }
    }

    #[test]
    fn component_selection_preserves_all_object_keys() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎮️commands/🗂️selection/🧪️multi-object.json")).unwrap();
        let mut selected = protocol::DomainSelection::default();
        selected.granularity = fixture["granularity"].as_str().unwrap().into();
        selected.ids = fixture["keys"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect();
        let selection = selection_from_state(fixture["active"].as_str().unwrap(), &selected);
        assert_eq!(selection.keys, selected.ids);
        assert_eq!(selection.ids, vec![2]);
    }
}

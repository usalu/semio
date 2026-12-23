//! 👁️ Preview of the instance-local progressive or completed fill at its exact source revision.

use crate::schema::snapshot::cell_key;
use crate::schema::scene_internals::volume::cell_at;
use crate::editor::grid3d::modes::edit::tools::fill::{self, Grid3dFillPayload};
use crate::editor::grid3d::modes::edit::windows::grid;
use crate::editor::grid3d::window::Grid3dWindowConfig;
use crate::schema::scene_internals::volume::{document_states, volume, CellState, Marks};
use crate::standards::v1::subsets::any::io::text::inferences::scene_projection::volume_json;
use crate::editor::grid3d::transient::Grid3dTransient;




use crate::Grid3dSnapshot;
use semio_plugin::world3d_camera_json;
use semio_plugin::world3d_scene;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_plugin::WorldSunConfig;
use semio_plugin::plugin_app_close_prelude::SurfaceKind;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "wfc-grid3d-preview";
pub const BODY_KEY: &str = "wfc.grid3d.preview";
pub const SURFACE_ID: &str = "wfc.grid3d.preview";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 👁️ Declares the read-only editor window that presents the current fill.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Preview", "Vorschau"),
        body_key: BODY_KEY.into(),
        surface_kind: semio_plugin::SurfaceKind::World3d,
        icon_id: "preview".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: vec![semio_plugin::InteractionRef::new(grid::INTERACTION_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

/// 🪪️ A result is visible only at its exact canonical render revision.
pub fn source_matches(source:&[u8],revision:Option<&[u8;32]>)->bool {revision.is_some_and(|revision|source==revision.as_slice())}

/// 🪣️ Only a running fill at the current document revision supplies a live preview.
pub fn select_fill_payload<R:std::io::Read>(tool_id:&str,state:semio_framework_tool_run::ToolRunState,base_revision:&[u8;32],reader:R,revision:Option<&[u8;32]>)->Option<Grid3dFillPayload>{
    if (tool_id!=fill::TOOL_ID&&tool_id!=fill::COLLAPSE_TOOL_ID)||matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted)||!source_matches(base_revision,revision){return None;}
    let payload:Grid3dFillPayload=serde_json::from_reader(reader).ok()?;
    ((state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done)&&source_matches(&payload.source_revision,revision)).then_some(payload)
}
pub fn live_fill_payload(tool_run:Option<semio_plugin::OriginalToolRunView<'_>>,revision:Option<&[u8;32]>)->Option<Grid3dFillPayload>{
    let run=tool_run?;select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?,revision)
}

/// 🏁️ The collapse the windows show: the live run at this revision, else the completed one in the transient.
pub fn shown_payload(transient:&Grid3dTransient,tool_run:Option<semio_plugin::OriginalToolRunView<'_>>,revision:Option<&[u8;32]>)->Option<Grid3dFillPayload>{
    stored_or_live(transient,live_fill_payload(tool_run,revision),revision)
}
/// 🕰️ Whether the stored result was solved for another revision of the document.
pub fn outdated(transient:&Grid3dTransient,revision:Option<&[u8;32]>)->bool {
    Grid3dFillPayload::decode(transient.payload_json.as_bytes()).is_some_and(|payload|payload.done&&!source_matches(&payload.source_revision,revision))
}
/// 🗄️ The live payload wins; a stored one counts only when finished at this exact revision.
pub fn stored_or_live(transient:&Grid3dTransient,live:Option<Grid3dFillPayload>,revision:Option<&[u8;32]>)->Option<Grid3dFillPayload>{
    let stored = Grid3dFillPayload::decode(transient.payload_json.as_bytes()).filter(|payload|payload.done&&payload.parts==0&&source_matches(&payload.source_revision,revision));
    match (live, stored) {
        (Some(live), Some(stored)) if live.done && stored.count > live.count => Some(stored),
        (live, stored) => live.or(stored),
    }
}

/// 🚦️ The document's cell states overlaid with what the collapse decided, and where its search is.
pub fn shown_states(document: &Grid3dSnapshot, payload: Option<&Grid3dFillPayload>) -> (Vec<CellState>, Marks) {
    let mut states = document_states(document);
    let Some(payload) = payload else { return (states, Marks::default()) };
    for (offset, shown) in payload.states().into_iter().enumerate() {
        let Some(state) = states.get_mut(payload.first as usize + offset) else { break };
        *state = match (*state, shown) {
            (CellState::Masked, _) => CellState::Masked,
            (CellState::Pinned(tile), CellState::Decided(_)) => CellState::Pinned(tile),
            (CellState::Restricted(_), CellState::Open(count)) => CellState::Restricted(count),
            (_, shown) => shown,
        };
    }
    let cells = |list: &[u32]| list.iter().map(|&index| index as usize).collect();
    let conflict = payload.conflict.map(|index| index as usize);
    let (contradiction, retracted) = match conflict {
        Some(index) if states.get(index) == Some(&CellState::Contradiction) => (conflict, None),
        _ => (None, conflict),
    };
    let mut undone: std::collections::BTreeSet<usize> = cells(&payload.undone);
    undone.extend(retracted);
    (states, Marks { active: payload.active.map(|index| index as usize), wave: cells(&payload.wave), contradiction, retracted, undone })
}

//#region 🔖️Render
/// 👁️ The collapse as it stands: open cells with their candidate count, decided ones as tiles.
pub fn render(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, selected: &[String], payload: Option<&Grid3dFillPayload>, locale: semio_ui_locale::Locale, requests: Option<semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    world_surface(SURFACE_ID, scene(document, config, selected, payload), semio_plugin::surface_name(locale, "Preview", "Vorschau"), requests)
}

/// 🚚️ A world body: paged when the renderer receives pages, so a large grid is not cut at the body limit, else inline.
pub fn world_surface(id: &str, scene: semio_ui_declaration::ui::World3dScene, name: &str, requests: Option<semio_plugin::WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    match requests {
        Some(requests) => semio_plugin::scene_surface_with_resources(id, SurfaceKind::World3d, scene, name, None, &requests),
        None => semio_plugin::scene_surface(id, SurfaceKind::World3d, &scene, name, None),
    }
}

/// 👁️ The scene `render` paints.
pub fn scene(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, selected: &[String], payload: Option<&Grid3dFillPayload>) -> semio_ui_declaration::ui::World3dScene {
    let (position, target) = super::grid::framed_camera(document, config);
    let (states, marks) = shown_states(document, payload);
    let volume = volume(document, &states, config.layers(), &marks);
    let (meshes, instances) = volume_json(&volume);
    let mut scene = semio_ui_declaration::ui::World3dScene {
        domain_id: Some(grid::INTERACTION_DOMAIN.into()),
        domain_granularity_id: Some(grid::INTERACTION_GRANULARITY_CELL.into()),
        status_json: Some(status_json(document, payload)),
        ..world3d_scene(
            world3d_camera_json(position, target, 45.0),
            meshes,
            instances,
            semio_plugin::world3d_selection_json_with_granularity("interactionSelect", selected, None, Some(grid::INTERACTION_GRANULARITY_CELL)),
            &WorldSunConfig::default(),
        )
    };
    scene.instances_delta_json = payload.and_then(|payload| payload.changed.as_ref().map(|changed| instances_delta_json(document, &scene.instances_json, payload.revision, changed)));
    scene
}

/// 🚚️ The instances of the changed cells, for a host that holds the tick before this one.
pub fn instances_delta_json(document: &Grid3dSnapshot, instances_json: &str, revision: u32, changed: &[u32]) -> String {
    let keys: std::collections::BTreeSet<String> = changed.iter().map(|&index| {
        let (x, y, z) = cell_at(document, index as usize);
        cell_key(x, y, z)
    }).collect();
    let instances: Vec<serde_json::Value> = serde_json::from_str(instances_json).unwrap_or_default();
    let count = instances.len();
    let records: Vec<serde_json::Value> = instances.into_iter().filter(|record| record["id"].as_str().is_some_and(|id| keys.contains(id))).collect();
    serde_json::json!({ "base": revision.wrapping_sub(1), "revision": revision, "count": count, "changed": records, "removed": [] }).to_string()
}

/// 🩺️ The one-line verdict the window chrome shows. Kept short on purpose — an oversized status
/// string fails the WHOLE surface's admission, not just this field.
pub fn status_json(document: &Grid3dSnapshot, payload: Option<&Grid3dFillPayload>) -> String {
    let total = (document.width as usize) * (document.height as usize) * (document.depth as usize);
    let cells = total.saturating_sub(document.masked.len().min(total));
    let state = match payload {
        None => "unsolved",
        Some(payload) if payload.contradiction => "contradiction",
        Some(payload) if !payload.done => "running",
        Some(payload) if (payload.decided as usize) < cells => "partial",
        Some(_) => "solved",
    };
    let fields = vec![
        ("state".to_string(), semio_framework_pack_json::Value::String(state.to_string())),
        ("solved".to_string(), semio_framework_pack_json::Value::from(payload.map_or(0, |payload| u64::from(payload.decided)))),
        ("cells".to_string(), semio_framework_pack_json::Value::from(cells as u64)),
        ("seed".to_string(), semio_framework_pack_json::Value::from(document.seed)),
    ];
    semio_framework_pack_json::to_string(&semio_framework_pack_json::object(fields))
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

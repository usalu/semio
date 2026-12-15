//! 👁️ Preview of the instance-local progressive or completed fill at its exact source revision.

use crate::editor::grid3d::modes::edit::tools::fill::{self, Grid3dFillPayload};
use crate::editor::grid3d::window::Grid3dWindowConfig;
use crate::schema::inferences::Grid3dAssignment;
use crate::editor::grid3d::transient::Grid3dTransient;




use crate::Grid3dSnapshot;
use semio_plugin::world3d_camera_json;
use semio_plugin::world3d_scene;
use semio_plugin::world3d_selection_json;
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
        interactions: Vec::new(),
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
    if tool_id!=fill::TOOL_ID||matches!(state,semio_framework_tool_run::ToolRunState::Aborting|semio_framework_tool_run::ToolRunState::Aborted|semio_framework_tool_run::ToolRunState::Faulted)||!source_matches(base_revision,revision){return None;}
    let payload:Grid3dFillPayload=serde_json::from_reader(reader).ok()?;
    ((state!=semio_framework_tool_run::ToolRunState::Finalized||payload.done)&&source_matches(&payload.source_revision,revision)).then_some(payload)
}
/// 🪣️ The live tick with its instance lane: a delta is resolved through the run's local fold and carries the lane that fold last applied; a keyframe carries one only when the fold sits at that very tick.
pub fn live_fill(tool_run:Option<semio_plugin::OriginalToolRunView<'_>>,revision:Option<&[u8;32]>)->Option<(Grid3dFillPayload,Option<fill::Grid3dFillLane>)>{
    let run=tool_run?;
    let tick=select_fill_payload(run.tool_id,run.state,&run.identity.base_revision,run.payload?.reader()?,revision)?;
    fill::Grid3dFillFolds::resolve(run.identity.id,tick)
}
pub fn live_fill_payload(tool_run:Option<semio_plugin::OriginalToolRunView<'_>>,revision:Option<&[u8;32]>)->Option<Grid3dFillPayload>{
    live_fill(tool_run,revision).map(|(payload,_)|payload)
}

/// 🏁️ Completed fills live in the app transient; an unsolved or stale document remains empty.
pub fn paint_assignments(transient:&Grid3dTransient,tool_run:Option<semio_plugin::OriginalToolRunView<'_>>,revision:Option<&[u8;32]>)->(Vec<Grid3dAssignment>,bool){
    paint_assignments_from_payload(transient,live_fill_payload(tool_run,revision),revision)
}
/// 🚚️ The instance-lane JSON of one paint: the folded tick's own `changed` and `removed` while a live fill supplies a lane, else one full generation.
pub fn lane_json(document:&Grid3dSnapshot,lane:Option<&fill::Grid3dFillLane>,assignments:&[Grid3dAssignment])->String{
    use crate::standards::v1::subsets::any::io::text::inferences::scene_projection::{preview_instances_delta_json,preview_instances_lane_json};
    let Some(lane)=lane else{return preview_instances_delta_json(document,&[],assignments,1)};
    let changed:Vec<Grid3dAssignment>=lane.changed.iter().map(|((x,y,z),tile)|Grid3dAssignment{x:*x,y:*y,z:*z,tile_id:tile.clone()}).collect();
    preview_instances_lane_json(document,lane.base,lane.revision,lane.count,&changed,&lane.removed)
}
pub fn paint_assignments_from_payload(transient:&Grid3dTransient,live:Option<Grid3dFillPayload>,revision:Option<&[u8;32]>)->(Vec<Grid3dAssignment>,bool){
    let payload=live.or_else(||Grid3dFillPayload::decode(transient.payload_json.as_bytes()).filter(|payload|payload.done&&source_matches(&payload.source_revision,revision)));
    let Some(payload)=payload else{return (Vec::new(),true)};
    if payload.contradiction{return (Vec::new(),false)}
    let mut assignments=payload.decided_assignments();
    if !payload.done {for event in &payload.trace {
        assignments.retain(|cell|cell.x!=event.x||cell.y!=event.y||cell.z!=event.z);
        assignments.push(Grid3dAssignment{x:event.x,y:event.y,z:event.z,tile_id:event.tile_id.clone()});
    }
    }
    (assignments,true)
}

//#region 🔖️Render
/// 👁️ The solved scene. A contradiction paints the empty instance set and says so in the status line,
/// rather than failing the surface.
pub fn render(document: &Grid3dSnapshot, config: &Grid3dWindowConfig, transient:&Grid3dTransient, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, revision:Option<&[u8;32]>, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    let (position, target) = super::grid::framed_camera(document, config);
    let live=live_fill(tool_run,revision);
    let lane=live.as_ref().and_then(|(_,lane)|lane.clone());
    let (assignments,satisfiable)=paint_assignments_from_payload(transient,live.map(|(payload,_)|payload),revision);
    let instances=crate::standards::v1::subsets::any::io::text::inferences::scene_projection::preview_instances_json(document,&assignments);
    let status = status_json(document, satisfiable, &instances);
    let scene = semio_ui_declaration::ui::World3dScene {
        instances_delta_json: Some(lane_json(document,lane.as_ref(),&assignments)),
        status_json: Some(status),
        ..world3d_scene(
            world3d_camera_json(position, target, 45.0),
            crate::standards::v1::subsets::any::io::text::inferences::scene_projection::preview_meshes_json(document),
            instances,
            world3d_selection_json("interactionSelect", &[], None),
            &WorldSunConfig::default(),
        )
    };
    semio_plugin::scene_surface(SURFACE_ID, SurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)
}

/// 🩺️ The one-line verdict the window chrome shows: solved cell count against the cells the grid
/// actually has to fill, plus the last solve's verdict. Kept short on purpose — an oversized status
/// string fails the WHOLE surface's admission, not just this field.
pub fn status_json(document: &Grid3dSnapshot, satisfiable: bool, instances: &str) -> String {
    let total = (document.width as usize) * (document.height as usize) * (document.depth as usize);
    let cells = total.saturating_sub(document.masked.len().min(total));
    let solved = instances.matches("\"meshId\"").count();
    let state = if !satisfiable {
        "contradiction"
    } else if solved == 0 {
        "unsolved"
    } else {
        "solved"
    };
    semio_framework_pack_json::to_string(&semio_framework_pack_json::object([
        ("state".to_string(), semio_framework_pack_json::Value::String(state.to_string())),
        ("solved".to_string(), semio_framework_pack_json::Value::from(solved as u64)),
        ("cells".to_string(), semio_framework_pack_json::Value::from(cells as u64)),
        ("seed".to_string(), semio_framework_pack_json::Value::from(document.seed)),
    ]))
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

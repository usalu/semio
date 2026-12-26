//! ⌨️ Action decoding of the CAD play app: the flag value reader and the command from action mapping. See [`super`].

use super::*;
use semio_framework_tool_machine::{ScrubPhase, SCRUB_ABORT_ARG, SCRUB_COMMIT_ARG, SCRUB_GESTURE_ARG};

//#region 🔖️Commands
/// 🙈️ A reference set-verb (`setReferenceHidden{hidden}`, `setReferenceLocked{locked}`) sets exactly the boolean its
/// arguments carry — the row target's explicit next state — so a missing value is refused, never defaulted into a flip.
fn cad_flag_value_required(action: &str, flag: &str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("cad.action.flag-value-required"), format!("action '{action}' requires the boolean '{flag}' it sets")).with_param("action", action).with_param("flag", flag)
}

/// 🌉️ Converts the host shell's declared action id and JSON arguments into cad's closed typed
/// command vocabulary before the app dispatches through the binary command path. A streamed gumball press (`gesture`)
/// moves nothing until its release: ticks and a cancel decode as the rest motion, the `commit` carries the whole offset.
pub fn cad_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<CadCommand, Fault> {
    let str_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
    let f64_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_f64);
    let bool_field = |key: &str| args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_bool);
    let str_vec_field = |key: &str| -> Vec<String> { args.and_then(|value| value.get(key)).and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).unwrap_or_default() };
    let gumball_ids = || -> Vec<String> { let named = str_vec_field("objectIds"); if named.is_empty() { str_vec_field("ids") } else { named } };
    let held = matches!(ScrubPhase::parse(str_field(SCRUB_GESTURE_ARG).as_deref(), bool_field(SCRUB_COMMIT_ARG), str_field(SCRUB_ABORT_ARG).as_deref()), Some(ScrubPhase::Tick { .. } | ScrubPhase::Abort { .. }));
    let motion = |key: &str, rest: f64| if held { rest } else { f64_field(key).unwrap_or(rest) };
    let value_string = || -> Option<String> {
        args.and_then(|value| value.get("value")).and_then(|value| match value {
            semio_framework_value::DslValue::String(text) => Some(text.clone()),
            semio_framework_value::DslValue::Bool(flag) => Some(flag.to_string()),
            semio_framework_value::DslValue::Number(number) => Some(match number {
                semio_framework_value::Number::UInt(number) => number.to_string(),
                semio_framework_value::Number::Int(number) => number.to_string(),
                semio_framework_value::Number::Float(number) => number.to_string(),
            }),
            _ => None,
        })
    };
    let position_axis = |index: usize| args.and_then(|value| value.get("position")).and_then(semio_framework_value::DslValue::as_array).and_then(|array| array.get(index)).and_then(semio_framework_value::DslValue::as_f64);
    let revision = || f64_field("revision");
    let vector = |key: &str| {
        let sides = args.and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_array)?;
        Some([sides.first()?.as_f64()?, sides.get(1)?.as_f64()?, sides.get(2)?.as_f64()?])
    };
    Ok(match action {
        "setActiveExample" => CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: str_field("exampleId").unwrap_or_default() }),
        "setDislocateOption" => CadCommand::SetDislocateOption(set_dislocate_option::SetDislocateOption { pane: str_field("pane"), option: str_field("option").unwrap_or_default(), pressed: bool_field("pressed") }),
        "setNodeSelection" => CadCommand::SetNodeSelection(set_node_selection::SetNodeSelection { node_ids: str_vec_field("nodeIds") }),
        "setCamera" => CadCommand::SetCamera(set_camera::SetCamera { pane: str_field("surfaceId"), camera: args.and_then(|value| value.get("camera")).and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()).unwrap_or_default() }),
        "setProjection" => CadCommand::SetProjection(set_projection::SetProjection {
            pane: str_field("surfaceId"),
            field: str_field("field"),
            value_str: args.and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_str).map(String::from),
            value_num: args.and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_f64),
            param: str_field("param"),
        }),
        "setProjectionParam" => CadCommand::SetProjectionParam(set_projection_param::SetProjectionParam {
            pane: str_field("surfaceId"),
            field: str_field("field"),
            value_str: args.and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_str).map(String::from),
            value_num: args.and_then(|value| value.get("value")).and_then(semio_framework_value::DslValue::as_f64),
            param: str_field("param"),
        }),
        "translateSelection" => {
            CadCommand::TranslateSelection(translate_selection::TranslateSelection { object_ids: gumball_ids(), dx: motion("dx", 0.0), dy: motion("dy", 0.0), dz: motion("dz", 0.0) })
        }
        "rotateSelection" => CadCommand::RotateSelection(rotate_selection::RotateSelection {
            object_ids: gumball_ids(),
            ax: motion("ax", 0.0),
            ay: motion("ay", 0.0),
            az: motion("az", 0.0),
            angle: motion("angle", 0.0),
        }),
        "scaleSelection" => CadCommand::ScaleSelection(scale_selection::ScaleSelection { object_ids: gumball_ids(), sx: motion("sx", 1.0), sy: motion("sy", 1.0), sz: motion("sz", 1.0) }),
        "addObject" => CadCommand::AddObject(add_object::AddObject { typology: str_field("typology") }),
        "patchObject" => CadCommand::PatchObject(patch_object::PatchObject { object_id: str_field("objectId").unwrap_or_default(), field: str_field("field").unwrap_or_default(), value: value_string(), delta: f64_field("delta") }),
        "patchSelection" => CadCommand::PatchSelection(patch_selection::PatchSelection { object_ids: str_vec_field("objectIds"), field: str_field("field").unwrap_or_default(), value: value_string(), delta: f64_field("delta") }),
        "deleteObject" => CadCommand::DeleteObject(delete_object::DeleteObject { object_id: str_field("objectId").unwrap_or_default() }),
        "duplicateObject" => CadCommand::DuplicateObject(duplicate_object::DuplicateObject { object_id: str_field("objectId").unwrap_or_default() }),
        "groupSelection" => CadCommand::GroupSelection(group_selection::GroupSelection { object_ids: str_vec_field("objectIds") }),
        "ungroupSelection" => CadCommand::UngroupSelection(ungroup_selection::UngroupSelection { object_ids: str_vec_field("objectIds") }),
        "addNode" => CadCommand::AddNode(add_node::AddNode { kind: str_field("kind").unwrap_or_else(|| "solid".into()) }),
        "renameNode" => CadCommand::RenameNode(rename_node::RenameNode { node_id: str_field("nodeId").unwrap_or_default(), value: str_field("value").unwrap_or_default() }),
        "addLayer" => CadCommand::AddLayer(add_layer::AddLayer { name: str_field("name") }),
        "renameLayer" => CadCommand::RenameLayer(rename_layer::RenameLayer { layer_id: str_field("layerId").unwrap_or_default(), value: str_field("value").unwrap_or_default() }),
        "setLayerColor" => CadCommand::SetLayerColor(set_layer_color::SetLayerColor { layer_id: str_field("layerId").unwrap_or_default(), value: str_field("value").unwrap_or_default() }),
        "setLayerMaterial" => CadCommand::SetLayerMaterial(set_layer_material::SetLayerMaterial { layer_id: str_field("layerId").unwrap_or_default(), value: str_field("value").unwrap_or_default() }),
        "setLayerHidden" => CadCommand::SetLayerHidden(set_layer_hidden::SetLayerHidden { layer_id: str_field("layerId").unwrap_or_default(), hidden: bool_field("hidden").ok_or_else(|| cad_flag_value_required(action, "hidden"))? }),
        "setLayerLocked" => CadCommand::SetLayerLocked(set_layer_locked::SetLayerLocked { layer_id: str_field("layerId").unwrap_or_default(), locked: bool_field("locked").ok_or_else(|| cad_flag_value_required(action, "locked"))? }),
        "moveLayer" => CadCommand::MoveLayer(move_layer::MoveLayer { layer_id: str_field("layerId").unwrap_or_default(), offset: f64_field("offset").unwrap_or(0.0) }),
        "deleteLayer" => CadCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: str_field("layerId").unwrap_or_default() }),
        "applyTransformation" => CadCommand::ApplyTransformation(apply_transformation::ApplyTransformation { qid: str_field("qid").unwrap_or_default() }),
        "saveSelected" => CadCommand::SaveSelected(save_selected::SaveSelected {}),
        "saveInPlay" => CadCommand::SaveInPlay(save_in_play::SaveInPlay {}),
        "saveCurrent" => CadCommand::SaveCurrent(save_current::SaveCurrent { format: str_field("format") }),
        "loadRawRequest" => CadCommand::LoadRawRequest(load_raw_request::LoadRawRequest {}),
        "importCadFile" => {
            let payload = args.and_then(|value| value.get("payload").or_else(|| value.get("modelSpace"))).cloned().or_else(|| args.cloned());
            let payload = match payload {
                Some(semio_framework_value::DslValue::String(text)) => text,
                Some(other) => semio_framework_pack_json::to_json_string(&other),
                None => String::new(),
            };
            CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: str_field("name").unwrap_or_default(), payload })
        }
        "setReferenceSelection" => CadCommand::SetReferenceSelection(set_reference_selection::SetReferenceSelection { pane: str_field("pane"), model_definition_id: str_field("modelDefinitionId"), reference_id: str_field("referenceId") }),
        "referenceHover" => CadCommand::ReferenceHover(reference_hover::ReferenceHover { reference_id: str_field("referenceId") }),
        "patchCadPlayReference" => CadCommand::PatchCadPlayReference(patch_cad_play_reference::PatchCadPlayReference {
            model_definition_id: str_field("modelDefinitionId").unwrap_or_default(),
            reference_id: str_field("referenceId").unwrap_or_default(),
            field: str_field("field").unwrap_or_default(),
            value: value_string(),
            delta: f64_field("delta"),
        }),
        "setReferenceHidden" => CadCommand::SetReferenceHidden(set_reference_hidden::SetReferenceHidden {
            model_definition_id: str_field("modelDefinitionId").unwrap_or_default(),
            reference_id: str_field("referenceId").unwrap_or_default(),
            hidden: bool_field("hidden").ok_or_else(|| cad_flag_value_required(action, "hidden"))?,
        }),
        "setReferenceLocked" => CadCommand::SetReferenceLocked(set_reference_locked::SetReferenceLocked {
            model_definition_id: str_field("modelDefinitionId").unwrap_or_default(),
            reference_id: str_field("referenceId").unwrap_or_default(),
            locked: bool_field("locked").ok_or_else(|| cad_flag_value_required(action, "locked"))?,
        }),
        "engagementInput" => CadCommand::EngagementInput(engagement_input::EngagementInput { value: str_field("value").unwrap_or_default(), pane: str_field("pane") }),
        "engagementSubmit" => CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { pane: str_field("pane"), value: str_field("value") }),
        "engagementPossibleSelect" => CadCommand::EngagementPossibleSelect(engagement_possible_select::EngagementPossibleSelect { pane: str_field("pane"), possible_id: str_field("possibleId").unwrap_or_default() }),
        "dragAnnotation" => CadCommand::DragAnnotation(drag_annotation::DragAnnotation { pane: str_field("pane"), handle: str_field("handle").unwrap_or_default(), s: f64_field("s").unwrap_or(0.0), origin: f64_field("origin").unwrap_or(0.0), phase: str_field("phase").unwrap_or_default() }),
        "patchAnnotation" => CadCommand::PatchAnnotation(patch_annotation::PatchAnnotation { annotation_id: str_field("annotationId").unwrap_or_default(), field: str_field("field").unwrap_or_default(), value: value_string(), delta: f64_field("delta") }),
        "deleteAnnotation" => CadCommand::DeleteAnnotation(delete_annotation::DeleteAnnotation { annotation_id: str_field("annotationId").unwrap_or_default() }),
        "setConstructionPlane" => CadCommand::SetConstructionPlane(set_construction_plane::SetConstructionPlane { pane: str_field("pane"), plane_id: str_field("planeId").unwrap_or_default() }),
        "renameConstructionPlane" => CadCommand::RenameConstructionPlane(rename_construction_plane::RenameConstructionPlane { plane_id: str_field("planeId").unwrap_or_default(), value: str_field("value").unwrap_or_default(), field: str_field("field") }),
        "deleteConstructionPlane" => CadCommand::DeleteConstructionPlane(delete_construction_plane::DeleteConstructionPlane { plane_id: str_field("planeId").unwrap_or_default() }),
        "startTool" => CadCommand::StartTool(start_tool::StartTool { tool: str_field("tool").unwrap_or_default(), pane: str_field("pane") }),
        "engagementRepeatLast" => CadCommand::EngagementRepeatLast(engagement_repeat_last::EngagementRepeatLast { pane: str_field("pane") }),
        "engagementAbort" => CadCommand::EngagementAbort(engagement_abort::EngagementAbort {}),
        "worldPointerDown" => CadCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { pane: str_field("pane"), surface_id: str_field("surfaceId"), x: position_axis(0), y: position_axis(1), z: position_axis(2), revision: revision(), units_per_pixel: f64_field("unitsPerPixel"), shift_key: bool_field("shiftKey"), ctrl_key: bool_field("ctrlKey"), alt_key: bool_field("altKey"), meta_key: bool_field("metaKey"), ray_origin: vector("rayOrigin"), ray_direction: vector("rayDirection") }),
        "worldPointerUp" => CadCommand::WorldPointerUp(world_pointer_up::WorldPointerUp { pane: str_field("pane"), surface_id: str_field("surfaceId"), x: position_axis(0), y: position_axis(1), z: position_axis(2), revision: revision(), units_per_pixel: f64_field("unitsPerPixel"), shift_key: bool_field("shiftKey"), ctrl_key: bool_field("ctrlKey"), alt_key: bool_field("altKey"), meta_key: bool_field("metaKey"), ray_origin: vector("rayOrigin"), ray_direction: vector("rayDirection") }),
        "worldToolPick" => CadCommand::WorldToolPick(world_tool_pick::WorldToolPick { pane: str_field("pane"), id: str_field("id"), x: position_axis(0), y: position_axis(1), z: position_axis(2) }),
        "worldPointerMove" => CadCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { x: position_axis(0), y: position_axis(1), z: position_axis(2), revision: revision(), units_per_pixel: f64_field("unitsPerPixel"), shift_key: bool_field("shiftKey"), ctrl_key: bool_field("ctrlKey"), alt_key: bool_field("altKey"), meta_key: bool_field("metaKey") }),
        "previewResult" => CadCommand::PreviewResult(preview_result::PreviewResult { window_id: str_field("windowId").unwrap_or_default() }),
        "toggleSun" => CadCommand::ToggleSun(toggle_sun::ToggleSun { pane: str_field("surfaceId") }),
        "setSunAzimuth" => CadCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { pane: str_field("surfaceId"), value: f64_field("value").unwrap_or(0.0) }),
        "setSunElevation" => CadCommand::SetSunElevation(set_sun_elevation::SetSunElevation { pane: str_field("surfaceId"), value: f64_field("value").unwrap_or(0.0) }),
        "setSunIntensity" => CadCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { pane: str_field("surfaceId"), value: f64_field("value").unwrap_or(0.0) }),
        "setContributions" => CadCommand::SetContributions(set_contributions::SetContributions { json: str_field("json").unwrap_or_else(|| "[]".into()) }),
        "setStandardView" => CadCommand::SetStandardView(set_standard_view::SetStandardView { view: str_field("view").unwrap_or_default() }),
        "zoomExtents" => CadCommand::ZoomExtents(zoom_extents::ZoomExtents {}),
        "zoomSelection" => CadCommand::ZoomSelection(zoom_selection::ZoomSelection {}),
        "setDisplayMode" => CadCommand::SetDisplayMode(set_display_mode::SetDisplayMode { mode: str_field("mode").unwrap_or_default() }),
        "setPickFilter" => CadCommand::SetPickFilter(set_pick_filter::SetPickFilter { filter: str_field("filter").unwrap_or_default() }),
        "setSnap" => CadCommand::SetSnap(set_snap::SetSnap { kind: str_field("kind").unwrap_or_default() }),
        "setGridStep" => CadCommand::SetGridStep(set_grid_step::SetGridStep { step: str_field("step").unwrap_or_default() }),
        "setSectionPlane" => CadCommand::SetSectionPlane(set_section_plane::SetSectionPlane { mode: str_field("mode"), value: f64_field("value") }),
        "isolateSelection" => CadCommand::IsolateSelection(isolate_selection::IsolateSelection {}),
        "endIsolation" => CadCommand::EndIsolation(end_isolation::EndIsolation {}),
        "hideSelection" => CadCommand::HideSelection(hide_selection::HideSelection {}),
        "hideOthers" => CadCommand::HideOthers(hide_others::HideOthers {}),
        "showAll" => CadCommand::ShowAll(show_all::ShowAll {}),
        "lockSelection" => CadCommand::LockSelection(lock_selection::LockSelection {}),
        "unlockSelection" => CadCommand::UnlockSelection(unlock_selection::UnlockSelection {}),
        "unlockAll" => CadCommand::UnlockAll(unlock_all::UnlockAll {}),
        other => return Err(Fault::from(format!("unknown cad action '{other}'"))),
    })
}
//#endregion 🔖️Commands

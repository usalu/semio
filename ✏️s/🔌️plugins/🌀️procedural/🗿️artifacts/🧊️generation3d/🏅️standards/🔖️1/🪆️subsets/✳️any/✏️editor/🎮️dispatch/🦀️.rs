//! 🎮️ Generation3d command schema and its action argument dispatcher.
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
use semio_os_flow::FlowEvalSession;
use semio_plugin::Fault;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_procedural_3d_mutations::Generation3dMutation;
use semio_s_artifact_procedural_3d_editor_config::{Generation3dConfig,Generation3dConfigMutation};
use semio_s_artifact_procedural_3d_editor_commands::{add_generation,cycle_lod_mode,cycle_show_mode,edit_mesh_selection,flow_eval_release,flow_eval_resolve,flow_tessellate_cancel_resolve,flow_tessellate_resolve,import_document_request,knife_mesh_selection,node_graph_viewport,patch_flow_widgets,remove_generation,remove_widget,rename_generation,reorganize,select_generation,set_active_example,set_camera,set_lod_mode,set_show_mode,set_sun_azimuth,set_sun_elevation,set_sun_intensity,toggle_sun,translate_selection,update_generation_values};
use semio_s_artifact_procedural_3d_navigate_graph::{activate_selection,select_downstream_node,select_next_node,select_previous_node,select_upstream_node};
use semio_s_artifact_procedural_3d_add_widget as add_widget;
use semio_s_artifact_procedural_3d_delete_selection as delete_selection;
use semio_s_artifact_procedural_3d_export_document as export_document;
use semio_s_artifact_procedural_3d_flow_eval_tick as flow_eval_tick;
use semio_s_artifact_procedural_3d_import_document as import_document;
use semio_s_artifact_procedural_3d_node_graph_edit as node_graph_edit;
use semio_s_artifact_procedural_3d_rotate_selection as rotate_selection;
use semio_s_artifact_procedural_3d_scale_selection as scale_selection;
use semio_s_artifact_procedural_3d_set_contributions as set_contributions;
use semio_s_artifact_procedural_3d_set_widget_input as set_widget_input;

semio_plugin::app_commands! {
    /// 🎯️ `Generation3dPlayApp::Command` — the SOLE dispatch surface for generation3d's own behavior,
    /// covering EVERY declared action. Row order is the binary variant ordinal: appending is safe,
    /// reordering is a wire-format break.
    pub enum Generation3dCommand for Generation3dSnapshot, Generation3dMutation, Generation3dConfig, Generation3dConfigMutation, ctx = FlowEvalSession {
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "nodeGraphEdit" as "graph-edit" => node_graph_edit::NodeGraphEdit,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "removeWidget" as "remove-widget" => remove_widget::RemoveWidget,
        "addWidget" as "add-widget" => add_widget::AddWidget,
        "patchFlowWidgets" as "patch-flow-widgets" => patch_flow_widgets::PatchFlowWidgets,
        "reorganize" as "reorganize" => reorganize::Reorganize,
        "translateSelection" as "translate-selection" => translate_selection::TranslateSelection,
        "rotateSelection" as "rotate-selection" => rotate_selection::RotateSelection,
        "scaleSelection" as "scale-selection" => scale_selection::ScaleSelection,
        "addGeneration" as "add-generation" => add_generation::AddGeneration,
        "removeGeneration" as "remove-generation" => remove_generation::RemoveGeneration,
        "renameGeneration" as "rename-generation" => rename_generation::RenameGeneration,
        "updateGenerationValues" as "update-generation-values" => update_generation_values::UpdateGenerationValues,
        "nodeGraphViewport" as "viewport" => node_graph_viewport::NodeGraphViewport,
        "setLodMode" as "lod-mode" => set_lod_mode::SetLodMode,
        "setShowMode" as "show-mode" => set_show_mode::SetShowMode,
        "toggleSun" as "toggle-sun" => toggle_sun::ToggleSun,
        "setSunAzimuth" as "sun-azimuth" => set_sun_azimuth::SetSunAzimuth,
        "setSunElevation" as "sun-elevation" => set_sun_elevation::SetSunElevation,
        "setSunIntensity" as "sun-intensity" => set_sun_intensity::SetSunIntensity,
        "setCamera" as "camera" => set_camera::SetCamera,
        "selectGeneration" as "select-generation" => select_generation::SelectGeneration,
        "flowEvalTick" as "flow-eval-tick" => flow_eval_tick::FlowEvalTick,
        "flowEvalResolve" as "flow-eval-resolve" => flow_eval_resolve::FlowEvalResolve,
        "flowTessellateResolve" as "flow-tessellate-resolve" => flow_tessellate_resolve::FlowTessellateResolve,
        "flowEvalRelease" as "flow-eval-release" => flow_eval_release::FlowEvalRelease,
        "flowTessellateCancelResolve" as "flow-tessellate-cancel-resolve" => flow_tessellate_cancel_resolve::FlowTessellateCancelResolve,
        "setContributions" as "set-contributions" => set_contributions::SetContributions,
        "importDocumentRequest" as "import-document-request" => import_document_request::ImportDocumentRequest,
        "importDocument" as "import-document" => import_document::ImportDocument,
        "exportDocument" as "export-document" => export_document::ExportDocument,
        "cycleShowMode" as "cycle-show-mode" => cycle_show_mode::CycleShowMode,
        "cycleLodMode" as "cycle-lod-mode" => cycle_lod_mode::CycleLodMode,
        "selectNextNode" as "select-next-node" => select_next_node::SelectNextNode,
        "selectPreviousNode" as "select-previous-node" => select_previous_node::SelectPreviousNode,
        "selectUpstreamNode" as "select-upstream-node" => select_upstream_node::SelectUpstreamNode,
        "selectDownstreamNode" as "select-downstream-node" => select_downstream_node::SelectDownstreamNode,
        "activateSelection" as "activate-selection" => activate_selection::ActivateSelection,
        "editMeshSelection" as "edit-mesh-selection" => edit_mesh_selection::EditMeshSelection,
        "knifeMeshSelection" as "knife-mesh-selection" => knife_mesh_selection::KnifeMeshSelection,
        "setWidgetInput" as "set-widget-input" => set_widget_input::SetWidgetInput}
}

impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for Generation3dCommand {
    fn projection_view(&self, path: &[usize]) -> Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>, semio_framework_value::ValueError> { semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_view(self, path) }
    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, semio_framework_value::ValueError> { semio_framework_dsl_record::BorrowedDslVariants::projected_borrowed_variant_key(self, path, index) }
}

fn parse_flow_viewport(args: &semio_framework_value::DslValue) -> Result<semio_os_kernel::Viewport2d, Fault> {
    let Some(value) = args.get("viewport").cloned() else { return Ok(semio_os_kernel::Viewport2d::default()) };
    semio_framework_value::FromValue::from_value(value).map_err(|error| Fault::from(format!("invalid nodeGraphViewport viewport: {error}")))
}

/// 🎥️ Parses the 3D preview camera out of `command_from_action`'s JSON args; falls back to the default
/// camera on any malformed/missing `camera` object.
fn parse_preview_camera_json(args: &semio_framework_value::DslValue) -> semio_s_artifact_procedural_3d_editor_config::Generation3dPreviewCamera {
    if let Some(camera) = args.get("camera") {
        if let Ok(parsed) = <semio_s_artifact_procedural_3d_editor_config::Generation3dPreviewCamera as semio_framework_value::FromValue>::from_value(camera.clone()) {
            return parsed;
        }
    }
    semio_s_artifact_procedural_3d_editor_config::Generation3dPreviewCamera::default()
}

pub fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<semio_framework::Fault>) -> Result<Generation3dCommand, Fault> {
    let mut original_fault=original_fault;if !matches!(action,"flowEvalResolve"|"flowTessellateResolve"|"flowTessellateCancelResolve"){if let Some(fault)=original_fault.take(){return Err(fault)}}
    let mut args = args.get_or_insert(semio_framework_value::DslValue::Null);
    let str_arg = |keys: &[&str]| -> Option<String> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_str()).map(str::to_string)) };
    let string_list = |key: &str| -> Vec<String> { args.get(key).and_then(|value| value.as_array()).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect()).unwrap_or_default() };
    let f64_arg = |keys: &[&str]| -> Option<f64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_f64())) };
    let u64_arg = |keys: &[&str]| -> Option<u64> { keys.iter().find_map(|key| args.get(key).and_then(|value| value.as_u64().or_else(|| value.as_f64().map(|number| number as u64)))) };
    fn original_reply_valid(args:&semio_framework_value::DslValue,tessellate:bool,cancel:bool)->bool{
        let semio_framework_value::DslValue::Object(rows)=args else{return false};
        let field=|key:&str|{let mut values=rows.iter().filter(|(name,_)|name==key);let value=values.next().map(|(_,value)|value);if values.next().is_some(){None}else{value}};
        if !["windowId","windowKindId"].iter().all(|key|field(key).and_then(|value|value.as_str()).is_some_and(|value|!value.is_empty()))||field("output").is_none(){return false}
        if cancel{return true}
        if field("nodeHash").and_then(semio_framework_value::DslValue::as_u64).is_none(){return false}
        if tessellate{return field("handle").and_then(|value|value.as_str()).is_some_and(|value|!value.is_empty())&&field("tolerance").and_then(|value|value.as_f64()).is_some_and(|value|value.is_finite()&&value>0.0)}
        let extensions=rows.iter().filter(|(key,_)|key=="extensionId").count();extensions==0||(extensions==1&&field("extensionId").and_then(|value|value.as_str()).is_some())
    }
    fn original_reply_text(args:&mut semio_framework_value::DslValue,key:&str,required:bool)->Result<String,Fault>{
        let semio_framework_value::DslValue::Object(rows)=args else{return Err(Fault::from("original reply argument object is absent"))};let Some((_,source))=rows.iter_mut().find(|(name,_)|name==key)else{return if required{Err(Fault::from("original reply text is absent"))}else{Ok(String::new())}};if !matches!(source,semio_framework_value::DslValue::String(_)){return Err(Fault::from("original reply text has another type"))}let semio_framework_value::DslValue::String(value)=std::mem::replace(source,semio_framework_value::DslValue::Null)else{unreachable!()};Ok(value)
    }
    fn original_reply_output(args:&mut semio_framework_value::DslValue)->Result<semio_framework_value::DslValue,Fault>{let semio_framework_value::DslValue::Object(rows)=args else{return Err(Fault::from("original reply argument object is absent"))};rows.iter_mut().find(|(key,_)|key=="output").map(|(_,source)|std::mem::replace(source,semio_framework_value::DslValue::Null)).ok_or_else(||Fault::from("original reply output is absent"))}

    match action {
        "setActiveExample" => Ok(Generation3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: str_arg(&["exampleId", "example_id", "value"]).unwrap_or_default() })),
        "nodeGraphEdit" => {
            semio_framework_tool_machine::node_graph_edit_rows(&args).map_err(Fault::from)?;
            Ok(Generation3dCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json: args.get("operations").map(semio_framework_pack_json::to_json_string).unwrap_or_else(|| "[]".into()) }))
        }
        "deleteSelection" => Ok(Generation3dCommand::DeleteSelection(delete_selection::DeleteSelection {})),
        "removeWidget" => Ok(Generation3dCommand::RemoveWidget(remove_widget::RemoveWidget { widget_id: str_arg(&["widgetId", "widget_id", "id"]).unwrap_or_default() })),
        "addWidget" => Ok(Generation3dCommand::AddWidget(add_widget::AddWidget { kind: str_arg(&["kind"]).unwrap_or_else(|| "inputSlider".into()), neuron_kind: str_arg(&["neuronKind"]), format: str_arg(&["format"]), action: str_arg(&["action"]), x: f64_arg(&["x"]), y: f64_arg(&["y"]),source_widget:str_arg(&["sourceWidget"]),source_port:str_arg(&["sourcePort"]),target_port:str_arg(&["targetPort"]),source_revision:str_arg(&["sourceRevision"]) })),
        "setWidgetInput" => {
            let mesh_source = str_arg(&["facet"]).as_deref() == Some("meshSource");
            let index = |key: &str| -> Result<Option<u32>, Fault> {
                let maximum = if mesh_source && key == "destination" { 599999.0 } else { 1023.0 };
                args.get(key).map(|value| value.as_f64().filter(|value| value.is_finite() && *value >= 0.0 && *value <= maximum && value.fract() == 0.0).map(|value| value as u32).ok_or_else(|| Fault::from("Choose an integer within the input bounds"))).transpose()
            };
            let operation = args.get("operation").map(|value| value.as_str().filter(|value| matches!(*value,"set"|"add"|"remove"|"move")).map(str::to_string).ok_or_else(|| Fault::from("Unknown list operation"))).transpose()?;
            Ok(Generation3dCommand::SetWidgetInput(set_widget_input::SetWidgetInput {
            widget_id: str_arg(&["widgetId"]).ok_or_else(|| Fault::from("Choose a widget"))?,
            channel: str_arg(&["channel"]).ok_or_else(|| Fault::from("Choose an input"))?,
            value: set_widget_input::widget_input_action_value(args.get("value").ok_or_else(|| Fault::from("Input value is missing"))?).map_err(Fault::from)?,
            component: str_arg(&["component"]),
            operation,
            index: index("index")?,
            destination: index("destination")?,
            facet: args.get("facet").map(|value| value.as_str().filter(|value| matches!(*value, "port" | "variableName" | "variableSchema" | "exportFormat" | "meshSource")).map(str::to_string).ok_or_else(|| Fault::from("Unknown widget facet"))).transpose()?,
            path: args.get("path").map(|value| value.as_array().filter(|parts| !parts.is_empty() && parts.len() <= 16).ok_or_else(|| Fault::from("Choose a structured mesh field"))?.iter().map(|part| part.as_str().filter(|part| !part.is_empty() && part.chars().count() <= 128).map(str::to_owned).ok_or_else(|| Fault::from("Choose a bounded field name"))).collect::<Result<Vec<_>, _>>()).transpose()?,
        }))
        }
        "patchFlowWidgets" => Ok(Generation3dCommand::PatchFlowWidgets(patch_flow_widgets::PatchFlowWidgets {
            widget_ids: {
                let mut ids = string_list("widgetIds");
                if ids.is_empty() {
                    ids = string_list("widget_ids");
                }
                ids
            },
            field: str_arg(&["field"]).unwrap_or_default(),
            value: f64_arg(&["value"]),
        })),
        "editMeshSelection" => {
            let number = |key: &str, default: f64| -> Result<f64, Fault> {
                match args.get(key) {
                    None => Ok(default),
                    Some(value) => value.as_f64().filter(|value| value.is_finite()).ok_or_else(|| Fault::from(format!("{key} must be a finite number"))),
                }
            };
            let text = |key: &str, default: &str| -> Result<String, Fault> {
                match args.get(key) {
                    None => Ok(default.into()),
                    Some(value) => value.as_str().map(str::to_string).ok_or_else(|| Fault::from(format!("{key} must be text"))),
                }
            };
            let integer = |key: &str, maximum: f64| -> Result<u32, Fault> {
                let value = number(key, 1.0)?;
                if !value.is_finite() || value.fract() != 0.0 || !(1.0..=maximum).contains(&value) { return Err(Fault::from(format!("{key} must be an integer from 1 to {maximum}"))); }
                Ok(value as u32)
            };
            let center = match args.get("center") {
                None => [0.0; 3],
                Some(value) => {
                    let values = value.as_array().filter(|values| values.len() == 3).ok_or_else(|| Fault::from("Center requires three coordinates"))?;
                    let mut center = [0.0; 3];
                    for axis in 0..3 { center[axis] = values[axis].as_f64().filter(|value| value.is_finite()).ok_or_else(|| Fault::from("Center coordinates must be finite"))?; }
                    center
                }
            };
            let point=|key:&str,default:[f64;3]|->Result<[f64;3],Fault>{let Some(value)=args.get(key)else{return Ok(default)};let values=value.as_array().filter(|values|values.len()==3).ok_or_else(||Fault::from("Point inputs require three coordinates"))?;let mut point=[0.0;3];for axis in 0..3{point[axis]=values[axis].as_f64().filter(|value|value.is_finite()).ok_or_else(||Fault::from("Point inputs must be finite"))?;}Ok(point)};
            Ok(Generation3dCommand::EditMeshSelection(semio_s_artifact_procedural_3d_editor_commands::edit_mesh_selection::EditMeshSelection {
                operation: text("operation", "extrude")?, amount: number("amount", 0.1)?, cuts: integer("cuts", 256.0)?,
                dx: number("dx", 0.0)?, dy: number("dy", 0.0)?, dz: number("dz", 0.0)?,
                width: number("width", 0.1)?, segments: integer("segments", 64.0)?, merge_mode: text("mergeMode", "center")?,
                tolerance: number("tolerance", 0.0001)?, radius: number("radius", 1.0)?, grid: number("grid", 1.0)?, center,angle:number("angle",0.1)?,pull_direction:point("pullDirection",[0.0,0.0,1.0])?,neutral_point:point("neutralPoint",[0.0;3])?,
            }))
        }
        "knifeMeshSelection" => {
            let point = |key: &str, default: [f64; 3]| -> Result<[f64; 3], Fault> {
                let Some(value) = args.get(key) else { return Ok(default); };
                let values = value.as_array().filter(|values| values.len() == 3).ok_or_else(|| Fault::from("Knife points require three coordinates"))?;
                let mut point = [0.0; 3];
                for axis in 0..3 {
                    point[axis] = values[axis].as_f64().filter(|value| value.is_finite() && value.abs() <= f32::MAX as f64).ok_or_else(|| Fault::from("Knife points must be finite mesh coordinates"))?;
                }
                Ok(point)
            };
            Ok(Generation3dCommand::KnifeMeshSelection(semio_s_artifact_procedural_3d_editor_commands::knife_mesh_selection::KnifeMeshSelection { start: point("start", [0.0, -1.0, 0.0])?, end: point("end", [0.0, 1.0, 0.0])? }))
        }
        "reorganize" => Ok(Generation3dCommand::Reorganize(reorganize::Reorganize {})),
        "translateSelection" => {
            let mut node_ids = string_list("nodeIds");
            if node_ids.is_empty() {
                node_ids = string_list("node_ids");
            }
            if node_ids.is_empty() {
                node_ids = string_list("ids");
            }
            Ok(Generation3dCommand::TranslateSelection(translate_selection::TranslateSelection { node_ids, dx: f64_arg(&["dx"]).unwrap_or(0.0), dy: f64_arg(&["dy"]).unwrap_or(0.0), dz: f64_arg(&["dz"]).unwrap_or(0.0), phase: str_arg(&["phase"]), reason: str_arg(&["reason"]), window_id: str_arg(&["windowId"]) }))
        }
        "rotateSelection" => {
            let mut node_ids = string_list("nodeIds");
            if node_ids.is_empty() {
                node_ids = string_list("node_ids");
            }
            if node_ids.is_empty() {
                node_ids = string_list("ids");
            }
            Ok(Generation3dCommand::RotateSelection(rotate_selection::RotateSelection {
                node_ids,
                ax: f64_arg(&["ax"]).unwrap_or(0.0),
                ay: f64_arg(&["ay"]).unwrap_or(0.0),
                az: f64_arg(&["az"]).unwrap_or(0.0),
                angle: f64_arg(&["angle"]).unwrap_or(0.0),
                phase: str_arg(&["phase"]),
                reason: str_arg(&["reason"]),
                window_id: str_arg(&["windowId"]),
            }))
        }
        "scaleSelection" => {
            let mut node_ids = string_list("nodeIds");
            if node_ids.is_empty() {
                node_ids = string_list("node_ids");
            }
            if node_ids.is_empty() {
                node_ids = string_list("ids");
            }
            Ok(Generation3dCommand::ScaleSelection(scale_selection::ScaleSelection { node_ids, sx: f64_arg(&["sx"]).unwrap_or(1.0), sy: f64_arg(&["sy"]).unwrap_or(1.0), sz: f64_arg(&["sz"]).unwrap_or(1.0), phase: str_arg(&["phase"]), reason: str_arg(&["reason"]), window_id: str_arg(&["windowId"]) }))
        }
        "addGeneration" => Ok(Generation3dCommand::AddGeneration(add_generation::AddGeneration {})),
        "removeGeneration" => Ok(Generation3dCommand::RemoveGeneration(remove_generation::RemoveGeneration { id: str_arg(&["id"]).unwrap_or_default() })),
        "renameGeneration" => Ok(Generation3dCommand::RenameGeneration(rename_generation::RenameGeneration { id: str_arg(&["id"]).unwrap_or_default(), name: str_arg(&["name", "value"]).unwrap_or_default() })),
        "updateGenerationValues" => {
            let value = args.get("value").cloned().unwrap_or(semio_framework_value::DslValue::Null);
            Ok(Generation3dCommand::UpdateGenerationValues(update_generation_values::UpdateGenerationValues {
                generation_id: str_arg(&["generationId", "generation_id"]),
                question_id: str_arg(&["questionId", "question_id"]).unwrap_or_default(),
                field_index: args.get("fieldIndex").filter(|value| !matches!(value, semio_framework_value::DslValue::Null))
                    .map(|value| semio_framework_artifact_playbook_playbook::generation_field_index(value).ok_or_else(|| Fault::from("Invalid generation field index"))).transpose()?,
                value,
            }))
        }
        "nodeGraphViewport" => Ok(Generation3dCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: parse_flow_viewport(&args)? })),
        "setLodMode" => Ok(Generation3dCommand::SetLodMode(set_lod_mode::SetLodMode { value: str_arg(&["value", "lodMode", "lod_mode"]).unwrap_or_default() })),
        "setShowMode" => Ok(Generation3dCommand::SetShowMode(set_show_mode::SetShowMode { value: str_arg(&["value", "showMode", "show_mode"]).unwrap_or_default() })),
        "cycleShowMode" => Ok(Generation3dCommand::CycleShowMode(cycle_show_mode::CycleShowMode {})),
        "cycleLodMode" => Ok(Generation3dCommand::CycleLodMode(cycle_lod_mode::CycleLodMode {})),
        "selectNextNode" => Ok(Generation3dCommand::SelectNextNode(select_next_node::SelectNextNode {})),
        "selectPreviousNode" => Ok(Generation3dCommand::SelectPreviousNode(select_previous_node::SelectPreviousNode {})),
        "selectUpstreamNode" => Ok(Generation3dCommand::SelectUpstreamNode(select_upstream_node::SelectUpstreamNode {})),
        "selectDownstreamNode" => Ok(Generation3dCommand::SelectDownstreamNode(select_downstream_node::SelectDownstreamNode {})),
        "activateSelection" => Ok(Generation3dCommand::ActivateSelection(activate_selection::ActivateSelection {})),
        "toggleSun" => Ok(Generation3dCommand::ToggleSun(toggle_sun::ToggleSun {})),
        "setSunAzimuth" => Ok(Generation3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: f64_arg(&["value"]).unwrap_or(0.0) })),
        "setSunElevation" => Ok(Generation3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: f64_arg(&["value"]).unwrap_or(0.0) })),
        "setSunIntensity" => Ok(Generation3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: f64_arg(&["value"]).unwrap_or(1.0) })),
        "setCamera" => Ok(Generation3dCommand::SetCamera(set_camera::SetCamera { camera: parse_preview_camera_json(&args) })),
        "selectGeneration" => Ok(Generation3dCommand::SelectGeneration(select_generation::SelectGeneration { id: str_arg(&["id"]).unwrap_or_default() })),
        "flowEvalTick" => Ok(Generation3dCommand::FlowEvalTick(semio_s_artifact_procedural_3d_preview_eval::FlowEvalTick {
            window_id: str_arg(&["windowId", "window_id"]).unwrap_or_default(),
            window_kind_id: str_arg(&["windowKindId", "window_kind_id"]).unwrap_or_default(),
        })),
        "flowEvalResolve" => {
            let input_valid=original_reply_valid(&args,false,false);
            if !input_valid{return Ok(Generation3dCommand::FlowEvalResolve(semio_s_artifact_procedural_3d_preview_eval::FlowEvalResolve{window_id:String::new(),window_kind_id:String::new(),node_hash:0,extension_id:String::new(),output:semio_framework_value::DslValue::Null,ok:original_fault.is_none(),fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))}
            let node_hash=args.get("nodeHash").and_then(semio_framework_value::DslValue::as_u64).unwrap();
            let window_id=original_reply_text(&mut args,"windowId",true).unwrap();let window_kind_id=original_reply_text(&mut args,"windowKindId",true).unwrap();let extension_id=original_reply_text(&mut args,"extensionId",false).unwrap();let output=original_reply_output(&mut args).unwrap();
            Ok(Generation3dCommand::FlowEvalResolve(semio_s_artifact_procedural_3d_preview_eval::FlowEvalResolve{window_id,window_kind_id,node_hash,extension_id,output,ok:original_fault.is_none(),fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))
        },
        "flowTessellateResolve" => {
            let input_valid=original_reply_valid(&args,true,false);
            if !input_valid{return Ok(Generation3dCommand::FlowTessellateResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateResolve{window_id:String::new(),window_kind_id:String::new(),node_hash:0,handle:String::new(),tolerance:0.0,output:semio_framework_value::DslValue::Null,fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))}
            let node_hash=args.get("nodeHash").and_then(semio_framework_value::DslValue::as_u64).unwrap();let tolerance=args.get("tolerance").and_then(|value|value.as_f64()).unwrap();
            let window_id=original_reply_text(&mut args,"windowId",true).unwrap();let window_kind_id=original_reply_text(&mut args,"windowKindId",true).unwrap();let handle=original_reply_text(&mut args,"handle",true).unwrap();let output=original_reply_output(&mut args).unwrap();
            Ok(Generation3dCommand::FlowTessellateResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateResolve{window_id,window_kind_id,node_hash,handle,tolerance,output,fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))
        },
        "flowEvalRelease" => Ok(Generation3dCommand::FlowEvalRelease(semio_s_artifact_procedural_3d_preview_eval::FlowEvalRelease {
            window_id: str_arg(&["windowId", "window_id"]).unwrap_or_default(),
            window_kind_id: str_arg(&["windowKindId", "window_kind_id"]).unwrap_or_default(),
            brep_evaluation_parked: args.get("brepEvaluationParked").and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false),
            brep_tessellation_parked: args.get("brepTessellationParked").and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false),
            math_parked: args.get("mathParked").and_then(semio_framework_value::DslValue::as_bool).unwrap_or(false),
        })),
        "flowTessellateCancelResolve"=>{let input_valid=original_reply_valid(&args,false,true);if !input_valid{return Ok(Generation3dCommand::FlowTessellateCancelResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateCancelResolve{window_id:String::new(),window_kind_id:String::new(),output:semio_framework_value::DslValue::Null,ok:original_fault.is_none(),fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))}let window_id=original_reply_text(&mut args,"windowId",true)?;let window_kind_id=original_reply_text(&mut args,"windowKindId",true)?;let output=original_reply_output(&mut args)?;Ok(Generation3dCommand::FlowTessellateCancelResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateCancelResolve{window_id,window_kind_id,output,ok:original_fault.is_none(),fault:original_fault.take().map(|fault|semio_framework_value::ToValue::to_value(&fault)),original_input:Some(std::mem::replace(args,semio_framework_value::DslValue::Null)),input_valid}))},
        "setContributions" => Ok(Generation3dCommand::SetContributions(set_contributions::SetContributions {
            json: str_arg(&["json"]).unwrap_or_default(),
            page: u64_arg(&["page"]).unwrap_or_default(),
            page_count: u64_arg(&["pageCount", "page_count"]).unwrap_or(1),
        })),
        "importDocumentRequest" => Ok(Generation3dCommand::ImportDocumentRequest(import_document_request::ImportDocumentRequest { widget_id: str_arg(&["widgetId"]), channel: str_arg(&["channel"]), texture_id: str_arg(&["textureId"]) })),
        "importDocument" => Ok(Generation3dCommand::ImportDocument(import_document::ImportDocument {
            name: str_arg(&["name"]).unwrap_or_default(),
            payload: str_arg(&["payload", "contents"]).unwrap_or_default(),
            widget_id: str_arg(&["widgetId"]), channel: str_arg(&["channel"]), texture_id: str_arg(&["textureId"]),
        })),
        "exportDocument" => Ok(Generation3dCommand::ExportDocument(export_document::ExportDocument { format: str_arg(&["format", "value"]).unwrap_or_else(|| "stl".into()), widget_id: str_arg(&["widgetId"]) })),
        other => Err(Fault::from(format!(
            "action '{other}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — \
             app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"
        ))),
    }
}


/// 📨️ Prices and creates the window-scoped abort command for a host event.
pub fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
    let fixed=match event{semio_plugin::HostEvent::WindowBlurred{..}=>9,semio_plugin::HostEvent::PointerCaptureLost{..}=>16,semio_plugin::HostEvent::UtilityChanged{..}|semio_plugin::HostEvent::ToolChanged{..}|semio_plugin::HostEvent::Retiring{..}=>12,semio_plugin::HostEvent::TimeTravelFrozen{..}=>11,semio_plugin::HostEvent::BaseMoved{..}=>14};let bytes=event.window_id().map_or(0,str::len).saturating_add(fixed);
    let header=std::mem::size_of::<Generation3dCommand>();Some(semio_framework_value::RetirementDemand{copy_bytes:header.saturating_mul(2).saturating_add(bytes),capacity_bytes:header.saturating_add(bytes),depth:1,..Default::default()})
}

pub fn host_event(event: &semio_plugin::HostEvent) -> Option<Generation3dCommand> {
    use semio_plugin::HostEvent;
    use semio_framework_tool_machine::ToolAbortReason;
    let reason = match event {
        HostEvent::WindowBlurred { .. } => ToolAbortReason::Blur,
        HostEvent::PointerCaptureLost { .. } => ToolAbortReason::CaptureLost,
        HostEvent::UtilityChanged { .. } | HostEvent::ToolChanged { .. } | HostEvent::Retiring { .. } => ToolAbortReason::Retired,
        HostEvent::TimeTravelFrozen { .. } => ToolAbortReason::Frozen,
        HostEvent::BaseMoved { .. } => ToolAbortReason::BaseMoved,
    };
    Some(Generation3dCommand::TranslateSelection(translate_selection::TranslateSelection {
        node_ids: Vec::new(),
        dx: 0.0,
        dy: 0.0,
        dz: 0.0,
        phase: Some("abort".into()),
        reason: Some(reason.as_str().into()),
        window_id: event.window_id().map(str::to_string),
    }))
}

#[cfg(test)]
#[path = "🧪️host-event/🦀️.rs"]
mod host_event_birth_tests;

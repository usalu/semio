//! 🕹️ Document-axis keyboard movement for layers and path points — each nudge is ONE canvas tool transaction of the
//! relative leaf the drag gesture yields too (`drag-layers`, or `drag-path-points` under `editNodes`).
use semio_s_artifact_draw_drawing_editor_tool::DrawingSelectionTargets;
use semio_s_artifact_draw_drawing_editor_tool::drawing_selection_targets;
use semio_s_artifact_draw_drawing_editor_tool::canvas_tool;
use semio_s_artifact_draw_drawing_editor_tool::{drawing_rebound_points, drawing_tool_emit, point_selection_effect, DrawingNodeTranslation, DrawingSession, DrawingTool, HeldNudge};
use semio_s_artifact_draw_drawing_editor_interaction::points;
use semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers;
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::{drag_path_points, DrawingPathPointTarget};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options;
use semio_s_artifact_draw_drawing_editor_tool::option_selection_effect;
use crate::edit_selection::panel::remembering;
use semio_s_artifact_draw_drawing_geometry::editing::{PathPointRef, translate_world_path_points};
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation};
use std::collections::{BTreeMap,BTreeSet};
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;


/// 🧮️ The one parametric leaf a nudge of the current selection by `delta` yields — `drag-path-points` under `editNodes`,
/// `drag-layers` under a select utility — `None` when the utility does not move or nothing is selected — with whether
/// some of the selection is out of reach.
pub fn plan_selection(document:&DrawingSnapshot,utility:&str,ids:&[String],point_ids:&[String],delta:[f64;2])->Result<(Option<DrawingMutation>,bool),Fault> {
    let (targets,lost)=moved_targets(document,utility,ids,point_ids,delta)?;
    Ok((match targets {
        Some(DrawingSelectionTargets::Layers(targets))=>Some(drag_layers(targets,delta[0],delta[1])),
        Some(DrawingSelectionTargets::Points(targets))=>Some(drag_path_points(targets.into(),delta[0],delta[1])),
        None=>None,
    },lost))
}

/// 🎯️ What moves of the selection by `delta`: the selected points under `editNodes`, else the selected layers, whatever tool is armed.
fn moved_targets(document:&DrawingSnapshot,utility:&str,ids:&[String],point_ids:&[String],delta:[f64;2])->Result<(Option<DrawingSelectionTargets>,bool),Fault> {
    let nodes=utility=="editNodes";
    drawing_selection_targets(document,nodes,ids,point_ids,delta)
}

/// ⏸️ One step of a held press: the selection caught at its start is painted where the whole press has moved it, and nothing is written.
fn hold_step(doc:&ArtifactView<'_,DrawingSnapshot>,session:&mut DrawingSession,step:[f64;2],times:u32)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    let first=session.held_nudge.is_none();
    let mut held=session.drop_held_nudge().unwrap_or_else(||HeldNudge{utility:session.active_utility_id.clone(),ids:session.interaction.ids.clone(),points:session.interaction.points.clone(),..Default::default()});
    held.total=[held.total[0]+step[0]*f64::from(times),held.total[1]+step[1]*f64::from(times)];
    let (targets,lost)=moved_targets(doc.snapshot,&held.utility,&held.ids,&held.points,held.total)?;
    (held.transformation,held.node_translation)=match targets {
        Some(DrawingSelectionTargets::Layers(targets))=>(Some((targets.iter().map(PagedUtf8::to_string_owner).collect(),[1.0,0.0,0.0,1.0,held.total[0],held.total[1]])),None),
        Some(DrawingSelectionTargets::Points(targets))=>(None,Some(DrawingNodeTranslation{targets,delta:held.total})),
        None=>(None,None),
    };
    let moved=held.transformation.is_some()||held.node_translation.is_some();
    let notice=(first&&lost).then(||semio_plugin::Effect::Notify {message:if moved {session.labels.selection_partly_unavailable} else {session.labels.selection_unavailable}.as_str().to_owned()});
    session.hold_nudge(held);
    let mut emit=Emit::default();
    emit.effects.extend(notice);
    Ok(emit)
}

/// ⌨️ One keyboard nudge as ONE canvas tool transaction under the verb's tool id; a node nudge re-binds the point selection.
/// A `delta` of one is the chosen small step, of ten the chosen large one; a layer nudge is remembered for repeating.
pub fn nudge(doc:&ArtifactView<'_,DrawingSnapshot>,session:&mut DrawingSession,verb:&str,delta:[f64;2],hold:Option<&str>,times:Option<u32>)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    let step={
        let options=panel_options(session.interaction.options.iter().map(String::as_str));
        delta.map(|value|if value.abs()>=10.0 {value.signum()*options.large} else {value*options.small})
    };
    let held=match hold {
        Some("step")=>return hold_step(doc,session,step,times.unwrap_or(1)),
        Some("cancel")=>{session.drop_held_nudge();return Ok(Emit::default());}
        Some("commit")=>match session.drop_held_nudge() {Some(held)=>Some(held),None=>return Ok(Emit::default())},
        _=>None,
    };
    if held.as_ref().is_some_and(|held| held.total == [0.0, 0.0]) { return Ok(Emit::default()); }
    let (utility,ids,points,delta)=match &held {
        Some(held)=>(held.utility.as_str(),&held.ids,&held.points,held.total),
        None=>(session.active_utility_id.as_str(),&session.interaction.ids,&session.interaction.points,step),
    };
    let (leaf,lost)=plan_selection(doc.snapshot,utility,ids,points,delta)?;
    let notice=lost.then(||semio_plugin::Effect::Notify {message:if leaf.is_some() {session.labels.selection_partly_unavailable} else {session.labels.selection_unavailable}.as_str().to_owned()});
    let Some(leaf)=leaf else {let mut emit=Emit::default();emit.effects.extend(notice);return Ok(emit);};
    let mut tool=DrawingTool::start(verb,doc.operation_optional().map_or("",|operation|operation.authoring_seed.as_str()));
    let mut emit=drawing_tool_emit(tool.send(canvas_tool::Event::Once(leaf.clone())))?;
    if matches!(leaf,DrawingMutation::DragPathPoints(_)) {emit.effects.push(point_selection_effect(&drawing_rebound_points(doc.snapshot,&leaf)?));}
    if matches!(leaf,DrawingMutation::DragLayers(_)) {emit.effects.push(option_selection_effect(&remembering(&session.interaction.options,[1.0,0.0,0.0,1.0,delta[0],delta[1]])));}
    emit.effects.extend(notice);
    Ok(emit)
}

macro_rules! nudge_command {
    ($module:ident,$name:ident,$verb:literal,$keyword:literal,$dx:expr,$dy:expr)=>{
        pub mod $module {
            use super::*;
            #[derive(Clone,Debug,Default,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
            #[dsl(keyword=$keyword)]
            pub struct $name {
                /// ⏸️ `step`, `commit` or `cancel` of a held key; absent for a single nudge.
                #[value(default)]
                pub hold:Option<String>,
                /// 🔁️ How many repeats one `step` carries; absent for one.
                #[value(default)]
                pub times:Option<u32>,
            }
            pub fn handle(payload:&$name,doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
                nudge(doc,session,$verb,[$dx,$dy],payload.hold.as_deref(),payload.times)
            }
        }
    };
}

nudge_command!(nudge_selection_left,NudgeSelectionLeft,"nudgeSelectionLeft","nudge-selection-left",-1.0,0.0);
nudge_command!(nudge_selection_right,NudgeSelectionRight,"nudgeSelectionRight","nudge-selection-right",1.0,0.0);
nudge_command!(nudge_selection_up,NudgeSelectionUp,"nudgeSelectionUp","nudge-selection-up",0.0,-1.0);
nudge_command!(nudge_selection_down,NudgeSelectionDown,"nudgeSelectionDown","nudge-selection-down",0.0,1.0);
nudge_command!(nudge_selection_left_fast,NudgeSelectionLeftFast,"nudgeSelectionLeftFast","nudge-selection-left-fast",-10.0,0.0);
nudge_command!(nudge_selection_right_fast,NudgeSelectionRightFast,"nudgeSelectionRightFast","nudge-selection-right-fast",10.0,0.0);
nudge_command!(nudge_selection_up_fast,NudgeSelectionUpFast,"nudgeSelectionUpFast","nudge-selection-up-fast",0.0,-10.0);
nudge_command!(nudge_selection_down_fast,NudgeSelectionDownFast,"nudgeSelectionDownFast","nudge-selection-down-fast",0.0,10.0);


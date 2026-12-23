//! ⌫️ Atomic keyboard deletion of selected layers, anchors and handles.
use semio_s_artifact_draw_drawing_editor_tool::{DrawingSession, point_selection_effect, interaction_select_effect};
use semio_s_artifact_draw_drawing_editor_interaction::{points, terminology::DrawingPlayLabels};
use semio_s_artifact_draw_drawing_geometry::editing::{edit_path, PathEdit, PathPointRef};
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation};
use std::collections::{BTreeMap,BTreeSet};
use semio_framework_value::paged::PagedUtf8;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword="delete-selection")]
pub struct DeleteSelection {}

/// ✂️ Deletes what is still within reach of the selection; layers another author removed, locked or hid drop out and are reported.
pub fn plan(document:&DrawingSnapshot,utility:&str,ids:&[String],point_ids:&[String],labels:&DrawingPlayLabels)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    let nodes=utility=="editNodes";
    if !nodes && !matches!(utility,"selectDirect"|"selectMarquee"|"selectLasso"|"transformMove") {return Ok(Emit::default());}
    if ids.is_empty() || (nodes && point_ids.is_empty()) {return Ok(Emit::default());}
    if ids.len()>4096 || point_ids.len()>4096 {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.gesture.delete-capacity"),"Selection exceeds deletion capacity"));}
    let selected:BTreeSet<_>=ids.iter().map(|id|PagedUtf8::<{usize::MAX}>::from(id.as_str())).collect();
    let mut references:BTreeMap<PagedUtf8<{usize::MAX}>,Vec<points::PointSelectionRef<'_>>>=BTreeMap::new();
    if nodes {for id in point_ids {
        let point=points::parse_point_id(id).ok_or_else(||Fault::from("drawing.path.invalid-selected-point"))?;
        if selected.contains(&PagedUtf8::from(point.layer_id)) {references.entry(point.layer_id.into()).or_default().push(point);}
    }}
    let wanted:BTreeSet<_>=if nodes {references.keys().cloned().collect()}else {selected};
    if wanted.is_empty() {return Ok(Emit::default());}
    let mut stack=vec![(&document.layers,0usize,true,false)];
    let mut found=BTreeSet::new();
    let mut deleted=BTreeSet::new();
    let mut mutations=Vec::new();
    let mut remaining=4096usize;
    let (mut blocked,mut reshaped)=(false,false);
    while let Some((layers,index,editable,ancestor_selected))=stack.last_mut() {
        let Some(layer)=layers.get(*index) else {stack.pop();continue;};
        *index+=1;
        remaining=remaining.checked_sub(1).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.gesture.delete-capacity"),"Drawing exceeds deletion capacity"))?;
        let base=semio_s_artifact_draw_drawing_model::layer_base(layer);
        let editable=*editable && base.visible && !base.locked;
        let ancestor_selected=*ancestor_selected;
        let chosen=wanted.contains(&base.id);
        if chosen {
            found.insert(base.id.clone());
        }
        if chosen && !editable {blocked=true;}
        else if chosen {
            if nodes {
                let DrawingLayerNode::Path(path)=layer else {reshaped=true;continue;};
                remaining=remaining.checked_sub(path.segments.len()).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.gesture.delete-capacity"),"Path exceeds deletion capacity"))?;
                let geometry=points::geometry_id(&path.segments).ok_or_else(||Fault::from("drawing.path.invalid-path-geometry"))?;
                let targets=&references[&base.id];
                if targets.iter().any(|point|point.geometry!=geometry) {reshaped=true;continue;}
                let refs=targets.iter().map(|point|PathPointRef {index:point.index,point:point.point}).collect();
                let segments=edit_path(&path.segments,&PathEdit::DeletePoints {points:refs}).map_err(Fault::from)?;
                if segments.is_empty() {mutations.push(semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(base.id.clone()));deleted.insert(base.id.clone());}
                else if !segments.iter().eq(path.segments.iter()) {mutations.push(semio_s_artifact_draw_drawing_transform::update_path_geometry::mutation::update_path_geometry(base.id.clone(),segments.into()));}
            } else if !ancestor_selected {mutations.push(semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(base.id.clone()));}
        }
        if let DrawingLayerNode::Group(group)=layer {stack.push((&group.children,0,editable,ancestor_selected || chosen));}
    }
    let lost=blocked || reshaped || found!=wanted;
    if blocked && mutations.is_empty() {return Err(Fault::from("drawing.layer.unlock-and-show-selected-layers-before-deleting"));}
    let unchanged=mutations.is_empty();
    let mut emit=if unchanged {Emit::default()}else {Emit::mutations(mutations)};
    emit.effects.push(point_selection_effect(&[]));
    let selection=if nodes {ids.iter().filter(|id|!deleted.contains(&PagedUtf8::from(id.as_str()))).cloned().collect::<Vec<_>>()}else {Vec::new()};
    emit.effects.push(interaction_select_effect(&selection,"replace"));
    if lost {emit.effects.push(semio_plugin::Effect::Notify {message:if unchanged {labels.selection_unavailable} else {labels.selection_partly_unavailable}.as_str().to_owned()});}
    Ok(emit)
}

pub fn handle(_payload:&DeleteSelection,doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    plan(doc.snapshot,&session.active_utility_id,&session.interaction.ids,&session.interaction.points,session.labels)
}


//! 🗂️ 🗂️ Drawing play app commands command — `combine-boolean`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::{create_drawing_boolean_layer, find_drawing_layer, find_drawing_layer_location, layer_base, layer_base_mut};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "combine-boolean")]
pub struct CombineBoolean {
    pub operation: String,
    pub ids: Vec<String>,
}

pub fn plan(document:&DrawingSnapshot,ids:&[String],operation:&str,admission:&semio_plugin::AppOperationContext,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<(Vec<DrawingMutation>,String),Fault> {
    if !semio_s_artifact_draw_drawing_model::DRAWING_BOOLEAN_OPERATIONS.contains(&operation) {return Err(Fault::from("drawing.boolean.choose-union-difference-intersection-or-exclusive-or"));}
    let unique=ids.iter().collect::<std::collections::BTreeSet<_>>();
    if let Some(id)=ids.iter().find(|id|find_drawing_layer(document,id).is_none()) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.layer.unknown"),format!("The drawing holds no layer `{id}`. / Die Zeichnung enthält keine Ebene `{id}`.")));}
    if ids.len()<2 || unique.len()!=ids.len() {return Err(Fault::from("drawing.boolean.select-at-least-two-distinct-geometric-layers"));}
    let selected=ids.iter().map(|id|find_drawing_layer(document,id).ok_or_else(||Fault::from("drawing.selection.a-selected-layer-no-longer-exists"))).collect::<Result<Vec<_>,_>>()?;
    if selected.iter().any(|layer|!matches!(layer,DrawingLayerNode::Shape(_)|DrawingLayerNode::Path(_)|DrawingLayerNode::Boolean(_)|DrawingLayerNode::Trace(_))) {return Err(Fault::from("drawing.boolean.select-geometric-layers-to-combine"));}
    let (ids,selected):(Vec<String>,Vec<_>)=ids.iter().cloned().zip(selected).filter(|(_,layer)|semio_s_artifact_draw_drawing_geometry::boolean_operand(layer)).unzip();
    if ids.len()<2 {return Err(Fault::from("drawing.boolean.two-shapes-needed"));}
    let locations=ids.iter().map(|id|find_drawing_layer_location(document,id).ok_or_else(||Fault::from("drawing.selection.a-selected-layer-no-longer-exists"))).collect::<Result<Vec<_>,_>>()?;
    let parent=locations[0].parent_id.clone();
    if locations.iter().any(|location|location.parent_id!=parent) {return Err(Fault::from("drawing.selection.same-group"));}
    for layer in &selected {
        let mut current=Some(layer_base(layer).id.clone());
        while let Some(id)=current {
            let node=find_drawing_layer(document,&id).ok_or_else(||Fault::from("drawing.selection.a-selected-layer-no-longer-exists"))?;
            if layer_base(node).locked || !layer_base(node).visible {return Err(Fault::from("drawing.layer.unlock-and-show-selected-layers-and-their-groups"));}
            current=find_drawing_layer_location(document,&id).and_then(|location|location.parent_id);
        }
    }
    let identity=semio_s_artifact_draw_drawing_editor_tool::prepare_identity(document,"boolean",admission,control)?;
    let id=identity.key().to_string_owner();
    let mut layer=create_drawing_boolean_layer(identity,"",operation,ids.iter().map(|id|id.as_str().into()).collect());
    layer_base_mut(&mut layer).attributes=layer_base(selected[0]).attributes.clone();
    let index=locations.iter().map(|location|location.index).max().unwrap()+1;
    Ok((vec![semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(parent,Some(index),layer)],id))
}

pub fn handle(payload:&CombineBoolean,doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    let ids=if payload.ids.is_empty(){session.interaction.ids.clone()}else{payload.ids.clone()};
    let admission=doc.operation()?;
    let (mutations,id)=session.with_identity_control(|control|plan(doc.snapshot,&ids,&payload.operation,admission,control))?;
    let mut emit=Emit::mutations(mutations);
    emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&[id],"replace"));
    Ok(emit)
}


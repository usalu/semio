//! 🖱️ Selection requests join the framework interaction lane after the new layer is published.
use super::{RASTER_INTERACTION_DOMAIN,RASTER_INTERACTION_GRANULARITY};
use semio_plugin::{Fault,RequestId,INTERACTION_SELECT_ACTION_ID};
use semio_s_artifact_raster_raster_model::{RasterLayerNode, layer_locked, layer_visible};

/// 🖌️ Finds the topmost visible, editable pixel layer in compositing order.
pub fn initial_paint_layer(layers: &[RasterLayerNode]) -> Option<&str> {
    layers.iter().rev().filter(|layer| layer_visible(layer) && !layer_locked(layer)).find_map(|layer| {
        match layer {
            RasterLayerNode::Pixel { id, .. } => Some(id.as_str()),
            RasterLayerNode::Group { children, .. } => initial_paint_layer(children),
            RasterLayerNode::Adjustment { .. } => None,
        }
    })
}

/// 🌳️ Gives framework selection validation the current layer membership and nesting.
pub fn layer_topology(layers:&[semio_s_artifact_raster_raster_model::RasterLayerNode])->semio_plugin::DomainTopology {
    fn visit(layers:&[semio_s_artifact_raster_raster_model::RasterLayerNode],parent:Option<&str>,ordered:&mut Vec<semio_plugin::TopologyNode>) {
        for layer in layers {
            let id=semio_s_artifact_raster_raster_model::layer_node_id(layer);
            ordered.push(semio_plugin::TopologyNode {id:id.into(),granularity:RASTER_INTERACTION_GRANULARITY.into(),parent:parent.map(str::to_owned)});
            if let semio_s_artifact_raster_raster_model::RasterLayerNode::Group {children,..}=layer {visit(children,Some(id),ordered);}
        }
    }
    let mut ordered=Vec::new();visit(layers,None,&mut ordered);
    semio_plugin::DomainTopology {ordered}
}

pub fn layer_selection_args(id:&str)->Result<semio_framework_value::DslValue,Fault> {
    if id.is_empty(){return Err(Fault::from("Layer selection requires an identity"));}
    let target=semio_framework_pack_json::object([("granularity".into(),semio_framework_pack_json::Value::String(RASTER_INTERACTION_GRANULARITY.into())),("id".into(),semio_framework_pack_json::Value::String(id.into()))]);
    let targets=semio_framework_pack_json::to_string(&semio_framework_pack_json::array([target]));
    let args=semio_framework_pack_json::object([("domainId".into(),semio_framework_pack_json::Value::String(RASTER_INTERACTION_DOMAIN.into())),("targets".into(),semio_framework_pack_json::Value::String(targets)),("merge".into(),semio_framework_pack_json::Value::String("replace".into())),("method".into(),semio_framework_pack_json::Value::String("pick".into()))]);
    Ok(semio_framework_pack_json::to_dsl_value(&args))
}

pub fn select_layer_effect(id:&str)->Result<semio_framework::kernel::Effect,Fault> {
    Ok(semio_framework::kernel::Effect::DispatchAction {req:RequestId(0),action:INTERACTION_SELECT_ACTION_ID.into(),args:Some(layer_selection_args(id)?),delay_ms:0})
}


/// 🌳️ The selected layers that move on their own: the existing ones without a selected ancestor, bottom of the stack first.
pub fn selected_roots<'a>(layers:&'a[RasterLayerNode],ids:&[String])->Vec<&'a RasterLayerNode> {
    fn visit<'a>(layers:&'a[RasterLayerNode],ids:&[String],found:&mut Vec<&'a RasterLayerNode>) {
        for layer in layers {
            if ids.iter().any(|id|id==semio_s_artifact_raster_raster_model::layer_node_id(layer)) {found.push(layer);}
            else if let RasterLayerNode::Group {children,..}=layer {visit(children,ids,found);}
        }
    }
    let mut found=Vec::new();visit(layers,ids,&mut found);found
}

/// 🖱️ Replaces the layer selection with `ids` through the framework interaction lane.
pub fn select_layers_effect(ids:&[String])->semio_framework::kernel::Effect {
    let targets=ids.iter().map(|id|semio_framework_pack_json::object([("granularity".into(),semio_framework_pack_json::Value::String(RASTER_INTERACTION_GRANULARITY.into())),("id".into(),semio_framework_pack_json::Value::String(id.clone()))]));
    let targets=semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets));
    let args=semio_framework_pack_json::object([("domainId".into(),semio_framework_pack_json::Value::String(RASTER_INTERACTION_DOMAIN.into())),("targets".into(),semio_framework_pack_json::Value::String(targets)),("merge".into(),semio_framework_pack_json::Value::String("replace".into())),("method".into(),semio_framework_pack_json::Value::String("pick".into()))]);
    semio_framework::kernel::Effect::DispatchAction {req:RequestId(0),action:INTERACTION_SELECT_ACTION_ID.into(),args:Some(semio_framework_pack_json::to_dsl_value(&args)),delay_ms:0}
}

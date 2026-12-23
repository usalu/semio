//! 📋️ Typed selection fragments reuse framework clipboard effects and semantic mutations.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{DrawingImageAsset, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, find_drawing_layer, find_drawing_layer_location};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{MediaType,MediaClass,MediaForm};
use semio_plugin::kernel::{ClipboardFragment,ClipboardError};
use std::collections::{BTreeMap,BTreeSet};
pub const SCHEMA:&str="drawing.clipboard.v1";
pub const MAX_BYTES:usize=semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES;
pub const MAX_NODES:usize=1024;
pub const MAX_DEPTH:usize=32;
pub const MAX_ID_BYTES:usize=4096;
pub const MAX_TASKS:usize=MAX_NODES*17+3;
#[path="🛫️encode/🦀️.rs"]
pub mod encode;
#[path="🛬️decode/🦀️.rs"]
pub mod decode;
#[path="🖼️assets/🦀️.rs"]
pub mod assets;
pub use assets::DrawingClipboardAssets;
#[derive(Clone,Debug,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned)]
#[value(rename_all="camelCase")]
#[cfg_attr(any(test, feature = "testkit"),derive(serde::Serialize,serde::Deserialize))]
pub struct DrawingClipboard {pub schema:String,pub roots:Vec<DrawingLayerNode>,pub selected:Vec<String>,pub assets:DrawingClipboardAssets}
/// 🥞️ Whether `candidate`, met after `best` in back-to-front preorder, is the layer to paste in front of (the topmost selected) or behind (the bottommost); a selected descendant of a chosen group never replaces it.
pub fn stack_prefers(best:Option<&[usize]>,candidate:&[usize],front:bool)->bool {best.is_none_or(|best|front&&!candidate.starts_with(best))}
pub fn media_type()->MediaType {MediaType {class:MediaClass::TwoD,form:MediaForm::Design}}
fn invalid(message:impl Into<String>)->ClipboardError {ClipboardError::ParseFailed(message.into())}
pub fn world(document:&DrawingSnapshot,id:&str)->Result<[f64;6],ClipboardError> {
    let mut transforms=Vec::new();let mut current=Some(id.to_owned());
    while let Some(id)=current {
        if transforms.len()>=32 {return Err(invalid("Clipboard ancestry exceeds capacity"));}
        let node=find_drawing_layer(document,id.as_str()).ok_or_else(||invalid("drawing.clipboard.layer-gone"))?;
        transforms.push(semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix(&layer_base(node).transform));
        current=find_drawing_layer_location(document,id.as_str()).and_then(|location|location.parent_id.map(|id|id.to_string_owner()));
    }
    Ok(transforms.into_iter().rev().fold([1.0,0.0,0.0,1.0,0.0,0.0],semio_s_artifact_draw_drawing_geometry::multiply))
}
fn visit<'a>(roots:&'a [DrawingLayerNode],output:&mut Vec<&'a DrawingLayerNode>){for node in roots {output.push(node);if let DrawingLayerNode::Group(group)=node {for child in &group.children {visit(std::slice::from_ref(child),output);}}}}
fn layer_ids(roots:&[DrawingLayerNode])->BTreeSet<String> {let mut nodes=Vec::new();visit(roots,&mut nodes);nodes.into_iter().map(|node|layer_base(node).id.to_string_owner()).collect()}
fn roots(document:&DrawingSnapshot,ids:&[String])->Result<Vec<String>,ClipboardError> {
    if ids.is_empty(){return Err(ClipboardError::EmptySelection);}
    let wanted=ids.iter().collect::<BTreeSet<_>>();
    let mut result=Vec::new();
    for id in ids {
        find_drawing_layer(document,id).ok_or_else(||invalid("drawing.clipboard.layer-gone"))?;
        let mut parent=find_drawing_layer_location(document,id).and_then(|location|location.parent_id);
        let mut contained=false;
        while let Some(id)=parent {if wanted.contains(&id.to_string_owner()){contained=true;break;}parent=find_drawing_layer_location(document,&id).and_then(|location|location.parent_id);}
        if !contained && !result.contains(id){result.push(id.clone());}
    }
    Ok(result)
}
pub fn copy(document:&DrawingSnapshot,ids:&[String])->Result<ClipboardFragment,ClipboardError> {
    let selected=roots(document,ids)?;let mut wanted=selected.clone();let mut at=0;
    while at<wanted.len() {
        if wanted.len()>1024 {return Err(invalid("Clipboard dependency capacity exceeded"));}
        let node=find_drawing_layer(document,wanted[at].as_str()).ok_or_else(||invalid("Clipboard dependency no longer exists"))?;
        let mut nodes=Vec::new();visit(std::slice::from_ref(node),&mut nodes);
        for node in nodes {if let DrawingLayerNode::Boolean(boolean)=node {for child in &boolean.children {let id=child.to_string_owner();if !wanted.contains(&id){wanted.push(id);}}}}
        at+=1;
    }
    let wanted=roots(document,&wanted)?;
    let mut packet=DrawingClipboard {schema:SCHEMA.into(),roots:Vec::new(),selected,assets:Default::default()};
    for id in wanted {
        let mut node=find_drawing_layer(document,id.as_str()).ok_or_else(||invalid("Clipboard layer no longer exists"))?.clone();
        let mut matrix=world(document,&id)?;
        if matches!(node,DrawingLayerNode::Boolean(_)) {
            let parent=find_drawing_layer_location(document,&id).and_then(|location|location.parent_id).map(|id|world(document,&id.to_string_owner())).transpose()?.unwrap_or([1.0,0.0,0.0,1.0,0.0,0.0]);
            matrix=semio_s_artifact_draw_drawing_geometry::multiply(matrix,invert(parent)?);
        }
        layer_base_mut(&mut node).transform=semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform(matrix);
        packet.roots.push(node);
    }
    let mut nodes=Vec::new();visit(&packet.roots,&mut nodes);
    for node in nodes {
        for id in semio_s_artifact_draw_drawing_model::layer_assets(node) {packet.assets.insert(id.to_string_owner(),document.assets.get(id).ok_or_else(||invalid("Copied image asset no longer exists"))?.clone());}
    }
    let text=semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&packet));
    if text.len()>MAX_BYTES {return Err(invalid("Clipboard fragment exceeds its admitted byte capacity"));}
    Ok(ClipboardFragment {schema:SCHEMA.into(),media_type:media_type(),dsl_text:text,pack_bytes:None,source_app:super::DRAWING_PLAY_CONTROLLER_ID.into(),label:format!("{} layers / Ebenen",packet.selected.len())})
}
pub fn decode(fragment:&ClipboardFragment)->Result<DrawingClipboard,ClipboardError> {
    if fragment.media_type!=media_type(){return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));}
    if fragment.schema!=SCHEMA || fragment.dsl_text.len()>MAX_BYTES {return Err(invalid("Clipboard schema or byte capacity is invalid"));}
    let packet:DrawingClipboard=semio_framework_pack_json::from_json_str(&fragment.dsl_text,semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error|invalid(error.to_string()))?;
    validate(&packet)?;
    Ok(packet)
}
pub fn validate(packet:&DrawingClipboard)->Result<(),ClipboardError> {
    if packet.schema!=SCHEMA || packet.roots.is_empty() || packet.roots.len()>MAX_NODES || packet.assets.len()>MAX_NODES || packet.selected.is_empty() || packet.selected.len()>MAX_NODES{return Err(invalid("Invalid drawing clipboard packet"));}
    let mut nodes=BTreeMap::new();let mut stack=packet.roots.iter().map(|node|(node,1usize)).collect::<Vec<_>>();
    while let Some((node,depth))=stack.pop(){let base=layer_base(node);if depth>MAX_DEPTH||base.id.is_empty()||base.id.len()>MAX_ID_BYTES||nodes.len()==MAX_NODES{return Err(invalid("Invalid clipboard ancestry or identity"));}let id=base.id.to_string_owner();if nodes.insert(id,node).is_some(){return Err(invalid("Clipboard identities must be unique"));}if let DrawingLayerNode::Group(group)=node{if group.children.len()>MAX_NODES{return Err(invalid("Clipboard group exceeds capacity"));}for child in &group.children{stack.push((child,depth+1));}}}
    if packet.selected.iter().any(|id|id.is_empty()||id.len()>MAX_ID_BYTES||!nodes.contains_key(id)) || packet.selected.iter().collect::<BTreeSet<_>>().len()!=packet.selected.len(){return Err(invalid("Clipboard identities must be unique and complete"));}
    for node in nodes.values() {
        if let DrawingLayerNode::Boolean(boolean)=node {if boolean.children.len()>MAX_NODES||boolean.operation.len()>16||!matches!(boolean.operation.to_string_owner().as_str(),"union"|"difference"|"intersection"|"xor")||boolean.children.iter().any(|id|id.is_empty()||id.len()>MAX_ID_BYTES||!nodes.contains_key(&id.to_string_owner())){return Err(invalid("Clipboard Boolean references must be included"));}}
        if semio_s_artifact_draw_drawing_model::layer_assets(node).any(|id|!packet.assets.contains_key(&id.to_string_owner())){return Err(invalid("Clipboard image assets must be included"));}
    }
    let mut active=BTreeSet::new();let mut done=BTreeSet::new();
    for root in nodes.keys(){if done.contains(root){continue;}let mut stack=vec![(root.clone(),0usize)];active.insert(root.clone());
        while let Some((id,edge))=stack.last_mut(){let node=*nodes.get(id.as_str()).ok_or_else(||invalid("Clipboard reference is missing"))?;let next=match node{DrawingLayerNode::Boolean(boolean)=>boolean.children.get(*edge).map(|id|id.to_string_owner()),DrawingLayerNode::Group(group)=>group.children.get(*edge).map(|node|layer_base(node).id.to_string_owner()),_=>None};
            if let Some(next)=next{*edge+=1;if active.contains(&next){return Err(invalid("drawing.clipboard.boolean-cycle"));}if done.contains(&next){continue;}active.insert(next.clone());stack.push((next,0));}
            else{let (id,_)=stack.pop().unwrap();active.remove(&id);done.insert(id);}
        }
    }
    for (id,asset) in &packet.assets {if id.is_empty() || id.len()>MAX_ID_BYTES || asset.width==0 || asset.height==0 || (asset.width as usize).checked_mul(asset.height as usize)!=Some(asset.samples.len()){return Err(invalid("drawing.clipboard.image-invalid"));}}
    Ok(())
}
pub fn cut(document:&DrawingSnapshot,ids:&[String])->Result<Vec<DrawingMutation>,ClipboardError> {
    let selected=roots(document,ids)?;
    let mut removed=BTreeSet::new();
    for id in &selected {
        if semio_s_artifact_draw_drawing_model::drawing_layer_is_locked(document,id){return Err(invalid("drawing.clipboard.unlock-selected-layers-before-cutting"));}
        let node=find_drawing_layer(document,id).ok_or_else(||invalid("Selected layer no longer exists"))?;
        let mut descendants=Vec::new();visit(std::slice::from_ref(node),&mut descendants);
        if descendants.iter().any(|node|layer_base(node).locked){return Err(invalid("drawing.clipboard.unlock-selected-descendants-before-cutting"));}
        removed.extend(layer_ids(std::slice::from_ref(node)));
    }
    for node in semio_s_artifact_draw_drawing_model::flatten_drawing_layers(&document.layers) {if !removed.contains(&layer_base(node).id.to_string_owner()) {if let DrawingLayerNode::Boolean(boolean)=node {if boolean.children.iter().any(|id|removed.contains(&id.to_string_owner())){return Err(invalid("drawing.clipboard.cut-used"));}}}}
    Ok(selected.iter().map(|id|semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(id.as_str().into())).collect())
}
pub fn invert(matrix:[f64;6])->Result<[f64;6],ClipboardError>{
    let [a,b,c,d,x,y]=matrix;let determinant=a*d-b*c;
    if determinant==0.0 || !matrix.iter().all(|n|n.is_finite()){return Err(invalid("drawing.clipboard.transform"));}
    Ok([d/determinant,-b/determinant,-c/determinant,a/determinant,(c*y-d*x)/determinant,(b*x-a*y)/determinant])
}

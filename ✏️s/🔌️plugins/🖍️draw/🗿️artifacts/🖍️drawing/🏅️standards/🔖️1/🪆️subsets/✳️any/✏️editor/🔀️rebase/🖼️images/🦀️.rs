//! 🖼️ What `importImage` adds to the shared settling of an import: layer ids stay unique, and a result that leans on a
//! picture or a target that is no longer there is refused. Assets are named by their content, so [`super::rebase_import`]
//! already leaves out one the drawing holds.
use super::{id_of,rebase_import,rename_taken_ids,source_changed,find};
use semio_plugin::{InteractionWrite,PublicationRebase,PublicationStep};
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

/// 🔎️ Whether the layer a replacement was computed from still shows the same picture in the same box, as open as before.
fn same_replacement_source(base:&DrawingSnapshot,current:&DrawingSnapshot,id:&str)->bool{
 let (Some(before),Some(now))=(find(base.layers.iter(),id,None,true),find(current.layers.iter(),id,None,true)) else{return false;};
 let (DrawingLayerNode::Image(then),DrawingLayerNode::Image(image))=(before.node,now.node) else{return false;};
 before.usable==now.usable&&then.image_key==image.image_key&&then.width==image.width&&then.height==image.height&&then.crop==image.crop
}

/// 📌️ Whether every picture a mutation shows is added by this emission or is still in the drawing.
fn pictured(current:&DrawingSnapshot,mutations:&[DrawingMutation])->bool{
 let added=|key:&str|mutations.iter().any(|mutation|matches!(mutation,DrawingMutation::ImportImageAsset(import) if import.asset_id.eq_str(key)));
 mutations.iter().all(|mutation|{
  let key=match mutation{
   DrawingMutation::UpdateImage(update)=>&update.image_key,
   DrawingMutation::CreateLayer(create)=>match create.layer.as_ref(){DrawingLayerNode::Image(image)=>&image.image_key,_=>return true},
   _=>return true,
  };
  current.assets.get(key).is_some()||added(&key.to_string_owner())
 })
}

/// 🧲️ Settles the images of one gesture, prepared against `base`, with `current`.
pub fn settle(base:&DrawingSnapshot,current:&DrawingSnapshot,mutations:&[DrawingMutation])->PublicationRebase<DrawingMutation>{
 let lost=mutations.iter().any(|mutation|matches!(mutation,DrawingMutation::UpdateImage(update) if !same_replacement_source(base,current,&update.layer_id.to_string_owner())));
 if lost||!pictured(current,mutations){return source_changed();}
 let mut result=rebase_import(current,mutations);
 let renamed=rename_taken_ids(current,mutations);
 if renamed.is_empty(){return PublicationRebase::Settled(result);}
 let mut selected=Vec::new();
 result.mutations=result.mutations.into_iter().map(|step|{
  let mutation=match &step{PublicationStep::Keep(at)=>&mutations[*at],PublicationStep::New(mutation)=>mutation};
  let DrawingMutation::CreateLayer(create)=mutation else{return step;};
  let id=id_of(create);
  let Some(free)=renamed.get(&id) else{selected.push(id);return step;};
  let mut create=create.clone();
  if let DrawingLayerNode::Image(image)=create.layer.as_mut(){image.base.id=free.clone().into();}
  selected.push(free.clone());
  PublicationStep::New(DrawingMutation::CreateLayer(create))
 }).collect();
 result.selection=Some(vec![InteractionWrite::replace(DRAWING_INTERACTION_DOMAIN,DRAWING_INTERACTION_GRANULARITY,selected)]);
 PublicationRebase::Settled(result)
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

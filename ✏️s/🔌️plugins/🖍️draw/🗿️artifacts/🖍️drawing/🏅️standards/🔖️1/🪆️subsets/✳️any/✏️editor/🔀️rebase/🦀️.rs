//! 🔀️ How draw settles a finished job's emission against the drawing as it is now (publication contract version 2).
//! SHARED FILE: the frame, `rebase_import` and the helpers belong to the colour, export and view session; the authors of other jobs add only their verbs to the one `match` of [`rebase_publication`].
//! Draw's `publication_source_changed` is not here: it is `E/🎮️commands/🎛️edit-selection/🧵️region-job/🛂️sources`.
use semio_plugin::{Fault,PublicationEmission,PublicationRebase,PublicationResult,PublicationStep};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base,DrawingLayerNode};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_structure::create_layer::mutation::CreateLayer;
use semio_s_artifact_draw_drawing_structure::import_image_asset::mutation::ImportImageAsset;
use std::collections::{BTreeMap,BTreeSet};

/// 🚫️ The notice of a job whose source changed while it ran.
pub const SOURCE_CHANGED:&str="drawing.publication.source-changed";

#[path="🖼️images/🦀️.rs"]
pub mod images;

/// 🪜️ The one dispatch by verb. A verb without an arm stays strict.
pub fn rebase_publication(verb:&str,base:&DrawingSnapshot,current:&DrawingSnapshot,emission:PublicationEmission<'_,DrawingMutation>)->PublicationRebase<DrawingMutation>{
 match verb{
  "importDocument"|"importPdf"=>PublicationRebase::Settled(rebase_import(current,emission.mutations)),
  "importImage"=>images::settle(base,current,emission.mutations),
  _=>PublicationRebase::Unhandled,
 }
}

/// 🚫️ The refusal of a changed source.
pub fn source_changed()->PublicationRebase<DrawingMutation>{PublicationRebase::Refused(Fault::from(SOURCE_CHANGED))}

struct Found<'a>{parent:Option<String>,index:usize,usable:bool,node:&'a DrawingLayerNode}
fn find<'a>(nodes:impl Iterator<Item=&'a DrawingLayerNode>,id:&str,parent:Option<&str>,usable:bool)->Option<Found<'a>>{
 for (index,node) in nodes.enumerate(){
  let base=layer_base(node);
  let usable=usable&&base.visible&&!base.locked;
  let own=base.id.to_string_owner();
  if own==id{return Some(Found{parent:parent.map(str::to_owned),index,usable,node});}
  if let DrawingLayerNode::Group(group)=node{if let Some(found)=find(group.children.iter(),id,Some(&own),usable){return Some(found);}}
 }
 None
}

/// 📍️ Where a layer is now: its parent group and its position there.
pub fn position_of(current:&DrawingSnapshot,id:&str)->Option<(Option<String>,usize)>{
 find(current.layers.iter(),id,None,true).map(|found|(found.parent,found.index))
}

/// 👶️ How many layers a parent holds now, if it still takes new ones: a visible, unlocked, unmasked group, or the root.
fn room(current:&DrawingSnapshot,parent:Option<&str>)->Option<usize>{
 let Some(id)=parent else{return Some(current.layers.len());};
 let found=find(current.layers.iter(),id,None,true)?;
 match found.node{
  DrawingLayerNode::Group(group) if found.usable&&!group.base.attributes.compositing.as_ref().is_some_and(|compositing|compositing.mask.is_some())=>Some(group.children.len()),
  _=>None,
 }
}

fn parent_of(create:&CreateLayer)->Option<String>{create.parent_id.as_ref().map(|parent|parent.to_string_owner())}
fn id_of(create:&CreateLayer)->String{layer_base(&create.layer).id.to_string_owner()}
/// 📦️ The same creation at another address; copies that one layer.
fn readdressed(create:&CreateLayer,parent:Option<String>,index:Option<usize>)->DrawingMutation{
 DrawingMutation::CreateLayer(CreateLayer{parent_id:parent.map(Into::into),index,layer:create.layer.clone()})
}

/// 🧲️ The creations that go to `parent` follow to `target`, one after the other from `at`; everything else is kept.
pub fn repoint_creates(mutations:&[DrawingMutation],parent:Option<&str>,target:Option<&str>,at:usize)->Vec<PublicationStep<DrawingMutation>>{
 let mut next=at;
 mutations.iter().enumerate().map(|(index,mutation)|match mutation{
  DrawingMutation::CreateLayer(create) if parent_of(create).as_deref()==parent=>{
   let step=PublicationStep::New(readdressed(create,target.map(str::to_owned),Some(next)));
   next+=1;
   step
  }
  _=>PublicationStep::Keep(index),
 }).collect()
}

/// 🪪️ New ids for the created layers whose id the drawing holds now: old id to new id.
pub fn rename_taken_ids(current:&DrawingSnapshot,mutations:&[DrawingMutation])->BTreeMap<String,String>{
 let own=mutations.iter().filter_map(|mutation|match mutation{DrawingMutation::CreateLayer(create)=>Some(id_of(create)),_=>None}).collect::<BTreeSet<_>>();
 let taken=|id:&str|find(current.layers.iter(),id,None,true).is_some();
 own.iter().filter(|id|taken(id)).map(|id|{
  let mut at=2;
  let free=loop{let candidate=format!("{id}-{at}");if !taken(&candidate)&&!own.contains(&candidate){break candidate;}at+=1;};
  (id.clone(),free)
 }).collect()
}

/// 📥️ An additive import against the current drawing: an asset that is there with the same content is left out for this round, a lost or closed parent becomes the root, positions are clamped.
pub fn rebase_import(current:&DrawingSnapshot,mutations:&[DrawingMutation])->PublicationResult<DrawingMutation>{
 let created=mutations.iter().filter_map(|mutation|match mutation{DrawingMutation::CreateLayer(create)=>Some(id_of(create)),_=>None}).collect::<BTreeSet<_>>();
 let mut added=BTreeMap::<Option<String>,usize>::new();
 let mut steps=Vec::with_capacity(mutations.len());
 for (at,mutation) in mutations.iter().enumerate(){
  match mutation{
   DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id,asset}) if current.assets.get(asset_id)==Some(asset)=>{}
   DrawingMutation::CreateLayer(create)=>{
    let parent=parent_of(create);
    if parent.as_ref().is_some_and(|parent|created.contains(parent)){steps.push(PublicationStep::Keep(at));continue;}
    let (target,length)=match room(current,parent.as_deref()){Some(length)=>(parent.clone(),length),None=>(None,current.layers.len())};
    let count=added.entry(target.clone()).or_default();
    let index=create.index.map(|index|index.min(length+*count));
    *count+=1;
    steps.push(if target==parent&&index==create.index{PublicationStep::Keep(at)}else{PublicationStep::New(readdressed(create,target,index))});
   }
   _=>steps.push(PublicationStep::Keep(at)),
  }
 }
 PublicationResult{mutations:steps,effects:None,selection:None}
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

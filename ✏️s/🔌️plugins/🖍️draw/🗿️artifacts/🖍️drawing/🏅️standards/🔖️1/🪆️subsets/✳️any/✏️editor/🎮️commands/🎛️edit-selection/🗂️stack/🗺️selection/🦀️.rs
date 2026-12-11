//! 🗺️ Resolves stack targets, inherited locks and sibling custody in one traversal.
use semio_framework_value::{NativeEncodeControl,paged::PagedUtf8};
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,layer_base,snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::Fault;
type Text=PagedUtf8<{usize::MAX}>;
type Layers=PagedList<DrawingLayerNode,{usize::MAX}>;
type Match<'a>=(&'a DrawingLayerNode,Option<&'a Text>,&'a Layers,bool);

fn walk<'a>(layers:&'a Layers,parent:Option<&'a Text>,locked:bool,ids:&[&str],selected:&mut Vec<Match<'a>>,control:&mut NativeEncodeControl<'_>)->Result<(),Fault>{
 for layer in layers{control.checkpoint().map_err(|error|Fault::from(error.to_string()))?;let base=layer_base(layer);let locked=locked||base.locked;
  if ids.binary_search_by(|id|id.bytes().cmp(base.id.chunks.iter().flat_map(|chunk|chunk.bytes()))).is_ok(){if selected.len()==selected.capacity(){let size=selected.len().checked_mul(2).and_then(|n|n.checked_add(1)).ok_or_else(||Fault::from("Selection capacity overflow"))?;let mut next=control.allocate_vec(size).map_err(|error|Fault::from(error.to_string()))?;next.extend(selected.drain(..));*selected=next;}selected.push((layer,parent,layers,locked));}
  if let DrawingLayerNode::Group(group)=layer{walk(&group.children,Some(&group.base.id),locked,ids,selected,control)?;}
 }Ok(())
}
pub fn plan(document:&DrawingSnapshot,ids:&[String],operation:&str,control:&mut NativeEncodeControl<'_>)->Result<Vec<DrawingMutation>,Fault>{
 let mut sorted=control.allocate_vec(ids.len()).map_err(|error|Fault::from(error.to_string()))?;sorted.extend(ids.iter().map(String::as_str));sorted.sort_unstable();sorted.dedup();let mut selected=control.allocate_vec(sorted.len()).map_err(|error|Fault::from(error.to_string()))?;walk(&document.layers,None,false,&sorted,&mut selected,control)?;
 if selected.is_empty(){return Err(Fault::from("Select at least one layer"))}if selected.iter().any(|row|row.3){return Err(Fault::from("Unlock the selected layers before editing"))}let parent=selected[0].1;if selected.iter().any(|row|row.1!=parent){return Err(Fault::from("Select layers in the same group"))}
 let siblings=selected[0].2;let mut order=control.allocate_vec(siblings.len()).map_err(|error|Fault::from(error.to_string()))?;order.extend(siblings.iter().map(|layer|layer_base(layer).id.clone()));let mut wanted=control.allocate_vec(selected.len()).map_err(|error|Fault::from(error.to_string()))?;wanted.extend(selected.iter().map(|row|layer_base(row.0).id.clone()));
 let moves=super::stack::stack_moves(&order,&wanted,operation).ok_or_else(||Fault::from("Invalid layer stack selection"))?;let parent=parent.cloned();Ok(moves.into_iter().map(|(id,index)|semio_s_artifact_draw_drawing_structure::reorder_layer::mutation::reorder_layer(id,parent.clone(),index)).collect())
}

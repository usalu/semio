//! 👁️ Borrow completed scene geometry without copying paths or paints during rendering.
use semio_s_artifact_draw_drawing_model::{PathSegment, FillStyle, StrokeStyle};
/// 📐️ Measures one transformed path segment without copying scene geometry.
pub use semio_s_artifact_draw_drawing_geometry::segment_bounds as prepared_segment_bounds;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::{DrawingSceneGroup,DrawingSceneEffect};
use crate::preparation::{DocumentScenePlan, DocumentSceneNode, DocumentSceneContent, DocumentSceneError};
use crate::raster::RasterSceneAsset;
use std::borrow::Cow;
use semio_framework_value::{DslValue,ToValue};
/// 🎚️ What a layer previews while an inspector value is dragged; `None` keeps the committed value.
#[derive(Clone,Debug,PartialEq)]
pub struct ScopePreview{pub layer_id:String,pub compositing:Option<Option<semio_s_artifact_draw_drawing_model::compositing::DrawingCompositing>>,pub opacity:Option<f64>}
/// 🎚️ The scopes and own style one node shows under a preview.
#[derive(Clone,Debug,PartialEq)]
pub struct PreviewedScopes{pub id:String,pub at:usize,pub groups:Vec<DrawingSceneGroup>,pub opacity:f64,pub blend_mode:String}
/// 🎚️ Rebuilds the scopes of every node a preview reaches: a leaf's own effect scope, or a group's scope and the effect
/// scope inside it, which never wraps the group's mask.
pub fn preview_scopes(plan:&DocumentScenePlan,nodes:&[PreparedSceneNode<'_>],previews:&[ScopePreview])->Vec<PreviewedScopes>{
 let mut out:Vec<PreviewedScopes>=Vec::new();
 for preview in previews{
  let Some(layer)=plan.nodes.iter().find(|node|node.id==preview.layer_id)else{continue};
  let is_group=matches!(layer.content,DocumentSceneContent::Group{..});
  let reached:std::collections::BTreeSet<&str>=plan.nodes.iter().filter(|node|node.source_path.starts_with(&layer.source_path)).map(|node|node.id.as_str()).collect();
  let scope=format!("{}#effect",preview.layer_id);let mask=format!("{}#mask",preview.layer_id);
  let effect=preview.compositing.as_ref().map(|facet|facet.as_ref().and_then(|facet|crate::preparation::effect_in_document_units(facet,layer.transform)));
  let mut occurrence=std::collections::BTreeMap::<&str,usize>::new();
  for node in nodes.iter().filter(|node|reached.contains(node.id)){
   let at=*occurrence.entry(node.id).and_modify(|at|*at+=1).or_insert(0);
   let previous=out.iter().position(|row|row.id==node.id&&row.at==at);
   let(mut groups,mut opacity,mut blend_mode)=match previous{Some(index)=>(out[index].groups.clone(),out[index].opacity,out[index].blend_mode.clone()),None=>(node.groups.to_vec(),node.opacity,node.blend_mode.to_string())};
   let existing=groups.iter().position(|group|group.id==scope);
   if is_group{
    let depth=layer.groups.len();let own=groups.get(depth).is_some_and(|group|group.id==preview.layer_id);
    if let Some(value)=preview.opacity{if own{groups[depth].opacity=value;}else{groups.insert(depth,DrawingSceneGroup{id:preview.layer_id.clone(),opacity:value,blend_mode:"normal".into(),effect:None});}}
    if let Some(effect)=effect{
     let inner=depth+usize::from(groups.get(depth).is_some_and(|group|group.id==preview.layer_id));
     if groups.get(inner).is_some_and(|group|group.id==scope){match effect{Some(effect)=>groups[inner].effect=Some(effect),None=>{groups.remove(inner);}}}
     else if let Some(effect)=effect{if !groups.get(inner).is_some_and(|group|group.id==mask){groups.insert(inner,DrawingSceneGroup{id:scope.clone(),opacity:1.0,blend_mode:"normal".into(),effect:Some(effect)});}}
    }
   }else{
    if let Some(index)=existing{let removed=groups.remove(index);opacity=removed.opacity;blend_mode=removed.blend_mode;}
    let committed=existing.and_then(|index|node.groups.get(index)).and_then(|group|group.effect);
    if let Some(value)=preview.opacity{opacity=value;}
    if let Some(effect)=effect.unwrap_or(committed){groups.push(DrawingSceneGroup{id:scope.clone(),opacity,blend_mode,effect:Some(effect)});opacity=1.0;blend_mode="normal".into();}
   }
   let row=PreviewedScopes{id:node.id.to_string(),at,groups,opacity,blend_mode};
   match previous{Some(index)=>out[index]=row,None=>out.push(row)}
  }
 }
 out
}
/// 🎚️ Lends the previewed scopes to the nodes they were built from.
pub fn apply_preview_scopes<'a>(nodes:&mut [PreparedSceneNode<'a>],previewed:&'a [PreviewedScopes]){
 let mut occurrence=std::collections::BTreeMap::<&str,usize>::new();
 for node in nodes{
  let at=*occurrence.entry(node.id).and_modify(|at|*at+=1).or_insert(0);
  if let Some(row)=previewed.iter().find(|row|row.id==node.id&&row.at==at){node.groups=&row.groups;node.opacity=row.opacity;node.blend_mode=&row.blend_mode;}
 }
}
/// 🎭️ The innermost matte scope, or `None` for ordinary content.
pub fn matte_scope_depth(groups:&[DrawingSceneGroup])->Option<usize>{
 groups.iter().rposition(|group|group.blend_mode=="maskAlpha"||group.blend_mode=="maskLuminance")
}

/// 🎭️ The group whose mask a matte node paints, `None` for ordinary content.
pub fn matte_scope(groups:&[DrawingSceneGroup])->Option<&str>{
 matte_scope_depth(groups).and_then(|depth|groups[depth].id.strip_suffix("#mask"))
}
/// 🎭️ Extent of each mask, keyed by its group; a mask that paints nothing keeps an empty extent.
pub type MaskExtents=std::collections::BTreeMap<String,[f64;4]>;
/// 🎭️ Grows one mask's extent by a matte node.
pub fn grow_mask(masks:&mut MaskExtents,group:&str,next:Option<[f64;4]>){
 let empty=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];let next=next.unwrap_or(empty);
 match masks.get_mut(group){Some(old)=>*old=union(Some(*old),next),None=>{masks.insert(group.to_string(),next);}}
}
/// ✨️ An extent enlarged by a scope's effect: three deviations of the blur, then the offset shadow and three of its own.
pub fn effect_extent(bounds:[f64;4],effect:&DrawingSceneEffect)->[f64;4]{
 let own=3.0*effect.blur;let out=[bounds[0]-own,bounds[1]-own,bounds[2]+own,bounds[3]+own];
 match &effect.shadow{Some(shadow)=>{let reach=3.0*shadow.blur;union(Some(out),[out[0]+shadow.dx-reach,out[1]+shadow.dy-reach,out[2]+shadow.dx+reach,out[3]+shadow.dy+reach])},None=>out}
}
/// ✂️ The painted extent inside the scopes around a node, innermost first: effects enlarge it when `spread` is set, masks
/// restrict it; `None` when the masks leave nothing.
pub fn masked_extent(mut bounds:[f64;4],groups:&[DrawingSceneGroup],masks:&MaskExtents,spread:bool)->Option<[f64;4]>{
 for group in groups.iter().rev(){if spread{if let Some(effect)=&group.effect{bounds=effect_extent(bounds,effect);}}if let Some(mask)=masks.get(group.id.as_str()){bounds=[bounds[0].max(mask[0]),bounds[1].max(mask[1]),bounds[2].min(mask[2]),bounds[3].min(mask[3])];if bounds[0]>bounds[2]||bounds[1]>bounds[3]{return None;}}}
 Some(bounds)
}
fn matte_paint_can_contribute(groups:&[DrawingSceneGroup],depth:usize,image:bool,fill:Option<&FillStyle>,stroke:Option<&StrokeStyle>)->bool{
 if image{return true;}
 let luminance=groups[depth].blend_mode=="maskLuminance";
 let paint=|style:Option<&FillStyle>,fallback:Option<&[f64;4]>,light:bool|{
  let color=match style{Some(FillStyle::Solid{color})=>Some(color),Some(_)=>return true,None=>fallback};
  color.is_some_and(|color|color[3]>0.0&&(!light||color[..3].iter().any(|channel|*channel>0.0)))
 };
 let channel=|light|paint(fill,None,light)||stroke.is_some_and(|stroke|paint(stroke.paint.as_ref(),Some(&stroke.color),light));
 channel(luminance)||(luminance&&channel(false)&&groups[depth+1..].iter().any(|group|group.effect.as_ref().is_some_and(|effect|effect.shadow.is_some())))
}
/// 🔦️ A document matte contributes when its paint or an inner effect provides the required channel.
pub fn matte_node_paint(node:&DocumentSceneNode,depth:usize)->bool{
 let (fill,stroke)=match &node.content{
  DocumentSceneContent::Image{..}=>return true,
  DocumentSceneContent::Path{fill,stroke,..}|DocumentSceneContent::Text{fill,stroke,..}|DocumentSceneContent::Glyphs{fill,stroke,..}|DocumentSceneContent::Boolean{fill,stroke,..}|DocumentSceneContent::Trace{fill,stroke,..}=>(fill.as_ref(),stroke.as_ref()),
  DocumentSceneContent::Group{..}=>return false
 };
 matte_paint_can_contribute(&node.groups,depth,false,fill,stroke)
}
/// 🎭️ Every mask extent of a completed plan.
pub fn mask_extents(plan:&DocumentScenePlan)->Result<MaskExtents,DocumentSceneError>{
 let mut masks=MaskExtents::new();
 for source in plan.nodes.iter().rev(){
  let Some(depth)=matte_scope_depth(&source.groups)else{continue};
  let Some(group)=source.groups[depth].id.strip_suffix("#mask")else{continue};
  let node=view(plan,source)?.filter(|node|node.visible&&node.opacity>0.0&&node.groups.iter().all(|scope|scope.opacity>0.0));
  let bounds=node.filter(|node|matte_paint_can_contribute(node.groups,depth,node.image.is_some(),node.fill,node.stroke)).and_then(|node|node.bounds().and_then(|own|masked_extent(own,&node.groups[depth..],&masks,true)));
  grow_mask(&mut masks,group,bounds);
 }
 Ok(masks)
}
/// 🪢️ Visible descendants contribute handles only through an unlocked selected prefix.
pub fn selection_bounds(plan:&DocumentScenePlan,ids:&[String])->Result<Option<[f64;4]>,DocumentSceneError>{
 let selected=crate::preparation::selection::SelectedScenePaths::new(plan,ids);
 let mut bounds=None;
 let masks=mask_extents(plan)?;
 for source in &plan.nodes{
  let Some(node)=view(plan,source)?else{continue};
  if !node.visible||node.opacity<=0.0||node.groups.iter().any(|group|group.opacity<=0.0){continue;}
  if crate::preparation::selection::scene_selection_relation(&source.source_path,source.locked_ancestors,&selected.prefixes(&source.source_path))?.bounds_selection.is_none(){continue;}
  if let Some(next)=node.bounds().and_then(|own|masked_extent(own,node.groups,&masks,true)){bounds=Some(union(bounds,next));}
 }
 Ok(bounds)
}
pub struct PreparedSceneNode<'a>{pub id:&'a str,pub groups:&'a[DrawingSceneGroup],pub transform:[f64;6],pub segments:Cow<'a,[PathSegment]>,pub fill:Option<&'a FillStyle>,pub stroke:Option<&'a StrokeStyle>,pub opacity:f64,pub blend_mode:&'a str,pub visible:bool,pub fill_rule:Option<&'static str>,pub image:Option<(&'a RasterSceneAsset,f64,f64)>,pub crop:Option<[f64;4]>}
impl PreparedSceneNode<'_>{
 pub fn bounds(&self)->Option<[f64;4]>{let rectangle=self.image.map(|(_,w,h)|(w,h));let shape;let segments=if let Some((w,h))=rectangle{shape=[PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[w,0.0]},PathSegment::Line{to:[w,h]},PathSegment::Line{to:[0.0,h]},PathSegment::Close];&shape[..]}else{self.segments.as_ref()};let(x,y,w,h)=semio_s_artifact_draw_drawing_geometry::path_segments_bounds_with_matrix(segments,self.transform)?;let radius=self.stroke.map_or(0.0,|stroke|stroke.width*0.5);let dx=radius*self.transform[0].hypot(self.transform[2]);let dy=radius*self.transform[1].hypot(self.transform[3]);Some([x-dx,y-dy,x+w+dx,y+h+dy])}
}
/// ✂️ A crop in asset pixels as the fractions of the asset the canvas host draws.
pub fn crop_fractions([x,y,across,down]:[f64;4],[width,height]:[u32;2])->[f64;4]{let(width,height)=(f64::from(width.max(1)),f64::from(height.max(1)));[x/width,y/height,across/width,down/height]}
impl ToValue for PreparedSceneNode<'_>{
 fn to_value(&self)->DslValue{let mut fields=vec![("id".into(),self.id.to_value()),("groups".into(),self.groups.to_value()),("transform".into(),self.transform.to_value()),("segments".into(),self.segments.as_ref().to_value()),("opacity".into(),self.opacity.to_value()),("blendMode".into(),self.blend_mode.to_value()),("visible".into(),self.visible.to_value())];if let Some(fill)=self.fill{fields.push(("fill".into(),fill.to_value()));}if let Some(stroke)=self.stroke{fields.push(("stroke".into(),stroke.to_value()));}if let Some(rule)=self.fill_rule{fields.push(("fillRule".into(),rule.to_value()));}if let Some((asset,width,height))=self.image{let mut image=vec![("assetId".into(),asset.id.to_value()),("width".into(),width.to_value()),("height".into(),height.to_value())];if let Some(crop)=self.crop{image.push(("crop".into(),crop_fractions(crop,[asset.image.width,asset.image.height]).to_value()));}fields.push(("image".into(),DslValue::object(image)));}DslValue::object(fields)}
}
/// 🎯️ Group selection includes all its rendered descendants, with authored identity preserved.
pub fn selected_ids<'a>(plan:&'a DocumentScenePlan,ids:&'a[String])->std::collections::BTreeSet<&'a str>{let index:std::collections::BTreeMap<_,_>=plan.nodes.iter().map(|node|(node.id.as_str(),node)).collect();let mut selected=std::collections::BTreeSet::new();let mut pending=ids.iter().map(String::as_str).collect::<Vec<_>>();while let Some(id)=pending.pop(){if !selected.insert(id){continue;}if let Some(node)=index.get(id){if let DocumentSceneContent::Group{children,..}=&node.content{pending.extend(children.iter().map(String::as_str));}}}selected}
/// ✂️ Hides every node outside the selection and returns the painted extent of what stays.
pub fn isolate(plan:&mut DocumentScenePlan,ids:&[String])->Result<Option<[f64;4]>,DocumentSceneError>{
 let selected=selected_ids(plan,ids).into_iter().map(String::from).collect::<std::collections::BTreeSet<_>>();
 for node in &mut plan.nodes{if !selected.contains(&node.id)&&matte_scope(&node.groups).is_none(){node.visible=false;}}
 let mut extent=None;
 let masks=mask_extents(plan)?;
 for source in &plan.nodes{
  let Some(node)=view(plan,source)?else{continue};
  if node.visible&&node.opacity>0.0&&node.groups.iter().all(|group|group.opacity>0.0)&&matte_scope(node.groups).is_none(){if let Some(next)=node.bounds().and_then(|own|masked_extent(own,node.groups,&masks,true)){extent=Some(union(extent,next));}}
 }
 Ok(extent)
}
/// 🎬️ Complete plans project semantic text, shared images and actual resolved paths.
pub fn nodes<'a>(plan:&'a DocumentScenePlan,transformation:Option<&(Vec<String>,[f64;6])>)->Result<Vec<PreparedSceneNode<'a>>,DocumentSceneError>{let selected=transformation.map(|(ids,_)|selected_ids(plan,ids));let mut nodes=Vec::with_capacity(plan.nodes.len());for node in &plan.nodes{if let Some(mut value)=view(plan,node)?{if let Some((_,matrix))=transformation{if selected.as_ref().is_some_and(|ids|ids.contains(value.id)){value.transform=semio_s_artifact_draw_drawing_geometry::multiply(*matrix,value.transform);}}nodes.push(value);}}Ok(nodes)}
/// 🎯️ [`nodes`](fn@nodes) of only the roots holding one of `wanted`, as a node or as one of its groups.
pub fn nodes_of<'a>(plan:&'a DocumentScenePlan,transformation:Option<&(Vec<String>,[f64;6])>,wanted:&std::collections::HashSet<&str>)->Result<Vec<PreparedSceneNode<'a>>,DocumentSceneError>{if wanted.is_empty(){return Ok(Vec::new());}let selected=transformation.map(|(ids,_)|selected_ids(plan,ids));let mut nodes=Vec::new();for run in plan.nodes.chunk_by(|left,right|left.source_path.first()==right.source_path.first()){if !run.iter().any(|node|wanted.contains(node.id.as_str())||node.groups.iter().any(|group|wanted.contains(group.id.as_str()))){continue}for node in run{if let Some(mut value)=view(plan,node)?{if let Some((_,matrix))=transformation{if selected.as_ref().is_some_and(|ids|ids.contains(value.id)){value.transform=semio_s_artifact_draw_drawing_geometry::multiply(*matrix,value.transform);}}nodes.push(value);}}}Ok(nodes)}
pub fn view<'a>(plan:&'a DocumentScenePlan,node:&'a DocumentSceneNode)->Result<Option<PreparedSceneNode<'a>>,DocumentSceneError>{
 let mut out=PreparedSceneNode{id:&node.id,groups:&node.groups,transform:node.transform,segments:Cow::Borrowed(&[]),fill:None,stroke:None,opacity:node.opacity,blend_mode:&node.blend_mode,visible:node.visible,fill_rule:None,image:None,crop:None};
 let paint=match &node.content{
  DocumentSceneContent::Path{segments,fill_rule,fill,stroke}|DocumentSceneContent::Glyphs{segments,fill_rule,fill,stroke,..}=>{out.segments=Cow::Borrowed(segments);Some((fill_rule,fill,stroke))},
  DocumentSceneContent::Image{asset,width,height,crop}=>{out.crop=*crop;out.image=Some((plan.assets.iter().find(|entry|entry.id==*asset).ok_or_else(||DocumentSceneError::owned(std::sync::Arc::new(format!("Missing completed scene image asset: {asset}"))))?,*width,*height));None},
  DocumentSceneContent::Group{..}=>return Ok(None),
  DocumentSceneContent::Text{..}|DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..}=>return Err(DocumentSceneError::Invalid("Unresolved algorithm in completed canvas plan".into())),
 };
 if let Some((rule,fill,stroke))=paint{out.fill=fill.as_ref();out.stroke=stroke.as_ref();out.fill_rule=Some(match rule{FillRule::Evenodd=>"evenodd",FillRule::Nonzero=>"nonzero"});}
 Ok(Some(out))
}
/// 🔤️ The exact glyph rectangle `[x, y, width, height]`, in layer coordinates, of every text a completed plan resolved.
pub fn text_rectangles(plan:&DocumentScenePlan)->std::collections::BTreeMap<String,[f64;4]>{
 plan.nodes.iter().filter_map(|node|match &node.content{
  DocumentSceneContent::Glyphs{segments,..}=>semio_s_artifact_draw_drawing_geometry::path_segments_bounds_with_matrix(segments,[1.0,0.0,0.0,1.0,0.0,0.0]).map(|(x,y,width,height)|(node.id.clone(),[x,y,width,height])),
  _=>None,
 }).collect()
}
/// 📷️ One complete picture supplies its selection and framing geometry.
pub fn bounds(artboard:Option<&semio_s_artifact_draw_drawing_model::DrawingArtboard>,nodes:&[PreparedSceneNode<'_>])->[f64;4]{let mut bounds=artboard.filter(|board|board.width>0.0&&board.height>0.0).map(|board|[0.0,0.0,board.width,board.height]);let mut masks=MaskExtents::new();for node in nodes.iter().rev(){
 let Some(depth)=matte_scope_depth(node.groups)else{continue};
 let Some(scope)=node.groups[depth].id.strip_suffix("#mask")else{continue};
 let extent=if node.visible&&node.opacity>0.0&&node.groups.iter().all(|group|group.opacity>0.0)&&matte_paint_can_contribute(node.groups,depth,node.image.is_some(),node.fill,node.stroke){
  node.bounds().and_then(|own|masked_extent(own,&node.groups[depth..],&masks,true))
 }else{None};
 grow_mask(&mut masks,scope,extent);
}for node in nodes.iter().filter(|node|node.visible&&node.opacity>0.0&&node.groups.iter().all(|group|group.opacity>0.0)&&matte_scope(node.groups).is_none()){if let Some(next)=node.bounds().and_then(|own|masked_extent(own,node.groups,&masks,true)){bounds=Some(union(bounds,next));}}bounds.unwrap_or([0.0,0.0,1024.0,1024.0])}
pub fn union(old:Option<[f64;4]>,next:[f64;4])->[f64;4]{old.map_or(next,|old|[old[0].min(next[0]),old[1].min(next[1]),old[2].max(next[2]),old[3].max(next[3])])}

/// 🖼️ The canvas layer of one view node, with the authored miter limit default spelled out because the host's own default differs.
pub fn canvas_record(node:&PreparedSceneNode<'_>)->DslValue{
 let mut record=node.to_value();
 if node.groups.iter().any(|group|group.blend_mode.starts_with("mask")){if let DslValue::Object(members)=&mut record{members.push(("matte".into(),DslValue::Bool(true)));}}
 if node.stroke.is_some_and(|stroke|stroke.miter_limit.is_none()){
  if let DslValue::Object(members)=&mut record{if let Some((_,DslValue::Object(stroke)))=members.iter_mut().find(|(key,_)|key=="stroke"){stroke.push(("miterLimit".into(),DslValue::float(semio_s_artifact_draw_drawing_model::stroke::DEFAULT_MITER_LIMIT)));}}
 }
 record
}

#[cfg(test)]
#[path="🧪️tests/✂️isolate/🦀️.rs"]
mod isolate_tests;

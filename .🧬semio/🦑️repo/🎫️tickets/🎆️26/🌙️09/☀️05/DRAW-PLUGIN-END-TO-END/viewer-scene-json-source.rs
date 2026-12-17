//! 👁️ Borrowed Viewer record projection over the exact prepared scene and URI table.
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Canon,ArtifactCanonicalJsonText as CanonText,ArtifactCanonicalJsonTree,JsonWriteNode,JsonWriteSource};
use semio_framework_value::{DslValue,Number,ValueError,ValueRefusalKind,paged::Utf8Text};
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity,preparation::{DocumentScenePlan,DocumentSceneContent}};
use super::scene_bindings::SceneBinding;
fn bad()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.viewer.borrowed-json-invalid")}
/// 🧷 Keeps the exact prepared URI and its scene identity throughout writing.
pub struct RasterText{pub source:SceneIdentity,pub index:usize,pub uri:PreparedRasterUri}
impl Utf8Text for RasterText{
 fn text_bytes(&self)->usize{self.uri.bytes(self.source,self.index).map_or(0,<[u8]>::len)}
 fn text_chunk_count(&self)->usize{self.text_bytes().div_ceil(256)}
 fn text_chunk(&self,index:usize)->Option<&str>{let bytes=self.uri.bytes(self.source,self.index)?;let start=index.checked_mul(256)?;if start>=bytes.len(){return None}std::str::from_utf8(&bytes[start..start.saturating_add(256).min(bytes.len())]).ok()}
}
/// 👁️ All source owners stay held by the original geometry job across writer turns.
pub struct SceneJsonSource<'a>{pub plan:&'a DocumentScenePlan,pub rows:&'a [SceneBinding],pub images:&'a [RasterText],pub frame:&'a DslValue}
fn number(value:f64)->JsonWriteNode<'static>{if value.is_finite(){JsonWriteNode::Number(Number::Float(value))}else{JsonWriteNode::Null}}
fn canonical<'a>(mut node:&'a dyn ArtifactCanonicalJsonTree,path:&[usize])->Result<&'a dyn ArtifactCanonicalJsonTree,ValueError>{for &index in path{node=node.canonical_tree_child(index)?}Ok(node)}
fn canon_node(node:&dyn ArtifactCanonicalJsonTree)->Result<JsonWriteNode<'_>,ValueError>{
 Ok(match node.canonical_tree_node()?{
  Canon::Null=>JsonWriteNode::Null,Canon::Bool(v)=>JsonWriteNode::Bool(v),Canon::I64(v)=>JsonWriteNode::Number(Number::Int(v)),Canon::U64(v)=>JsonWriteNode::Number(Number::UInt(v)),
  Canon::F64(v)=>number(v),Canon::F32(v)=>JsonWriteNode::Float32(v),Canon::String(v)=>JsonWriteNode::String(v),
  Canon::Text(CanonText::Contiguous(v))=>JsonWriteNode::String(v),Canon::Text(CanonText::Native(v))=>JsonWriteNode::NativeString(v),
  Canon::Array(v)=>JsonWriteNode::Array(v),Canon::Object(v)=>JsonWriteNode::Object(v),_=>return Err(bad()),
 })
}
fn canon_key(node:&dyn ArtifactCanonicalJsonTree,index:usize)->Result<&str,ValueError>{match node.canonical_tree_key(index)?{CanonText::Contiguous(v)=>Ok(v),_=>Err(bad())}}
fn paint<'a>(node:&'a semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode)->(Option<&'a semio_s_artifact_draw_drawing_model::FillStyle>,Option<&'a semio_s_artifact_draw_drawing_model::StrokeStyle>,Option<&'static str>){
 use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
 match &node.content{DocumentSceneContent::Path{fill,stroke,fill_rule,..}|DocumentSceneContent::Glyphs{fill,stroke,fill_rule,..}=>(fill.as_ref(),stroke.as_ref(),Some(match fill_rule{FillRule::Evenodd=>"evenodd",FillRule::Nonzero=>"nonzero"})),_=>(None,None,None)}
}
fn field<'a>(node:&'a semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode,index:usize)->Option<&'static str>{
 let(fill,stroke,rule)=paint(node);let mut fields=["id","groups","transform","segments","opacity","blendMode","visible", "","","",""];let mut count=7;
 if fill.is_some(){fields[count]="fill";count+=1}if stroke.is_some(){fields[count]="stroke";count+=1}if rule.is_some(){fields[count]="fillRule";count+=1}if matches!(node.content,DocumentSceneContent::Image{..}){fields[count]="image";count+=1}
 (index<count).then_some(fields[index])
}
fn segment<'a>(node:&'a semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode)->&'a [semio_s_artifact_draw_drawing_model::PathSegment]{match &node.content{DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=>segments,_=>&[]}}
impl JsonWriteSource for SceneJsonSource<'_>{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{
  if path.is_empty(){return Ok(JsonWriteNode::Array(self.rows.len()+1))}
  if path[0]==0{return self.frame.node_at_path(&path[1..])}
  let row=self.rows.get(path[0]-1).ok_or_else(bad)?;let node=self.plan.nodes.get(row.node).ok_or_else(bad)?;
  if path.len()==1{return Ok(JsonWriteNode::Object((0..11).take_while(|i|field(node,*i).is_some()).count()))}
  let name=field(node,path[1]).ok_or_else(bad)?;let rest=&path[2..];let(fill,stroke,rule)=paint(node);
  match(name,rest){
   ("id",[])=>Ok(JsonWriteNode::String(&node.id)),("opacity",[])=>Ok(number(node.opacity)),("blendMode",[])=>Ok(JsonWriteNode::String(&node.blend_mode)),("visible",[])=>Ok(JsonWriteNode::Bool(node.visible)),
   ("fillRule",[])=>Ok(JsonWriteNode::String(rule.ok_or_else(bad)?)),
   ("transform",[])=>Ok(JsonWriteNode::Array(6)),("transform",[i])=>node.transform.get(*i).copied().map(number).ok_or_else(bad),
   ("groups",[])=>Ok(JsonWriteNode::Array(node.groups.len())),("groups",[i])=>{node.groups.get(*i).ok_or_else(bad)?;Ok(JsonWriteNode::Object(3))},
   ("groups",[i,j])=>{let group=node.groups.get(*i).ok_or_else(bad)?;match j{0=>Ok(JsonWriteNode::String(&group.id)),1=>Ok(number(group.opacity)),2=>Ok(JsonWriteNode::String(&group.blend_mode)),_=>Err(bad())}},
   ("segments",[])=>Ok(JsonWriteNode::Array(segment(node).len())),
   ("segments",[i,tail @ ..])=>canon_node(canonical(segment(node).get(*i).ok_or_else(bad)?,tail)?),
   ("fill",tail)=>canon_node(canonical(fill.ok_or_else(bad)?,tail)?),
   ("stroke",tail)=>canon_node(canonical(stroke.ok_or_else(bad)?,tail)?),
   ("image",[])=>Ok(JsonWriteNode::Object(3)),
   ("image",[i])=>{let DocumentSceneContent::Image{width,height,..}=&node.content else{return Err(bad())};match i{0=>Ok(JsonWriteNode::NativeString(self.images.get(row.asset.ok_or_else(bad)?).ok_or_else(bad)?)),1=>Ok(number(*width)),2=>Ok(number(*height)),_=>Err(bad())}},
   _=>Err(bad()),
  }
 }
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{
  if path.first()==Some(&0){return self.frame.object_key_at_path(&path[1..],index)}
  let row=self.rows.get(path.first().copied().ok_or_else(bad)?.checked_sub(1).ok_or_else(bad)?).ok_or_else(bad)?;let node=self.plan.nodes.get(row.node).ok_or_else(bad)?;
  if path.len()==1{return field(node,index).ok_or_else(bad)}
  let name=field(node,path[1]).ok_or_else(bad)?;let rest=&path[2..];let(fill,stroke,_)=paint(node);
  match(name,rest){("groups",[_])=>["id","opacity","blendMode"].get(index).copied().ok_or_else(bad),("image",[])=>["src","width","height"].get(index).copied().ok_or_else(bad),
   ("segments",[i,tail @ ..])=>canon_key(canonical(segment(node).get(*i).ok_or_else(bad)?,tail)?,index),
   ("fill",tail)=>canon_key(canonical(fill.ok_or_else(bad)?,tail)?,index),("stroke",tail)=>canon_key(canonical(stroke.ok_or_else(bad)?,tail)?,index),_=>Err(bad())}
 }
}

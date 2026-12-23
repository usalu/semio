//! 🔑️ Per-root source keys prove which layer subtrees of a new revision equal the previous complete scene.
use crate::preparation::DrawingSceneSource;
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base,DrawingLayerNode,FillStyle,PathSegment,StrokeStyle};
use std::{collections::HashMap,fmt::{Debug,Write}};
/// 🔑️ A 128-bit streaming digest of authored values; equal values always give equal digests, unequal values collide with negligible probability.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub struct SourceDigest([u64;2]);
struct DebugSink<'a>(&'a mut SourceDigest);
impl Write for DebugSink<'_>{fn write_str(&mut self,text:&str)->std::fmt::Result{for byte in text.bytes(){self.0.word(u64::from(byte));}Ok(())}}
impl SourceDigest{
 fn start()->Self{Self([0x243F_6A88_85A3_08D3,0x1319_8A2E_0370_7344])}
 fn word(&mut self,word:u64){self.0[0]=(self.0[0].rotate_left(5)^word).wrapping_mul(0x9E37_79B9_7F4A_7C15);self.0[1]=(self.0[1].rotate_left(31)^word.rotate_left(17)^(self.0[0]>>29)).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);}
 fn float(&mut self,value:f64){self.word(value.to_bits());}
 fn pair(&mut self,value:&[f64;2]){self.float(value[0]);self.float(value[1]);}
 fn text(&mut self,text:&(impl Utf8Text+?Sized)){self.word(text.text_bytes() as u64);for at in 0..text.text_chunk_count(){if let Some(part)=text.text_chunk(at){for byte in part.bytes(){self.word(u64::from(byte));}}}}
 fn debug(&mut self,value:&impl Debug){let mut sink=DebugSink(self);let _=write!(sink,"{value:?}");}
 fn segment(&mut self,segment:&PathSegment){match segment{
  PathSegment::Move{to}=>{self.word(1);self.pair(to);}
  PathSegment::Line{to}=>{self.word(2);self.pair(to);}
  PathSegment::Quad{ctrl,to}=>{self.word(3);self.pair(ctrl);self.pair(to);}
  PathSegment::Cubic{ctrl1,ctrl2,to}=>{self.word(4);self.pair(ctrl1);self.pair(ctrl2);self.pair(to);}
  PathSegment::Close=>self.word(6),
  other=>{self.word(5);self.debug(other);}
 }}
 fn geometry_paint(&mut self,fill:Option<&FillStyle>,stroke:Option<&StrokeStyle>){self.word(u64::from(fill.is_some()));match stroke{None=>self.word(0),Some(stroke)=>{self.word(1);self.float(stroke.width);self.debug(&stroke.cap);self.debug(&stroke.join);self.debug(&stroke.dash);self.debug(&(stroke.miter_limit,stroke.dash_offset,stroke.align,stroke.start_arrow,stroke.end_arrow));}}}
 fn style_paint(&mut self,fill:Option<&FillStyle>,stroke:Option<&StrokeStyle>){self.debug(&fill);match stroke{None=>self.word(0),Some(stroke)=>{self.word(1);for channel in stroke.color{self.float(channel);}self.debug(&stroke.paint);}}}
}
/// 🔑️ The identity of one root layer subtree: `geometry` covers everything that decides painted geometry and picking (structure, ids, visibility, locks, hit visibility, transforms, geometry sources, fill presence and rule, stroke shape, operands, text, trace and image sources); `style` covers colors, gradients, stroke color, opacity and blend. Names reach neither.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RootKey{pub id:String,pub geometry:SourceDigest,pub style:SourceDigest,pub layers:usize,pub assets:bool}
/// 🔑️ The keys of one complete revision: one per root, the resolved operand edges between roots and the digest of every asset.
#[derive(Clone,Debug,Default)]
pub struct SceneKeys{pub roots:Vec<RootKey>,pub edges:Vec<(usize,usize)>,pub assets:SourceDigest,pub layers:usize,pub references:usize,pub refused:bool}
struct RootBuild{geometry:SourceDigest,style:SourceDigest,layers:usize,references:usize,assets:bool,ids:Vec<String>,refs:Vec<String>,soft:Vec<String>}
fn text_of(text:&(impl Utf8Text+?Sized))->String{let mut out=String::with_capacity(text.text_bytes());for at in 0..text.text_chunk_count(){if let Some(part)=text.text_chunk(at){out.push_str(part);}}out}
fn walk(node:&DrawingLayerNode,depth:usize,build:&mut RootBuild)->bool{
 if depth>=32{return false;}
 let base=layer_base(node);build.layers+=1;build.ids.push(text_of(&base.id));
 let geometry=&mut build.geometry;let style=&mut build.style;
 geometry.text(&base.id);geometry.word(u64::from(base.visible)|u64::from(base.locked)<<1|u64::from(base.opacity>0.0)<<2);
 for number in [base.transform.x,base.transform.y,base.transform.scale_x,base.transform.scale_y,base.transform.shear,base.transform.rotation]{geometry.float(number);}
 geometry.debug(&base.attributes.fill_rule);
 geometry.debug(&base.attributes.compositing.as_ref().and_then(|compositing|compositing.mask.as_ref()));
 geometry.geometry_paint(base.attributes.fill.as_ref(),base.attributes.stroke.as_ref());
 style.float(base.opacity);style.text(&base.blend_mode);style.style_paint(base.attributes.fill.as_ref(),base.attributes.stroke.as_ref());style.debug(&base.attributes.compositing);
 build.assets|=[base.attributes.fill.as_ref(),base.attributes.stroke.as_ref().and_then(|stroke|stroke.paint.as_ref())].into_iter().any(|paint|matches!(paint,Some(FillStyle::Pattern{..})));
 match node{
  DrawingLayerNode::Path(path)=>{geometry.word(1);geometry.word(path.segments.len() as u64);for segment in path.segments.iter(){geometry.segment(segment);}}
  DrawingLayerNode::Shape(shape)=>{geometry.word(2);geometry.text(&shape.shape_kind);geometry.debug(&(&shape.rect,&shape.ellipse,&shape.circle,&shape.line));match &shape.polygon{None=>geometry.word(0),Some(polygon)=>{geometry.word(1+polygon.points.len() as u64);for point in polygon.points.iter(){geometry.pair(point);}}}}
  DrawingLayerNode::Text(text)=>{geometry.word(3);geometry.float(text.x);geometry.float(text.y);geometry.float(text.size);geometry.text(&text.content);geometry.debug(&text.font_family);geometry.debug(&text.typography);geometry.debug(&text.path);if let Some(path)=&text.path{build.soft.push(text_of(&path.layer_id));}}
  DrawingLayerNode::Image(image)=>{geometry.word(4);geometry.text(&image.image_key);geometry.float(image.width);geometry.float(image.height);for word in image.crop.map_or([0.0;4],|crop|crop.rectangle()){geometry.float(word);}build.assets=true;}
  DrawingLayerNode::Group(group)=>{geometry.word(5);geometry.word(u64::from(group.isolation));geometry.word(group.children.len() as u64);build.references+=group.children.len();for child in group.children.iter(){if !walk(child,depth+1,build){return false;}}}
  DrawingLayerNode::Boolean(boolean)=>{geometry.word(6);geometry.text(&boolean.operation);geometry.word(boolean.children.len() as u64);build.references+=boolean.children.len();for child in boolean.children.iter(){geometry.text(child);build.refs.push(text_of(child));}}
  DrawingLayerNode::Trace(trace)=>{geometry.word(7);geometry.text(&trace.source_key);geometry.float(trace.params.threshold);geometry.float(trace.params.simplify_epsilon);build.assets=true;}
 }
 true
}
/// 🔑️ Resumable scan that keys a snapshot one root (or one asset chunk) per step; it only reads the snapshot and is bounded by the scene limits.
pub struct SceneKeyScan{keys:SceneKeys,ids:HashMap<String,usize>,refs:Vec<(usize,String)>,soft:Vec<(usize,String)>,assets:SourceDigest,at:usize,asset_at:usize,sample_at:usize,phase:u8,max_nodes:usize,max_references:usize}
impl SceneKeyScan{
 pub fn new(max_nodes:usize,max_references:usize)->Self{Self{keys:SceneKeys::default(),ids:HashMap::new(),refs:Vec::new(),soft:Vec::new(),assets:SourceDigest::start(),at:0,asset_at:0,sample_at:0,phase:0,max_nodes,max_references}}
 /// 🔑️ Performs one bounded step and returns whether the scan is complete and the approximate cpu work units the step spent.
 pub fn step(&mut self,document:&DrawingSnapshot)->(bool,u64){match self.phase{
  0=>{
   let Some(layer)=document.layers.get(self.at)else{self.phase=1;return(false,1);};
   let mut build=RootBuild{geometry:SourceDigest::start(),style:SourceDigest::start(),layers:0,references:0,assets:false,ids:Vec::new(),refs:Vec::new(),soft:Vec::new()};
   let mut admitted=walk(layer,0,&mut build);
   for id in &build.ids{admitted&=self.ids.insert(id.clone(),self.at).is_none();}
   let cost=build.layers as u64+1;
   self.keys.layers+=build.layers;self.keys.references+=build.references;self.keys.refused|=!admitted;
   self.keys.roots.push(RootKey{id:build.ids.first().cloned().unwrap_or_default(),geometry:build.geometry,style:build.style,layers:build.layers,assets:build.assets});
   for reference in build.refs{self.refs.push((self.at,reference));}
   for reference in build.soft{self.soft.push((self.at,reference));}
   self.at+=1;(false,cost)
  }
  1=>{
   let cost=(self.refs.len()+self.soft.len()) as u64+1;
   for(from,key)in std::mem::take(&mut self.soft){if let Some(&to)=self.ids.get(&key){if to!=from{self.keys.edges.push((from,to));}}}
   for(from,key)in std::mem::take(&mut self.refs){match self.ids.get(&key){Some(&to)=>{if to!=from{self.keys.edges.push((from,to));}}None=>self.keys.refused=true}}
   self.phase=2;(false,cost)
  }
  2=>{
   if self.asset_at==0&&self.sample_at==0{self.assets.word(document.asset_count() as u64);}
   let Some((key,asset))=document.asset_at(self.asset_at)else{self.phase=3;return(true,1);};
   if self.sample_at==0{self.assets.text(key);self.assets.word(u64::from(asset.width));self.assets.word(u64::from(asset.height));self.assets.word(asset.samples.len() as u64);}
   let end=(self.sample_at+4096).min(asset.samples.len());
   for index in self.sample_at..end{if let Some(sample)=asset.samples.get(index){self.assets.word(u64::from(u32::from_le_bytes(*sample)));}}
   let cost=((end-self.sample_at)/64+1)as u64;
   if end==asset.samples.len(){self.asset_at+=1;self.sample_at=0;}else{self.sample_at=end;}
   (false,cost)
  }
  _=>(true,1),
 }}
 /// 🔑️ The keys of the scanned snapshot; an unfinished scan, duplicate identities, unresolved operands or exceeded node or reference limits mark them refused.
 pub fn finish(mut self)->SceneKeys{self.keys.refused|=self.phase!=3||self.keys.layers>self.max_nodes||self.keys.references>self.max_references;self.keys.assets=self.assets;self.keys}
}
/// 🩹️ The roots of a new revision whose plan nodes must be prepared again, and whether any of them changes painted geometry.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SceneDelta{pub roots:Vec<usize>,pub geometry:bool}
/// 🩹️ Compares the keys of the visible complete scene with those of a new revision. `None` when the revision cannot patch the scene (different roots or assets, refused keys, an image or trace among the rebuilt roots, or a changed node count); otherwise exactly the roots to prepare again: every root whose key differs plus every root connected to one of them by a Boolean operand edge of either revision.
pub fn scene_delta(old:&SceneKeys,new:&SceneKeys)->Option<SceneDelta>{
 if old.refused||new.refused||old.assets!=new.assets||old.roots.len()!=new.roots.len(){return None;}
 let count=new.roots.len();let mut dirty:Vec<bool>=(0..count).map(|at|old.roots[at]!=new.roots[at]).collect();
 loop{let mut grew=false;for&(from,to)in old.edges.iter().chain(&new.edges){if dirty[from]!=dirty[to]{dirty[from]=true;dirty[to]=true;grew=true;}}if !grew{break;}}
 let roots:Vec<usize>=(0..count).filter(|at|dirty[*at]).collect();
 if roots.iter().any(|&at|new.roots[at].assets||old.roots[at].assets||old.roots[at].layers!=new.roots[at].layers||old.roots[at].id!=new.roots[at].id){return None;}
 let geometry=roots.iter().any(|&at|old.roots[at].geometry!=new.roots[at].geometry);
 Some(SceneDelta{roots,geometry})
}

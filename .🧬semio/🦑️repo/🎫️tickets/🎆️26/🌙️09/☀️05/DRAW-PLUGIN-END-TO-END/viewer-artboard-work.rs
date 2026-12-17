//! 📏 Incremental exact implicit-artboard resolution over the retained snapshot.
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,PathSegment,layer_base,affine::drawing_transform_to_matrix,snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_geometry::{segment_bounds,shape_path_segment};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,paged::Utf8Text};
/// 🧮 Visits at most one source byte or one path segment per funded step.
pub struct ArtboardWork{path:[usize;32],depth:usize,segment:usize,current:[f64;2],start:[f64;2],min:[f64;2],max:[f64;2],extent:[f64;2],chunk:usize,offset:usize,columns:usize,column:usize,lines:usize,carriage:bool,text_done:bool,done:bool,failed:bool}
impl ArtboardWork{
 pub fn new()->Self{Self{path:[0;32],depth:1,segment:0,current:[0.0;2],start:[0.0;2],min:[f64::INFINITY;2],max:[f64::NEG_INFINITY;2],extent:[0.0;2],chunk:0,offset:0,columns:0,column:0,lines:1,carriage:false,text_done:false,done:false,failed:false}}
 fn node<'a>(&self,doc:&'a DrawingSnapshot)->Option<&'a DrawingLayerNode>{let mut node=doc.layers.get(self.path[0])?;for index in &self.path[1..self.depth]{let DrawingLayerNode::Group(group)=node else{return None};node=group.children.get(*index)?}Some(node)}
 fn next(&mut self,doc:&DrawingSnapshot,descend:bool){
  if descend{if let Some(DrawingLayerNode::Group(group))=self.node(doc){if !group.children.is_empty(){if self.depth==self.path.len(){self.failed=true;self.done=true;return}self.path[self.depth]=0;self.depth+=1;return}}}
  self.path[self.depth-1]+=1;while self.node(doc).is_none(){if self.depth==1{self.done=true;return}self.depth-=1;self.path[self.depth-1]+=1}
 }
 fn clear(&mut self){self.segment=0;self.current=[0.0;2];self.start=[0.0;2];self.min=[f64::INFINITY;2];self.max=[f64::NEG_INFINITY;2];self.chunk=0;self.offset=0;self.columns=0;self.column=0;self.lines=1;self.carriage=false;self.text_done=false}
 pub fn done(&self)->bool{self.done}
 pub fn dimensions(&self)->Option<[f64;2]>{(self.done&&!self.failed).then_some(if self.extent[0]<=0.0||self.extent[1]<=0.0{[1024.0,1024.0]}else{self.extent})}
 pub fn step(&mut self,doc:&DrawingSnapshot,grant:RetainedCloneGrant)->RetainedCloneProgress{
  let bytes=std::mem::size_of::<Self>();if self.done||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Default::default()}
  let Some(node)=self.node(doc)else{self.done=true;return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}};
  if matches!(node,DrawingLayerNode::Group(_)|DrawingLayerNode::Boolean(_)|DrawingLayerNode::Trace(_)){let group=matches!(node,DrawingLayerNode::Group(_));self.clear();self.next(doc,group);return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
  if let DrawingLayerNode::Text(text)=node{if !self.text_done{
   if self.chunk<text.content.text_chunk_count(){let chunk=text.content.text_chunk(self.chunk).unwrap_or("").as_bytes();if self.offset<chunk.len(){let byte=chunk[self.offset];self.offset+=1;if byte==b'\n'&&self.carriage{self.carriage=false}else{if byte==b'\n'||byte==b'\r'{self.columns=self.columns.max(self.column);self.column=0;self.lines+=1}else if byte&0xc0!=0x80{self.column+=1}self.carriage=byte==b'\r'} }else{self.chunk+=1;self.offset=0}return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
   self.columns=self.columns.max(self.column);self.text_done=true;return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}
  }}
  let rect=match node{DrawingLayerNode::Image(image)=>Some((0.0,0.0,image.width,image.height)),DrawingLayerNode::Text(text)=>Some((text.x,text.y,(self.columns as f64*text.size*0.6).max(8.0),(self.lines as f64*text.size*semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT).max(8.0))),_=>None};
  let segment=if let Some((x,y,w,h))=rect{[PathSegment::Move{to:[x,y]},PathSegment::Line{to:[x+w,y]},PathSegment::Line{to:[x+w,y+h]},PathSegment::Line{to:[x,y+h]},PathSegment::Close].get(self.segment).cloned()}else{match node{DrawingLayerNode::Path(path)=>path.segments.get(self.segment).cloned(),DrawingLayerNode::Shape(shape)=>shape_path_segment(shape,self.segment),_=>None}};
  if let Some(segment)=segment{
   self.segment+=1;if !matches!(segment,PathSegment::Close)||self.min[0].is_finite(){let matrix=drawing_transform_to_matrix(&layer_base(node).transform);let bounds=segment_bounds(&segment,self.current,self.start,matrix);match segment{PathSegment::Move{to}=>{self.current=to;self.start=to},PathSegment::Line{to}|PathSegment::Quad{to,..}|PathSegment::Cubic{to,..}|PathSegment::Arc{to,..}=>self.current=to,PathSegment::Close=>self.current=self.start}for axis in 0..2{self.min[axis]=self.min[axis].min(bounds[axis]);self.max[axis]=self.max[axis].max(bounds[axis]+bounds[axis+2])}}
  }else{if self.min.iter().all(|n|n.is_finite()){for axis in 0..2{self.extent[axis]=self.extent[axis].max(self.min[axis]+(self.max[axis]-self.min[axis]))}}self.clear();self.next(doc,false)}
  RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}
 }
}

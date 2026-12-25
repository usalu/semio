//! 📇️ Bounded source-qualified scalar frame metadata and exact borrowed-key indexing.
use crate::metadata_index::{post_release,post_reservation};
use super::{FlowBounds,FlowFrame,FlowFrameContext,FlowFrameSource,FlowObstacle,flow_frame_from_model};
use semio_s_artifact_layout_layout_model::{Frame,FrameBoundsPreview,LayoutBounds,snapshot::LayoutSnapshot};
use semio_framework_value::{RetainedAllocationEffect,numeric_scratch::NumericIndex,RetirementDemand,ValueError,ValueRefusalKind};
use super::super::metadata_index::{MetadataIndex,MetadataKey as Key,MetadataSource,MetadataLookup};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct FlowProjectionGrant{pub maximum_source_items:u32,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_depth:usize}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct FlowProjectionReceipt{pub source_items:usize,pub copied_bytes:usize,pub allocated_bytes:usize,pub released_bytes:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FlowProjectionStep{Progress,Ready,Cancelled}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FlowFrameAddress{pub page_index:usize,pub frame_index:usize,pub parent_index:Option<usize>,pub override_index:Option<usize>,pub story_index:usize,pub next:Option<usize>,pub predecessor:Option<usize>,pub head:usize,pub visible:bool,pub locked:bool}
#[derive(Clone,Copy)]
struct Row{page:usize,frame:usize,parent:Option<usize>,over:Option<usize>,story:usize,next:Option<usize>,predecessor:Option<usize>,head:Option<usize>,seen:bool}
#[derive(Clone,Copy)]
struct PageRange{parent_base:usize,parent_count:usize,local_base:usize,local_count:usize}

struct KeySource<'a>{doc:&'a LayoutSnapshot,rows:&'a NumericIndex<usize,Row>}
impl MetadataSource for KeySource<'_>{
 fn identity(&self)->usize{self.doc as*const LayoutSnapshot as usize}
 fn text(&self,key:Key)->Result<&str,&'static str>{let doc=self.doc;let frame=||{let row=self.rows.get(&key.a).ok_or("layout.flow.projection.row")?;match row.parent{Some(parent)=>doc.parent_pages.get(parent).and_then(|page|page.frames.get(row.frame)),None=>doc.pages.get(row.page).and_then(|page|page.frames.get(row.frame))}.ok_or("layout.flow.projection.frame")};match key.kind{0=>doc.stories.get(key.a).map(|story|story.id.as_str()).ok_or("layout.flow.projection.story"),1=>doc.parent_pages.get(key.a).map(|page|page.id.as_str()).ok_or("layout.flow.projection.parent"),2|7=>Ok(frame()?.id()),3=>doc.pages.get(key.a).and_then(|page|page.overrides.get(key.b)).map(|over|over.object_id.as_str()).ok_or("layout.flow.projection.override"),4=>doc.pages.get(key.a).and_then(|page|page.parent_page_id.as_deref()).ok_or("layout.flow.projection.parent"),5=>match frame()?{Frame::Text{story_id,..}=>Ok(story_id),_=>Err("layout.flow.projection.text")},6=>match frame()?{Frame::Text{thread_next,..}=>thread_next.as_deref().ok_or("layout.flow.projection.next"),_=>Err("layout.flow.projection.text")},_=>Err("layout.flow.projection.key")}}
}
/// 📚️ Retains only paged scalar metadata; the immutable snapshot and its strings stay with the original caller.
pub struct FlowProjection{metadata:MetadataIndex,rows:NumericIndex<usize,Row>,locations:NumericIndex<usize,usize>,pages:NumericIndex<usize,PageRange>,source:Option<usize>,phase:u8,cursor:usize,page:usize,parent:Option<usize>,frame:usize,ordinal:usize,raw:usize,walk:Option<usize>,active_head:Option<usize>,visited:usize,cancelled:bool,last:FlowProjectionReceipt}
impl Default for FlowProjection{fn default()->Self{Self::new()}}
impl FlowProjection{
 pub fn new()->Self{Self{metadata:MetadataIndex::new(),rows:NumericIndex::new(),locations:NumericIndex::new(),pages:NumericIndex::new(),source:None,phase:0,cursor:0,page:0,parent:None,frame:0,ordinal:0,raw:0,walk:None,active_head:None,visited:0,cancelled:false,last:Default::default()}}
 pub fn len(&self)->usize{self.rows.len()}
 pub fn is_empty(&self)->bool{self.len()==0}
 pub fn ready(&self)->bool{self.phase==12&&!self.cancelled}
 pub fn last_receipt(&self)->FlowProjectionReceipt{self.last}
 fn row(&self,at:usize)->Result<Row,&'static str>{self.rows.get(&at).copied().ok_or("layout.flow.projection.row")}
 fn put(&mut self,at:usize,row:Row)->Result<(),&'static str>{self.last.copied_bytes+=std::mem::size_of::<Row>();self.rows.insert_reserved(at,row).map(|_|()).map_err(|_|"layout.flow.projection.reserved")}
 fn original<'a>(&self,doc:&'a LayoutSnapshot,row:Row)->Result<&'a Frame,&'static str>{match row.parent{Some(parent)=>doc.parent_pages.get(parent).and_then(|p|p.frames.get(row.frame)),None=>doc.pages.get(row.page).and_then(|p|p.frames.get(row.frame))}.ok_or("layout.flow.projection.frame")}
 fn text<'a>(&self,doc:&'a LayoutSnapshot,at:usize)->Result<(&'a str,Option<&'a str>),&'static str>{match self.original(doc,self.row(at)?)?{Frame::Text{story_id,thread_next,..}=>Ok((story_id,thread_next.as_deref())),_=>Err("layout.flow.projection.text")}}
 fn reserve<K:Copy+Ord,V>(index:&mut NumericIndex<K,V>,effect:&mut RetainedAllocationEffect<'_>,last:&mut FlowProjectionReceipt)->Result<bool,&'static str>{
    if index.next_reserve_demand().map_err(|_|"layout.flow.projection.capacity")?.depth==0{return Ok(false)}
    let mut receipt=Default::default();
    let result=post_reservation(index.reserve_one_funded(effect).result,&mut receipt);
    last.allocated_bytes+=receipt.retained_capacity_bytes;
    last.copied_bytes+=receipt.copied_bytes;
    result.map_err(|_|"layout.flow.projection.allocation")?;
    Ok(true)
 }
 fn query(&mut self,doc:&LayoutSnapshot,key:Key,domain:u8,scope:usize,insert:Option<usize>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Option<usize>>,&'static str>{let result=self.metadata.query(&KeySource{doc,rows:&self.rows},key,domain,scope,insert,effect);let receipt=self.metadata.last_receipt();self.last.allocated_bytes+=receipt.retained_capacity_bytes;self.last.copied_bytes+=receipt.copied_bytes;match result.map_err(|error|if error.kind==ValueRefusalKind::InvalidValue&&insert.is_some(){"layout.flow.projection.duplicate"}else{"layout.flow.projection.metadata"})?{MetadataLookup::Pending=>Ok(None),MetadataLookup::Ready(value)=>Ok(Some(value))}}
 fn reserve_demand<K:Copy+Ord,V>(index:&NumericIndex<K,V>)->Result<RetirementDemand,&'static str>{let mut demand=index.next_reserve_demand().map_err(|_|"layout.flow.projection.capacity")?;demand.depth=demand.depth.max(1);Ok(demand)}
 fn index_demand(&self)->Result<RetirementDemand,&'static str>{self.metadata.next_demand().map_err(|_|"layout.flow.projection.capacity")}
 fn admit_demand(&self,doc:&LayoutSnapshot,parent:Option<usize>)->Result<RetirementDemand,&'static str>{let frame=match parent{Some(parent)=>doc.parent_pages[parent].frames.get(self.frame),None=>doc.pages[self.page].frames.get(self.frame)};let mut demand=RetirementDemand{depth:1,..Default::default()};let Some(frame)=frame else{if parent.is_some(){demand.copy_bytes=std::mem::size_of::<PageRange>();}return Ok(demand)};if !matches!(frame,Frame::Text{..}){return Ok(demand)}if self.rows.get(&self.ordinal).is_none(){demand=Self::reserve_demand(&self.rows)?;if demand.depth==1{demand.copy_bytes=std::mem::size_of::<Row>();}}else if self.locations.get(&self.raw).is_none(){demand=Self::reserve_demand(&self.locations)?;if demand.depth==1{demand.copy_bytes=std::mem::size_of::<usize>();}}else{return self.index_demand();}Ok(demand)}
 pub fn next_advance_demand(&self,doc:&LayoutSnapshot)->Result<RetirementDemand,&'static str>{if self.source.is_some_and(|source|source!=doc as*const LayoutSnapshot as usize){return Err("layout.flow.projection.stale-source");}let mut demand=RetirementDemand{depth:1,..Default::default()};if self.cancelled||self.ready(){return Ok(demand)}match self.phase{0|1|2=>return self.index_demand(),3=>{if self.cursor==doc.pages[self.page].overrides.len(){if self.pages.get(&self.page).is_none(){demand=Self::reserve_demand(&self.pages)?;if demand.depth==1{demand.copy_bytes=std::mem::size_of::<PageRange>();}}}else{return self.index_demand();}},4=>{return match self.parent{Some(parent)=>self.admit_demand(doc,Some(parent)),None=>Ok(RetirementDemand{copy_bytes:std::mem::size_of::<PageRange>(),..demand})};},5=>return self.admit_demand(doc,None),7 if self.cursor<self.len()=>{demand=self.index_demand()?;demand.copy_bytes+=std::mem::size_of::<Row>();},8=>{if self.row(self.cursor)?.parent.is_some(){demand=self.index_demand()?;demand.copy_bytes+=std::mem::size_of::<Row>();}},9=>{if self.text(doc,self.cursor)?.1.is_some(){demand=self.index_demand()?;demand.copy_bytes+=std::mem::size_of::<Row>();}},10 if self.cursor<self.len()=>{if self.row(self.cursor)?.next.is_some(){demand.copy_bytes=std::mem::size_of::<Row>();}},11 if self.walk.is_some()=>demand.copy_bytes=std::mem::size_of::<Row>(),_=>{}}Ok(demand)}
 pub fn next_advance_capacity_bytes(&self,doc:&LayoutSnapshot)->Result<usize,&'static str>{Ok(self.next_advance_demand(doc)?.capacity_bytes)}
 fn increment_raw(&mut self)->Result<(),&'static str>{self.raw=self.raw.checked_add(1).ok_or("layout.flow.projection.address")?;Ok(())}
 fn admit(&mut self,doc:&LayoutSnapshot,parent:Option<usize>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,&'static str>{let frame=match parent{Some(parent)=>doc.parent_pages[parent].frames.get(self.frame),None=>doc.pages[self.page].frames.get(self.frame)};let Some(frame)=frame else{return Ok(true)};if !matches!(frame,Frame::Text{..}){self.frame+=1;self.increment_raw()?;return Ok(false)}if self.ordinal>u32::MAX as usize{return Err("layout.flow.projection.address")}if self.rows.get(&self.ordinal).is_none(){if Self::reserve(&mut self.rows,effect,&mut self.last)?{return Ok(false)}self.put(self.ordinal,Row{page:self.page,frame:self.frame,parent,over:None,story:0,next:None,predecessor:None,head:None,seen:false})?;return Ok(false)}if self.locations.get(&self.raw).is_none(){if Self::reserve(&mut self.locations,effect,&mut self.last)?{return Ok(false)}self.last.copied_bytes+=std::mem::size_of::<usize>();self.locations.insert_reserved(self.raw,self.ordinal).map_err(|_|"layout.flow.projection.reserved")?;return Ok(false)}if self.query(doc,Key{kind:2,a:self.ordinal,b:0},2,if parent.is_some(){self.page+1}else{0},Some(self.ordinal),effect)?.is_some(){self.ordinal+=1;self.frame+=1;self.increment_raw()?;}Ok(false)}
 /// 👣️ Debits one source scalar/header/index operation or one separately admitted original block.
 pub fn advance(&mut self,doc:&LayoutSnapshot,grant:FlowProjectionGrant,effect:&mut RetainedAllocationEffect<'_>)->Result<FlowProjectionStep,&'static str>{
  self.last=Default::default();if self.cancelled{return Ok(FlowProjectionStep::Cancelled)}let demand=self.next_advance_demand(doc)?;if self.ready(){return Ok(FlowProjectionStep::Ready)}if grant.maximum_source_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_depth<demand.depth{return Ok(FlowProjectionStep::Progress)}let source=doc as *const LayoutSnapshot as usize;if self.source.is_some_and(|old|old!=source){return Err("layout.flow.projection.stale-source")}self.source=Some(source);self.last.source_items=1;
  match self.phase{
   0=>{if self.cursor==doc.stories.len(){self.cursor=0;self.phase=1;}else if self.query(doc,Key{kind:0,a:self.cursor,b:0},0,0,Some(self.cursor),effect)?.is_some(){self.cursor+=1;}},
   1=>{if self.cursor==doc.parent_pages.len(){self.cursor=0;self.phase=2;}else if self.query(doc,Key{kind:1,a:self.cursor,b:0},1,0,Some(self.cursor),effect)?.is_some(){self.cursor+=1;}},
   2=>{if self.page==doc.pages.len(){self.cursor=0;self.phase=7;}else{if self.page>u32::MAX as usize{return Err("layout.flow.projection.address")}if doc.pages[self.page].parent_page_id.is_none(){self.parent=None;self.cursor=0;self.phase=3;}else if let Some(value)=self.query(doc,Key{kind:4,a:self.page,b:0},1,0,None,effect)?{self.parent=Some(value.ok_or("layout.flow.projection.parent")?);self.cursor=0;self.phase=3;}}},
   3=>{if self.cursor==doc.pages[self.page].overrides.len(){if self.pages.get(&self.page).is_none(){if !Self::reserve(&mut self.pages,effect,&mut self.last)?{self.last.copied_bytes+=std::mem::size_of::<PageRange>();self.pages.insert_reserved(self.page,PageRange{parent_base:self.raw,parent_count:self.parent.map_or(0,|p|doc.parent_pages[p].frames.len()),local_base:0,local_count:doc.pages[self.page].frames.len()}).map_err(|_|"layout.flow.projection.reserved")?;}}else{self.frame=0;self.phase=4;}}else if self.query(doc,Key{kind:3,a:self.page,b:self.cursor},3,self.page,Some(self.cursor),effect)?.is_some(){self.cursor+=1;}},
   4=>{if self.parent.is_none()||self.admit(doc,self.parent,effect)?{let mut range=*self.pages.get(&self.page).ok_or("layout.flow.projection.page")?;range.local_base=self.raw;self.last.copied_bytes+=std::mem::size_of::<PageRange>();self.pages.insert_reserved(self.page,range).map_err(|_|"layout.flow.projection.reserved")?;self.frame=0;self.phase=5;}},
   5=>{if self.admit(doc,None,effect)?{self.page+=1;self.phase=2;}},
   7=>{if self.cursor==self.len(){self.cursor=0;self.phase=10;}else if let Some(value)=self.query(doc,Key{kind:5,a:self.cursor,b:0},0,0,None,effect)?{let mut row=self.row(self.cursor)?;row.story=value.ok_or("layout.flow.projection.story")?;self.put(self.cursor,row)?;self.phase=8;}},
   8=>{let mut row=self.row(self.cursor)?;if row.parent.is_none(){self.phase=9;}else if let Some(value)=self.query(doc,Key{kind:7,a:self.cursor,b:0},3,row.page,None,effect)?{row.over=value;self.put(self.cursor,row)?;self.phase=9;}},
   9=>{let mut row=self.row(self.cursor)?;if self.text(doc,self.cursor)?.1.is_none(){self.cursor+=1;self.phase=7;}else if let Some(value)=self.query(doc,Key{kind:6,a:self.cursor,b:0},2,if row.parent.is_some(){row.page+1}else{0},None,effect)?{row.next=Some(value.ok_or("layout.flow.projection.next")?);self.put(self.cursor,row)?;self.cursor+=1;self.phase=7;}},
   10=>{if self.cursor==self.len(){self.cursor=0;self.phase=11;}else{let row=self.row(self.cursor)?;if let Some(at)=row.next{let mut next=self.row(at)?;if next.story!=row.story{return Err("layout.flow.projection.story")}if next.predecessor.is_some(){return Err("layout.flow.projection.fork")}next.predecessor=Some(self.cursor);self.put(at,next)?;}self.resolved(doc,self.cursor,None)?;self.cursor+=1;}},
   11=>{if let Some(at)=self.walk{let mut row=self.row(at)?;if row.seen{return Err("layout.flow.projection.cycle")}row.seen=true;row.head=self.active_head;self.put(at,row)?;self.visited+=1;self.walk=row.next;}else if self.cursor==self.len(){if self.visited!=self.len(){return Err("layout.flow.projection.cycle")}self.phase=12;}else{let at=self.cursor;self.cursor+=1;if self.row(at)?.predecessor.is_none(){self.active_head=Some(at);self.walk=Some(at);}}},
   _=>return Err("layout.flow.projection.phase")
  }Ok(if self.ready(){FlowProjectionStep::Ready}else{FlowProjectionStep::Progress})
 }
 fn resolved(&self,doc:&LayoutSnapshot,index:usize,preview:Option<&FrameBoundsPreview>)->Result<FlowFrame,&'static str>{let row=self.row(index)?;let original=self.original(doc,row)?;let mut frame=flow_frame_from_model(original,FlowFrameContext{page_index:row.page,frame_index:row.frame,parent:row.parent.is_some(),story_index:row.story,next:row.next,gutter:doc.pages[row.page].columns.gutter})?;let bounds=if row.parent.is_none(){preview.and_then(|p|p.bounds(doc,row.page,row.frame))}else{row.over.and_then(|at|doc.pages[row.page].overrides[at].bounds.as_ref())};if let Some(bounds)=bounds{frame.bounds=FlowBounds{x:bounds.x,y:bounds.y,width:bounds.width,height:bounds.height,rotation:bounds.rotation};frame.validate()?;}Ok(frame)}
 pub fn source_view<'a>(&'a self,doc:&'a LayoutSnapshot)->Result<FlowProjectionView<'a>,&'static str>{self.source_view_with_preview(doc,None)}
 pub(crate) fn source_view_with_preview<'a>(&'a self,doc:&'a LayoutSnapshot,preview:Option<&'a FrameBoundsPreview>)->Result<FlowProjectionView<'a>,&'static str>{if !self.ready()||self.source!=Some(doc as *const LayoutSnapshot as usize){return Err("layout.flow.projection.not-ready")}Ok(FlowProjectionView{owner:self,doc,preview})}
 pub fn ordinal(&self,page:usize,parent:bool,frame:usize)->Option<usize>{if !self.ready(){return None}let range=self.pages.get(&page)?;let(base,count)=if parent{(range.parent_base,range.parent_count)}else{(range.local_base,range.local_count)};if frame>=count{return None}self.locations.get(&base.checked_add(frame)?).copied()}
 pub fn is_head(&self,index:usize)->bool{self.ready()&&self.rows.get(&index).is_some_and(|row|row.predecessor.is_none())}
 pub fn address(&self,doc:&LayoutSnapshot,index:usize)->Result<Option<FlowFrameAddress>,&'static str>{self.source_view(doc)?;let Some(row)=self.rows.get(&index).copied() else{return Ok(None)};let frame=self.original(doc,row)?;let over=row.over.map(|at|&doc.pages[row.page].overrides[at]);Ok(Some(FlowFrameAddress{page_index:row.page,frame_index:row.frame,parent_index:row.parent,override_index:row.over,story_index:row.story,next:row.next,predecessor:row.predecessor,head:row.head.ok_or("layout.flow.projection.head")?,visible:over.and_then(|o|o.visible).unwrap_or_else(||frame.visible()),locked:over.and_then(|o|o.locked).unwrap_or_else(||frame.locked())}))}

 pub fn cancel(&mut self){self.cancelled=true;self.source=None;self.metadata.cancel();}
 pub fn next_close_demand(&self)->Result<RetirementDemand,ValueError>{
  Ok(if !self.rows.terminal_is_empty(){self.rows.next_close_demand()?}
     else if !self.locations.terminal_is_empty(){self.locations.next_close_demand()?}
     else if !self.pages.terminal_is_empty(){self.pages.next_close_demand()?}
     else{self.metadata.next_close_demand()?})
 }
 pub fn close_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<FlowProjectionReceipt,ValueError>{
  self.cancel();self.last=Default::default();
  let copy=self.next_close_demand()?.copy_bytes;
  let progress=if !self.rows.terminal_is_empty(){post_release(self.rows.close_copy_step(effect).result,copy)?}
     else if !self.locations.terminal_is_empty(){post_release(self.locations.close_copy_step(effect).result,copy)?}
     else if !self.pages.terminal_is_empty(){post_release(self.pages.close_copy_step(effect).result,copy)?}
     else{self.metadata.close_one(effect)?};
  self.last=FlowProjectionReceipt{source_items:progress.copied_items,copied_bytes:progress.copied_bytes,released_bytes:progress.released_bytes,..Default::default()};
  Ok(self.last)
 }
 pub fn terminal_is_empty(&self)->bool{self.cancelled&&self.rows.terminal_is_empty()&&self.locations.terminal_is_empty()&&self.pages.terminal_is_empty()&&self.metadata.terminal_is_empty()}

}
/// 🧭️ Borrows the prepared owner and original snapshot for one fixed scalar lookup.
pub struct FlowProjectionView<'a>{owner:&'a FlowProjection,doc:&'a LayoutSnapshot,preview:Option<&'a FrameBoundsPreview>}
impl FlowFrameSource for FlowProjectionView<'_>{
 fn len(&self)->usize{self.owner.len()}
 fn get(&self,index:usize)->Option<FlowFrame>{self.owner.rows.get(&index)?;self.owner.resolved(self.doc,index,self.preview).ok()}
 fn line_height(&self,index:usize)->f64{self.get(index).and_then(|frame|self.doc.stories.get(frame.story_index)).and_then(|story|story.style_runs.first()).and_then(|run|run.paragraph_style_id.as_deref()).and_then(|id|self.doc.paragraph_styles.iter().find(|style|style.id==id)).or_else(||self.doc.paragraph_styles.first()).map_or(14.4,|style|style.leading)}
 fn obstacle_count(&self,index:usize)->usize{let Some(row)=self.owner.rows.get(&index)else{return 0};let Ok(Frame::Text{wrap_mode,..})=self.owner.original(self.doc,*row)else{return 0};if wrap_mode=="none"{return 0}row.parent.map_or(0,|parent|self.doc.parent_pages[parent].frames.len())+self.doc.pages[row.page].frames.len()}
 fn obstacle(&self,index:usize,at:usize)->Option<FlowObstacle>{let row=*self.owner.rows.get(&index)?;let Ok(Frame::Text{wrap_mode,..})=self.owner.original(self.doc,row)else{return None};let parents=row.parent.map_or(0,|parent|self.doc.parent_pages[parent].frames.len());let(parent,frame)=if at<parents{(row.parent,at)}else{(None,at-parents)};let(below,held,_)=self.placed(row.page,row.parent,row.frame)?;let(order,bounds,shown)=self.placed(row.page,parent,frame)?;(shown&&order>below).then(||obstacle_quad(bounds,wrap_mode=="contour",held))}
}
impl<'a> FlowProjectionView<'a>{
 /// 📍️ Where a frame stands on its page: its painting order (parent frames below local ones, then layer and list order),
 /// its effective bounds and whether it is shown.
 fn placed(&self,page:usize,parent:Option<usize>,at:usize)->Option<((usize,usize,usize),&'a LayoutBounds,bool)>{let doc:&'a LayoutSnapshot=self.doc;let preview:Option<&'a FrameBoundsPreview>=self.preview;let(frames,layers)=match parent{Some(parent)=>(&doc.parent_pages[parent].frames,&doc.parent_pages[parent].layers),None=>(&doc.pages[page].frames,&doc.pages[page].layers)};let frame=frames.get(at)?;let over=parent.and_then(|_|doc.pages[page].overrides.iter().find(|over|over.object_id==frame.id()));let rank=layers.iter().position(|layer|layer.id==frame.layer_id());let shown=over.and_then(|over|over.visible).unwrap_or_else(||frame.visible())&&rank.is_none_or(|rank|layers[rank].visible);let planned=if parent.is_none(){preview.and_then(|preview|preview.bounds(doc,page,at))}else{over.and_then(|over|over.bounds.as_ref())};Some(((usize::from(parent.is_none()),rank.unwrap_or(layers.len()),at),planned.unwrap_or_else(||frame.bounds()),shown))}
}
/// 🧭️ The corners of `obstacle` as the text frame `text` sees them: its turned outline, or for a box wrap the upright box
/// around it, both turned back into the text frame's own space.
pub fn obstacle_quad(obstacle:&LayoutBounds,contour:bool,text:&LayoutBounds)->FlowObstacle{
 let turn=|point:[f64;2],center:[f64;2],angle:f64|{let(sin,cos)=angle.sin_cos();let(x,y)=(point[0]-center[0],point[1]-center[1]);[center[0]+x*cos-y*sin,center[1]+x*sin+y*cos]};
 let b=obstacle;
 let mut quad=[[b.x,b.y],[b.x+b.width,b.y],[b.x+b.width,b.y+b.height],[b.x,b.y+b.height]].map(|point|turn(point,[b.x+b.width*0.5,b.y+b.height*0.5],b.rotation));
 if !contour{let[mut low,mut high]=[quad[0],quad[0]];for point in quad{low=[low[0].min(point[0]),low[1].min(point[1])];high=[high[0].max(point[0]),high[1].max(point[1])];}quad=[low,[high[0],low[1]],high,[low[0],high[1]]];}
 quad.map(|point|turn(point,[text.x+text.width*0.5,text.y+text.height*0.5],-text.rotation))
}


semio_framework_value::artifact_retire_leaf!(Row,PageRange,FlowProjectionReceipt);
semio_framework_value::artifact_retire_struct!(FlowProjection{metadata,rows,locations,pages,source,phase,cursor,page,parent,frame,ordinal,raw,walk,active_head,visited,cancelled,last});

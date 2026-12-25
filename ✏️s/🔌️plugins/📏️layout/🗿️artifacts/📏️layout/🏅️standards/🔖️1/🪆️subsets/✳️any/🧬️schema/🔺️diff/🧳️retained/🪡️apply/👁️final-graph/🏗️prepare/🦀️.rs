//! 🏗️ Paid final plans select immutable original fields into a stable semantic reader without candidate rows.
use super::*;
use super::reader::*;
use semio_s_artifact_layout_layout_model::{ParagraphStyle,CharacterStyle,ParentPage,Page,Spread,TextStory,TextStyleRun,LayoutRect};
use semio_s_artifact_layout_layout_model::validation::graph::{ParagraphRead,CharacterRead,ParentRead,SpreadRead,PageRead,StoryRead};
use super::super::{collections::RootCollections,nested::NestedWork};
use super::super::super::{keyed_plan::Origin,chained_plan::Address};
use semio_framework_value::scratch_hash::ScratchHashMap;
use std::mem::{size_of,ManuallyDrop};
type Stamp=(u64,usize,usize,usize);type Key=(usize,usize,usize);
/// 🧷 The loans below are backed by the reader's original pair and immutable staged cache owners; only heap-backed staged spans are lent across turns.
unsafe fn loan<T:?Sized+'static>(value:&T)->&'static T{unsafe{&*(value as*const T)}}
macro_rules! bases{($($name:ident,$field:ident,$row:ty),+)=>{$(fn $name(post:&'static LayoutSnapshot,d:&'static LayoutDiff,roots:&RootCollections,index:usize)->&'static $row{let at=if d.$field.is_some(){roots.$field.origins().expect("admitted original root origins")[index].expect("occupied final root row")}else{Origin{inserted:false,index}};if at.inserted{&d.$field.as_ref().unwrap().inserted[at.index].row}else{&post.$field[at.index]}})+};}
bases!(paragraph_base,paragraph_styles,ParagraphStyle,character_base,character_styles,CharacterStyle,parent_base,parent_pages,ParentPage,spread_base,spreads,Spread,page_base,pages,Page,story_base,stories,TextStory,link_base,links,semio_s_artifact_layout_layout_model::ImageLink);
fn count(post:&LayoutSnapshot,d:&LayoutDiff,roots:&RootCollections,kind:usize)->usize{match kind{0=>if d.paragraph_styles.is_some(){roots.paragraph_styles.origins().unwrap().len()}else{post.paragraph_styles.len()},1=>if d.character_styles.is_some(){roots.character_styles.origins().unwrap().len()}else{post.character_styles.len()},2=>if d.parent_pages.is_some(){roots.parent_pages.origins().unwrap().len()}else{post.parent_pages.len()},3=>if d.spreads.is_some(){roots.spreads.origins().unwrap().len()}else{post.spreads.len()},4=>if d.pages.is_some(){roots.pages.origins().unwrap().len()}else{post.pages.len()},5=>if d.stories.is_some(){roots.stories.origins().unwrap().len()}else{post.stories.len()},6=>if d.links.is_some(){roots.links.origins().unwrap().len()}else{post.links.len()},_=>0}}
fn modifications(d:&LayoutDiff,kind:usize)->usize{match kind{0=>d.paragraph_styles.as_ref().map_or(0,|v|v.modified.len()),1=>d.character_styles.as_ref().map_or(0,|v|v.modified.len()),2=>d.parent_pages.as_ref().map_or(0,|v|v.modified.len()),3=>d.spreads.as_ref().map_or(0,|v|v.modified.len()),4=>d.pages.as_ref().map_or(0,|v|v.modified.len()),5=>d.stories.as_ref().map_or(0,|v|v.modified.len()),_=>0}}
fn start(key:Key,len:usize)->usize{(key.0.wrapping_mul(0x9e3779b9)^key.1.wrapping_mul(0x85ebca6b)^key.2.wrapping_mul(0xc2b2ae35))&(len-1)}
fn numeric_key(page:usize,address:Address)->Key{(page,address.step.unwrap_or(usize::MAX),address.row)}
/// 🧳 The builder owns both original aliases before reading any authored row and closes all validation ownership before reporting a decision.
pub(crate) struct FinalGraphPreparation{reader:ManuallyDrop<Option<GraphReader>>,validation:OwnedLayoutGraphValidation,map:ScratchHashMap<Key,usize>,stamps:Option<(Stamp,Stamp)>,phase:u8,kind:usize,index:usize,page:usize,sub:u8,frames:usize,key:Key,probe:usize,target:usize,closing:bool,error:Option<&'static str>}
impl Default for FinalGraphPreparation{fn default()->Self{Self{reader:ManuallyDrop::new(Some(GraphReader::default())),validation:OwnedLayoutGraphValidation::new(),map:Default::default(),stamps:None,phase:0,kind:0,index:0,page:0,sub:0,frames:0,key:(0,0,0),probe:0,target:0,closing:false,error:None}}}
impl FinalGraphPreparation{
 pub fn new()->Self{Default::default()}
 fn reader(&self)->Result<&GraphReader,ValueError>{self.reader.as_ref().ok_or_else(fault)}
 pub fn sources_ready(&self)->bool{self.phase>0&&!self.closing}
 fn verify(&self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>)->Result<(),ValueError>{if self.stamps.is_some_and(|(p,a)|p!=post.reference_identity()||a!=d.reference_identity()){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Layout final graph original live-post or authored source changed"))}Ok(())}
 pub fn sources_demand(&self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,body:usize)->Result<RetirementDemand,ValueError>{self.verify(d,post)?;if self.closing{return Err(fault())}if self.phase>0{return Ok(fixed())}nested(self.reader()?.bindings.demand(post,d,body.saturating_sub(META))?)}
 pub fn sources_work_demand(&self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,body:usize)->Result<u64,ValueError>{
  self.sources_demand(d,post,body)?;
  if self.phase>0{return Ok(0)}
  self.reader()?.bindings.work_demand(post,d,body.saturating_sub(META))?.checked_add(1).ok_or_else(fault)
 }
 pub fn bind_sources(&mut self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<PlanAdvance,RetirementPollExit>{
  if recover{return Err(fault().into())}
  let g=effect.grant();
  let demand=self.sources_demand(d,post,body)?;
  if self.phase>0{return Ok(PlanAdvance{progress:Default::default(),done:true,error:None})}
  if !retained_clone_grant_admits(g,demand)||effect.remaining_work_units()?<self.sources_work_demand(d,post,body)?{return Ok(PlanAdvance{progress:Default::default(),done:false,error:None})}
  let before=effect.performed_work();
  if !effect.performed(1)?{return Err(fault().into())}
  if self.stamps.is_none(){self.stamps=Some((post.reference_identity(),d.reference_identity()))}
  let step=self.reader.as_mut().ok_or_else(fault)?.bindings.advance(post,d,body.saturating_sub(META),&mut effect.nested(child(g)));
  *work+=effect.performed_work().saturating_sub(before);
  let p=step.map_err(refused)?.progress();
  if self.reader()?.bindings.ready(){self.phase=1}
  Ok(PlanAdvance{progress:receipt(p),done:self.phase>0,error:None})
 }
 fn root_capacity(&self,post:&LayoutSnapshot,d:&LayoutDiff,roots:&RootCollections)->Result<usize,ValueError>{let sizes=[size_of::<ParagraphRead<'static>>(),size_of::<CharacterRead<'static>>(),size_of::<ParentRow>(),size_of::<SpreadRow>(),size_of::<PageRow>(),size_of::<StoryRow>(),size_of::<&str>()];let mut total=0usize;for(kind,size)in sizes.into_iter().enumerate(){total=total.checked_add(count(post,d,roots,kind).checked_mul(size).ok_or_else(fault)?).ok_or_else(fault)?;}Ok(total)}
 fn root_bytes(reader:&GraphReader)->usize{reader.paragraphs.capacity()*size_of::<ParagraphRead<'static>>()+reader.characters.capacity()*size_of::<CharacterRead<'static>>()+reader.parents.capacity()*size_of::<ParentRow>()+reader.spreads.capacity()*size_of::<SpreadRow>()+reader.pages.capacity()*size_of::<PageRow>()+reader.stories.capacity()*size_of::<StoryRow>()+reader.links.capacity()*size_of::<&str>()}
 pub fn demand(&self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,roots:&RootCollections,nested_work:&NestedWork,body:usize)->Result<RetirementDemand,ValueError>{self.verify(d,post)?;if self.closing{return Err(fault())}Ok(match self.phase{0=>return self.sources_demand(d,post,body),1=>RetirementDemand{capacity_bytes:self.root_capacity(post.get(),d.get(),roots)?,..fixed()},2|3|4|13=>fixed(),5=>return nested(ScratchHashMap::<Key,usize>::reservation_demands(self.frames)?),6=>RetirementDemand{copy_bytes:ScratchHashMap::<Key,usize>::slot_bytes()+META,depth:1,..Default::default()},7=>{if self.page==self.reader()?.pages.len()||self.sub!=0{fixed()}else{let page=&self.reader()?.pages[self.page];let group=nested_work.final_page(self.page);let frames=group.map_or(page.base.frames.len(),|v|v.frame_count(page.base));let layers=group.map_or(page.base.layers.len(),|v|v.layer_count(page.base));let guides=group.map_or(page.base.guides.len(),|v|v.final_guide_count(page.base));let overrides=group.map_or(page.base.overrides.len(),|v|v.final_override_count(page.base));RetirementDemand{capacity_bytes:frames.checked_mul(size_of::<FrameRow>()).and_then(|n|layers.checked_mul(size_of::<LayerRow>()).and_then(|v|n.checked_add(v))).and_then(|n|guides.checked_mul(size_of::<&LayoutRect>()).and_then(|v|n.checked_add(v))).and_then(|n|overrides.checked_mul(size_of::<&semio_s_artifact_layout_layout_model::PageOverride>()).and_then(|v|n.checked_add(v))).ok_or_else(fault)?,..fixed()}}},8=>if self.page==self.reader()?.stories.len()||self.sub!=0{fixed()}else{let story=&self.reader()?.stories[self.page];RetirementDemand{capacity_bytes:nested_work.final_story(self.page).map_or(story.base.style_runs.len(),|v|v.final_run_count()).checked_mul(size_of::<&TextStyleRun>()).ok_or_else(fault)?,..fixed()}},9=>RetirementDemand{copy_bytes:ScratchHashMap::<Key,usize>::slot_bytes()+META,release_bytes:if self.map.initialized_slots()==0{self.map.backing_bytes()}else{0},depth:1,..Default::default()},10=>return nested(OwnedLayoutGraphValidation::reader_birth_demand::<GraphReader>()),11=>return nested(self.validation.demand(body.saturating_sub(META))?),12=>return nested(self.validation.close_demand(body.saturating_sub(META))?),_=>return Err(fault())})}
 pub fn work_demand(&self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,roots:&RootCollections,nested_work:&NestedWork,body:usize)->Result<u64,ValueError>{
  self.demand(d,post,roots,nested_work,body)?;
  let inner=body.saturating_sub(META);
  match self.phase{
   0=>self.sources_work_demand(d,post,body),
   10=>Ok(2),
   11=>self.validation.work_demand(inner)?.checked_add(1).ok_or_else(fault),
   12=>self.validation.close_work_demand(inner)?.checked_add(1).ok_or_else(fault),
   _=>Ok(1),
  }
 }
 pub fn advance(&mut self,d:RetainedCloneRef<'_,LayoutDiff>,post:RetainedCloneRef<'_,LayoutSnapshot>,roots:&RootCollections,nested_work:&NestedWork,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<PlanAdvance,RetirementPollExit>{
  if recover{return Err(fault().into())}
  let g=effect.grant();let demand=self.demand(d,post,roots,nested_work,body)?;
  let mut out=PlanAdvance{progress:Default::default(),done:false,error:self.error};
  if !retained_clone_grant_admits(g,demand)||effect.remaining_work_units()?<self.work_demand(d,post,roots,nested_work,body)?{return Ok(out)}
  if self.phase==0{let mut step=self.bind_sources(d,post,body,effect,false,work)?;step.done=false;return Ok(step)}
  let before=effect.performed_work();
  let marks=demand.capacity_bytes!=0;
  if marks{if effect.actual().is_some(){return Err(fault().into())}*effect.actual()=Some(0);}
  let result=(||->Result<PlanAdvance,ValueError>{
  if !effect.performed(1)?{return Err(fault())}
  out.progress=paid();let post:&'static LayoutSnapshot=unsafe{loan(post.get())};let d:&'static LayoutDiff=unsafe{loan(d.get())};match self.phase{
 1=>{let r=self.reader.as_mut().ok_or_else(fault)?;let reserved=r.paragraphs.try_reserve_exact(count(post,d,roots,0)).and_then(|_|r.characters.try_reserve_exact(count(post,d,roots,1))).and_then(|_|r.parents.try_reserve_exact(count(post,d,roots,2))).and_then(|_|r.spreads.try_reserve_exact(count(post,d,roots,3))).and_then(|_|r.pages.try_reserve_exact(count(post,d,roots,4))).and_then(|_|r.stories.try_reserve_exact(count(post,d,roots,5))).and_then(|_|r.links.try_reserve_exact(count(post,d,roots,6)));out.progress.retained_capacity_bytes=Self::root_bytes(r);if reserved.is_err()||out.progress.retained_capacity_bytes>g.maximum_capacity_bytes{return Err(fault().with_retained_progress(out.progress))}r.schema=Some(d.schema.as_deref().unwrap_or(&post.schema));r.grid.baseline_grid=d.grid.as_ref().and_then(|v|v.baseline_grid).unwrap_or(post.grid.baseline_grid);r.grid.baseline_offset=d.grid.as_ref().and_then(|v|v.baseline_offset).unwrap_or(post.grid.baseline_offset);r.background=d.background_drawing.as_ref().map(|v|v.as_ref()).unwrap_or(post.background_drawing.as_ref());self.kind=0;self.index=0;self.phase=2},
 2=>{if self.kind==7{self.phase=3;self.kind=0;self.index=0}else if self.index==count(post,d,roots,self.kind){self.kind+=1;self.index=0}else{let r=self.reader.as_mut().ok_or_else(fault)?;match self.kind{0=>{let v=paragraph_base(post,d,roots,self.index);r.paragraphs.push(ParagraphRead{id:&v.id,name:&v.name,font_family:&v.font_family,font_size:v.font_size,font_weight:v.font_weight,leading:v.leading,tracking:v.tracking,alignment:&v.alignment,space_before:v.space_before,space_after:v.space_after,first_line_indent:v.first_line_indent,left_indent:v.left_indent,right_indent:v.right_indent,list_kind:v.list_kind.as_deref(),list_marker:v.list_marker.as_deref()})},1=>{let v=character_base(post,d,roots,self.index);r.characters.push(CharacterRead{id:&v.id,font_size:v.font_size,font_weight:v.font_weight,tracking:v.tracking,color:v.color})},2=>{let v=parent_base(post,d,roots,self.index);r.parents.push(ParentRow{base:v,read:ParentRead{id:&v.id,name:&v.name,width:v.width,height:v.height}})},3=>{let v=spread_base(post,d,roots,self.index);r.spreads.push(SpreadRow{read:SpreadRead{id:&v.id,name:&v.name},pages:&v.page_ids})},4=>{let v=page_base(post,d,roots,self.index);r.pages.push(PageRow{base:v,read:PageRead{id:&v.id,spread_id:&v.spread_id,parent_page_id:v.parent_page_id.as_deref(),width:v.width,height:v.height,margins:[v.margins.top,v.margins.right,v.margins.bottom,v.margins.left],columns:v.columns.count,gutter:v.columns.gutter},drawing:v.background_drawing.as_ref(),cached_layers:&v.layer_ids,frames:Vec::new(),layers:Vec::new(),guides:Vec::new(),overrides:Vec::new()})},5=>{let v=story_base(post,d,roots,self.index);r.stories.push(StoryRow{base:v,read:StoryRead{id:&v.id,content:&v.content},runs:Vec::new()})},6=>r.links.push(&link_base(post,d,roots,self.index).id),_=>return Err(fault())}self.index+=1}},
 3=>{if self.kind==6{self.phase=4;self.page=0;self.frames=0}else if self.index==modifications(d,self.kind){self.kind+=1;self.index=0}else{let i=self.index;let r=self.reader.as_mut().ok_or_else(fault)?;match self.kind{
 0=>{let p=&d.paragraph_styles.as_ref().unwrap().modified[i].patch;let v=&mut r.paragraphs[roots.paragraph_styles.modification_targets().unwrap()[i]];if let Some(x)=p.name.as_deref(){v.name=x}if let Some(x)=p.font_family.as_deref(){v.font_family=x}if let Some(x)=p.font_size{v.font_size=x}if let Some(x)=p.font_weight{v.font_weight=x}if let Some(x)=p.leading{v.leading=x}if let Some(x)=p.tracking{v.tracking=x}if let Some(x)=p.alignment.as_deref(){v.alignment=x}if let Some(x)=p.space_before{v.space_before=x}if let Some(x)=p.space_after{v.space_after=x}if let Some(x)=p.first_line_indent{v.first_line_indent=x}if let Some(x)=p.left_indent{v.left_indent=x}if let Some(x)=p.right_indent{v.right_indent=x}if let Some(x)=p.list_kind.as_ref(){v.list_kind=x.as_deref()}if let Some(x)=p.list_marker.as_ref(){v.list_marker=x.as_deref()}},
 1=>{let p=&d.character_styles.as_ref().unwrap().modified[i].patch;let v=&mut r.characters[roots.character_styles.modification_targets().unwrap()[i]];if let Some(x)=p.font_size{v.font_size=x}if let Some(x)=p.font_weight{v.font_weight=x}if let Some(x)=p.tracking{v.tracking=x}if let Some(x)=p.color{v.color=x}},
 2=>{let p=&d.parent_pages.as_ref().unwrap().modified[i].patch;let v=&mut r.parents[roots.parent_pages.modification_targets().unwrap()[i]].read;if let Some(x)=p.name.as_deref(){v.name=x}if let Some(x)=p.width{v.width=x}if let Some(x)=p.height{v.height=x}},
 3=>{let p=&d.spreads.as_ref().unwrap().modified[i].patch;let v=&mut r.spreads[roots.spreads.modification_targets().unwrap()[i]];if let Some(x)=p.name.as_deref(){v.read.name=x}if let Some(x)=&p.page_ids{v.pages=x}},
 4=>{let p=&d.pages.as_ref().unwrap().modified[i].patch;let v=&mut r.pages[roots.pages.modification_targets().unwrap()[i]];if let Some(x)=p.spread_id.as_deref(){v.read.spread_id=x}if let Some(x)=p.width{v.read.width=x}if let Some(x)=p.height{v.read.height=x}if let Some(x)=p.margin_top{v.read.margins[0]=x}if let Some(x)=p.margin_right{v.read.margins[1]=x}if let Some(x)=p.margin_bottom{v.read.margins[2]=x}if let Some(x)=p.margin_left{v.read.margins[3]=x}if let Some(x)=p.columns_count{v.read.columns=x}if let Some(x)=p.columns_gutter{v.read.gutter=x}if let Some(x)=&p.parent_page_id{v.read.parent_page_id=x.as_deref()}if let Some(x)=&p.background_drawing{v.drawing=x.as_ref()}},
 5=>{let p=&d.stories.as_ref().unwrap().modified[i].patch;if let Some(x)=p.content.as_deref(){r.stories[roots.stories.modification_targets().unwrap()[i]].read.content=x}},_=>return Err(fault())}self.index+=1}},
 4=>{if self.page==self.reader()?.pages.len(){self.phase=5;self.page=0}else{let row=&self.reader()?.pages[self.page];if let Some(group)=nested_work.final_page(self.page){if !group.final_frame_modifications().is_empty(){self.frames=self.frames.checked_add(group.frame_count(row.base)).ok_or_else(||fault().with_retained_progress(out.progress))?}}self.page+=1}},
 5=>{self.map=ScratchHashMap::try_reserve_uninitialized(self.frames).map_err(|e|e.with_retained_progress(out.progress))?;out.progress.retained_capacity_bytes=self.map.backing_bytes();out.progress.copied_bytes=demand.copy_bytes;if out.progress.retained_capacity_bytes>g.maximum_capacity_bytes{return Err(fault().with_retained_progress(out.progress))}self.phase=6},
 6=>{out.progress.copied_bytes=demand.copy_bytes;if !self.map.initialize_one().map_err(|e|e.with_retained_progress(out.progress))?{self.phase=7;self.page=0;self.index=0;self.sub=0}},
 7=>self.build_page(d,nested_work,g,&mut out)?,
 8=>{if self.page==self.reader()?.stories.len(){self.phase=9}else{let r=self.reader.as_mut().ok_or_else(fault)?;let row=&mut r.stories[self.page];let group=nested_work.final_story(self.page);let n=group.map_or(row.base.style_runs.len(),|v|v.final_run_count());if self.sub==0{let reserved=row.runs.try_reserve_exact(n);out.progress.retained_capacity_bytes=row.runs.capacity()*size_of::<&TextStyleRun>();if reserved.is_err()||out.progress.retained_capacity_bytes>g.maximum_capacity_bytes{return Err(fault().with_retained_progress(out.progress))}self.sub=1;self.index=0}else if self.index==n{self.page+=1;self.sub=0;self.index=0}else{let run=match group{Some(group)=>group.final_run(row.base,d.stories.as_ref().ok_or_else(fault)?,self.index),None=>&row.base.style_runs[self.index]};row.runs.push(run);self.index+=1}}},
 9=>{out.progress.copied_bytes=demand.copy_bytes;if self.map.pop_last_slot().is_none(){out.progress.released_bytes=self.map.release_empty_backing()?;self.phase=10}},
 10=>{let reader=self.reader.take().ok_or_else(fault)?;match self.validation.start(reader,&mut effect.nested(child(g))){Ok(p)=>out.progress=receipt(p),Err((e,reader))=>{*self.reader=Some(reader);return Err(refused(e))}}self.phase=11},
 11=>{let turn=self.validation.advance(body.saturating_sub(META),&mut effect.nested(child(g))).map_err(refused)?;out.progress=receipt(turn.progress);if turn.done{self.error=turn.error;self.validation.begin_close();self.phase=12}},
 12=>{out.progress=receipt(self.validation.close_step(body.saturating_sub(META),&mut effect.nested(child(g))).map_err(refused)?.progress());if self.validation.terminal_is_empty(){self.phase=13}},
 13=>{self.stamps=None;out.done=true;out.error=self.error},_=>return Err(fault())}Ok(out)})();*work+=effect.performed_work().saturating_sub(before);if marks{*effect.actual()=Some(result.as_ref().map_or_else(|e|e.retained_progress().retained_capacity_bytes,|step|step.progress.retained_capacity_bytes));}Ok(result?)}
 fn build_page(&mut self,d:&'static LayoutDiff,nested_work:&NestedWork,g:RetainedCloneGrant,out:&mut PlanAdvance)->Result<(),ValueError>{if self.page==self.reader()?.pages.len(){self.phase=8;self.page=0;self.sub=0;self.index=0;return Ok(())}let page=self.page;let group=nested_work.final_page(page);let row=&mut self.reader.as_mut().ok_or_else(fault)?.pages[page];let delta=d.pages.as_ref();let frames=group.map_or(row.base.frames.len(),|v|v.frame_count(row.base));let layers=group.map_or(row.base.layers.len(),|v|v.layer_count(row.base));match self.sub{
 0=>{let guides=group.map_or(row.base.guides.len(),|v|v.final_guide_count(row.base));let overrides=group.map_or(row.base.overrides.len(),|v|v.final_override_count(row.base));let reserved=row.frames.try_reserve_exact(frames).and_then(|_|row.layers.try_reserve_exact(layers)).and_then(|_|row.guides.try_reserve_exact(guides)).and_then(|_|row.overrides.try_reserve_exact(overrides));out.progress.retained_capacity_bytes=row.frames.capacity()*size_of::<FrameRow>()+row.layers.capacity()*size_of::<LayerRow>()+row.guides.capacity()*size_of::<&LayoutRect>()+row.overrides.capacity()*size_of::<&semio_s_artifact_layout_layout_model::PageOverride>();if reserved.is_err()||out.progress.retained_capacity_bytes>g.maximum_capacity_bytes{return Err(fault().with_retained_progress(out.progress))}if let Some(group)=group{row.cached_layers=unsafe{loan(group.final_cached_layer_ids(row.base).map_err(|e|e.with_retained_progress(out.progress))?)}}self.sub=1;self.index=0},
 1=>{if self.index==frames{self.sub=3;self.index=0}else{let frame=match group{Some(group)=>group.frame(row.base,delta.ok_or_else(fault)?,self.index),None=>&row.base.frames[self.index]};row.frames.push(FrameRow::original(frame));if let Some(group)=group{if !group.final_frame_modifications().is_empty(){self.key=numeric_key(page,group.final_frame_origin(self.index));self.target=self.index;self.probe=start(self.key,self.map.initialized_slots());self.sub=2;}else{self.index+=1}}else{self.index+=1}}},
 2=>{let slots=self.map.slots();if slots.is_vacant(self.probe){self.map.insert_vacant(self.probe,self.key,self.target).map_err(|_|fault().with_retained_progress(out.progress))?;self.index+=1;self.sub=1}else{self.probe=(self.probe+1)&(slots.len()-1)}},
 3=>{if self.index==layers{self.sub=4;self.index=0}else{let layer=match group{Some(group)=>group.layer(row.base,delta.ok_or_else(fault)?,self.index),None=>&row.base.layers[self.index]};let objects=match group{Some(group)=>unsafe{loan(group.final_cached_objects(row.base,self.index).map_err(|e|e.with_retained_progress(out.progress))?)},None=>layer.object_ids.as_slice()};row.layers.push(LayerRow{id:&layer.id,objects});self.index+=1}},
 4=>{let n=group.map_or(row.base.guides.len(),|v|v.final_guide_count(row.base));if self.index==n{self.sub=5;self.index=0}else{let guide=match group{Some(group)=>group.final_guide(row.base,delta.ok_or_else(fault)?,self.index),None=>&row.base.guides[self.index]};row.guides.push(guide);self.index+=1}},
 5=>{let n=group.map_or(row.base.overrides.len(),|v|v.final_override_count(row.base));if self.index==n{self.sub=6;self.index=0}else{let value=match group{Some(group)=>group.final_override(row.base,delta.ok_or_else(fault)?,self.index),None=>&row.base.overrides[self.index]};row.overrides.push(value);self.index+=1}},
 6=>{let modifications=group.map_or(&[][..],|v|v.final_frame_modifications());if self.index==modifications.len(){self.sub=9}else if self.map.initialized_slots()==0{self.index+=1}else{self.key=numeric_key(page,modifications[self.index].target);self.probe=start(self.key,self.map.initialized_slots());self.sub=7}},
 7=>{let slots=self.map.slots();if let Some((key,target))=slots.get(self.probe){if *key==self.key{let group=group.ok_or_else(fault)?;let p=group.final_frame_patch(delta.ok_or_else(fault)?,group.final_frame_modifications()[self.index]);row.frames[*target].patch(p);self.index+=1;self.sub=6}else{self.probe=(self.probe+1)&(slots.len()-1)}}else{self.index+=1;self.sub=6}},
 9=>{self.page+=1;self.index=0;self.sub=0},_=>return Err(fault())}Ok(())}
 pub fn begin_close(&mut self){self.closing=true;self.validation.begin_close();if let Some(reader)=self.reader.as_mut(){reader.begin_close()}}
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.validation.terminal_is_empty(){return nested(self.validation.close_demand(body.saturating_sub(META))?)}if self.map.initialized_slots()>0||self.map.backing_bytes()>0{return Ok(RetirementDemand{copy_bytes:ScratchHashMap::<Key,usize>::slot_bytes()+META,release_bytes:if self.map.initialized_slots()==0{self.map.backing_bytes()}else{0},depth:1,..Default::default()})}if let Some(reader)=self.reader.as_ref(){if !reader.terminal_is_empty(){return nested(reader.close_demand(body.saturating_sub(META))?)}}Ok(fixed())}
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if self.terminal_is_empty(){return Ok(0)}
  let inner=body.saturating_sub(META);
  if !self.validation.terminal_is_empty(){return self.validation.close_work_demand(inner)?.checked_add(1).ok_or_else(fault)}
  if self.map.initialized_slots()==0&&self.map.backing_bytes()==0{
   if let Some(reader)=self.reader.as_ref().filter(|reader|!reader.terminal_is_empty()){
    return reader.close_work_demand(inner)?.checked_add(1).ok_or_else(fault)
   }
  }
  Ok(1)
 }
 pub fn close_step(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
  if !self.closing||recover||original.is_some(){return Err(fault().into())}
  if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
  let g=effect.grant();let d=self.close_demand(body)?;
  if !retained_clone_grant_admits(g,d)||effect.remaining_work_units()?<self.close_work_demand(body)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
  let before=effect.performed_work();
  let result=(||->Result<RetainedCloneStep,ValueError>{
   if !effect.performed(1)?{return Err(fault())}
   let inner=body.saturating_sub(META);
   if !self.validation.terminal_is_empty(){return self.validation.close_step(inner,&mut effect.nested(child(g))).map(|v|RetainedCloneStep::Progress(receipt(v.progress()))).map_err(refused)}
   let mut p=paid();
   if self.map.initialized_slots()>0||self.map.backing_bytes()>0{
    p.copied_bytes=d.copy_bytes;
    if self.map.pop_last_slot().is_none(){p.released_bytes=self.map.release_empty_backing()?}
    return Ok(RetainedCloneStep::Progress(p))
   }
   if let Some(reader)=self.reader.as_mut().filter(|reader|!reader.terminal_is_empty()){
    return reader.close_step(inner,&mut effect.nested(child(g))).map(|v|RetainedCloneStep::Progress(receipt(v.progress()))).map_err(refused)
   }
   self.reader.take();self.stamps=None;Ok(RetainedCloneStep::Complete(p))
  })();
  *work+=effect.performed_work().saturating_sub(before);
  Ok(result?)
 }
 pub fn terminal_is_empty(&self)->bool{self.validation.terminal_is_empty()&&self.map.initialized_slots()==0&&self.map.backing_bytes()==0&&self.reader.is_none()&&self.stamps.is_none()}
}
impl Drop for FinalGraphPreparation{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Final graph validation and original source custody require funded close")}}

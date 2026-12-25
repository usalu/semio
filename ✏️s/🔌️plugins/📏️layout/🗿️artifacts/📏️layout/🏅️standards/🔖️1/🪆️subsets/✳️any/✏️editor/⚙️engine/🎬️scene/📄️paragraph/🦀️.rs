//! 📄️ Immutable Layout stories share controlled Unicode/OpenType paragraph ownership across export and interactive surfaces.
use semio_framework_value::RetainedAllocationEffect as Effect;
use semio_framework_2d_text_font::work::slot;
use semio_s_artifact_layout_layout_model::{Frame,FrameBoundsPreview};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_framework_2d_text_font::{AdmittedFont,FontFaceAdmissionJob,FontOutlineLimits,StaticFontBytes,work::RetainedWorkLedger};
use semio_framework_2d_text_font_shape_unicode::{AdmittedUnicode,UnicodeDataAdmissionJob,UNICODE_BYTES};
use semio_framework_2d_text_font_shape_unicode::line_break::{AdmittedLineBreak,LineBreakDataAdmissionJob,LINE_BREAK_BYTES};
use semio_framework_2d_text_font_run::{FontRunSpan,paragraph::{FontParagraph,FontParagraphCursor,ParagraphAlignment,ParagraphIndent,ParagraphStyle}};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_2d_engine::PathSegment;
use semio_s_artifact_layout_card::synthesis::{weight_offsets,EMBOLDEN};
use super::text_flow::projection::{FlowProjection,FlowProjectionGrant,FlowProjectionStep};
use semio_framework_value_persistent::list::PagedList;
use super::text_flow::{TextFlowCursor,FlowBounds,FlowRegion,FlowFrame,FlowFrameSource,FlowStep};
use semio_framework_2d_text_font_run::paragraph::ParagraphRegion;
semio_framework_value::artifact_retire_leaf!(FlowRegion);
#[derive(semio_framework_value::RetireOwned)]
struct FlowPlan{head:usize,page:usize,target:Option<usize>,cursor:TextFlowCursor,regions:PagedList<FlowRegion,{usize::MAX}>,active:bool,overset:bool}
use super::text_fonts::{export_font_count,export_font_source};
#[derive(semio_framework_value::RetireOwned)]
enum TextSource{Story(usize),Link{index:usize,document:usize,pointer:usize,length:usize},Label(String),External{index:usize,pointer:usize,length:usize}}
#[derive(Clone,Copy)]
struct StyleRef{paragraph:Option<usize>,character:Option<usize>,weight:u32,italic:bool}
semio_framework_value::artifact_retire_leaf!(StyleRef);
pub use semio_s_artifact_layout_layout_model::{PAGE_COUNT,PAGE_NUMBER};
/// 📏️ Story bytes of one reserved page character.
const FIELD_BYTES:usize=3;
/// 📐️ The most digits one field resolves to.
const FIELD_DIGITS:usize=20;
/// 📦️ Story bytes one step copies into the resolved text.
const FIELD_COPY_BYTES:usize=4096;
/// 📐️ The most bytes one list marker resolves to: a number, the longest marker and the space behind it.
const MARKER_BYTES:usize=64;
/// 🔘️ The marker of a bulleted paragraph whose style names none.
const BULLET:&str="•";
/// 🔢️ The text behind the number of a numbered paragraph whose style names none.
const NUMBER_SUFFIX:&str=".";
/// ␠️ The unbreakable space between a list marker and its paragraph.
const MARKER_SPACE:&str="\u{a0}";
fn is_page_field(scalar:char)->bool{scalar==PAGE_NUMBER||scalar==PAGE_COUNT}
fn is_paragraph_break(scalar:char)->bool{matches!(scalar,'\n'|'\r'|'\u{85}'|'\u{2029}')}
/// 📐️ Whether a style sets its paragraphs apart or marks them as a list.
fn has_layout(style:&semio_s_artifact_layout_layout_model::ParagraphStyle)->bool{[style.space_before,style.space_after,style.first_line_indent,style.left_indent,style.right_indent].iter().any(|value|value.is_some_and(|value|value!=0.0))||style.list_kind.is_some()}
/// 🧱️ The paragraph style ruling the paragraph that starts at story byte `at`: that of the last run covering it, else the first.
pub fn paragraph_style_at<'a>(snapshot:&'a LayoutSnapshot,story:&semio_s_artifact_layout_layout_model::TextStory,at:usize)->Option<&'a semio_s_artifact_layout_layout_model::ParagraphStyle>{let(at,end)=(at as u64,story.content.len() as u64);let run=story.style_runs.iter().rev().find(|run|run.start<=at&&at<run.end||at==end&&run.start<at&&run.end==at);run.and_then(|run|run.paragraph_style_id.as_deref()).and_then(|id|snapshot.paragraph_styles.iter().find(|style|style.id==id)).or_else(||snapshot.paragraph_styles.first())}
/// ↔️ The alignment a style names.
fn paragraph_alignment(name:&str)->ParagraphAlignment{match name{"center"|"middle"=>ParagraphAlignment::Center,"right"=>ParagraphAlignment::Right,"justify"|"justified"=>ParagraphAlignment::Justify,_=>ParagraphAlignment::Left}}
/// 🔖️ One resolved insertion: the story bytes `story_at..story_at+story_len` it stands for, the bytes of the resolved text and the page whose number it shows. A list marker stands for no story bytes.
#[derive(Clone,Copy)]
struct PageMark{story_at:usize,story_len:usize,resolved_at:usize,len:usize,page:usize,count:bool}
semio_framework_value::artifact_retire_leaf!(PageMark);
/// 📄️ The text a story with page fields or lists is shaped from, and the box of each of its paragraphs. `text` and `marks` stay unused for a story without fields or lists, `indents` for one without paragraph layout.
#[derive(Default,semio_framework_value::RetireOwned)]
struct PageFields{ready:bool,relaid:bool,copying:bool,opened:bool,copied:usize,built:usize,number:usize,paragraphs:usize,fields:usize,text:Vec<u8>,marks:Vec<PageMark>,indents:Vec<ParagraphIndent>}
impl PageFields{
 /// 📍️ The byte of the resolved text at which the story byte `at` stands, before a marker that starts there.
 fn resolved(&self,at:usize)->usize{self.marks.iter().take_while(|mark|mark.story_at<at).fold(at,|at,mark|at+mark.len-mark.story_len)}
 /// ↩️ The story byte of a byte of the resolved text; one inside an insertion is its start, or with `end` the byte after it.
 fn story(&self,at:usize,end:bool)->usize{let mut story=at;for mark in self.marks.iter().take_while(|mark|mark.resolved_at<at){if at<mark.resolved_at+mark.len{return if end{mark.story_at+mark.story_len}else{mark.story_at};}story=story+mark.story_len-mark.len;}story}
 /// ➕️ Keeps a mark in the place the previous shaping pass gave it.
 fn mark(&mut self,mark:PageMark){match self.marks.get_mut(self.built){Some(held)=>*held=mark,None=>self.marks.push(mark)}self.built+=1;}
}
/// ↕️ Where the vertical alignment of the laid out glyphs stands.
#[derive(Default,semio_framework_value::RetireOwned)]
struct Alignment{done:bool,at:usize,region:Option<usize>,offset:f64}
#[derive(semio_framework_value::RetireOwned)]
struct TextPlan{base_span:FontRunSpan,base_color:[f32;4],base_italic:bool,base_metadata:StyleRef,base_ready:bool,style_count:usize,document:Option<usize>,flow:Option<FlowPlan>,height:Option<f64>,region_finished:bool,empty:bool,source:TextSource,spans:Vec<FontRunSpan>,colors:Vec<[f32;4]>,italics:Vec<bool>,metadata:Vec<StyleRef>,cursor:Option<FontParagraphCursor>,output:Option<FontParagraph>,style:ParagraphStyle,rotation:f32,center:[f32;2],style_at:usize,glyph_at:usize,lookup_at:usize,paragraph:Option<usize>,character:Option<usize>,lookup_phase:u8,fields:PageFields,align:Alignment}
#[derive(Clone,Copy)]
struct FlowRequest{target:usize,head:usize}
#[derive(Clone,Copy)]
struct FlowReplay{source:usize,glyph_at:usize,end:usize}
#[derive(Clone,Copy)]
struct FrameGlyphRange{source:Option<usize>,start:usize,end:usize}
semio_framework_value::artifact_retire_leaf!(FlowRequest,FlowReplay,FrameGlyphRange);
#[derive(semio_framework_value::RetireOwned)]
struct TextOwners{frames:PagedList<FrameGlyphRange,{usize::MAX}>,request:Option<FlowRequest>,replay:Option<FlowReplay>,line_job:LineBreakDataAdmissionJob<StaticFontBytes>,line:Option<AdmittedLineBreak<StaticFontBytes>>,unicode_job:UnicodeDataAdmissionJob<StaticFontBytes>,unicode:Option<AdmittedUnicode<StaticFontBytes>>,font_job:Option<FontFaceAdmissionJob<StaticFontBytes>>,font_jobs:PagedList<FontFaceAdmissionJob<StaticFontBytes>,{usize::MAX}>,fonts:Vec<AdmittedFont<StaticFontBytes>>,plans:PagedList<TextPlan,{usize::MAX}>,active:Option<TextPlan>}
/// 🔠️ Cluster source text remains borrowed from its immutable canonical document or retained label.
pub struct LayoutTextCluster<'a>{pub text:&'a str,pub range:std::ops::Range<usize>,pub first_glyph:bool}
/// 🎚️ Authored style metadata retains indices and lends family text without source-sized clones or searches.
pub struct LayoutGlyphStyle<'a>{pub family:&'a str,pub weight:u32,pub italic:bool}
#[derive(Clone,Copy)]
pub struct LayoutExternalTextStyle{pub paragraph:Option<usize>,pub weight:u32,pub leading:f64,pub tracking:f64}
#[derive(Clone,Copy)]
pub struct LayoutParagraphGlyph{pub source:usize,pub glyph:usize,pub color:[f32;4],pub italic:bool,pub rotation:f32,pub center:[f32;2]}
semio_framework_value::artifact_retire_leaf!(LayoutParagraphGlyph);
pub enum LayoutParagraphTurn{Pending,Glyph(LayoutParagraphGlyph),Complete}
/// 📍️ Where one published glyph stands in the shared layout: its line, its pen span on the baseline before the frame turn about `center`, and the story bytes it draws.
#[derive(Clone,Debug,PartialEq)]
pub struct LayoutGlyphPlace{pub line:usize,pub left:f64,pub baseline:f64,pub advance:f64,pub size:f64,pub range:std::ops::Range<usize>,pub rotation:f32,pub center:[f32;2]}
/// 📶️ The glyphs of one line gathered into the box that stands for it where text is too small to read.
#[derive(Clone,Copy)]
struct LineRun{row:LayoutParagraphGlyph,line:usize,left:f64,right:f64,baseline:f64,size:f64}
semio_framework_value::artifact_retire_leaf!(LineRun);
/// ▭️ The closed outline of the published line box.
#[derive(semio_framework_value::RetireOwned)]
struct BarPath{source:usize,glyph:usize,a:semio_framework_2d_engine::PathSegment,b:semio_framework_2d_engine::PathSegment,c:semio_framework_2d_engine::PathSegment,d:semio_framework_2d_engine::PathSegment,close:semio_framework_2d_engine::PathSegment}
/// 📊️ Line box publication of one addressed frame.
#[derive(Default,semio_framework_value::RetireOwned)]
struct LineBars{on:bool,done:bool,open:Option<LineRun>,path:Option<BarPath>}
#[derive(semio_framework_value::RetireOwned)]
pub struct LayoutParagraphState{owners:TextOwners,projection:FlowProjection,font_count:usize,font_at:usize,last:semio_framework_value::RetainedCloneProgress,work_demand:semio_framework_value::RetirementDemand,bars:LineBars}
/// 📦️ Immutable pinned records one admission step validates; a step is charged by the records it actually covers.
const ADMISSION_RECORDS_PER_STEP:usize=16384;
/// 🧮️ Pure paragraph micro-steps one funded turn runs before it yields its single retained item.
const PARAGRAPH_STEPS_PER_TURN:usize=2048;
/// 🅱️ The lightest weight a regular face is thickened for.
const BOLD_WEIGHT:u32=600;
/// 🖋️ Step `at` of a glyph's outline as painted: its `count` steps as drawn, repeated once per shifted copy when the authored weight asks for bold.
pub fn weighted_segment<'a>(count:usize,size:f64,weight:u32,at:usize,drawn:impl FnOnce(usize)->Option<&'a PathSegment>)->Option<PathSegment>{if count==0{return None;}let[x,y]=*weight_offsets(weight>=BOLD_WEIGHT).get(at/count)?;let map=|point:[f64;2]|[point[0]+x*EMBOLDEN*size,point[1]+y*EMBOLDEN*size];Some(match *drawn(at%count)?{PathSegment::Move{to}=>PathSegment::Move{to:map(to)},PathSegment::Line{to}=>PathSegment::Line{to:map(to)},PathSegment::Quad{ctrl,to}=>PathSegment::Quad{ctrl:map(ctrl),to:map(to)},PathSegment::Cubic{ctrl1,ctrl2,to}=>PathSegment::Cubic{ctrl1:map(ctrl1),ctrl2:map(ctrl2),to:map(to)},ref other=>other.clone()})}
fn face_index(family:&str,count:usize)->usize{let index=match family{"Anta"=>1,"Kelly Slab"=>2,"Share Tech Mono"=>3,_=>0};if index<count{index}else{0}}
impl LayoutParagraphState{
 pub fn new()->Self{let font_count=export_font_count();Self{owners:TextOwners{frames:PagedList::new(),request:None,replay:None,line_job:LineBreakDataAdmissionJob::new(StaticFontBytes(LINE_BREAK_BYTES),1000000),line:None,unicode_job:UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES),1000000),unicode:None,font_job:None,font_jobs:PagedList::new(),fonts:Vec::new(),plans:PagedList::new(),active:None},projection:FlowProjection::new(),font_count,font_at:0,last:Default::default(),work_demand:semio_framework_value::RetirementDemand{depth:1,..Default::default()},bars:LineBars::default()}}
 pub fn has_active(&self)->bool{self.owners.active.is_some()||self.owners.request.is_some()||self.owners.replay.is_some()}


 pub fn next_demand(&self)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(self.work_demand)}
 pub fn last_receipt(&self)->semio_framework_value::RetainedCloneProgress{self.last}
 pub fn flow_projection_last_receipt(&self)->semio_framework_value::RetainedCloneProgress{self.last}
 pub fn flow_projection_ready(&self)->bool{self.projection.ready()&&self.owners.frames.len()==self.projection.len()}
 pub fn flow_projection_demand(&self,snapshot:&LayoutSnapshot)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};if !self.projection.ready(){return self.projection.next_advance_demand(snapshot).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"layout flow projection demand failed"));}self.projection.source_view(snapshot).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"layout flow projection source changed"))?;if self.owners.frames.len()==self.projection.len(){return Ok(RetirementDemand{depth:1,..Default::default()});}if self.owners.frames.has_reserved_slot(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<FrameGlyphRange>(),depth:1,..Default::default()});}let limit=self.projection.len();Ok(RetirementDemand{copy_bytes:self.owners.frames.next_capacity_copy_byte_demand(limit)?,capacity_bytes:self.owners.frames.next_capacity_allocation_bytes(limit)?.unwrap_or(0),depth:self.owners.frames.next_capacity_depth_demand(limit)?,..Default::default()})}
 pub fn prepare_flow_projection(&mut self,snapshot:&LayoutSnapshot,effect:&mut Effect<'_>)->Result<semio_framework_value::retained_clone::RetainedCloneProgress,semio_framework_value::ValueError>{use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};self.last=Default::default();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth<1{return Ok(Default::default());}if !self.projection.ready(){let result=self.projection.advance(snapshot,FlowProjectionGrant{maximum_source_items:1,maximum_copy_bytes:grant.maximum_copy_bytes,maximum_capacity_bytes:grant.maximum_capacity_bytes,maximum_depth:grant.maximum_depth},effect);let receipt=self.projection.last_receipt();self.last=RetainedCloneProgress{copied_items:receipt.source_items,copied_bytes:receipt.copied_bytes,retained_capacity_bytes:receipt.allocated_bytes,released_bytes:receipt.released_bytes};let step=result.map_err(|code|ValueError::literal(ValueRefusalKind::InvalidValue,code))?;if step==FlowProjectionStep::Cancelled{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"layout flow projection cancelled"));}return Ok(self.last);}self.projection.source_view(snapshot).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"layout flow projection source changed"))?;if self.owners.frames.len()==self.projection.len(){return Ok(Default::default());}if !self.owners.frames.has_reserved_slot(){let result=self.owners.frames.reserve_capacity_one_funded(self.projection.len(),effect);crate::metadata_index::post_reservation(result.result,&mut self.last)?;return Ok(self.last);}let bytes=std::mem::size_of::<FrameGlyphRange>();if grant.maximum_copy_bytes<bytes||grant.maximum_depth<1{return Ok(Default::default());}self.owners.frames.push_reserved(FrameGlyphRange{source:None,start:0,end:0}).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"layout frame glyph range reservation failed"))?;self.last=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};Ok(self.last)}
 pub fn begin_addressed_frame(&mut self,snapshot:&LayoutSnapshot,page:usize,parent:bool,frame:usize,bars:bool)->Result<(),&'static str>{if self.has_active(){return Err("layout-paragraph-source-active".into());}if !self.flow_projection_ready(){return Err("layout-paragraph-projection-not-ready".into());}self.projection.source_view(snapshot).map_err(|code|code)?;let target=self.projection.ordinal(page,parent,frame).ok_or("layout-paragraph-frame-address")?;let head=self.projection.address(snapshot,target).map_err(|code|code)?.ok_or("layout-paragraph-frame-address")?.head;self.owners.request=Some(FlowRequest{target,head});self.bars=LineBars{on:bars,..LineBars::default()};Ok(())}

 fn request_one(&mut self,snapshot:&LayoutSnapshot)->Result<(),&'static str>{let request=self.owners.request.take().ok_or("layout-paragraph-flow-request")?;if let Some(source)=self.owners.frames.get(request.head).ok_or("layout-paragraph-flow-head")?.source{let range=*self.owners.frames.get(request.target).ok_or("layout-paragraph-flow-target")?;self.owners.replay=Some(FlowReplay{source,glyph_at:range.start,end:range.end});return Ok(());}let address=self.projection.address(snapshot,request.head).map_err(|code|code)?.ok_or("layout-paragraph-flow-address")?;self.begin_story_flow(snapshot,address.story_index,request.head)?;let flow=self.owners.active.as_mut().unwrap().flow.as_mut().unwrap();(flow.target,flow.page)=(Some(request.target),address.page_index);self.owners.frames.get_mut(request.head).ok_or("layout-paragraph-flow-head")?.source=Some(self.owners.plans.len());Ok(())}
 fn replay_one(&mut self)->Result<LayoutParagraphTurn,&'static str>{let replay=self.owners.replay.as_mut().ok_or("layout-paragraph-flow-replay")?;if replay.glyph_at==replay.end{self.owners.replay=None;return Ok(LayoutParagraphTurn::Complete);}let plan=self.owners.plans.get(replay.source).ok_or("layout-paragraph-flow-plan")?;let glyph=replay.glyph_at;replay.glyph_at+=1;Ok(LayoutParagraphTurn::Glyph(Self::glyph_turn(plan,replay.source,glyph)?))}
 fn plan_region(plan:&TextPlan,glyph:usize)->Result<Option<FlowRegion>,&'static str>{let Some(flow)=plan.flow.as_ref()else{return Ok(None);};let record=plan.output.as_ref().and_then(|output|output.glyphs.get(glyph)).ok_or("layout-paragraph-glyph-missing")?;let placement=plan.cursor.as_ref().ok_or("layout-paragraph-cursor-missing")?.line_placement(record.line)?;Ok(Some(*flow.regions.get(placement.region).ok_or("layout-paragraph-region-missing")?))}
 fn glyph_turn(plan:&TextPlan,source:usize,glyph:usize)->Result<LayoutParagraphGlyph,&'static str>{let record=plan.output.as_ref().and_then(|paragraph|paragraph.glyphs.get(glyph)).ok_or("layout-paragraph-glyph-missing")?;let region=Self::plan_region(plan,glyph)?;Ok(LayoutParagraphGlyph{source,glyph,color:record.style.map_or([0.0,0.0,0.0,1.0],|id|plan.colors[id]),italic:record.style.is_some_and(|id|plan.italics[id]),rotation:region.map_or(plan.rotation,|region|region.rotation as f32),center:region.map_or(plan.center,|region|[region.center[0]as f32,region.center[1]as f32])})}

 pub fn begin_frame(&mut self,snapshot:&LayoutSnapshot,frame:&Frame)->Result<(),&'static str>{if self.has_active(){return Err("layout-export-text-plan-active".into());}let Frame::Text{bounds,story_id,inset,..}=frame else{return Err("layout-export-text-frame-required".into());};let story=snapshot.stories.iter().position(|story|story.id==*story_id).ok_or("layout-export-story-missing")?;self.begin_story_frame(snapshot,frame,story)}
 pub fn begin_story_frame(&mut self,snapshot:&LayoutSnapshot,frame:&Frame,story:usize)->Result<(),&'static str>{let Frame::Text{bounds,inset,..}=frame else{return Err("layout-text-frame-required".into());};let x=inset.x.max(0.0);let y=inset.y.max(0.0);let width=(bounds.width.min(inset.x+inset.width)-x).max(0.0);self.begin_story_box(snapshot,story,[bounds.x+x,bounds.y+y],width,bounds.rotation as f32,[(bounds.x+bounds.width*0.5)as f32,(bounds.y+bounds.height*0.5)as f32])}
 pub fn begin_story_box(&mut self,snapshot:&LayoutSnapshot,story:usize,origin:[f64;2],width:f64,rotation:f32,center:[f32;2])->Result<(),&'static str>{if self.has_active()||story>=snapshot.stories.len(){return Err("layout-paragraph-source-invalid".into());}let paragraph=paragraph_style_at(snapshot,&snapshot.stories[story],0);let paragraph_index=paragraph.and_then(|style|snapshot.paragraph_styles.iter().position(|other|other.id==style.id));let size=paragraph.map_or(12.0,|p|p.font_size);let line_height=paragraph.map_or(14.4,|p|p.leading);let tracking=paragraph.map_or(0.0,|p|p.tracking);let alignment=paragraph_alignment(paragraph.map_or("left",|p|p.alignment.as_str()));let count=snapshot.stories[story].style_runs.len().checked_add(1).ok_or("layout-paragraph-style-count")?;self.owners.active=Some(TextPlan{base_span:FontRunSpan{start:0,end:snapshot.stories[story].content.len(),size,tracking,face:face_index(paragraph.map_or("Layout Sans",|p|p.font_family.as_str()),self.font_count)},base_color:[0.0,0.0,0.0,1.0],base_italic:false,base_metadata:StyleRef{paragraph:paragraph_index,character:None,weight:paragraph.map_or(400,|style|style.font_weight),italic:false},base_ready:false,style_count:count,document:Some(snapshot as*const LayoutSnapshot as usize),flow:None,height:None,region_finished:false,empty:width<=0.0,source:TextSource::Story(story),spans:Vec::new(),colors:Vec::new(),italics:Vec::new(),metadata:Vec::new(),cursor:None,output:None,style:ParagraphStyle{width:width.max(1.0),origin,size,line_height,tracking,alignment},rotation,center,style_at:0,glyph_at:0,lookup_at:0,paragraph:None,character:None,lookup_phase:0,fields:PageFields::default(),align:Alignment::default()});Ok(())}
 fn initialize(plan:&mut TextPlan,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<bool,&'static str>{if plan.base_ready{return Ok(true);}if !work.contiguous(&mut plan.spans,plan.style_count,effect.actual())?||!work.contiguous(&mut plan.colors,plan.style_count,effect.actual())?||!work.contiguous(&mut plan.italics,plan.style_count,effect.actual())?||!work.contiguous(&mut plan.metadata,plan.style_count,effect.actual())?{return Ok(false);}if !work.vec_slot(&mut plan.spans)?||!work.vec_slot(&mut plan.colors)?||!work.vec_slot(&mut plan.italics)?||!work.vec_slot(&mut plan.metadata)?{return Ok(false);}work.vec_push(&mut plan.spans,plan.base_span).map_err(|_|"layout-paragraph-base-span-copy")?;work.vec_push(&mut plan.colors,plan.base_color).map_err(|_|"layout-paragraph-base-color-copy")?;work.vec_push(&mut plan.italics,plan.base_italic).map_err(|_|"layout-paragraph-base-italic-copy")?;work.vec_push(&mut plan.metadata,plan.base_metadata).map_err(|_|"layout-paragraph-base-style-copy")?;plan.base_ready=true;Ok(true)}
 /// 🔖️ Builds, a paragraph or a slice at a time, the text a story with page fields or lists is shaped from and the boxes of its
 /// paragraphs; `true` once they stand or none are needed.
 fn resolve_fields(plan:&mut TextPlan,snapshot:&LayoutSnapshot,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<bool,&'static str>{
     if plan.fields.ready{return Ok(true);}
     let(Some(page),TextSource::Story(index))=(plan.flow.as_ref().map(|flow|flow.page),&plan.source)else{plan.fields.ready=true;return Ok(true);};
     let story=&snapshot.stories[*index];
     let content=story.content.as_str();
     let styled=snapshot.paragraph_styles.iter().any(has_layout)||story.style_runs.iter().any(|run|run.paragraph_style_id!=story.style_runs[0].paragraph_style_id);
     let fields=&mut plan.fields;
     if !fields.copying{
         if fields.paragraphs==0{
             fields.fields=content.chars().filter(|scalar|is_page_field(*scalar)).count();
             fields.paragraphs=1+content.char_indices().filter(|(at,scalar)|is_paragraph_break(*scalar)&&!(*scalar=='\r'&&content.as_bytes().get(at+1)==Some(&b'\n'))).count();
             if !styled&&fields.fields==0{fields.ready=true;return Ok(true);}
             return Ok(false);
         }
         let listed=if styled{fields.paragraphs}else{0};
         let marks=(fields.fields+listed).max(fields.marks.len());
         if styled&&fields.indents.capacity()==0&&!work.contiguous(&mut fields.indents,fields.paragraphs,effect.actual())?{return Ok(false);}
         if marks>0&&fields.marks.capacity()==0&&!work.contiguous(&mut fields.marks,marks,effect.actual())?{return Ok(false);}
         if fields.text.capacity()==0&&!work.contiguous(&mut fields.text,(content.len()+fields.fields*FIELD_DIGITS+listed*MARKER_BYTES).max(1),effect.actual())?{return Ok(false);}
         fields.copying=true;
         return Ok(false);
     }
     if !fields.opened&&styled{
         let style=paragraph_style_at(snapshot,story,fields.copied);
         let value=|pick:fn(&semio_s_artifact_layout_layout_model::ParagraphStyle)->Option<f64>|style.and_then(pick).unwrap_or(0.0);
         let indent=ParagraphIndent{first:value(|style|style.first_line_indent),left:value(|style|style.left_indent),right:value(|style|style.right_indent),before:value(|style|style.space_before),after:value(|style|style.space_after),line_height:style.map_or(0.0,|style|style.leading),alignment:style.map(|style|paragraph_alignment(&style.alignment))};
         let kind=style.and_then(|style|style.list_kind.as_deref());
         let mut marker=[0u8;MARKER_BYTES];
         let mut len=0;
         let mut push=|bytes:&[u8]|{let end=(len+bytes.len()).min(MARKER_BYTES);marker[len..end].copy_from_slice(&bytes[..end-len]);len=end;};
         let number=if kind==Some("number"){fields.number+1}else{0};
         if let Some(kind)=kind{
             let suffix=style.and_then(|style|style.list_marker.as_deref());
             if kind=="number"{
                 let mut value=number;
                 let mut digits=[0u8;FIELD_DIGITS];
                 let mut at=FIELD_DIGITS;
                 loop{at-=1;digits[at]=b'0'+(value%10)as u8;value/=10;if value==0{break;}}
                 push(&digits[at..]);
                 push(suffix.unwrap_or(NUMBER_SUFFIX).as_bytes());
             }else{push(suffix.unwrap_or(BULLET).as_bytes());}
             push(MARKER_SPACE.as_bytes());
         }
         if !work.copy_bytes(len+std::mem::size_of::<ParagraphIndent>()){return Ok(false);}
         fields.indents.push(indent);
         fields.number=number;
         if len>0{
             fields.mark(PageMark{story_at:fields.copied,story_len:0,resolved_at:fields.text.len(),len,page,count:false});
             fields.text.extend_from_slice(&marker[..len]);
         }
         fields.opened=true;
         return Ok(false);
     }
     let rest=&content[fields.copied..];
     let stop=rest.char_indices().take_while(|(at,_)|*at<FIELD_COPY_BYTES).find(|(_,scalar)|is_page_field(*scalar)||is_paragraph_break(*scalar));
     let mut len=match stop{
         Some((at,scalar))if is_page_field(scalar)=>at,
         Some((at,scalar))=>at+if scalar=='\r'&&rest.as_bytes().get(at+1)==Some(&b'\n'){2}else{scalar.len_utf8()},
         None=>rest.len().min(FIELD_COPY_BYTES),
     };
     while !rest.is_char_boundary(len){len-=1;}
     if len>0{
         if work.copy_bytes(len){
             fields.text.extend_from_slice(&rest.as_bytes()[..len]);
             fields.copied+=len;
             if stop.is_some_and(|(_,scalar)|is_paragraph_break(scalar)){fields.opened=false;}
         }
         return Ok(false);
     }
     let Some(scalar)=rest.chars().next()else{
         if fields.marks.is_empty(){fields.text.clear();}else{plan.base_span.end=fields.text.len();}
         fields.ready=true;
         return Ok(true);
     };
     let count=scalar==PAGE_COUNT;
     let shown=fields.marks.get(fields.built).map_or(page,|mark|mark.page);
     let mut value=if count{snapshot.pages.len()}else{shown+1};
     let mut digits=[0u8;FIELD_DIGITS];
     let mut at=FIELD_DIGITS;
     loop{at-=1;digits[at]=b'0'+(value%10)as u8;value/=10;if value==0{break;}}
     if !work.copy_bytes(FIELD_DIGITS-at){return Ok(false);}
     fields.mark(PageMark{story_at:fields.copied,story_len:FIELD_BYTES,resolved_at:fields.text.len(),len:FIELD_DIGITS-at,page:shown,count});
     fields.text.extend_from_slice(&digits[at..]);
     fields.copied+=FIELD_BYTES;
     Ok(false)
 }
 /// ↕️ Moves the glyphs of a centred or bottom aligned frame down before the first one is published, one glyph a step. A
 /// column that text wraps around stays at the top. `true` while that takes the turn.
 fn align_one(&mut self,snapshot:&LayoutSnapshot,work:&mut RetainedWorkLedger)->Result<bool,&'static str>{
     let Some(plan)=self.owners.active.as_mut()else{return Ok(false);};
     if plan.align.done||plan.glyph_at!=0||plan.output.is_none(){return Ok(false);}
     let(Some(flow),Some(cursor))=(plan.flow.as_ref(),plan.cursor.as_ref())else{plan.align.done=true;return Ok(false);};
     if plan.align.at==0&&plan.align.region.is_none(){
         let aligned=snapshot.pages.iter().flat_map(|page|&page.frames).chain(snapshot.parent_pages.iter().flat_map(|page|&page.frames)).any(|frame|matches!(frame,Frame::Text{vertical_align:Some(align),..}if align!="top"));
         if !aligned{plan.align.done=true;return Ok(false);}
     }
     let line_height=plan.style.line_height;
     let Some(output)=plan.output.as_mut()else{return Ok(false);};
     let Some(record)=output.glyphs.get(plan.align.at)else{plan.align.done=true;return Ok(false);};
     let(line,first,count)=(record.line,record.segment_start,record.segment_count);
     let ordinal=cursor.line_placement(line)?.region;
     if plan.align.region!=Some(ordinal){
         let region=*flow.regions.get(ordinal).ok_or("layout-paragraph-region-missing")?;
         let page=snapshot.pages.get(region.page_index).ok_or("layout-paragraph-flow-address")?;
         let frames=if region.parent{page.parent_page_id.as_ref().and_then(|id|snapshot.parent_pages.iter().find(|parent|parent.id==*id)).map_or(&[][..],|parent|parent.frames.as_slice())}else{page.frames.as_slice()};
         let share=match frames.get(region.frame_index){Some(Frame::Text{vertical_align:Some(align),..})=>match align.as_str(){"center"=>0.5,"bottom"=>1.0,_=>0.0},_=>0.0};
         let column=|other:usize|flow.regions.get(other).is_some_and(|other|other.frame==region.frame&&other.column==region.column);
         let whole=!(ordinal>0&&column(ordinal-1))&&!column(ordinal+1);
         let mut used=0.0f64;
         if share>0.0&&whole{
             for at in 0..output.lines.len(){
                 let placement=cursor.line_placement(at)?;
                 if placement.region==ordinal{used=used.max(placement.origin[1]-region.rect.y+placement.row as f64*line_height+placement.height);}
             }
         }
         (plan.align.region,plan.align.offset)=(Some(ordinal),if share>0.0&&whole{share*(region.rect.height-used).max(0.0)}else{0.0});
     }
     let offset=plan.align.offset;
     if offset!=0.0{
         if !work.copy_bytes(std::mem::size_of::<f64>()*(1+count*6)){return Ok(true);}
         output.glyphs.get_mut(plan.align.at).ok_or("layout-paragraph-glyph-missing")?.origin[1]+=offset;
         let lower=|point:&mut [f64;2]|point[1]+=offset;
         for at in first..first+count{
             match output.segments.get_mut(at).ok_or("layout-paragraph-segment-missing")?{
                 PathSegment::Move{to}|PathSegment::Line{to}=>lower(to),
                 PathSegment::Quad{ctrl,to}=>{lower(ctrl);lower(to);}
                 PathSegment::Cubic{ctrl1,ctrl2,to}=>{lower(ctrl1);lower(ctrl2);lower(to);}
                 _=>{}
             }
         }
     }
     plan.align.at+=1;
     Ok(true)
 }
 /// 🔁️ A thread may carry a page number onto another page than the one it was shaped for: before the first glyph is published,
 /// such a story is laid out once more with the pages its numbers landed on. `true` while that takes the turn.
 fn relay_fields(&mut self,snapshot:&LayoutSnapshot,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<bool,&'static str>{
     let Some(plan)=self.owners.active.as_mut()else{return Ok(false);};
     if plan.fields.relaid||plan.fields.marks.is_empty()||plan.glyph_at!=0||plan.output.is_none(){return Ok(false);}
     let mut moved=false;
     for at in 0..plan.fields.marks.len(){
         let mark=plan.fields.marks[at];
         let Some(output)=plan.output.as_ref()else{return Ok(false);};
         let Some(glyph)=(0..output.glyphs.len()).find(|glyph|output.glyphs.get(*glyph).is_some_and(|record|record.source_at==mark.resolved_at))else{continue;};
         let Some(region)=Self::plan_region(plan,glyph)?else{continue;};
         if !mark.count&&mark.story_len>0&&region.page_index!=mark.page{plan.fields.marks[at].page=region.page_index;moved=true;}
     }
     if !moved{plan.fields.relaid=true;return Ok(false);}
     if !slot(work,&mut self.owners.plans,effect)?{return Ok(true);}
     let mut old=self.owners.active.take().ok_or("layout-paragraph-flow-plan")?;
     let marks=std::mem::take(&mut old.fields.marks);
     let(TextSource::Story(story),Some(flow))=(&old.source,old.flow.as_ref())else{return Err("layout-paragraph-flow-plan");};
     let(story,head,page,target)=(*story,flow.head,flow.page,flow.target);
     work.push(&mut self.owners.plans,old).map_err(|_|"layout-paragraph-relay-reservation")?;
     self.begin_story_flow(snapshot,story,head)?;
     let plan=self.owners.active.as_mut().ok_or("layout-paragraph-flow-plan")?;
     (plan.fields.marks,plan.fields.relaid)=(marks,true);
     if let Some(flow)=plan.flow.as_mut(){(flow.page,flow.target)=(page,target);}
     self.owners.frames.get_mut(head).ok_or("layout-paragraph-flow-head")?.source=Some(self.owners.plans.len());
     Ok(true)
 }
 fn admission_batch(
     work: &mut RetainedWorkLedger,
     effect: &mut Effect<'_>,
     mut step: impl FnMut(&mut RetainedWorkLedger, &mut Effect<'_>, usize) -> Result<bool, &'static str>,
 ) -> Result<bool, &'static str> {
     let remaining = work.remaining().maximum_items;
     let units = effect.remaining_work_units().map_err(|_| "layout-paragraph-work-authority")?;
     if remaining == 0 || units == 0 {
         return Ok(false);
     }
     let grant = units.min(ADMISSION_RECORDS_PER_STEP as u64) as usize;
     if !effect.performed(grant as u64).map_err(|_| "layout-paragraph-work-authority")? {
         return Ok(false);
     }
     let done = step(work, effect, grant)?;
     if work.blocked() {
         return Ok(false);
     }
     if remaining > 1 {
         work.note_source(true);
     }
     Ok(done)
 }
 fn ready_one(
     owners: &mut TextOwners,
     font_count: usize,
     font_at: &mut usize,
     work: &mut RetainedWorkLedger,
     effect: &mut Effect<'_>,
 ) -> Result<bool, &'static str> {
     if owners.line.is_none() {
         if Self::admission_batch(work, effect, |work, effect, grant| Ok(owners.line_job.advance(grant, work, effect)?.done))? {
             owners.line = Some(owners.line_job.take_result()?);
         }
         return Ok(false);
     }
     if owners.unicode.is_none() {
         if Self::admission_batch(work, effect, |work, effect, grant| Ok(owners.unicode_job.advance(grant, work, effect)?.done))? {
             owners.unicode = Some(owners.unicode_job.take_result()?);
         }
         return Ok(false);
     }
     if *font_at == font_count {
         return Ok(true);
     }
     if owners.font_job.is_none() {
         let source = export_font_source(*font_at).ok_or("layout-export-font-source-missing")?;
         owners.font_job = Some(FontFaceAdmissionJob::new(StaticFontBytes(source), FontOutlineLimits::default()));
         return Ok(false);
     }
     if owners.font_job.as_ref().unwrap().result().is_err() {
         Self::admission_batch(work, effect, |work, _, grant| Ok(owners.font_job.as_mut().unwrap().advance(grant, work)?.done))?;
         return Ok(false);
     }
     if !slot(work, &mut owners.font_jobs, effect)? {
         return Ok(false);
     }
     if !work.contiguous(&mut owners.fonts, font_count, effect.actual())? || !work.vec_slot(&mut owners.fonts)? {
         return Ok(false);
     }
     work.vec_push(&mut owners.fonts, owners.font_job.as_mut().unwrap().take_result()?)
         .map_err(|_| "layout-paragraph-font-copy-authority")?;
     let value = owners.font_job.take().unwrap();
     work.push(&mut owners.font_jobs, value).map_err(|_| "layout-export-font-child-reservation")?;
     *font_at += 1;
     Ok(false)
 }
 pub fn begin_label(&mut self,content:String,x:f32,y:f32,size:f32,color:[f32;4],rotation:f32,center:[f32;2],width:f64)->Result<(),(&'static str,String)>{if self.has_active(){return Err(("layout-paragraph-source-active",content));}let end=content.len();self.owners.active=Some(TextPlan{base_span:FontRunSpan{start:0,end,size:f64::from(size),tracking:0.0,face:0},base_color:color,base_italic:false,base_metadata:StyleRef{paragraph:None,character:None,weight:400,italic:false},base_ready:false,style_count:1,document:None,flow:None,height:None,region_finished:false,empty:false,source:TextSource::Label(content),spans:Vec::new(),colors:Vec::new(),italics:Vec::new(),metadata:Vec::new(),cursor:None,output:None,style:ParagraphStyle{width,origin:[f64::from(x),f64::from(y)],size:f64::from(size),line_height:f64::from(size)*1.2,tracking:0.0,alignment:ParagraphAlignment::Left},rotation,center,style_at:0,glyph_at:0,lookup_at:0,paragraph:None,character:None,lookup_phase:0,fields:PageFields::default(),align:Alignment::default()});Ok(())}
 pub fn begin_story_flow(&mut self,snapshot:&LayoutSnapshot,story:usize,head:usize)->Result<(),&'static str>{self.begin_story_box(snapshot,story,[0.0,0.0],1.0,0.0,[0.0,0.0])?;self.owners.active.as_mut().unwrap().flow=Some(FlowPlan{head,page:0,target:None,cursor:TextFlowCursor::new(head,0).map_err(|code|code)?,regions:PagedList::new(),active:false,overset:false});Ok(())}
 fn advance_flow_in<S:FlowFrameSource+?Sized>(&mut self,snapshot:&LayoutSnapshot,frames:&S,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{self.advance_source(snapshot,None,Some(frames),work,effect)}
 pub fn begin_link_label(&mut self,snapshot:&LayoutSnapshot,index:usize,bounds:&semio_s_artifact_layout_layout_model::LayoutBounds)->Result<(),&'static str>{if self.has_active(){return Err("layout-paragraph-source-active".into());}let link=snapshot.links.get(index).ok_or("layout-paragraph-link-missing")?;let width=(bounds.width-8.0).max(0.0);let height=(bounds.height-8.0).max(0.0);self.begin_label(String::new(),(bounds.x+4.0)as f32,(bounds.y+4.0)as f32,11.0,[0.0,0.0,0.0,1.0],bounds.rotation as f32,[(bounds.x+bounds.width*0.5)as f32,(bounds.y+bounds.height*0.5)as f32],width.max(1.0)).map_err(|(code,_)|code)?;let plan=self.owners.active.as_mut().unwrap();plan.document=Some(snapshot as*const LayoutSnapshot as usize);plan.source=TextSource::Link{index,document:snapshot as*const LayoutSnapshot as usize,pointer:link.artifact_kind.as_ptr()as usize,length:link.artifact_kind.len()};plan.base_span.end=link.artifact_kind.len();plan.height=Some(height);plan.empty=width<=0.0||height<=0.0||link.artifact_kind.is_empty();Ok(())}
 pub fn begin_external_styled_label(&mut self,snapshot:&LayoutSnapshot,index:usize,content:&str,origin:[f64;2],size:f64,color:[f32;4],width:f64,style:LayoutExternalTextStyle)->Result<(),&'static str>{let paragraph=style.paragraph.map(|at|snapshot.paragraph_styles.get(at).ok_or("layout-external-paragraph-style-missing")).transpose()?;if !style.leading.is_finite()||style.leading<=0.0||!style.tracking.is_finite(){return Err("layout-external-style-invalid".into());}self.begin_external_label(index,content,origin,size,color,width)?;let plan=self.owners.active.as_mut().unwrap();plan.document=Some(snapshot as*const LayoutSnapshot as usize);plan.style.line_height=style.leading;plan.style.tracking=style.tracking;plan.base_span.tracking=style.tracking;plan.base_span.face=face_index(paragraph.map_or("Layout Sans",|paragraph|paragraph.font_family.as_str()),self.font_count);plan.base_metadata=StyleRef{paragraph:style.paragraph,character:None,weight:style.weight,italic:false};Ok(())}
 pub fn begin_external_label(&mut self,index:usize,content:&str,origin:[f64;2],size:f64,color:[f32;4],width:f64)->Result<(),&'static str>{if self.has_active(){return Err("layout-paragraph-source-active".into());}self.begin_label(String::new(),origin[0]as f32,origin[1]as f32,size as f32,color,0.0,[0.0,0.0],width).map_err(|(code,_)|code)?;let plan=self.owners.active.as_mut().unwrap();plan.source=TextSource::External{index,pointer:content.as_ptr()as usize,length:content.len()};plan.base_span.end=content.len();Ok(())}
 pub fn advance_one_funded(&mut self,snapshot:&LayoutSnapshot,preview:Option<&FrameBoundsPreview>,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{if self.bars.done{if !effect.performed(1)?{return Ok(LayoutParagraphTurn::Pending);}self.bars.done=false;self.last=semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()};return Ok(LayoutParagraphTurn::Complete);}let turn=self.advance_one_with_preview(snapshot,preview,&mut RetainedWorkLedger::new(effect.grant()),effect)?;if !self.bars.on{return Ok(turn);}self.line_bar(turn).map_err(|code|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,code).with_retained_progress(self.last))}
 fn line_bar(&mut self,turn:LayoutParagraphTurn)->Result<LayoutParagraphTurn,&'static str>{Ok(match turn{LayoutParagraphTurn::Pending=>LayoutParagraphTurn::Pending,LayoutParagraphTurn::Glyph(row)=>{let record=*self.glyph(row.source,row.glyph)?;let next=LineRun{row,line:record.line,left:record.origin[0],right:record.origin[0]+record.advance,baseline:record.origin[1],size:record.size};match self.bars.open{Some(mut open)if open.row.source==row.source&&open.line==record.line&&open.row.rotation==row.rotation&&open.row.center==row.center=>{open.left=open.left.min(next.left);open.right=open.right.max(next.right);open.size=open.size.max(next.size);self.bars.open=Some(open);LayoutParagraphTurn::Pending},previous=>{self.bars.open=Some(next);previous.map_or(LayoutParagraphTurn::Pending,|run|self.publish_bar(run))}}},LayoutParagraphTurn::Complete=>match self.bars.open.take(){Some(run)=>{self.bars.done=true;self.publish_bar(run)},None=>LayoutParagraphTurn::Complete}})}
 fn publish_bar(&mut self,run:LineRun)->LayoutParagraphTurn{use semio_framework_2d_engine::PathSegment::{Close,Line,Move};let[top,bottom]=[run.baseline-run.size*0.62,run.baseline-run.size*0.12];self.bars.path=Some(BarPath{source:run.row.source,glyph:run.row.glyph,a:Move{to:[run.left,top]},b:Line{to:[run.right,top]},c:Line{to:[run.right,bottom]},d:Line{to:[run.left,bottom]},close:Close});let mut row=run.row;row.color[3]*=0.45;row.italic=false;LayoutParagraphTurn::Glyph(row)}
 pub fn advance_one_in(&mut self,snapshot:&LayoutSnapshot,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{self.advance_one_with_preview(snapshot,None,work,effect)}
 fn advance_one_with_preview(&mut self,snapshot:&LayoutSnapshot,preview:Option<&FrameBoundsPreview>,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{let entered=work.enter();let result=if entered.is_some(){self.advance_one_batch(snapshot,preview,work,effect)}else{Ok(LayoutParagraphTurn::Pending)};if entered.is_some(){if !work.blocked(){work.note_source(entered==Some(true));}work.exit();}self.last=work.receipt();self.work_demand=work.next_demand();result.map_err(|code|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,code).with_retained_progress(self.last))}
 fn advance_one_batch(&mut self,snapshot:&LayoutSnapshot,preview:Option<&FrameBoundsPreview>,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{let mut steps=0;loop{if effect.remaining_work_units().map_err(|_|"layout-paragraph-work-authority")?==0{return Ok(LayoutParagraphTurn::Pending);}let before=effect.performed_work();let turn=self.advance_one_parts(snapshot,preview,work,effect);if effect.performed_work()==before&&!effect.performed(1).map_err(|_|"layout-paragraph-work-authority")?{return Err("layout-paragraph-work-authority");}steps+=1;match turn{Ok(LayoutParagraphTurn::Pending)if !work.blocked()&&steps<PARAGRAPH_STEPS_PER_TURN=>{},turn=>return turn}}}
 pub fn advance_external_funded(&mut self,snapshot:&LayoutSnapshot,index:usize,content:&str,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{let mut work=RetainedWorkLedger::new(effect.grant());let entered=work.enter();let result=if entered.is_some(){self.advance_external_in(snapshot,index,content,&mut work,effect)}else{Ok(LayoutParagraphTurn::Pending)};if entered.is_some(){if !work.blocked(){work.note_source(entered==Some(true));}work.exit();}self.last=work.receipt();self.work_demand=work.next_demand();result.map_err(|code|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,code).with_retained_progress(self.last))}
 pub fn advance_flow_funded<S:FlowFrameSource+?Sized>(&mut self,snapshot:&LayoutSnapshot,frames:&S,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,semio_framework_value::ValueError>{let mut work=RetainedWorkLedger::new(effect.grant());let entered=work.enter();let result=if entered.is_some(){self.advance_flow_in(snapshot,frames,&mut work,effect)}else{Ok(LayoutParagraphTurn::Pending)};if entered.is_some(){if !work.blocked(){work.note_source(entered==Some(true));}work.exit();}self.last=work.receipt();self.work_demand=work.next_demand();result.map_err(|code|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,code).with_retained_progress(self.last))}
 fn advance_one_parts(&mut self,snapshot:&LayoutSnapshot,preview:Option<&FrameBoundsPreview>,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{if self.owners.request.is_some(){self.request_one(snapshot)?;return Ok(LayoutParagraphTurn::Pending);}if self.owners.replay.is_some(){self.projection.source_view(snapshot).map_err(|code|code)?;return self.replay_one();}if self.relay_fields(snapshot,work,effect)?{return Ok(LayoutParagraphTurn::Pending);}if self.align_one(snapshot,work)?{return Ok(LayoutParagraphTurn::Pending);}if self.owners.active.as_ref().is_some_and(|plan|plan.flow.is_some()){let view=self.projection.source_view_with_preview(snapshot,preview).map_err(|code|code)?;return Self::advance_source_parts(&mut self.owners,self.font_count,&mut self.font_at,snapshot,None,Some(&view),work,effect);}self.advance_source::<[FlowFrame]>(snapshot,None,None,work,effect)}
 fn advance_external_in(&mut self,snapshot:&LayoutSnapshot,index:usize,content:&str,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{self.advance_source::<[FlowFrame]>(snapshot,Some((index,content)),None,work,effect)}
 fn advance_source<S:FlowFrameSource+?Sized>(&mut self,snapshot:&LayoutSnapshot,external:Option<(usize,&str)>,frames:Option<&S>,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{Self::advance_source_parts(&mut self.owners,self.font_count,&mut self.font_at,snapshot,external,frames,work,effect)}
 fn advance_source_parts<S:FlowFrameSource+?Sized>(owners:&mut TextOwners,font_count:usize,font_at:&mut usize,snapshot:&LayoutSnapshot,external:Option<(usize,&str)>,frames:Option<&S>,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<LayoutParagraphTurn,&'static str>{if owners.active.is_none(){return Ok(LayoutParagraphTurn::Complete);}if owners.active.as_ref().unwrap().document.is_some_and(|document|document!=snapshot as*const LayoutSnapshot as usize){return Err("layout-paragraph-document-source-changed");}match &owners.active.as_ref().unwrap().source{TextSource::Link{index,document,pointer,length}=>{let value=snapshot.links.get(*index).ok_or("layout-paragraph-link-missing")?.artifact_kind.as_str();if *document!=snapshot as*const LayoutSnapshot as usize||value.as_ptr()as usize!=*pointer||value.len()!=*length{return Err("layout-paragraph-link-source-changed".into());}},TextSource::External{index,pointer,length}=>{let(actual,value)=external.ok_or("layout-paragraph-external-source-required")?;if actual!=*index||value.as_ptr()as usize!=*pointer||value.len()!=*length{return Err("layout-paragraph-external-source-changed".into());}},_=>{}}if owners.active.as_ref().is_some_and(|plan|plan.empty){if !slot(work,&mut owners.plans,effect)?{return Ok(LayoutParagraphTurn::Pending);}let mut plan=owners.active.take().unwrap();plan.output=Some(FontParagraph{glyphs:PagedList::new(),segments:PagedList::new(),lines:PagedList::new(),width:0.0,height:0.0});{let value=plan;work.push(&mut owners.plans,value)}.map_err(|_|"layout-paragraph-empty-reservation")?;return Ok(LayoutParagraphTurn::Complete);}if !Self::ready_one(owners,font_count,font_at,work,effect)?{return Ok(LayoutParagraphTurn::Pending);}if !Self::resolve_fields(owners.active.as_mut().unwrap(),snapshot,work,effect)?{return Ok(LayoutParagraphTurn::Pending);}if !Self::initialize(owners.active.as_mut().unwrap(),work,effect)?{return Ok(LayoutParagraphTurn::Pending);}let source=owners.plans.len();let plan=owners.active.as_mut().ok_or("layout-export-text-plan-missing")?;let story=match &plan.source{TextSource::Story(index)=>Some(&snapshot.stories[*index]),TextSource::Link{..}|TextSource::Label(_)|TextSource::External{..}=>None};let content=match &plan.source{TextSource::Story(_)if !plan.fields.marks.is_empty()=>std::str::from_utf8(&plan.fields.text).map_err(|_|"layout-paragraph-field-text")?,TextSource::Story(index)=>snapshot.stories[*index].content.as_str(),TextSource::Link{index,document,pointer,length}=>{if *document!=snapshot as*const LayoutSnapshot as usize{return Err("layout-paragraph-link-source-changed".into());}let value=snapshot.links.get(*index).ok_or("layout-paragraph-link-missing")?.artifact_kind.as_str();if value.as_ptr()as usize!=*pointer||value.len()!=*length{return Err("layout-paragraph-link-source-changed".into());}value},TextSource::Label(value)=>value.as_str(),TextSource::External{index,pointer,length}=>{let (actual,value)=external.ok_or("layout-paragraph-external-source-required")?;if actual!=*index||value.as_ptr()as usize!=*pointer||value.len()!=*length{return Err("layout-paragraph-external-source-changed".into());}value}};if let Some(story)=story.filter(|story|plan.style_at<story.style_runs.len()){let run=&story.style_runs[plan.style_at];if plan.lookup_phase==0{if let Some(id)=run.paragraph_style_id.as_ref(){if let Some(style)=snapshot.paragraph_styles.get(plan.lookup_at){let at=plan.lookup_at;plan.lookup_at+=1;if style.id==*id{plan.paragraph=Some(at);plan.lookup_phase=1;plan.lookup_at=0;}return Ok(LayoutParagraphTurn::Pending);}}plan.lookup_phase=1;plan.lookup_at=0;return Ok(LayoutParagraphTurn::Pending);}if plan.lookup_phase==1{if let Some(id)=run.character_style_id.as_ref(){if let Some(style)=snapshot.character_styles.get(plan.lookup_at){let at=plan.lookup_at;plan.lookup_at+=1;if style.id==*id{plan.character=Some(at);plan.lookup_phase=2;}return Ok(LayoutParagraphTurn::Pending);}}plan.lookup_phase=2;return Ok(LayoutParagraphTurn::Pending);}if !work.vec_slot(&mut plan.spans)?||!work.vec_slot(&mut plan.colors)?||!work.vec_slot(&mut plan.italics)?||!work.vec_slot(&mut plan.metadata)?{return Ok(LayoutParagraphTurn::Pending);}let paragraph=plan.paragraph.and_then(|index|snapshot.paragraph_styles.get(index));let character=plan.character.and_then(|index|snapshot.character_styles.get(index));let size=character.and_then(|s|s.font_size).or_else(||paragraph.map(|s|s.font_size)).unwrap_or(plan.style.size);let tracking=character.and_then(|s|s.tracking).or_else(||paragraph.map(|s|s.tracking)).unwrap_or(plan.style.tracking);let family=character.and_then(|s|s.font_family.as_deref()).or_else(||paragraph.map(|s|s.font_family.as_str())).or_else(||snapshot.paragraph_styles.first().map(|s|s.font_family.as_str())).unwrap_or("Layout Sans");work.vec_push(&mut plan.spans,FontRunSpan{start:plan.fields.resolved(run.start as usize),end:plan.fields.resolved(run.end as usize),size,tracking,face:face_index(family,font_count)}).map_err(|_|"layout-paragraph-style-span-copy")?;work.vec_push(&mut plan.colors,character.and_then(|s|s.color).unwrap_or([0.0,0.0,0.0,1.0])).map_err(|_|"layout-paragraph-style-color-copy")?;work.vec_push(&mut plan.italics,character.and_then(|s|s.italic).unwrap_or(false)).map_err(|_|"layout-paragraph-style-italic-copy")?;work.vec_push(&mut plan.metadata,StyleRef{paragraph:plan.paragraph.or((!snapshot.paragraph_styles.is_empty()).then_some(0)),character:plan.character,weight:character.and_then(|style|style.font_weight).or_else(||paragraph.map(|style|style.font_weight)).unwrap_or_else(||snapshot.paragraph_styles.first().map_or(400,|style|style.font_weight)),italic:character.and_then(|style|style.italic).unwrap_or(false)}).map_err(|_|"layout-paragraph-style-metadata-copy")?;plan.lookup_at=0;plan.paragraph=None;plan.character=None;plan.lookup_phase=0;plan.style_at+=1;return Ok(LayoutParagraphTurn::Pending);}if let Some(flow)=plan.flow.as_mut(){let frames=frames.ok_or("layout-paragraph-flow-source-required")?;if !flow.active{match flow.cursor.advance_source(frames,content,1).map_err(|code|code)?{FlowStep::Progress=>return Ok(LayoutParagraphTurn::Pending),FlowStep::Cancelled=>return Err("layout-paragraph-flow-cancelled".into()),FlowStep::Region(region)=>{if !slot(work,&mut flow.regions,effect)?{return Ok(LayoutParagraphTurn::Pending);}if plan.cursor.is_none(){plan.cursor=Some(FontParagraphCursor::new(content,owners.fonts.len(),plan.style,&plan.spans,FontOutlineLimits::default(),owners.unicode.as_ref().unwrap().layout,owners.line.as_ref().unwrap().layout));}if !plan.fields.indents.is_empty(){plan.cursor.as_mut().unwrap().set_indents(std::mem::take(&mut plan.fields.indents))?;}plan.cursor.as_mut().unwrap().supply_region(ParagraphRegion{width:region.rect.width,height:region.rect.height,origin:[region.rect.x,region.rect.y]})?;{let value=region;work.push(&mut flow.regions,value)}.map_err(|_|"layout-paragraph-flow-region-reservation")?;flow.active=true;return Ok(LayoutParagraphTurn::Pending);},terminal @ (FlowStep::Done|FlowStep::Overset)=>{flow.overset=matches!(terminal,FlowStep::Overset);if plan.cursor.is_none(){plan.empty=true;return Ok(LayoutParagraphTurn::Pending);}plan.cursor.as_mut().unwrap().finish_flow()?;flow.active=true;return Ok(LayoutParagraphTurn::Pending);}}}}if plan.cursor.is_none(){let mut cursor=FontParagraphCursor::new(content,owners.fonts.len(),plan.style,&plan.spans,FontOutlineLimits::default(),owners.unicode.as_ref().unwrap().layout,owners.line.as_ref().unwrap().layout);if let Some(height)=plan.height{cursor.supply_region(ParagraphRegion{width:plan.style.width,height,origin:plan.style.origin})?;}plan.cursor=Some(cursor);return Ok(LayoutParagraphTurn::Pending);}if plan.output.is_none(){if plan.cursor.as_mut().unwrap().advance(content,&owners.fonts,&plan.spans,owners.unicode.as_ref().unwrap().source.as_ref(),owners.line.as_ref().unwrap().source.as_ref(),1,work,effect)?.done{plan.output=Some(plan.cursor.as_mut().unwrap().take_result()?);if let Some(flow)=plan.flow.as_mut(){if !flow.cursor.terminal_is_empty(){flow.cursor.accept(content,content.len()).map_err(|code|code)?;}}}else if let Some(pause)=plan.cursor.as_ref().unwrap().flow_pause(){if let Some(flow)=plan.flow.as_mut(){flow.cursor.accept(content,pause.source_end).map_err(|code|code)?;flow.active=false;}else if plan.height.is_some()&&!plan.region_finished{plan.cursor.as_mut().unwrap().finish_flow()?;plan.region_finished=true;}else{return Err("layout-paragraph-unexpected-flow-pause".into());}}return Ok(LayoutParagraphTurn::Pending);}let paragraph=plan.output.as_ref().unwrap();if paragraph.glyphs.get(plan.glyph_at).is_some(){if plan.flow.as_ref().is_some_and(|flow|flow.target.is_some())&&!work.copy_bytes(std::mem::size_of::<FrameGlyphRange>()){return Ok(LayoutParagraphTurn::Pending);}let glyph=plan.glyph_at;plan.glyph_at+=1;if let Some(target)=plan.flow.as_ref().and_then(|flow|flow.target){let region=Self::plan_region(plan,glyph)?.ok_or("layout-paragraph-flow-region")?;let range=owners.frames.get_mut(region.frame).ok_or("layout-paragraph-frame-range")?;if range.source.is_none()||range.start==range.end{range.start=glyph;}range.source=Some(source);range.end=glyph+1;if region.frame!=target{return Ok(LayoutParagraphTurn::Pending);}}return Ok(LayoutParagraphTurn::Glyph(Self::glyph_turn(plan,source,glyph)?));}if !slot(work,&mut owners.plans,effect)?{return Ok(LayoutParagraphTurn::Pending);}{let value=owners.active.take().unwrap();work.push(&mut owners.plans,value)}.map_err(|_|"layout-export-paragraph-reservation")?;Ok(LayoutParagraphTurn::Complete)}
 pub fn line(&self,source:usize,index:usize)->Result<Option<&semio_framework_2d_text_font_run::paragraph::ParagraphLine>,&'static str>{Ok(self.plan(source)?.output.as_ref().ok_or("layout-paragraph-not-ready")?.lines.get(index))}
 pub fn line_count(&self,source:usize)->Result<usize,&'static str>{Ok(self.plan(source)?.output.as_ref().ok_or("layout-paragraph-not-ready")?.lines.len())}
 fn plan(&self,source:usize)->Result<&TextPlan,&'static str>{if source==self.owners.plans.len(){self.owners.active.as_ref()}else{self.owners.plans.get(source)}.ok_or_else(||"layout-paragraph-missing".into())}
 pub fn glyph_cluster<'a>(&'a self,snapshot:&'a LayoutSnapshot,source:usize,glyph:usize)->Result<LayoutTextCluster<'a>,&'static str>{let plan=self.plan(source)?;let output=plan.output.as_ref().ok_or("layout-export-paragraph-missing")?;let record=output.glyphs.get(glyph).ok_or("layout-export-paragraph-glyph-missing")?;let content=match &plan.source{TextSource::Story(_)if !plan.fields.marks.is_empty()=>std::str::from_utf8(&plan.fields.text).map_err(|_|"layout-paragraph-field-text")?,TextSource::Story(index)=>snapshot.stories.get(*index).ok_or("layout-export-story-missing")?.content.as_str(),TextSource::Link{index,document,pointer,length}=>{if *document!=snapshot as*const LayoutSnapshot as usize{return Err("layout-paragraph-link-source-changed".into());}let value=snapshot.links.get(*index).ok_or("layout-paragraph-link-missing")?.artifact_kind.as_str();if value.as_ptr()as usize!=*pointer||value.len()!=*length{return Err("layout-paragraph-link-source-changed".into());}value},TextSource::Label(value)=>value.as_str(),TextSource::External{..}=>return Err("layout-paragraph-external-cluster-required".into())};let end=plan.cursor.as_ref().ok_or("layout-export-paragraph-cursor-missing")?.cluster_end(record.source_at)?;let line=output.lines.get(record.line).ok_or("layout-export-paragraph-line-missing")?;let range=record.source_at..end.min(line.end);let text=content.get(range.clone()).ok_or("layout-export-paragraph-cluster-invalid")?;let first_glyph=glyph==0||output.glyphs.get(glyph-1).unwrap().source_at!=record.source_at;let range=plan.fields.story(range.start,false)..plan.fields.story(range.end,true);Ok(LayoutTextCluster{text,range,first_glyph})}
 pub fn glyph(&self,source:usize,glyph:usize)->Result<&semio_framework_2d_text_font_run::paragraph::ParagraphGlyph,&'static str>{self.plan(source).ok().and_then(|plan|plan.output.as_ref()).and_then(|paragraph|paragraph.glyphs.get(glyph)).ok_or_else(||"layout-export-paragraph-glyph-missing".into())}
 pub fn segment(&self,source:usize,glyph:usize,at:usize)->Result<Option<PathSegment>,&'static str>{if let Some(bar)=self.bars.path.as_ref().filter(|bar|bar.source==source&&bar.glyph==glyph){return Ok([&bar.a,&bar.b,&bar.c,&bar.d,&bar.close].get(at).map(|step|(*step).clone()));}let plan=self.plan(source)?;let paragraph=plan.output.as_ref().ok_or("layout-export-paragraph-missing")?;let record=paragraph.glyphs.get(glyph).ok_or("layout-export-paragraph-glyph-missing")?;let weight=plan.metadata.get(record.style.unwrap_or(0)).map_or(400,|style|style.weight);Ok(weighted_segment(record.segment_count,record.size,weight,at,|step|paragraph.segments.get(record.segment_start+step)))}
 pub fn glyph_place(&self,snapshot:&LayoutSnapshot,row:LayoutParagraphGlyph)->Result<LayoutGlyphPlace,&'static str>{let range=self.glyph_cluster(snapshot,row.source,row.glyph)?.range;let record=self.glyph(row.source,row.glyph)?;Ok(LayoutGlyphPlace{line:record.line,left:record.origin[0],baseline:record.origin[1],advance:record.advance,size:record.size,range,rotation:row.rotation,center:row.center})}
 pub fn glyph_region(&self,source:usize,glyph:usize)->Result<Option<FlowRegion>,&'static str>{let plan=self.plan(source)?;let Some(flow)=plan.flow.as_ref()else{return Ok(None);};let record=self.glyph(source,glyph)?;let placement=plan.cursor.as_ref().ok_or("layout-paragraph-cursor-missing")?.line_placement(record.line)?;Ok(Some(*flow.regions.get(placement.region).ok_or("layout-paragraph-region-missing")?))}
 pub fn flow_overset(&self,source:usize)->Result<bool,&'static str>{Ok(self.plan(source)?.flow.as_ref().is_some_and(|flow|flow.overset))}
/// 🚩️ The effective bounds of the addressed frame when it ends its thread and the story does not fit, once it was laid out.
 pub fn overset_bounds(&self,snapshot:&LayoutSnapshot,preview:Option<&FrameBoundsPreview>,page:usize,parent:bool,frame:usize)->Result<Option<FlowBounds>,&'static str>{let target=self.projection.ordinal(page,parent,frame).ok_or("layout-paragraph-frame-address")?;let address=self.projection.address(snapshot,target)?.ok_or("layout-paragraph-frame-address")?;if address.next.is_some(){return Ok(None);}let Some(source)=self.owners.frames.get(address.head).ok_or("layout-paragraph-flow-head")?.source else{return Ok(None);};if !self.flow_overset(source)?{return Ok(None);}Ok(self.projection.source_view_with_preview(snapshot,preview)?.get(target).map(|frame|frame.bounds))}
 pub fn glyph_style<'a>(&'a self,snapshot:&'a LayoutSnapshot,source:usize,glyph:usize)->Result<LayoutGlyphStyle<'a>,&'static str>{let plan=self.plan(source)?;let record=self.glyph(source,glyph)?;let style=plan.metadata.get(record.style.unwrap_or(0)).ok_or("layout-paragraph-style-missing")?;let paragraph=style.paragraph.and_then(|index|snapshot.paragraph_styles.get(index));let character=style.character.and_then(|index|snapshot.character_styles.get(index));let family=character.and_then(|style|style.font_family.as_deref()).or_else(||paragraph.map(|style|style.font_family.as_str())).unwrap_or("Layout Sans");Ok(LayoutGlyphStyle{family,weight:style.weight,italic:style.italic})} pub fn external_cluster<'a>(&'a self,index:usize,content:&'a str,source:usize,glyph:usize)->Result<LayoutTextCluster<'a>,&'static str>{let plan=self.plan(source)?;let TextSource::External{index:expected,pointer,length}=&plan.source else{return Err("layout-paragraph-external-source-required".into());};if index!=*expected||content.as_ptr()as usize!=*pointer||content.len()!=*length{return Err("layout-paragraph-external-source-changed".into());}let output=plan.output.as_ref().ok_or("layout-paragraph-not-ready")?;let record=output.glyphs.get(glyph).ok_or("layout-paragraph-glyph-missing")?;let end=plan.cursor.as_ref().ok_or("layout-paragraph-cursor-missing")?.cluster_end(record.source_at)?;let line=output.lines.get(record.line).ok_or("layout-paragraph-line-missing")?;let range=record.source_at..end.min(line.end);let text=content.get(range.clone()).ok_or("layout-paragraph-cluster-invalid")?;let first_glyph=glyph==0||output.glyphs.get(glyph-1).unwrap().source_at!=record.source_at;Ok(LayoutTextCluster{text,range,first_glyph})}

}



#[cfg(feature="testkit")]
impl LayoutParagraphState {
    pub fn test_source_count(&self) -> usize { self.owners.plans.len() }
}

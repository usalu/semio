//! 🔤️ Genuine semantic text and shipped font owners publish the shared resolved glyph path.
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_draw_drawing_model::text_path;
use crate::preparation::{DocumentScenePlan, DocumentSceneContent, DocumentSceneError};
use semio_framework_2d_text_font::{FontOutlineLimits,AdmittedFont,StaticFontBytes};
use semio_framework_value::RetainedAllocationEffect as Effect;
use semio_framework_2d_text_font::work::slot;
use semio_framework_value::RetirementDemand;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_framework_2d_text_font_catalog::FontCatalogAdmissionJob;
use semio_framework_2d_text_font_run::{FontOutlineRun,FontOutlineRunCursor,FontRunStyle};
use semio_framework_2d_text_font_run::paragraph::{FontParagraph,FontParagraphCursor,ParagraphAlignment,ParagraphStyle};
use semio_framework_2d_text_font_shape_unicode::line_break::{AdmittedLineBreak,LineBreakDataAdmissionJob,LINE_BREAK_BYTES};
use semio_s_artifact_draw_drawing_model::typography::{DrawingTextTypography,TextAlignment};
use semio_framework_2d_text_font_shape_unicode::{UnicodeDataAdmissionJob,AdmittedUnicode,UNICODE_BYTES,bidi::UnicodeBidiDirection};
use semio_framework_value::retirement::{RetireOwned, RetirementCursor};
use semio_framework_value_persistent::list::PagedList;
fn invalid(message:&'static str)->DocumentSceneError{DocumentSceneError::literal(message)}
/// ↔️ Box width of a text without authored box: wide enough that no line wraps, so alignment anchors at the text origin.
const UNBOXED_TEXT_WIDTH:f64=536870912.0;
pub use semio_s_artifact_draw_drawing_geometry::handles::text_path::{measure_path, path_pieces};
#[path="✍️draft/🦀️.rs"] mod draft;
pub use draft::{draft_text_on_path,layout_draft_text,layout_path_text,DraftGlyph,DraftTextLayout,DRAFT_TEXT_BYTES};
/// 📄️ Paragraph authority of one authored typography facet.
fn paragraph_style(typography:&DrawingTextTypography,x:f64,y:f64,size:f64)->ParagraphStyle{
 let factor=typography.alignment().factor();
 let (width,left)=typography.box_width.map_or((UNBOXED_TEXT_WIDTH,x-UNBOXED_TEXT_WIDTH*factor),|width|(width,x));
 let alignment=match typography.alignment(){TextAlignment::Start=>ParagraphAlignment::Left,TextAlignment::Center=>ParagraphAlignment::Center,TextAlignment::End=>ParagraphAlignment::Right};
 ParagraphStyle{width,origin:[left,y],size,line_height:size*typography.line_height_or_default(),tracking:typography.letter_spacing_or_default(),alignment}
}
#[derive(semio_framework_value::RetireOwned)]
#[doc(hidden)]
pub struct Owners{unicode_admission:Option<UnicodeDataAdmissionJob<StaticFontBytes>>,unicode:Option<AdmittedUnicode<StaticFontBytes>>,plan:Option<DocumentScenePlan>,catalog:[Option<FontCatalogAdmissionJob>;6],fonts:[Vec<AdmittedFont<StaticFontBytes>>;6],run:Option<FontOutlineRunCursor>,completed_runs:PagedList<FontOutlineRunCursor,{usize::MAX}>,outputs:PagedList<FontOutlineRun,{usize::MAX}>,geometry:Vec<PathSegment>,lines:Vec<[usize;2]>,line_admission:Option<LineBreakDataAdmissionJob<StaticFontBytes>>,line_break:Option<AdmittedLineBreak<StaticFontBytes>>,paragraph:Option<FontParagraphCursor>,completed_paragraphs:PagedList<FontParagraphCursor,{usize::MAX}>,paragraphs:PagedList<FontParagraph,{usize::MAX}>,failure:Option<DocumentSceneError>,reference:Vec<PathSegment>,polyline:Vec<[f64;5]>,spent:PagedList<Vec<[f64;5]>,{usize::MAX}>}
/// 📏️ The zero-area caret of a text without any glyph outline: the font's ascender to descender over every line, so blank text keeps exact bounds and stays selectable.
fn caret_segments(bytes:&[u8],face:&semio_framework_2d_text_font::FontFace,[x,y]:[f64;2],size:f64,typography:Option<semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography>,lines:usize)->[semio_s_artifact_draw_drawing_model::PathSegment;3]{
 let metric=|offset:usize|f64::from(i16::from_be_bytes([bytes[face.hhea.offset+offset],bytes[face.hhea.offset+offset+1]]))*size/f64::from(face.units_per_em);
 let advance=size*typography.map_or(1.2,|value|value.line_height_or_default());
 let x=x+typography.and_then(|value|value.box_width.map(|width|width*value.alignment().factor())).unwrap_or(0.0);
 let baseline=y+size;
 [PathSegment::Move{to:[x,baseline-metric(4)]},PathSegment::Line{to:[x,baseline+lines.saturating_sub(1) as f64*advance-metric(6)]},PathSegment::Close]
}
/// 🧵️ Cursor of one text moving onto its referenced path.
#[derive(Clone,Copy,Default)]
struct Follow{done:bool,target:usize,matrix:[f64;6],sample:usize,pen:[f64;2],start:[f64;2],glyph:usize,within:usize,kept:usize}
/// ✖️ `inverse(outer) * inner`: the matrix taking `inner` coordinates into `outer` coordinates, or nothing when `outer` is singular.
fn relative([a,b,c,d,x,y]:[f64;6],inner:[f64;6])->Option<[f64;6]>{
 let determinant=a*d-b*c;if determinant==0.0||!determinant.is_finite(){return None;}
 Some(semio_s_artifact_draw_drawing_geometry::multiply([d/determinant,-b/determinant,-c/determinant,a/determinant,(c*y-d*x)/determinant,(b*x-a*y)/determinant],inner))
}
fn moved([a,b,c,d,x,y]:[f64;6],[px,py]:[f64;2])->[f64;2]{[a*px+c*py+x,b*px+d*py+y]}
fn turned([a,b,c,d,..]:[f64;6],[px,py]:[f64;2])->[f64;2]{[a*px+c*py,b*px+d*py]}
pub struct DocumentTextJob{owners:Owners,limits:FontOutlineLimits,at:usize,family:usize,phase:u8,segment:usize,total_segments:usize,work:u64,cancelled:bool,pending:RetirementDemand,last_turn_work:u64,last_turn_semantic_work:u64,child_work:u64,child_ready:bool,step_cpu:bool,step_semantic:u64,wrapped:bool,follow:Follow}
#[derive(Clone,Copy,Debug)]
pub struct DocumentTextProgress{pub phase:&'static str,pub nodes:usize,pub work:u64,pub done:bool}
impl RetireOwned for DocumentTextJob{type RetirementCursor=<Owners as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.owners.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
impl DocumentTextJob{
 pub fn new(plan:DocumentScenePlan,max_work:u64)->Self{let invalid_contract=plan.nodes.len()>1024||!(1..=1000000000).contains(&max_work);Self{owners:Owners{unicode_admission:None,unicode:None,plan:Some(plan),catalog:std::array::from_fn(|_|None),fonts:std::array::from_fn(|_|Vec::new()),run:None,completed_runs:PagedList::new(),outputs:PagedList::new(),geometry:Vec::new(),lines:Vec::new(),line_admission:None,line_break:None,paragraph:None,completed_paragraphs:PagedList::new(),paragraphs:PagedList::new(),reference:Vec::new(),polyline:Vec::new(),spent:PagedList::new(),failure:invalid_contract.then(||invalid("Invalid text scene contract"))},limits:FontOutlineLimits{max_glyphs:65536,max_segments:65536,max_work,..Default::default()},at:0,family:0,phase:0,segment:0,total_segments:0,work:0,cancelled:false,pending:RetirementDemand{depth:1,..Default::default()},last_turn_work:0,last_turn_semantic_work:0,child_work:0,child_ready:false,step_cpu:false,step_semantic:0,wrapped:false,follow:Follow::default()}}
 fn step(&mut self,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<bool,DocumentSceneError>{match self.phase{
  0=>{let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let Some(node)=plan.nodes.get(self.at)else{self.phase=6;self.step_cpu=true;return Ok(false);};if let DocumentSceneContent::Text{content,x,y,size,font_family,typography,path,..}=&node.content{if self.owners.unicode.is_none(){if !work.can_step(){return Ok(false);}self.owners.unicode_admission=Some(UnicodeDataAdmissionJob::new(StaticFontBytes(UNICODE_BYTES),self.limits.max_work));self.child_work=0;self.child_ready=false;self.phase=7;self.step_cpu=true;return Ok(false);}let family=match font_family{semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta=>0,semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::KellySlab=>1,semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::ShareTechMono=>2,semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::NotoEmoji=>3,semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::LibertinusSerif=>if typography.is_some_and(|value|value.italic_or_default()){5}else{4}};if typography.is_some()&&self.owners.line_break.is_none(){if !work.can_step(){return Ok(false);}self.owners.line_admission=Some(LineBreakDataAdmissionJob::new(StaticFontBytes(LINE_BREAK_BYTES),self.limits.max_work));self.child_work=0;self.child_ready=false;self.phase=8;self.step_cpu=true;return Ok(false);}if self.owners.fonts[family].is_empty(){if self.owners.catalog[family].is_none(){if !work.can_step(){return Ok(false);}self.owners.catalog[family]=Some(FontCatalogAdmissionJob::new(font_family.face(typography.is_some_and(|value|value.italic_or_default())),400,self.limits));}self.child_work=0;self.child_ready=false;self.family=family;self.phase=1;}else if let Some(typography)=typography{if !work.can_step(){return Ok(false);}self.family=family;self.wrapped=true;self.owners.paragraph=Some(FontParagraphCursor::new(content,self.owners.fonts[family].len(),paragraph_style(&DrawingTextTypography{box_width:typography.box_width.filter(|_|path.is_none()),..*typography},*x,*y,*size),&[],self.limits,self.owners.unicode.as_ref().ok_or_else(DocumentSceneError::held)?.layout,self.owners.line_break.as_ref().ok_or_else(DocumentSceneError::held)?.layout));self.child_work=0;self.child_ready=false;self.phase=9;}else{if !work.can_step(){return Ok(false);}self.family=family;self.wrapped=false;self.owners.run=Some(FontOutlineRunCursor::new(content,self.owners.fonts[self.family].len(),FontRunStyle{size:*size,origin:[*x,*y],line_height:1.2,kerning:true,outlines:true},self.limits,self.owners.unicode.as_ref().ok_or_else(DocumentSceneError::held)?.layout,self.owners.unicode.as_ref().ok_or_else(DocumentSceneError::held)?.source.0,&[],UnicodeBidiDirection::Auto));self.child_work=0;self.child_ready=false;self.phase=2;}self.step_cpu=true;return Ok(false);}else{if let DocumentSceneContent::Path{segments,..}|DocumentSceneContent::Glyphs{segments,..}=&node.content{self.total_segments=self.total_segments.checked_add(segments.len()).ok_or_else(||invalid("Text scene segment authority exceeded"))?;if self.total_segments>65536{return Err(invalid("Text scene segment limit exceeded"));}}self.at+=1;}},
  7=>{
   if !self.child_ready{let progress=self.owners.unicode_admission.as_mut().ok_or_else(DocumentSceneError::held)?.advance(1,work,effect).map_err(invalid)?;self.step_semantic=progress.work-self.child_work;self.step_cpu|=self.step_semantic>0;self.child_work=progress.work;self.child_ready=progress.done;return Ok(false);}
   if !work.can_step(){return Ok(false);}self.owners.unicode=Some(self.owners.unicode_admission.as_mut().ok_or_else(DocumentSceneError::held)?.take_result().map_err(invalid)?);self.phase=0;self.step_cpu=true;return Ok(false);
  },
  8=>{
   if !self.child_ready{let progress=self.owners.line_admission.as_mut().ok_or_else(DocumentSceneError::held)?.advance(1,work,effect).map_err(invalid)?;self.step_semantic=progress.work-self.child_work;self.step_cpu|=self.step_semantic>0;self.child_work=progress.work;self.child_ready=progress.done;return Ok(false);}
   if !work.can_step(){return Ok(false);}self.owners.line_break=Some(self.owners.line_admission.as_mut().ok_or_else(DocumentSceneError::held)?.take_result().map_err(invalid)?);self.phase=0;self.step_cpu=true;return Ok(false);
  },
  9=>{
   let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let DocumentSceneContent::Text{content,..}=&plan.nodes[self.at].content else{return Err(invalid("Captured semantic text changed"));};
   if !self.child_ready{let progress=self.owners.paragraph.as_mut().ok_or_else(DocumentSceneError::held)?.advance(content,&self.owners.fonts[self.family],&[],self.owners.unicode.as_ref().ok_or_else(DocumentSceneError::held)?.source.0,self.owners.line_break.as_ref().ok_or_else(DocumentSceneError::held)?.source.0,1,work,effect).map_err(invalid)?;self.step_semantic=progress.work-self.child_work;self.step_cpu|=self.step_semantic>0;self.child_work=progress.work;self.child_ready=progress.done;return Ok(false);}
   if !slot(work,&mut self.owners.completed_paragraphs,effect).map_err(invalid)?||!slot(work,&mut self.owners.paragraphs,effect).map_err(invalid)?{return Ok(false);}
   let output=self.owners.paragraph.as_mut().ok_or_else(DocumentSceneError::held)?.take_result().map_err(invalid)?;let fits=self.total_segments.checked_add(output.segments.len()).filter(|count|*count<=65536);self.total_segments=fits.unwrap_or(self.total_segments);work.push(&mut self.owners.paragraphs,output).map_err(|_|invalid("Paragraph result reservation lost"))?;if fits.is_none(){return Err(invalid("Text scene segment limit exceeded"));}work.push(&mut self.owners.completed_paragraphs,self.owners.paragraph.take().ok_or_else(DocumentSceneError::held)?).map_err(|_|invalid("Paragraph child reservation lost"))?;self.child_ready=false;self.phase=3;self.step_cpu=true;return Ok(false);
  },
  1=>{
   if !self.child_ready{let progress=self.owners.catalog[self.family].as_mut().ok_or_else(DocumentSceneError::held)?.advance(1,work,effect).map_err(invalid)?;self.step_semantic=progress.work-self.child_work;self.step_cpu|=self.step_semantic>0;self.child_work=progress.work;self.child_ready=progress.done;return Ok(false);}
   if !work.can_step(){return Ok(false);}self.owners.fonts[self.family]=self.owners.catalog[self.family].as_mut().ok_or_else(DocumentSceneError::held)?.take_result().map_err(invalid)?;self.phase=0;self.step_cpu=true;return Ok(false);
  },
  2=>{
   let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let DocumentSceneContent::Text{content,..}=&plan.nodes[self.at].content else{return Err(invalid("Captured semantic text changed"));};
   if !self.child_ready{let progress=self.owners.run.as_mut().ok_or_else(DocumentSceneError::held)?.advance(content,&self.owners.fonts[self.family],self.owners.unicode.as_ref().ok_or_else(DocumentSceneError::held)?.source.0,&[],1,work,effect).map_err(invalid)?;self.step_semantic=progress.work-self.child_work;self.step_cpu|=self.step_semantic>0;self.child_work=progress.work;self.child_ready=progress.done;return Ok(false);}
   if !slot(work,&mut self.owners.completed_runs,effect).map_err(invalid)?||!slot(work,&mut self.owners.outputs,effect).map_err(invalid)?{return Ok(false);}
   let output=self.owners.run.as_mut().ok_or_else(DocumentSceneError::held)?.take_result().map_err(invalid)?;if self.total_segments.checked_add(output.segments.len()).is_none_or(|count|count>65536){work.push(&mut self.owners.outputs,output).map_err(|_|invalid("Font result reservation lost"))?;return Err(invalid("Text scene segment limit exceeded"));}
   self.total_segments+=output.segments.len();work.push(&mut self.owners.outputs,output).map_err(|_|invalid("Font result reservation lost"))?;work.push(&mut self.owners.completed_runs,self.owners.run.take().ok_or_else(DocumentSceneError::held)?).map_err(|_|invalid("Font child reservation lost"))?;self.child_ready=false;self.phase=3;self.step_cpu=true;return Ok(false);
  },
  3=>{let count=if self.wrapped{self.owners.paragraphs.last().ok_or_else(DocumentSceneError::held)?.segments.len()}else{self.owners.outputs.last().ok_or_else(DocumentSceneError::held)?.segments.len()};if !work.contiguous(&mut self.owners.geometry,count,effect.actual()).map_err(invalid)?{return Ok(false);}self.segment=0;self.phase=4;self.step_cpu=true;return Ok(false);},
  4=>{let segment=if self.wrapped{self.owners.paragraphs.last().ok_or_else(DocumentSceneError::held)?.segments.get(self.segment)}else{self.owners.outputs.last().ok_or_else(DocumentSceneError::held)?.segments.get(self.segment)};if let Some(segment)=segment{if !work.vec_slot(&mut self.owners.geometry).map_err(invalid)?{return Ok(false);}work.vec_push(&mut self.owners.geometry,semio_s_artifact_draw_drawing_geometry::from_kernel_segment(segment)).map_err(|_|invalid("Glyph geometry copy authority lost"))?;self.segment+=1;}else{self.segment=0;self.phase=if self.wrapped{10}else{5};}self.step_cpu=true;return Ok(false);},
  10=>{let paragraph=self.owners.paragraphs.last().ok_or_else(DocumentSceneError::held)?;if !work.contiguous(&mut self.owners.lines,paragraph.lines.len(),effect.actual()).map_err(invalid)?{return Ok(false);}if let Some(line)=paragraph.lines.get(self.segment){if !work.vec_slot(&mut self.owners.lines).map_err(invalid)?{return Ok(false);}work.vec_push(&mut self.owners.lines,[line.start,line.trim_end]).map_err(|_|invalid("Text line copy authority lost"))?;self.segment+=1;}else{self.phase=5;}self.step_cpu=true;return Ok(false);},
  5=>{if !work.can_step(){return Ok(false);}if !self.follow.done&&matches!(&self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?.nodes[self.at].content,DocumentSceneContent::Text{path:Some(_),..}){self.phase=12;self.step_cpu=true;return Ok(false);}if !self.owners.polyline.is_empty(){if !slot(work,&mut self.owners.spent,effect).map_err(invalid)?{return Ok(false);}work.push(&mut self.owners.spent,std::mem::take(&mut self.owners.polyline)).map_err(|_|invalid("Path polyline reservation lost"))?;}if self.owners.geometry.is_empty(){self.segment=0;self.phase=11;self.step_cpu=true;return Ok(false);}let node=&mut self.owners.plan.as_mut().ok_or_else(DocumentSceneError::held)?.nodes[self.at];let content=std::mem::replace(&mut node.content,DocumentSceneContent::Group{children:Vec::new(),isolation:false});let DocumentSceneContent::Text{content,x,y,size,font_family,typography,mut path,fill_rule,fill,stroke}=content else{unreachable!()};if let Some(path)=path.as_mut().filter(|_|!self.owners.reference.is_empty()){path.matrix=self.follow.matrix;path.segments=std::mem::take(&mut self.owners.reference);}self.follow=Follow::default();node.content=DocumentSceneContent::Glyphs{content,x,y,size,font_family,typography,lines:std::mem::take(&mut self.owners.lines),path,segments:std::mem::take(&mut self.owners.geometry),fill_rule,fill,stroke};self.at+=1;self.phase=0;self.step_cpu=true;return Ok(false);},
  11=>{if self.owners.geometry.capacity()==0&&!work.contiguous(&mut self.owners.geometry,3,effect.actual()).map_err(invalid)?{return Ok(false);}let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let DocumentSceneContent::Text{x,y,size,typography,path,..}=&plan.nodes[self.at].content else{return Err(invalid("Captured semantic text changed"));};let lines=if self.wrapped{self.owners.paragraphs.last().ok_or_else(DocumentSceneError::held)?.lines.len()}else{self.owners.outputs.last().ok_or_else(DocumentSceneError::held)?.lines};let font=self.owners.fonts[self.family].first().ok_or_else(DocumentSceneError::held)?;let caret=caret_segments(font.source.0,&font.face,[*x,*y],*size,typography.map(|value|DrawingTextTypography{box_width:value.box_width.filter(|_|path.is_none()),..value}),lines);if !work.vec_slot(&mut self.owners.geometry).map_err(invalid)?{return Ok(false);}work.vec_push(&mut self.owners.geometry,caret[self.segment].clone()).map_err(|_|invalid("Caret geometry authority lost"))?;self.segment+=1;if self.segment==caret.len(){self.segment=0;self.phase=5;}self.step_cpu=true;return Ok(false);},
  12=>{
   let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let node=&plan.nodes[self.at];let DocumentSceneContent::Text{path:Some(path),..}=&node.content else{return Err(invalid("Captured semantic text changed"));};
   let found=plan.nodes.iter().enumerate().find_map(|(index,target)|match &target.content{DocumentSceneContent::Path{segments,..}if target.id==path.layer_id&&!segments.is_empty()&&segments.len()<=4096=>relative(node.transform,target.transform).map(|matrix|(index,matrix)),_=>None});
   match found{Some((target,matrix))=>{self.follow.target=target;self.follow.matrix=matrix;self.segment=0;self.phase=13;},None=>{self.follow.done=true;self.phase=5;}}
   self.step_cpu=true;return Ok(false);
  },
  13=>{
   let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let DocumentSceneContent::Path{segments,..}=&plan.nodes[self.follow.target].content else{return Err(invalid("Captured path changed"));};
   if self.owners.reference.capacity()==0&&!work.contiguous(&mut self.owners.reference,segments.len(),effect.actual()).map_err(invalid)?{return Ok(false);}
   if let Some(segment)=segments.get(self.segment){if !work.vec_slot(&mut self.owners.reference).map_err(invalid)?{return Ok(false);}work.vec_push(&mut self.owners.reference,segment.clone()).map_err(|_|invalid("Path copy authority lost"))?;self.segment+=1;}else{self.segment=0;self.phase=14;}
   self.step_cpu=true;return Ok(false);
  },
  14=>{
   if self.owners.polyline.capacity()==0{let capacity=self.owners.reference.iter().map(|segment|match segment{PathSegment::Arc{..}=>129,PathSegment::Quad{..}|PathSegment::Cubic{..}=>33,PathSegment::Move{..}=>1,_=>2}).sum();if !work.contiguous(&mut self.owners.polyline,capacity,effect.actual()).map_err(invalid)?{return Ok(false);}}
   let Some(segment)=self.owners.reference.get(self.segment)else{self.segment=0;self.phase=15;self.step_cpu=true;return Ok(false);};
   let(pieces,point,tangent,jump)=path_pieces(segment,self.follow.pen,self.follow.start,self.follow.sample);
   if !work.vec_slot(&mut self.owners.polyline).map_err(invalid)?{return Ok(false);}let vertex=text_path::measure_vertex(&self.owners.polyline,moved(self.follow.matrix,point),jump,turned(self.follow.matrix,tangent));work.vec_push(&mut self.owners.polyline,vertex).map_err(|_|invalid("Path polyline authority lost"))?;
   self.follow.sample+=1;
   if self.follow.sample>=pieces{self.follow.sample=0;self.follow.pen=match segment{PathSegment::Move{to}|PathSegment::Line{to}|PathSegment::Quad{to,..}|PathSegment::Cubic{to,..}|PathSegment::Arc{to,..}=>*to,PathSegment::Close=>self.follow.start};if let PathSegment::Move{to}=segment{self.follow.start=*to;}self.segment+=1;}
   self.step_cpu=true;return Ok(false);
  },
  15=>{
   let glyph=if self.wrapped{self.owners.paragraphs.last().ok_or_else(DocumentSceneError::held)?.glyphs.get(self.follow.glyph).map(|glyph|(glyph.origin[0],glyph.advance,glyph.segment_start,glyph.segment_count))}else{self.owners.outputs.last().ok_or_else(DocumentSceneError::held)?.glyphs.get(self.follow.glyph).map(|glyph|(glyph.origin[0],glyph.advance,glyph.segment_start,glyph.segment_count))};
   let Some((glyph_x,advance,start,count))=glyph else{self.owners.geometry.truncate(self.follow.kept);self.follow.done=true;self.phase=5;self.step_cpu=true;return Ok(false);};
   let plan=self.owners.plan.as_ref().ok_or_else(DocumentSceneError::held)?;let DocumentSceneContent::Text{x,y,size,path:Some(path),..}=&plan.nodes[self.at].content else{return Err(invalid("Captured semantic text changed"));};
   let reference=text_path::DrawingTextPath{layer_id:Default::default(),start_offset:path.start_offset,side:path.side};
   let placement=text_path::GlyphPlacement::on(&self.owners.polyline,&reference,[*x,*y+*size],glyph_x,advance);
   match placement{
    Some(placement)if self.follow.within<count=>{let segment=self.owners.geometry[start+self.follow.within].clone();self.owners.geometry[self.follow.kept]=placement.segment(segment);self.follow.kept+=1;self.follow.within+=1;},
    _=>{self.follow.glyph+=1;self.follow.within=0;}
   }
   self.step_cpu=true;return Ok(false);
  },
  _=>return Err(invalid("Text scene stage invalid")),
 }Ok(true)}
 pub fn failure_pending(&self)->bool{self.owners.failure.is_some()}
 pub fn settlement_pending(&self)->bool{self.phase==6||self.phase==0&&self.owners.plan.as_ref().is_some_and(|plan|self.at>=plan.nodes.len())||matches!(self.phase,3|4|5|10..=15)||matches!(self.phase,1|2|7|8|9)&&self.child_ready}
 pub fn next_work_demand(&self)->RetirementDemand{self.pending}
 pub fn last_turn_work(&self)->u64{self.last_turn_work}
 pub fn last_turn_semantic_work(&self)->u64{self.last_turn_semantic_work}
 pub fn advance(&mut self,grant:usize,work:&mut RetainedWorkLedger,effect:&mut Effect<'_>)->Result<DocumentTextProgress,DocumentSceneError>{
  self.last_turn_work=0;self.last_turn_semantic_work=0;if grant==0{return Err(invalid("Invalid text scene grant"));}if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.owners.failure{return Err(error.clone());}if !work.admits_absolute(self.pending){work.require_absolute(self.pending);return Ok(self.progress());}
  let entered=work.enter();if let Some(root)=entered{let result=(||{for _ in 0..grant{if self.phase==6{break;}if !work.can_step(){self.pending=work.next_demand();break;}let settling=self.settlement_pending();let exhausted=self.work>=self.limits.max_work&&!settling;let before=work.receipt();self.step_cpu=false;self.step_semantic=0;let result=if exhausted{Err(invalid("Text scene work limit exceeded"))}else{self.step(work,effect)};let completed=result.as_ref().copied().unwrap_or(true);let semantic=if exhausted{0}else if self.step_semantic>0{self.step_semantic}else{u64::from(completed&&!settling)};let actual=work.receipt()!=before||semantic>0||self.step_cpu||result.is_err();if actual{work.note_source(root);self.last_turn_work+=1;}self.work+=semantic;self.last_turn_semantic_work+=semantic;self.pending=work.next_demand();if let Err(error)=result{self.owners.failure=Some(error.clone());return Err(error);}if work.blocked()||effect.actual().is_some()||!actual{break;}}Ok(self.progress())})();work.exit();result}else{self.pending=work.next_demand();Ok(self.progress())}
 }
 fn progress(&self)->DocumentTextProgress{DocumentTextProgress{phase:match self.phase{0=>"nodes",1|8=>"fonts",2|9=>"run",3=>"geometryAdmission",4|10..=15=>"geometry",5=>"publishing",7=>"unicode",_=>"complete"},nodes:self.at,work:self.work,done:self.phase==6}}
 pub fn result(&self)->Result<&DocumentScenePlan,DocumentSceneError>{if self.cancelled{return Err(DocumentSceneError::Cancelled);}if let Some(error)=&self.owners.failure{return Err(error.clone());}if self.phase!=6{return Err(DocumentSceneError::Incomplete);}self.owners.plan.as_ref().ok_or(DocumentSceneError::Incomplete)}
 pub fn cancel(&mut self){self.cancelled=true;}
 pub fn into_retirement(mut self)->(DocumentTextRetirement,Option<DocumentScenePlan>){let output=if self.phase==6&&!self.cancelled&&self.owners.failure.is_none(){self.owners.plan.take()}else{None};self.cancelled=true;(DocumentTextRetirement::new(self),output)}
}
semio_framework_2d::physical_work_retirement!(DocumentTextRetirement,DocumentTextJob);


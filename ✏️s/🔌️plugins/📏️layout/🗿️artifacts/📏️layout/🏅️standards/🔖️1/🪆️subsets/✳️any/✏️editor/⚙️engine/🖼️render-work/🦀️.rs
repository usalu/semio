//! 🧵️ Canonical interactive render work retains paragraph ownership across bounded original turns.
use serde_json::json;
#[cfg(test)]
use serde_json::Value;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use crate::scene::canvas_layers::{append_piece_layers, CanvasChrome, PageBackdropRow};
use crate::scene::display_list_and_hit_testing::{DisplayList,StackPiece,visible_page_guide_at,visible_page_guide_count};
use crate::scene::layout_engine_and_views::build_deferred_display_list;
use crate::scene::paragraph::{LayoutParagraphState,LayoutParagraphTurn,LayoutParagraphGlyph};
use semio_framework_value::retirement::{RetireOwned,RetirementCursor};
use semio_framework_value::sort::{HeapSortCursor,HeapSortWork};
use semio_framework_value_persistent::list::PagedList;
use semio_framework_2d_engine::PathSegment;
use crate::scene::drawing_planning::composition::DrawingCompositionState;
use crate::text_edit::{TextEditStops,TextHighlight};
#[path="🖼️drawing/🦀️.rs"]mod drawing;
use drawing::LiveDrawingPiece;
use crate::scene::drawing_planning::source::OriginalPageDrawingSource;
use semio_s_artifact_layout_layout_model::{DrawingSourceAddress,FrameBoundsPreview};
type List<T>=PagedList<T,{usize::MAX}>;
const BACKDROP_PHASE:u8=18;
const OVERSET_PHASE:u8=19;
/// 📐️ The side of the overset mark in screen pixels.
const OVERSET_MARK: f64 = 10.0;
/// 🎟️ Card job turns one render spends before it paints what the unfinished cards show and asks to be repeated; every card gets at least one.
const CARD_TURNS_PER_RENDER:u32=32;
const BACKDROP_ROW_BYTES:usize=1024;
const BACKDROP_COPY_BYTES:usize=512;
#[derive(Clone,Copy)]
struct Key{stack:u32,bucket:u8,index:usize}
semio_framework_value::artifact_retire_leaf!(Key);
#[derive(semio_framework_value::RetireOwned)]
struct Chunk{value:String,start:usize,end:usize}
/// 📦️ Output bytes one join step copies; a turn's copy grant, not a per-byte item, bounds the pace.
const JOIN_BYTES:usize=16_384;
#[derive(semio_framework_value::RetireOwned)]
pub struct Owners{drawing:DrawingCompositionState,document_drawing_read:Option<OriginalPageDrawingSource>,page_drawing_read:Option<OriginalPageDrawingSource>,drawing_image:String,text:LayoutParagraphState,list:Option<DisplayList>,preview:Option<FrameBoundsPreview>,keys:List<Key>,chunks:List<Chunk>,output:String,overlay:String,edit:Option<TextEditStops>,highlight:Option<TextHighlight>}
/// 🎛️ Concrete canvas inputs supplied by its owning surface.
pub struct CanvasRenderInput<'a> {
    pub page_id: &'a str,
    pub camera: [f64; 3],
    pub selected_ids: &'a [String],
    pub hovered_id: Option<&'a str>,
    pub blueprint: bool,
    pub chrome: CanvasChrome,
    pub preview: Option<FrameBoundsPreview>,
    pub overlay: String,
    /// 🔤️ The window's text edit session, empty while nothing is typed.
    pub text_edit: String,
    /// 🖍️ A story id and the bytes `from..to` of it to mark in every frame that shows them.
    pub highlight: Option<(String, usize, usize)>,
    pub framing: Option<semio_plugin::Canvas2dFraming>,
}

impl<'a> CanvasRenderInput<'a> {
    /// 👁️ A page projection without authoring chrome.
    pub fn preview(page_id: &'a str, camera: [f64; 3]) -> Self {
        Self { page_id, camera, selected_ids: &[], hovered_id: None, blueprint: false, chrome: CanvasChrome::default(), preview: None, overlay: String::new(), text_edit: String::new(), highlight: None, framing: None }
    }
}

pub struct LayoutRenderWork{drawing_source:Option<DrawingSourceAddress>,drawing_work_demand:u64,drawing_fragment_byte:usize,drawing_demand:semio_framework_value::RetirementDemand,drawing_page:Option<usize>,drawing_background:u8,backdrop_rows:usize,backdrop_byte:usize,drawing_resume:u8,drawing_piece:Option<LiveDrawingPiece>,drawing_segment:usize,drawing_id:usize,owners:Owners,flow_demand:Option<semio_framework_value::RetirementDemand>,source:usize,blueprint:bool,chrome:CanvasChrome,phase:u8,bucket:u8,index:usize,sort:Option<HeapSortCursor>,piece:usize,glyph:Option<LayoutParagraphGlyph>,segment:usize,bytes:usize,join:usize,join_byte:usize,camera:[f64;3],framing:Option<semio_plugin::Canvas2dFraming>,work:u64,card_turns:u32}
impl RetireOwned for LayoutRenderWork{type RetirementCursor=<Owners as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.owners.retirement_seed()}fn retirement_birth_bytes(&self)->Option<usize>{self.owners.retirement_birth_bytes()}fn controlled_retirement_supported()->bool{true}}
impl LayoutRenderWork{
 pub fn new()->Self{Self{drawing_source:None,drawing_work_demand:0,drawing_fragment_byte:0,drawing_demand:semio_framework_value::RetirementDemand{depth:1,..Default::default()},drawing_page:None,drawing_background:0,backdrop_rows:1,backdrop_byte:0,drawing_resume:11,drawing_piece:None,drawing_segment:0,drawing_id:0,owners:Owners{drawing:DrawingCompositionState::new(),document_drawing_read:None,page_drawing_read:None,drawing_image:String::new(),text:LayoutParagraphState::new(),list:None,preview:None,keys:List::new(),chunks:List::new(),output:String::new(),overlay:String::new(),edit:None,highlight:None},flow_demand:None,source:0,blueprint:false,chrome:CanvasChrome::default(),phase:0,bucket:0,index:0,sort:None,piece:0,glyph:None,segment:0,bytes:0,join:0,join_byte:0,camera:[0.0,0.0,1.0],framing:None,work:0,card_turns:0}}
 pub fn needs_inputs(&self)->bool{self.phase==0}
 pub fn prepare(&mut self, snapshot: &LayoutSnapshot, input: CanvasRenderInput<'_>) -> Result<(), String> {
     if self.phase != 0 { return Err("layout-render-inputs-already-captured".into()); }
     self.source = snapshot as *const LayoutSnapshot as usize;
     self.blueprint = input.blueprint;
     self.chrome = input.chrome;
     self.camera = input.camera;
     self.framing = input.framing;
     crate::scene::cards::begin_pass();
     self.owners.preview = input.preview;
     self.phase = BACKDROP_PHASE;
     let Some((page_index, page)) = snapshot.pages.iter().enumerate().find(|(_, page)| page.id == input.page_id)
         .or_else(|| snapshot.pages.first().map(|page| (0, page))) else {
         return Ok(());
     };
     self.drawing_page = Some(page_index);
     if self.blueprint {
         self.backdrop_rows = 1usize.checked_add(visible_page_guide_count(page, input.chrome)).ok_or("layout-render-backdrop-count")?;
     }
     let [x, y, zoom] = input.camera;
     let list = build_deferred_display_list(snapshot, page, &page.id, input.selected_ids, input.hovered_id, input.blueprint, x, y, zoom, self.owners.preview.as_ref());
     self.owners.overlay = input.overlay;
     self.owners.edit = TextEditStops::open(snapshot, &input.text_edit);
     self.owners.highlight = input.highlight.as_ref().and_then(|highlight| TextHighlight::open(snapshot, highlight));
     self.owners.list = Some(list);
     Ok(())
 }
 fn backdrop_demand(&self, maximum_body_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
     if !self.owners.chunks.has_reserved_slot() {
         return drawing::reservation_demand(&self.owners.chunks);
     }
     let bytes = maximum_body_bytes.clamp(1, BACKDROP_COPY_BYTES);
     Ok(semio_framework_value::RetirementDemand {
         copy_bytes: std::mem::size_of::<Chunk>() + bytes,
         capacity_bytes: bytes, depth: 1, ..Default::default()
     })
 }

 fn advance_backdrop(&mut self, snapshot: &LayoutSnapshot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
     use semio_framework_value::{ValueError, ValueRefusalKind};
     cx.set_stage("layout.render.page-background");
     if !drawing::reserve(&mut self.owners.chunks, cx)? { return Ok(false); }
     let grant = cx.retained_grant();
     let maximum = grant.maximum_copy_bytes.saturating_sub(std::mem::size_of::<Chunk>())
         .min(grant.maximum_capacity_bytes).min(BACKDROP_COPY_BYTES);
     if grant.maximum_items == 0 || grant.maximum_depth < 1 || maximum == 0 { return Ok(false); }
     let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "layout page background fragment is invalid");
     let mut bytes = [0; BACKDROP_ROW_BYTES];
     let len = if let Some(page) = self.drawing_page.and_then(|index| snapshot.pages.get(index)) {
         let row = if self.index == 0 {
             PageBackdropRow::page(page.width as f32, page.height as f32, self.blueprint)
         } else {
             let (kind, rect) = visible_page_guide_at(page, self.chrome, self.index - 1).ok_or_else(invalid)?;
             PageBackdropRow::guide(kind, &rect)
         };
         bytes[0] = if self.index == 0 { b'[' } else { b',' };
         let mut target = &mut bytes[1..];
         row.write_json(&mut target).map_err(|_| invalid())?;
         BACKDROP_ROW_BYTES - target.len()
     } else {
         bytes[..2].copy_from_slice(b"[]");
         2
     };
     let end = (self.backdrop_byte + maximum).min(len);
     let raw = std::str::from_utf8(&bytes[self.backdrop_byte..end]).map_err(|_| invalid())?;
     if drawing::copy(&mut self.owners.chunks, &mut self.bytes, raw, cx)? {
         self.backdrop_byte = end;
         if end == len {
             self.backdrop_byte = 0;
             self.index += 1;
             if self.index == self.backdrop_rows {
                 self.phase = if self.drawing_page.is_some() { 1 } else { 8 };
                 self.index = 0;
             }
         }
     }
     Ok(false)
 }
 fn push(&mut self, value: String, start: usize, end: usize) -> Result<(), String> {
    let bytes = self.bytes.checked_add(end - start).ok_or("layout-render-byte-overflow")?;
    self.owners.chunks.try_push(Chunk { value, start, end }).map_err(|_| "layout-render-chunk-reservation")?;
    self.bytes = bytes;
    Ok(())
 }
 /// 📍️ Hands a painted glyph to the caret stops of the edited story and to the mark of the highlighted one.
 fn gather(&mut self,snapshot:&LayoutSnapshot,glyph:LayoutParagraphGlyph)->Result<(),String>{
    let Some(key)=self.owners.keys.get(self.piece).copied()else{return Ok(())};
    let Some(run)=self.owners.list.as_ref().and_then(|list|list.text_runs[key.index].deferred)else{return Ok(())};
    let edited=self.owners.edit.as_ref().is_some_and(|edit|edit.wants(run.story));
    let marked=!run.bars&&self.owners.highlight.as_ref().is_some_and(|highlight|highlight.wants(run.story));
    if !edited&&!marked{return Ok(());}
    let place=self.owners.text.glyph_place(snapshot,glyph)?;
    if let Some(highlight)=self.owners.highlight.as_mut().filter(|_|marked){highlight.push(&place);}
    if let Some(edit)=self.owners.edit.as_mut().filter(|_|edited){if let Some(region)=self.owners.text.glyph_region(glyph.source,glyph.glyph)?{edit.push(key.index,&place,region.rect.x);}}
    Ok(())
 }
 fn fragment(&mut self,value:String)->Result<(),String>{let end=value.len();self.push(value,0,end)}
 fn piece_ref(list:&DisplayList,key:Key)->StackPiece<'_>{match key.bucket{0=>StackPiece::Stroke(&list.strokes[key.index]),1=>StackPiece::Rect(&list.rects[key.index]),2=>StackPiece::Image(&list.images[key.index]),3=>StackPiece::FrameStroke(&list.frame_strokes[key.index]),4=>StackPiece::Text(&list.text_runs[key.index]),_=>StackPiece::Card(&list.cards[key.index])}}
 fn step(&mut self,snapshot:&LayoutSnapshot,paragraph:Option<LayoutParagraphTurn>)->Result<(),String>{if snapshot as*const LayoutSnapshot as usize!=self.source{return Err("layout-render-original-source-changed".into());}match self.phase{
  1=>{if self.bucket==6{self.sort=Some(HeapSortCursor::new(self.owners.keys.len()));self.phase=2;return Ok(());}let list=self.owners.list.as_ref().unwrap();let stack=match self.bucket{0=>list.strokes.get(self.index).map(|x|x.stack),1=>list.rects.get(self.index).map(|x|x.stack),2=>list.images.get(self.index).map(|x|x.stack),3=>list.frame_strokes.get(self.index).map(|x|x.stack),4=>list.text_runs.get(self.index).map(|x|x.stack),_=>list.cards.get(self.index).map(|x|x.stack)};if let Some(stack)=stack{self.owners.keys.try_push(Key{stack,bucket:self.bucket,index:self.index}).map_err(|_|"layout-render-key-reservation")?;self.index+=1;}else{self.index=0;self.bucket+=1;}},
  2=>{let sort=self.sort.as_mut().unwrap();match sort.next(){HeapSortWork::Advance=>sort.advance(None).map_err(|_|"layout-render-sort")?,HeapSortWork::Compare{left,right}=>{let a=*self.owners.keys.get(left).unwrap();let b=*self.owners.keys.get(right).unwrap();sort.advance(Some((a.stack,a.bucket,a.index).cmp(&(b.stack,b.bucket,b.index)))).map_err(|_|"layout-render-sort")?;},HeapSortWork::Swap{left,right}=>{let a=*self.owners.keys.get(left).unwrap();let b=*self.owners.keys.get(right).unwrap();*self.owners.keys.get_mut(left).unwrap()=b;*self.owners.keys.get_mut(right).unwrap()=a;sort.advance(None).map_err(|_|"layout-render-sort")?;},HeapSortWork::Complete=>self.phase=11}},
  3=>{let Some(key)=self.owners.keys.get(self.piece).copied()else{if let Some(mark)=self.owners.highlight.take().and_then(|highlight|highlight.layer()){self.fragment(format!(",{mark}"))?;}if !self.owners.overlay.is_empty(){self.fragment(",".into())?;let overlay=std::mem::take(&mut self.owners.overlay);let end=overlay.len()-1;self.push(overlay,1,end)?;}let edit=match self.owners.edit.take(){Some(edit)=>edit.layer(snapshot),None=>None};self.fragment(edit.map_or_else(||"]".into(),|layer|format!(",{layer}]")))?;self.phase=8;return Ok(());};if key.bucket==4{let run=&mut self.owners.list.as_mut().unwrap().text_runs[key.index];if let Some(region)=run.deferred{if region.width<=0.0||region.height<=0.0{self.piece+=1;return Ok(());}if !self.owners.text.flow_projection_ready(){self.flow_demand=Some(self.owners.text.flow_projection_demand(snapshot).map_err(|error|error.to_string())?);return Ok(());}self.owners.text.begin_addressed_frame(snapshot,region.page_index.ok_or("layout-render-page-address")?,region.parent,region.frame_index,region.bars)?;}else{let content=std::mem::take(&mut run.content);if let Err((error,content))=self.owners.text.begin_label(content,run.origin_x,run.origin_y,run.font_size,run.color,run.rotation,run.center,1e9){run.content=content;return Err(error.into());}}self.phase=4;return Ok(());}if key.bucket==5{let card=&self.owners.list.as_ref().unwrap().cards[key.index];let view=crate::scene::cards::advance(card);if !view.status.done(){self.card_turns=self.card_turns.saturating_add(1);if self.card_turns<CARD_TURNS_PER_RENDER{return Ok(());}crate::scene::cards::request_refresh();}let nodes=crate::scene::cards::view_layers(card,&view);if !nodes.is_empty(){self.fragment(",".into())?;self.fragment(nodes.join(","))?;}self.piece+=1;self.work+=1;return Ok(());}let drawing_bounds=if key.bucket==2{self.owners.list.as_ref().unwrap().images[key.index].drawing_bounds}else{None};let list=self.owners.list.as_ref().unwrap();let mut layers=Vec::new();let mut plan_index=key.index;let mut frame_index=key.index;append_piece_layers(&mut layers,Self::piece_ref(list,key),self.blueprint,self.chrome,&mut plan_index,&mut frame_index);if !layers.is_empty(){let raw=serde_json::to_string(&layers).map_err(|e|e.to_string())?;self.fragment(",".into())?;let end=raw.len()-1;self.push(raw,1,end)?;}self.piece+=1;if let Some([x,y,width,height,rotation])=drawing_bounds{self.owners.drawing.begin(crate::scene::drawing_planning::DrawingSourceAddress::Document,crate::scene::drawing_planning::DrawingPlacement::Content,semio_s_artifact_layout_layout_model::LayoutBounds{x,y,width,height,rotation})?;self.drawing_source=Some(DrawingSourceAddress::Document);self.drawing_demand=Default::default();self.drawing_resume=3;self.phase=11;}},
  4=>{match paragraph.ok_or("layout-render-funded-paragraph-turn-required")?{LayoutParagraphTurn::Pending=>{},LayoutParagraphTurn::Complete=>{self.phase=OVERSET_PHASE;},LayoutParagraphTurn::Glyph(glyph)=>{self.gather(snapshot,glyph)?;self.glyph=Some(glyph);self.segment=0;self.phase=5;}}},
  OVERSET_PHASE=>{let key=*self.owners.keys.get(self.piece).ok_or("layout-render-piece-missing")?;if self.blueprint{let run=&self.owners.list.as_ref().unwrap().text_runs[key.index];if let Some(region)=run.deferred{let page=region.page_index.ok_or("layout-render-page-address")?;if let Some(bounds)=self.owners.text.overset_bounds(snapshot,self.owners.preview.as_ref(),page,region.parent,region.frame_index)?{let mark=overset_mark(&run.object_id,[bounds.x,bounds.y,bounds.width,bounds.height,bounds.rotation],self.camera[2])?;self.fragment(format!(",{mark}"))?;}}}self.piece+=1;self.phase=3;},
  5=>{let row=self.glyph.unwrap();let key=*self.owners.keys.get(self.piece).unwrap();let id=&self.owners.list.as_ref().unwrap().text_runs[key.index].object_id;let id=serde_json::to_string(&format!("{id}.glyph.{}",row.glyph)).map_err(|e|e.to_string())?;self.fragment(format!(r#",{{"id":{id},"kind":"path","fillRule":"nonzero","segments":["#))?;self.phase=6;},
  6=>{let row=self.glyph.unwrap();if let Some(segment)=self.owners.text.segment(row.source,row.glyph,self.segment)?{let glyph=self.owners.text.glyph(row.source,row.glyph)?;let value=segment_json(&segment,glyph.origin[1],row.italic,row.rotation,row.center)?;self.fragment(if self.segment==0{value}else{format!(",{value}")})?;self.segment+=1;}else{self.phase=7;}},
  7=>{let color=self.glyph.unwrap().color;self.fragment(format!(r#"],"fill":{{"color":[{},{},{},{}]}}}}"#,color[0],color[1],color[2],color[3]))?;self.glyph=None;self.phase=4;},
  8=>{self.owners.output.try_reserve_exact(self.bytes).map_err(|_|"layout-render-output-admission")?;self.phase=9;},
  9=>{let Some(chunk)=self.owners.chunks.get(self.join)else{self.phase=10;return Ok(());};let at=chunk.start+self.join_byte;if at==chunk.end{self.join+=1;self.join_byte=0;return Ok(());}let mut end=(at+JOIN_BYTES).min(chunk.end);while !chunk.value.is_char_boundary(end){end-=1;}self.owners.output.push_str(&chunk.value[at..end]);self.join_byte+=end-at;},
  _=>return Err("layout-render-stage-invalid".into()),
 }self.work+=1;Ok(())}
 fn page_reservation(&self)->Option<(bool,usize)>{if self.phase==1&&!self.owners.keys.has_reserved_slot(){return Some((true,usize::MAX));}if ((3..=7).contains(&self.phase)||self.phase==OVERSET_PHASE)&&self.owners.chunks.capacity()-self.owners.chunks.len()<4{return Some((false,usize::MAX));}None}
 pub fn demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{use semio_framework_value::RetirementDemand;if self.phase==BACKDROP_PHASE{return self.backdrop_demand(maximum_body_bytes);}if (11..=17).contains(&self.phase){return self.drawing_publication_demand(maximum_body_bytes);}if let Some(demand)=self.flow_demand{return Ok(demand);}if self.phase==4{return self.owners.text.next_demand();}if let Some((keys,limit))=self.page_reservation(){let demand=if keys{RetirementDemand{copy_bytes:self.owners.keys.next_capacity_copy_byte_demand(limit)?,capacity_bytes:self.owners.keys.next_capacity_allocation_bytes(limit)?.unwrap_or(0),depth:self.owners.keys.next_capacity_depth_demand(limit)? ,..Default::default()}}else{RetirementDemand{copy_bytes:self.owners.chunks.next_capacity_copy_byte_demand(limit)?,capacity_bytes:self.owners.chunks.next_capacity_allocation_bytes(limit)?.unwrap_or(0),depth:self.owners.chunks.next_capacity_depth_demand(limit)?,..Default::default()}};return Ok(demand);}Ok(match self.phase{8=>RetirementDemand{capacity_bytes:self.bytes.saturating_sub(self.owners.output.capacity()),depth:1,..Default::default()},9=>{let bytes=self.owners.chunks.get(self.join).map_or(0,|chunk|{let at=chunk.start+self.join_byte;let text=&chunk.value[at..chunk.end];let first=text.chars().next().map_or(0,char::len_utf8);let mut bytes=text.len().min(JOIN_BYTES).min(maximum_body_bytes).max(first);while !text.is_char_boundary(bytes){bytes-=1;}bytes});RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}},_=>RetirementDemand{depth:1,..Default::default()}})}
 pub fn advance(&mut self,snapshot:&LayoutSnapshot,artifact:Option<&semio_plugin::ArtifactView<'_,LayoutSnapshot>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    self.advance_from_source(snapshot,artifact,cx,#[cfg(test)] None)
 }
 fn advance_from_source(&mut self,snapshot:&LayoutSnapshot,artifact:Option<&semio_plugin::ArtifactView<'_,LayoutSnapshot>>,cx:&mut semio_framework_job::StepContext<'_>,#[cfg(test)] issued:Option<&[semio_framework_io_ports::ChildAdmissionRead<'_>;2]>)->Result<bool,semio_framework_job::OriginalTurnFailure>{use semio_framework_value::{ValueError,ValueRefusalKind,RetainedCloneProgress};if self.needs_inputs(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"layout render inputs are unavailable").into());}if cx.should_yield()||cx.is_cancelled(){return Ok(false);}if self.phase==10{return Ok(true);}if (11..=17).contains(&self.phase){return self.advance_drawing(snapshot,artifact,cx,#[cfg(test)] issued);}if snapshot as*const LayoutSnapshot as usize!=self.source{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"layout render original source changed").into());}if self.phase==BACKDROP_PHASE{return self.advance_backdrop(snapshot,cx);}if self.flow_demand.is_some(){cx.set_stage("layout.render.text-flow");let grant=cx.retained_grant();let Some((result,work))=cx.with_original_effect(grant,|_,effect|{let result=self.owners.text.prepare_flow_projection(snapshot,effect);crate::scene::metadata_index::record_native_step(effect)?;result})?else{return Ok(false)};cx.consume_work(work);cx.consume_retained(self.owners.text.flow_projection_last_receipt())?;result?;self.flow_demand=if self.owners.text.flow_projection_ready(){None}else{Some(self.owners.text.flow_projection_demand(snapshot)?)};return Ok(false);}cx.set_stage(match self.phase{1|2=>"layout.render.order",3=>"layout.render.frames",4..=7=>"layout.render.paragraph",_=>"layout.render.publish"});if self.phase==4{let grant=cx.retained_grant();let Some((result,work))=cx.with_original_effect(grant,|_,effect|{let result=self.owners.text.advance_one_funded(snapshot,self.owners.preview.as_ref(),effect);crate::scene::metadata_index::record_native_step(effect)?;result})?else{return Ok(false)};cx.consume_work(work);cx.consume_retained(self.owners.text.last_receipt())?;let turn=result?;self.step(snapshot,Some(turn)).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"layout render funded paragraph handoff failed"))?;return Ok(false);}if let Some((keys,limit))=self.page_reservation(){let grant=cx.retained_grant();if let Some((result,work))=cx.with_original_effect(grant,|_,effect|if keys{self.owners.keys.reserve_capacity_one_funded(limit,effect).result}else{self.owners.chunks.reserve_capacity_one_funded(limit,effect).result})?{cx.consume_work(work);drawing::debit_reservation(cx,result)?;}return Ok(false);}let before=self.owners.output.capacity();let joined=self.owners.output.len();if self.phase==9{let budget=cx.retained_grant().maximum_copy_bytes;if budget==0{return Ok(false);}self.copy_one(budget.min(JOIN_BYTES));}else{self.step(snapshot,None).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"layout render paragraph failed"))?;}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:self.owners.output.len()-joined,retained_capacity_bytes:self.owners.output.capacity()-before,..Default::default()})?;cx.consume_fuel(1);Ok(self.phase==10)}
 fn copy_one(&mut self,maximum_bytes:usize){let Some(chunk)=self.owners.chunks.get(self.join)else{self.phase=10;return;};let at=chunk.start+self.join_byte;if at==chunk.end{self.join+=1;self.join_byte=0;return;}let mut end=(at+maximum_bytes).min(chunk.end);while !chunk.value.is_char_boundary(end){end-=1;}if end==at{return;}self.owners.output.push_str(&chunk.value[at..end]);self.join_byte+=end-at;}
 /// 🎬️ The published scene: the window's camera and framing request over the joined layers.
 pub fn take_scene(&mut self) -> semio_plugin::Canvas2dScene {
     let [x, y, zoom] = self.camera;
     semio_plugin::Canvas2dScene { framing: self.framing.take(), ..semio_plugin::Canvas2dScene::base(x, y, zoom, std::mem::take(&mut self.owners.output)) }
 }
 pub fn take_tree(&mut self, surface: &str, name: &str) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
     let node = semio_plugin::scene_surface(surface, semio_plugin::app::SurfaceKind::Canvas2d, &self.take_scene(), name, None)?;
     Ok(semio_plugin::built_to_component_tree(node))
 }
}
/// 🚩️ The canvas-only mark of a story that does not fit its last frame: a red square with a cut-out plus in the frame's lower
/// right corner, the same size on screen at every zoom.
fn overset_mark(object_id:&str,[x,y,width,height,rotation]:[f64;5],zoom:f64)->Result<String,String>{
    let side=OVERSET_MARK/zoom.max(0.0001);
    let(sin,cos)=rotation.sin_cos();
    let(cx,cy)=(x+width*0.5,y+height*0.5);
    let(left,top)=(x+width-side,y+height-side);
    let turned=|[u,v]:[f64;2]|{let(px,py)=(left+u*side-cx,top+v*side-cy);[cx+px*cos-py*sin,cy+px*sin+py*cos]};
    let square=[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]];
    let plus=[[0.4,0.2],[0.4,0.4],[0.2,0.4],[0.2,0.6],[0.4,0.6],[0.4,0.8],[0.6,0.8],[0.6,0.6],[0.8,0.6],[0.8,0.4],[0.6,0.4],[0.6,0.2]];
    let segments:Vec<_>=[&square[..],&plus[..]].into_iter().flat_map(|ring|ring.iter().enumerate().map(|(at,point)|json!({"kind":if at==0{"move"}else{"line"},"to":turned(*point)})).chain([json!({"kind":"close"})])).collect();
    serde_json::to_string(&json!({"id":format!("{object_id}.overset"),"kind":"path","fillRule":"nonzero","segments":segments,"fill":{"color":[0.86,0.15,0.15,1.0]}})).map_err(|error|error.to_string())
}
fn segment_json(segment:&PathSegment,baseline:f64,italic:bool,rotation:f32,center:[f32;2])->Result<String,String>{let map=|point:[f64;2]|{let x=point[0]-if italic{(point[1]-baseline)*0.22}else{0.0};let y=point[1];let(sin,cos)=f64::from(rotation).sin_cos();[f64::from(center[0])+(x-f64::from(center[0]))*cos-(y-f64::from(center[1]))*sin,f64::from(center[1])+(x-f64::from(center[0]))*sin+(y-f64::from(center[1]))*cos]};let value=match segment{PathSegment::Move{to}=>json!({"kind":"move","to":map(*to)}),PathSegment::Line{to}=>json!({"kind":"line","to":map(*to)}),PathSegment::Quad{ctrl,to}=>json!({"kind":"quad","ctrl":map(*ctrl),"to":map(*to)}),PathSegment::Cubic{ctrl1,ctrl2,to}=>json!({"kind":"cubic","ctrl1":map(*ctrl1),"ctrl2":map(*ctrl2),"to":map(*to)}),PathSegment::Close=>json!({"kind":"close"}),_=>return Err("layout-render-outline-not-resolved".into())};serde_json::to_string(&value).map_err(|e|e.to_string())}

#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod tests;

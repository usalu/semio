//! 🧺️ Assembles one archive's original buffers and images under the released typed document.
use super::{buffer_rows::BufferRows,buffer_uri::BufferUri,retirement};
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
 io::{data_uri,import::BufferSource,scene_assembly::{SourceArchive,StableSource}},
 schema::snapshot::GltfDocument,
};
use std::mem::size_of;
type Files=Vec<(String,Vec<u8>)>;
fn invalid(message:&'static str)->ValueError{ValueError::invariant(message)}
fn limited()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"archive resources exceed their budget")}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Scan,Rows,Directory,Buffer,BinBegin,BinCopy,Inline,InlineAppend,InlineClose,EmptyAppend,FindBuffer,CopyBuffer,FinishBuffer,ClearBuffer,BodyAppend,BodyClose,Images,FindImage,CopyImage,FinishImage,ReplaceImage,RetireUri,Done,Closing}
/// 🧳️ Retains one resource row or image replacement until it is safely transferred or retired.
pub(super) struct ArchiveResources{
 binding:Option<OriginalSourceBinding>,source:usize,document:usize,archive:usize,has_bin:bool,
 phase:Phase,after_retire:Phase,scan:usize,image:usize,remaining:usize,external:bool,resolved:bool,ticks:u64,
 rows:Option<BufferRows>,inline:BufferUri,body:ControlledRetirement<Vec<u8>>,image_uri:ControlledRetirement<String>,old_uri:ControlledRetirement<String>,empty_body:Vec<u8>,
}
impl ArchiveResources{
 /// 🌱️ Starts before any source borrow; the GLB layout has already validated whether a BIN exists.
 pub(super) fn new(has_bin:bool)->Self{Self{binding:None,source:0,document:0,archive:0,has_bin,phase:Phase::Scan,after_retire:Phase::Done,scan:0,image:0,remaining:1<<30,external:false,resolved:false,ticks:0,rows:None,inline:Default::default(),body:ControlledRetirement::empty(),image_uri:ControlledRetirement::empty(),old_uri:ControlledRetirement::empty(),empty_body:Vec::new()}}
 fn enter(&mut self,source:&StableSource<Files>,archive:usize,document:&GltfDocument,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.phase==Phase::Closing{return Err(invalid("archive resources are closing").into())}
  if self.binding.is_some_and(|b|!b.matches(cx))||self.binding.is_some()&&(self.source!=source as *const _ as usize||self.document!=document as *const _ as usize||self.archive!=archive){return Err(invalid("archive resources original owner changed").into())}
  let copy=size_of::<Option<OriginalSourceBinding>>()+6*size_of::<usize>()+size_of::<u64>()+2*size_of::<Phase>()+2*size_of::<bool>();
  let p=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}
  cx.consume_fuel(1);cx.consume_retained(p)?;self.ticks=self.ticks.wrapping_add(1);
  if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.source=source as *const _ as usize;self.document=document as *const _ as usize;self.archive=archive}Ok(true)
 }
 fn rows(&mut self)->Result<&mut BufferRows,OriginalTurnFailure>{self.rows.as_mut().ok_or_else(||invalid("archive buffer rows absent").into())}
 fn paid_swap(&mut self,document:&mut GltfDocument,image:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let copy=3*size_of::<Option<String>>()+size_of::<usize>();let p=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}
  if self.old_uri.original().is_some(){return Err(invalid("old URI owner is occupied").into())}
  let new_len=if image{self.image_uri.original().ok_or_else(||invalid("archive image URI absent"))?.len()}else{0};
  let remaining=self.remaining.checked_sub(new_len).ok_or_else(limited)?;
  cx.consume_fuel(1);cx.consume_retained(p)?;
  let old=if image{let replacement=self.image_uri.take_original().ok_or_else(||invalid("archive image URI cannot transfer"))?;document.images.get_mut(self.image).ok_or_else(||invalid("archive image ordinal absent"))?.uri.replace(replacement)}else{let ordinal=self.rows.as_ref().and_then(BufferRows::next_ordinal).ok_or_else(||invalid("archive buffer ordinal absent"))?;document.buffers.get_mut(ordinal).ok_or_else(||invalid("archive buffer missing"))?.uri.take()};
  *self.old_uri.original_slot_mut().ok_or_else(||invalid("old URI owner is closing"))?=old;self.remaining=remaining;Ok(true)
 }
 /// ⏭️ Advances one paid resource action while the document remains at its original address.
 pub(super) fn advance(&mut self,source:&StableSource<Files>,package:&mut SourceArchive,archive:usize,document:&mut Option<GltfDocument>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let doc=document.as_ref().ok_or_else(||invalid("archive typed document is absent"))?;if !self.enter(source,archive,doc,cx)?{return Ok(false)}
  match self.phase{
   Phase::Scan=>{
    let total=doc.buffers.len().checked_add(doc.images.len()).ok_or_else(||limited())?;
    if self.scan==total{self.phase=Phase::Rows;return Ok(false)}
    let uri=if self.scan<doc.buffers.len(){doc.buffers[self.scan].uri.as_deref()}else{doc.images[self.scan-doc.buffers.len()].uri.as_deref()};
    if let Some(uri)=uri{if data_uri::has_scheme(uri){self.remaining=self.remaining.checked_sub(uri.len()).ok_or_else(limited)?}else{self.external=true}}self.scan+=1;
   }
   Phase::Rows=>{
    if self.rows.is_none(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<BufferRows>>(),..Default::default()};if cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;self.rows=Some(BufferRows::new(doc.buffers.len(),self.remaining));return Ok(false)}
    if self.rows()?.prepare(cx)?{self.phase=if self.external{Phase::Directory}else{Phase::Buffer}}
   }
   Phase::Directory=>{if package.prepare_directory(source,archive,cx)?{self.phase=Phase::Buffer}}
   Phase::Buffer=>{
    let Some(ordinal)=self.rows()?.next_ordinal() else{self.remaining=self.rows()?.remaining_bytes();self.phase=Phase::Images;return Ok(false)};
    self.phase=match BufferSource::for_buffer(&doc.buffers[ordinal],ordinal){BufferSource::GlbBin if self.has_bin=>Phase::BinBegin,BufferSource::GlbBin|BufferSource::Missing=>Phase::EmptyAppend,BufferSource::DataUri(_)=>Phase::Inline,BufferSource::External(_)=>Phase::FindBuffer};
   }
   Phase::BinBegin=>{let ordinal=self.rows()?.next_ordinal().ok_or_else(||invalid("BIN ordinal absent"))?;let len=doc.buffers[ordinal].byte_length;if len>self.rows()?.remaining_bytes(){return Err(limited().into())}if package.begin_bin(source,archive,len,cx)?{self.phase=Phase::BinCopy}}
   Phase::BinCopy=>{if package.advance_bin(source,archive,&mut self.body,cx)?{self.phase=Phase::BodyAppend}}
   Phase::Inline=>{let ordinal=self.rows()?.next_ordinal().ok_or_else(||invalid("inline buffer ordinal absent"))?;let limit=self.rows()?.remaining_bytes();if self.inline.step(doc,ordinal,limit,cx)?{self.phase=Phase::InlineAppend}}
   Phase::InlineAppend=>{let rows=self.rows.as_mut().ok_or_else(||invalid("archive rows absent"))?;let ordinal=rows.next_ordinal().ok_or_else(||invalid("inline ordinal absent"))?;let bytes=self.inline.output_mut(cx).ok_or_else(||invalid("inline bytes absent"))?;if rows.append(ordinal,bytes,cx)?{self.phase=Phase::InlineClose}}
   Phase::InlineClose=>{if self.inline.close(cx)?&&self.inline.reset(cx)?{self.phase=Phase::Buffer}}
   Phase::EmptyAppend=>{let rows=self.rows.as_mut().ok_or_else(||invalid("archive rows absent"))?;let ordinal=rows.next_ordinal().ok_or_else(||invalid("empty buffer ordinal absent"))?;if rows.append(ordinal,&mut self.empty_body,cx)?{self.phase=Phase::Buffer}}
   Phase::FindBuffer=>{let ordinal=self.rows()?.next_ordinal().ok_or_else(||invalid("external buffer ordinal absent"))?;if let Some(found)=package.find_buffer(source,archive,doc,ordinal,cx)?{self.resolved=found.is_some();self.phase=if self.resolved{Phase::CopyBuffer}else{Phase::FinishBuffer}}}
   Phase::CopyBuffer=>{let ordinal=self.rows()?.next_ordinal().ok_or_else(||invalid("external buffer ordinal absent"))?;let limit=self.rows()?.remaining_bytes();if package.advance_buffer(source,archive,doc,ordinal,limit,&mut self.body,cx)?{self.phase=Phase::FinishBuffer}}
   Phase::FinishBuffer=>{let ordinal=self.rows()?.next_ordinal().ok_or_else(||invalid("external buffer ordinal absent"))?;if package.finish_buffer(source,archive,doc,ordinal,cx)?{self.phase=if self.resolved{Phase::ClearBuffer}else{Phase::EmptyAppend}}}
   Phase::ClearBuffer=>{if self.paid_swap(document.as_mut().unwrap(),false,cx)?{self.after_retire=Phase::BodyAppend;self.phase=Phase::RetireUri}}
   Phase::BodyAppend=>{let rows=self.rows.as_mut().ok_or_else(||invalid("archive rows absent"))?;let ordinal=rows.next_ordinal().ok_or_else(||invalid("buffer ordinal absent"))?;let body=self.body.original_mut().ok_or_else(||invalid("archive body absent"))?;if rows.append(ordinal,body,cx)?{self.phase=Phase::BodyClose}}
   Phase::BodyClose=>{if retirement::step(&mut self.body,cx)?{self.body=ControlledRetirement::empty();self.phase=Phase::Buffer}}
   Phase::Images=>{if self.image==doc.images.len(){self.phase=Phase::Done}else{match doc.images[self.image].uri.as_deref(){Some(uri) if !data_uri::has_scheme(uri)=>self.phase=Phase::FindImage,_=>self.image+=1}}}
   Phase::FindImage=>{if let Some(found)=package.find_image(source,archive,doc,self.image,cx)?{self.resolved=found.is_some();self.phase=if self.resolved{Phase::CopyImage}else{Phase::FinishImage}}}
   Phase::CopyImage=>{if package.advance_image(source,archive,doc,self.image,self.remaining,&mut self.image_uri,cx)?{self.phase=Phase::FinishImage}}
   Phase::FinishImage=>{if package.finish_image(source,archive,doc,self.image,cx)?{if self.resolved{self.phase=Phase::ReplaceImage}else{self.image+=1;self.phase=Phase::Images}}}
   Phase::ReplaceImage=>{if self.paid_swap(document.as_mut().unwrap(),true,cx)?{self.after_retire=Phase::Images;self.image+=1;self.phase=Phase::RetireUri}}
   Phase::RetireUri=>{if retirement::step(&mut self.old_uri,cx)?{self.old_uri=ControlledRetirement::empty();self.phase=self.after_retire}}
   Phase::Done=>return Ok(true),Phase::Closing=>return Err(invalid("archive resources are closing").into()),
  }Ok(self.phase==Phase::Done)
 }
 /// 🤝️ Lends the settled original buffer rows to the same-source snapshot admission.
 pub(super) fn settled_slot(&mut self,cx:&StepContext<'_>)->Option<&mut Option<Vec<Vec<u8>>>>{if self.phase!=Phase::Done||!self.binding.is_some_and(|b|b.matches(cx)){return None}self.rows.as_mut()?.settled_slot(cx)}
 pub(super) fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.inline.needs_close(){self.inline.close_demands(body)}else if !self.old_uri.terminal_is_empty(){self.old_uri.selected_demand(body)}else if !self.image_uri.terminal_is_empty(){self.image_uri.selected_demand(body)}else if !self.body.terminal_is_empty(){self.body.selected_demand(body)}else if let Some(rows)=self.rows.as_ref().filter(|r|!r.empty()){rows.close_demands(body)}else{Ok(Default::default())}}
 /// ♻️ Returns every local child while the caller keeps the archive and typed document alive.
 pub(super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|b|!b.matches(cx)){return Err(invalid("archive resources retirement caller changed").into())}self.phase=Phase::Closing;if self.inline.needs_close(){self.inline.close(cx)?;return Ok(false)}if !self.old_uri.terminal_is_empty(){retirement::step(&mut self.old_uri,cx)?;return Ok(false)}if !self.image_uri.terminal_is_empty(){retirement::step(&mut self.image_uri,cx)?;return Ok(false)}if !self.body.terminal_is_empty(){retirement::step(&mut self.body,cx)?;return Ok(false)}if let Some(rows)=self.rows.as_mut().filter(|r|!r.empty()){rows.close(cx)?;return Ok(false)}Ok(self.empty())}
 pub(super) fn empty(&self)->bool{!self.inline.needs_close()&&self.old_uri.terminal_is_empty()&&self.image_uri.terminal_is_empty()&&self.body.terminal_is_empty()&&self.rows.as_ref().is_none_or(BufferRows::empty)}
}

#[cfg(test)]
#[path="archive-resources-tests.rs"]
mod tests;

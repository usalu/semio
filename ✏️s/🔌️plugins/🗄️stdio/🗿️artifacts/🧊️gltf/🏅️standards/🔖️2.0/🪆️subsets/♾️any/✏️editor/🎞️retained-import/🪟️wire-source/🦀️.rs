//! 🪟️ Bounded JSON and GLB range selection over frozen original file bytes.
use super::pending::Files;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{GlbChunkCursor,GlbChunkError};
use std::ops::Range;

const TAIL_WORK:usize=1024;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"the glTF binary container is invalid")}
/// 🏷️ The selected original file's wire format.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WireKind{Json,Glb}
/// 🪟️ Turn-local immutable JSON and original BIN range.
pub struct WireView<'a>{pub ordinal:usize,pub kind:WireKind,pub json:&'a [u8],pub json_range:Range<usize>,pub bin_range:Option<Range<usize>>,pub opaque_count:usize}

/// 🧵️ Retains only source identity, a bounded GLB cursor, and owned ranges.
#[derive(Default)]
pub struct WireSource{binding:Option<OriginalSourceBinding>,files:usize,count:usize,ordinal:usize,source:usize,length:usize,phase:u8,cursor:Option<GlbChunkCursor>,json:Option<Range<usize>>,bin:Option<Range<usize>>,kind:Option<WireKind>,opaque_count:usize,failure:Option<GlbChunkError>,ready:bool,work:u64}
impl WireSource{
 pub fn ready(&self)->bool{self.ready}
 pub fn work_done(&self)->u64{self.work}
 pub fn opaque_count(&self)->usize{self.opaque_count}
 pub fn failure(&self)->Option<GlbChunkError>{self.failure}
 pub fn kind(&self)->Option<WireKind>{self.ready.then_some(self.kind).flatten()}
 pub fn json_range(&self)->Option<Range<usize>>{if self.ready{self.json.clone()}else{None}}
 pub fn bin_range(&self)->Option<Range<usize>>{if self.ready{self.bin.clone()}else{None}}
 fn bytes<'a>(&self,files:&'a Files,ordinal:usize,cx:&StepContext<'_>)->Result<&'a [u8],ValueError>{
  if self.binding.is_some_and(|binding|!binding.matches(cx))||self.binding.is_some()&&(self.files!=files.as_ptr() as usize||self.count!=files.len()||self.ordinal!=ordinal){return Err(ValueError::invariant("wire source owner changed"))}let bytes=files.get(ordinal).ok_or_else(||ValueError::invariant("wire source ordinal is invalid"))?.1.as_slice();if self.binding.is_some()&&(self.source!=bytes.as_ptr() as usize||self.length!=bytes.len()){return Err(ValueError::invariant("wire source bytes changed"))}Ok(bytes)
 }
 /// ⏱️ Reads at most one fixed GLB header, or a bounded tail of JSON padding, per turn.
 pub fn step(&mut self,files:&Files,ordinal:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;let bytes=self.bytes(files,ordinal,cx)?;if self.ready{return Ok(true)}if let Some(error)=self.failure{return Err(self.refuse(error).into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}let grant=cx.retained_grant();let copy=std::mem::size_of::<Self>();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}let available=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX);let minimum=match self.phase{0=>16,1=>12,2=>4,_=>1};if available<minimum{return Ok(false)}if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.files=files.as_ptr() as usize;self.count=files.len();self.ordinal=ordinal;self.source=bytes.as_ptr() as usize;self.length=bytes.len()}
  let mut work=minimum;let mut error=None;match self.phase{
   0=>{if bytes.starts_with(b"glTF"){match GlbChunkCursor::start(bytes){Ok(cursor)=>{self.cursor=Some(cursor);self.kind=Some(WireKind::Glb);self.phase=1},Err(failure)=>error=Some(failure)}}else{let start=if bytes.starts_with(b"\xef\xbb\xbf"){3}else{0};self.kind=Some(WireKind::Json);self.json=Some(start..bytes.len());self.ready=true;self.phase=4}},
   1=>match self.cursor.as_mut().expect("GLB cursor exists").advance(bytes){Ok(true)=>self.phase=2,Ok(false)=>{},Err(failure)=>error=Some(failure)},
   2=>match self.cursor.take().expect("GLB cursor exists").finish(){Ok(ranges)=>{self.json=Some(ranges.json);self.bin=ranges.bin;self.opaque_count=ranges.opaque_count;self.phase=3},Err(failure)=>error=Some(failure)},
   3=>{let range=self.json.as_mut().expect("GLB JSON range exists");if range.end==range.start{self.ready=true;self.phase=4;work=1}else{work=0;let budget=available.min(TAIL_WORK);while work<budget&&!cx.is_cancelled(){if range.end==range.start{self.ready=true;self.phase=4;break}work+=1;match bytes[range.end-1]{0|b' '|b'\t'|b'\n'|b'\r'=>range.end-=1,_=>{self.ready=true;self.phase=4;break}}}}},
   _=>return Err(ValueError::invariant("wire source phase is invalid").into())
  }
  self.work=self.work.saturating_add(work as u64);cx.consume_work(work as u128);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;if let Some(failure)=error{self.failure=Some(failure);return Err(self.refuse(failure).into())}Ok(self.ready)
 }
 fn refuse(&self,_:GlbChunkError)->ValueError{invalid()}
 /// 📖️ Reborrows the exact selected original slice after all checks have succeeded.
 pub fn view<'a>(&self,files:&'a Files,cx:&mut StepContext<'_>)->Result<Option<WireView<'a>>,OriginalTurnFailure>{
  let bytes=self.bytes(files,self.ordinal,cx)?;if !self.ready||cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(None)}cx.consume_fuel(1);let range=self.json.as_ref().expect("ready JSON range").clone();Ok(Some(WireView{ordinal:self.ordinal,kind:self.kind.expect("ready wire kind"),json:&bytes[range.clone()],json_range:range,bin_range:self.bin.clone(),opaque_count:self.opaque_count}))
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

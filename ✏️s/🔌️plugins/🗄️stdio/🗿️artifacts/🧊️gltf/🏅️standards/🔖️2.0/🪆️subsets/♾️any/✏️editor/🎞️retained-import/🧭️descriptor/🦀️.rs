//! 🧭️ Bounded original-file descriptors before canonical package policy.
use super::pending::Files;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};

const MAX_FILES:usize=4096;
const MAX_BYTES:usize=1<<30;
const TURN_WORK:usize=1024;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn limit()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"the package holds too much data")}
fn suffix(name:&str,tail:&[u8])->bool{name.as_bytes().get(name.len().saturating_sub(tail.len())..).is_some_and(|end|end.eq_ignore_ascii_case(tail))}
fn archive(name:&str)->bool{suffix(name,b".zip")}
fn document(name:&str)->bool{!name.starts_with("__MACOSX/")&&(suffix(name,b".gltf")||suffix(name,b".glb"))}

/// 🪪️ The kind of one original input file before any package expansion.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DescriptorKind{Direct,Archive}
/// 📦️ A provisional original-file ordinal and input extent; package path and archive validation remain outstanding.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FileDescriptor{pub ordinal:usize,pub kind:DescriptorKind,pub bytes:usize}
/// 🧭️ A single-file root, or an explicit handoff to canonical package policy.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DescriptorResult{Direct(usize),NeedsArchive(usize),NeedsNormalization,NeedsPackagePolicy,MissingDocument}
/// ⏱️ One provisional descriptor, an incomplete turn, or the preflight result.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DescriptorStep{Pending,File(FileDescriptor),Complete(DescriptorResult)}

/// 🧵️ Holds only scalar cursors; all path and payload bytes remain in the frozen file owner.
#[derive(Default)]
pub struct DescriptorPreflight{binding:Option<OriginalSourceBinding>,source:usize,length:usize,index:usize,phase:u8,at:usize,segment:usize,first_archive:Option<usize>,direct_files:usize,direct_bytes:usize,needs_normalization:bool,result:Option<DescriptorResult>,work:u64}
impl DescriptorPreflight{
 pub fn result(&self)->Option<DescriptorResult>{self.result}
 pub fn work_done(&self)->u64{self.work}
 fn segment(&mut self,name:&[u8],end:usize){let segment=&name[self.segment..end];if segment.is_empty()||segment==b"."||segment==b".."{self.needs_normalization=true}}
 /// ⏱️ Emits one original-file descriptor per turn and scans a single direct root in bounded pieces.
 pub fn step(&mut self,files:&Files,cx:&mut StepContext<'_>)->Result<DescriptorStep,OriginalTurnFailure>{
  cx.original_source_parent()?;if self.binding.is_some_and(|binding|!binding.matches(cx))||self.binding.is_some()&&(self.source!=files.as_ptr() as usize||self.length!=files.len()){return Err(ValueError::invariant("descriptor source changed").into())}if let Some(result)=self.result{return Ok(DescriptorStep::Complete(result))}if cx.is_cancelled()||cx.should_yield(){return Ok(DescriptorStep::Pending)}
  let grant=cx.retained_grant();let copy=std::mem::size_of::<Self>();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(DescriptorStep::Pending)}let budget=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(TURN_WORK);let next_cost=match self.phase{0=>16,1=>4,_=>1};if budget<next_cost{return Ok(DescriptorStep::Pending)}if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.source=files.as_ptr() as usize;self.length=files.len()}
  let mut used=0usize;let mut error=None;let mut output=None;
  while used<budget&&!cx.is_cancelled(){let cost=match self.phase{0=>16,1=>4,_=>1};if budget-used<cost{break}used+=cost;match self.phase{
   0=>{if self.index==files.len(){self.phase=if files.len()==1&&self.first_archive.is_none(){1}else{2};continue}let(name,bytes)=&files[self.index];let kind=if archive(name){if self.first_archive.is_none(){self.first_archive=Some(self.index)}DescriptorKind::Archive}else{self.direct_files+=1;if self.direct_files>MAX_FILES{error=Some(limit());break}let Some(total)=self.direct_bytes.checked_add(bytes.len()).filter(|total|*total<=MAX_BYTES)else{error=Some(limit());break};self.direct_bytes=total;DescriptorKind::Direct};output=Some(DescriptorStep::File(FileDescriptor{ordinal:self.index,kind,bytes:bytes.len()}));self.index+=1;break},
   1=>{let name=files[0].0.as_bytes();if self.at==name.len(){if !name.is_empty(){self.segment(name,self.at)}self.phase=2;continue}let byte=name[self.at];if byte==0||byte==b':'||(self.at==0&&(byte==b'/'||byte==b'\\')){error=Some(invalid("the package contains an unsafe path"));break}if byte==b'\\'{self.needs_normalization=true}if byte==b'/'{self.segment(name,self.at);self.segment=self.at+1}self.at+=1},
   _=>{self.result=Some(if self.needs_normalization{DescriptorResult::NeedsNormalization}else if let Some(archive)=self.first_archive{DescriptorResult::NeedsArchive(archive)}else if files.is_empty(){DescriptorResult::MissingDocument}else if files.len()>1{DescriptorResult::NeedsPackagePolicy}else if document(&files[0].0){DescriptorResult::Direct(0)}else{DescriptorResult::MissingDocument});output=self.result.map(DescriptorStep::Complete);break}
  }}
  if used!=0{self.work=self.work.saturating_add(used as u64);cx.consume_work(used as u128);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?}if let Some(error)=error{return Err(error.into())}Ok(output.unwrap_or(DescriptorStep::Pending))
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

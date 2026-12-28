
extern crate self as semio_framework_value;
use std::mem::size_of;
use std::sync::atomic::{AtomicUsize,AtomicBool,Ordering};
static ALLOC:AtomicUsize=AtomicUsize::new(0);
static FREE:AtomicUsize=AtomicUsize::new(0);
static REFUSE:AtomicBool=AtomicBool::new(false);
struct Witness;
unsafe impl std::alloc::GlobalAlloc for Witness {
 unsafe fn alloc(&self,l:std::alloc::Layout)->*mut u8 {if REFUSE.load(Ordering::SeqCst)&&l.size()==4096{return std::ptr::null_mut()} let p=unsafe{std::alloc::System.alloc(l)};if !p.is_null(){ALLOC.fetch_add(l.size(),Ordering::SeqCst);}p}
 unsafe fn alloc_zeroed(&self,l:std::alloc::Layout)->*mut u8 {if REFUSE.load(Ordering::SeqCst)&&l.size()==4096{return std::ptr::null_mut()} let p=unsafe{std::alloc::System.alloc_zeroed(l)};if !p.is_null(){ALLOC.fetch_add(l.size(),Ordering::SeqCst);}p}
 unsafe fn dealloc(&self,p:*mut u8,l:std::alloc::Layout){FREE.fetch_add(l.size(),Ordering::SeqCst);unsafe{std::alloc::System.dealloc(p,l)}}
}
#[global_allocator] static A:Witness=Witness;
const COMMAND_PAGE_MAXIMUM_BYTES:usize=4096;
struct FixedCommandPage{bytes:Box<[u8;COMMAND_PAGE_MAXIMUM_BYTES]>,len:u16}
impl FixedCommandPage{fn as_slice(&self)->&[u8]{&self.bytes[..self.len as usize]}fn len(&self)->usize{self.len as usize}}
#[derive(Default,Copy,Clone)]pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub depth:usize,pub release_bytes:usize}
#[derive(Default,Copy,Clone)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{fn progress(&self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>*p}}}
#[derive(Debug)]pub struct ValueError;
pub enum ValueRefusalKind{OwnershipLimit,InvariantViolated,WorkLimit,AllocationFailed,InvalidValue}
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}pub fn invariant(_:&str)->Self{Self}}
pub struct RetainedWorkOutcome{pub result:Result<RetainedCloneStep,ValueError>,pub work:u128}
pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
pub struct RetainedCloneRef<'a,T:?Sized>{value:&'a T,id:u64}
impl<T:?Sized> Copy for RetainedCloneRef<'_,T>{}
impl<T:?Sized> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
impl<'a> RetainedCloneRef<'a,[u8]>{fn get(self)->&'a [u8]{self.value}fn reference_identity(self)->(u64,usize,usize,usize){(self.id,self.value.as_ptr() as usize,self.value.as_ptr() as usize,0)}}
pub struct RetainedAllocationEffect<'a>{copy:usize,capacity:usize,depth:usize,work:u64,release:usize,spent:u128,actual:&'a mut Option<usize>}
impl RetainedAllocationEffect<'_>{
 pub fn grant(&self)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:self.copy,maximum_depth:self.depth}}
 pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work.saturating_sub(self.spent as u64))}
 pub fn performed_boundary(&self)->u128{self.spent}
 pub fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.spent-b)}
 pub fn funds(&self,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.depth>=d.depth&&self.work>=w&&self.release>=d.release_bytes)}
 pub fn performed(&mut self,w:u64)->Result<bool,ValueError>{self.spent+=w as u128;Ok(true)}
 pub fn actual(&mut self)->&mut Option<usize>{self.actual}
}

struct CommandPageSet{pages:std::collections::VecDeque<FixedCommandPage>,declared:usize,byte_len:usize,generic_shape_valid:bool}
struct PagedCommand{pages:std::collections::VecDeque<FixedCommandPage>,byte_len:usize,kind:u8,metadata:u32,item_count:u32}
const COMMAND_MAXIMUM_PAGES:usize=2048;
const COMMAND_MAXIMUM_BYTES:usize=8388608;
struct CommandBatchEntry{instance:u32,seq:u64,kind:u8,metadata:u32,item_count:u32,page_count:u32,remaining_pages:u32}
struct CommandBatch{generation:u64,commands:std::collections::VecDeque<CommandBatchEntry>,pages:std::collections::VecDeque<FixedCommandPage>,bytes:usize}
struct CommandBatchDriver{owner:u64,batch:CommandBatch,command_index:u32,page_index:u32,admitted_page_count:u32,admitted_kind:u8,faulted:bool,waiting:bool}
struct CommandPageCursor{owner:u64,generation:u64,command_index:u32,command_count:u32,instance:u32,seq:u64,kind:u8,page_index:u32,page_count:u32,item_count:u32,metadata:u32}
enum CursorShape{Page}
impl CommandBatchDriver{fn validate_cursor(&self,_:&CommandPageCursor,_:CursorShape)->Result<(),()>{Ok(())}}
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📄️command-page-behavior/🎟️paid/🧩️incremental/🦀️.rs"]mod incremental;
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🚚️batch-driver-behavior/🎟️paid-page/🦀️.rs"]mod driver;

#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📨️envelope-and-rejection-behavior/🎟️single-batch/🦀️.rs"]mod batch;

impl CommandPageSet{
 fn source_push_byte_len(&self,page:&FixedCommandPage)->Option<usize>{if self.pages.len()==self.declared{None}else{Some(self.byte_len+page.len as usize)}}
 fn push_validated(&mut self,page:FixedCommandPage,len:usize){self.pages.push_back(page);self.byte_len=len}
 fn is_empty(&self)->bool{self.pages.is_empty()}
 fn len(&self)->usize{self.pages.len()}
}
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs"]mod capture;
#[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📄️command-page-behavior/🎟️paid/🦀️.rs"]mod actual;
fn main(){
 let input=[27u8;377];let demand=FixedCommandPage::copied_source_demand(input.len()).unwrap();let work=FixedCommandPage::copied_source_work(input.len()).unwrap();
 let mut page=None;let mut marker=None;let mut effect=RetainedAllocationEffect{copy:demand.copy_bytes,capacity:demand.capacity_bytes-1,depth:1,work,release:usize::MAX,spent:0,actual:&mut marker};
 let before=ALLOC.load(Ordering::SeqCst);let t=FixedCommandPage::admit_copied_source_step(&mut page,&input,&mut effect);assert!(matches!(t.result.unwrap(),RetainedCloneStep::Progress(_)));assert_eq!(before,ALLOC.load(Ordering::SeqCst));assert!(page.is_none());
 effect.capacity=demand.capacity_bytes;effect.work=work-1;assert!(matches!(FixedCommandPage::admit_copied_source_step(&mut page,&input,&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));
 effect.work=work;REFUSE.store(true,Ordering::SeqCst);assert!(FixedCommandPage::admit_copied_source_step(&mut page,&input,&mut effect).result.is_err());REFUSE.store(false,Ordering::SeqCst);assert!(page.is_none());
 let start=ALLOC.load(Ordering::SeqCst);let t=FixedCommandPage::admit_copied_source_step(&mut page,&input,&mut effect);assert_eq!(t.work,work as u128);let RetainedCloneStep::Complete(p)=t.result.unwrap()else{panic!()};assert_eq!(ALLOC.load(Ordering::SeqCst)-start,4096);assert_eq!(p.retained_capacity_bytes,4096);assert_eq!(p.copied_bytes,demand.copy_bytes);assert_eq!(&page.as_ref().unwrap().bytes[..377],&input);assert_eq!(page.as_ref().unwrap().len,377);let mut set=CommandPageSet{pages:std::collections::VecDeque::with_capacity(1),declared:1,byte_len:0,generic_shape_valid:true};let pointer=page.as_ref().unwrap().bytes.as_ptr();let quote=CommandPageSet::source_page_capture_demand();effect.copy=quote.copy_bytes-1;assert!(matches!(set.capture_page_source_step(&mut page,&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(page.is_some());effect.copy=quote.copy_bytes;let start=ALLOC.load(Ordering::SeqCst);let captured=set.capture_page_source_step(&mut page,&mut effect);assert!(matches!(captured.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(ALLOC.load(Ordering::SeqCst),start);assert!(page.is_none());assert_eq!(set.pages.front().unwrap().bytes.as_ptr(),pointer);let mut set=Some(set);let mut command=None;let quote=PagedCommand::source_page_seal_demand();effect.copy=quote.copy_bytes-1;assert!(matches!(PagedCommand::seal_page_source_step(&mut set,&mut command,&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(set.is_some());effect.copy=quote.copy_bytes;let begin=ALLOC.load(Ordering::SeqCst);assert!(matches!(PagedCommand::seal_page_source_step(&mut set,&mut command,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(ALLOC.load(Ordering::SeqCst),begin);assert!(set.is_none());assert_eq!(command.as_ref().unwrap().pages.front().unwrap().bytes.as_ptr(),pointer);let mut batch=None;let quote=CommandBatch::single_source_demand();effect.copy=quote.copy_bytes;effect.capacity=quote.capacity_bytes-1;assert!(matches!(CommandBatch::admit_single_source_step(41,7,9,&mut command,&mut batch,&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));assert!(command.is_some());effect.capacity=quote.capacity_bytes;let begin=ALLOC.load(Ordering::SeqCst);assert!(matches!(CommandBatch::admit_single_source_step(41,7,9,&mut command,&mut batch,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(ALLOC.load(Ordering::SeqCst)-begin,quote.capacity_bytes);assert!(command.is_none());assert_eq!(batch.as_ref().unwrap().pages.front().unwrap().bytes.as_ptr(),pointer);let mut driver=CommandBatchDriver{owner:41,batch:batch.take().unwrap(),command_index:0,page_index:0,admitted_page_count:0,admitted_kind:0,faulted:false,waiting:false};let mut offer=None;let quote=driver.offered_source_demand().unwrap().unwrap();effect.copy=quote.copy_bytes;effect.capacity=quote.capacity_bytes;effect.work=10000;let start=ALLOC.load(Ordering::SeqCst);assert!(matches!(driver.offer_page_source_step(&mut offer,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(ALLOC.load(Ordering::SeqCst)-start,4096);let (mut cursor,offered)=offer.take().unwrap();drop(offered);let quote=CommandBatchDriver::accepted_source_demand();effect.copy=quote.copy_bytes;effect.release=quote.release_bytes-1;assert!(matches!(driver.accept_page_source_step(&cursor,&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));effect.release=quote.release_bytes;let n=FREE.load(Ordering::SeqCst);let step=driver.accept_page_source_step(&cursor,&mut effect).result.unwrap();assert_eq!(step.progress().released_bytes,4096);assert_eq!(FREE.load(Ordering::SeqCst)-n,4096);cursor.page_index+=1;let q=driver.terminal_source_demand().unwrap();effect.copy=q.copy_bytes;effect.release=q.release_bytes;assert!(matches!(driver.complete_command_source_step(&cursor,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));for _ in 0..4{let q=driver.close_source_demand().unwrap();effect.copy=q.copy_bytes;effect.release=q.release_bytes;let n=FREE.load(Ordering::SeqCst);let x=driver.close_source_step(&mut effect).result.unwrap();assert_eq!(FREE.load(Ordering::SeqCst)-n,x.progress().released_bytes);if matches!(x,RetainedCloneStep::Complete(_)){break}}for cut in [Some(0),Some(1),Some(5),None] {
  let payload=[7u8;377];let mut part=None;let mut output=None;
  let d=incremental::PartialFixedCommandPage::birth_demand(payload.len()).unwrap();effect.spent=0;effect.copy=d.copy_bytes;effect.capacity=d.capacity_bytes;effect.work=256;effect.release=usize::MAX;
  assert!(matches!(incremental::PartialFixedCommandPage::birth_step(RetainedCloneRef{value:&payload,id:1},&mut part,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));
  let original=part.as_ref().unwrap().backing_identity().unwrap();let mut turns=0;
  while part.as_ref().unwrap().initialized()<4096&&cut.is_none_or(|v|turns<v){effect.spent=0;effect.copy=264;let old=part.as_ref().unwrap().initialized();assert!(part.as_mut().unwrap().fill_step(RetainedCloneRef{value:&payload,id:1},&mut effect).result.is_ok());let n=part.as_ref().unwrap().initialized()-old;assert!(n>0&&n<=255);turns+=1;}
  effect.spent=0;effect.copy=264;let prefix=part.as_ref().unwrap().initialized();assert!(part.as_mut().unwrap().fill_step(RetainedCloneRef{value:&payload,id:2},&mut effect).result.is_err());assert_eq!(part.as_ref().unwrap().initialized(),prefix);
  if cut.is_some(){let d=part.as_ref().unwrap().close_demand();effect.copy=d.copy_bytes;effect.release=d.release_bytes-1;assert!(matches!(part.as_mut().unwrap().close_step(&mut effect).result.unwrap(),RetainedCloneStep::Progress(_)));effect.release=d.release_bytes;let n=FREE.load(Ordering::SeqCst);assert!(matches!(part.as_mut().unwrap().close_step(&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(FREE.load(Ordering::SeqCst)-n,4096);}
  else{let d=incremental::PartialFixedCommandPage::finish_demand();effect.spent=0;effect.copy=d.copy_bytes;assert!(matches!(incremental::PartialFixedCommandPage::finish_step(RetainedCloneRef{value:&payload,id:1},&mut part,&mut output,&mut effect).result.unwrap(),RetainedCloneStep::Complete(_)));let page=output.take().unwrap();assert_eq!(page.as_slice(),&payload);assert_eq!(page.as_slice().as_ptr(),original);assert!(page.bytes[377..].iter().all(|x|*x==0));drop(page);}
 }
 println!("paid incremental page, allocation, denial and cancellation passed");
}

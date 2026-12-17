"""🧪 Exercise staged PNG output append against real list cursor and an independent PNG oracle."""
from pathlib import Path
import hashlib,os,struct,subprocess,zlib
root=Path.cwd();ticket=Path(__file__).resolve().parent;g=ticket/'🗑️generated';out=g/'owned-encode-proof';out.mkdir(parents=True,exist_ok=True)
s=(ticket/'png-paged-encode-owned-append-dec12.rs').read_text();body=s[s.index('pub struct PagedPngEncodeWork<'):s.index(' pub fn take_output(')]
closing=s[s.index(' pub fn cancel(&mut self)'):s.index('impl<S:PagedPngRasterSource> Drop')];body=body.replace('crate::validate_extent','validate_extent').replace('super::original_work::','').replace('semio_framework_value_persistent::list::','')
head=r'''
use owned_byte_list::list::{PagedList,PagedByteOwnedAppend,PagedListReservationFailure,PagedListReservationOutcome};
use semio_framework_value_testing_effect_bank::*;use std::mem::{ManuallyDrop,size_of};
use semio_framework_value_retirement_contract::{OriginalRetirementPoll,OriginalRetirementFailure};
#[derive(Default)]struct RetainedCloneClose;
impl RetainedCloneClose{fn next_owner_demands<T>(&self,_a:bool,_b:&Option<T>,_body:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}fn is_empty(&self)->bool{true}fn step_granted(&mut self,_b:usize,_e:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{panic!("stub not entered")}fn begin_granted<T>(&mut self,_v:&mut ManuallyDrop<Option<T>>,_e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>,OriginalRetirementFailure>{panic!("stub not entered")}}
fn fault(s:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,s)}
fn validate_extent(w:u32,h:u32)->Result<(),()>{if w>0&&h>0{Ok(())}else{Err(())}}
fn crc(mut c:u32,b:u8)->u32{c^=u32::from(b);for _ in 0..8{c=(c>>1)^if c&1!=0{0xedb88320}else{0}}c}
fn filtered_index(w:u32,at:usize)->Option<usize>{let stride=w as usize*4+1;let col=at%stride;(col!=0).then(||at/stride*(stride-1)+col-1)}
fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
fn reservation_failure(error:PagedListReservationFailure)->ValueError{match error{PagedListReservationFailure::Work(e)=>e,PagedListReservationFailure::Allocation{error,copied_bytes}=>ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0||copied_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})}}
struct PagedBytes<const N:usize>{bytes:PagedList<u8,N>}type Bytes=PagedBytes<{usize::MAX}>;
impl<const N:usize> Default for PagedBytes<N>{fn default()->Self{Self{bytes:PagedList::default()}}}
impl<const N:usize> PagedBytes<N>{fn len(&self)->usize{self.bytes.len()}fn retained_bytes(&self)->&PagedList<u8,N>{&self.bytes}fn retained_bytes_mut(&mut self)->&mut PagedList<u8,N>{&mut self.bytes}fn byte_backing_demand(&self)->Result<RetirementDemand,ValueError>{if self.bytes.has_reserved_slot(){return Ok(Default::default())}Ok(RetirementDemand{copy_bytes:self.bytes.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:self.bytes.next_allocation_bytes().map_err(ValueError::from)?,depth:self.bytes.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()})}}
trait PagedPngRasterSource{type ByteRead:Default;fn width(&self)->u32;fn height(&self)->u32;fn byte_len(&self)->usize;fn byte_read_demand(&self,c:&Self::ByteRead,i:usize)->Result<RetirementDemand,ValueError>;fn byte_read_step(&self,c:&mut Self::ByteRead,i:usize,e:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<u8>),ValueError>;fn byte_read_close_demand(&self,c:&Self::ByteRead)->Option<RetirementDemand>;fn byte_read_close(&self,c:&mut Self::ByteRead,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>;}
struct Data<S:PagedPngRasterSource>{source:S,output:Bytes}
struct Raster{width:u32,height:u32,bytes:Vec<u8>,depth:usize}
#[derive(Default)]struct ReadState{remaining:usize,active:bool}
fn read_pay(e:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{let g=e.grant();if g.maximum_items==0||g.maximum_copy_bytes<16||g.maximum_depth<1||e.remaining_work_units()?<1{return Ok(false)}if !e.performed(1)?{return Err(fault("mock read work"))}Ok(true)}
fn read_progress()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:16,..Default::default()}}
impl PagedPngRasterSource for Raster{type ByteRead=ReadState;fn width(&self)->u32{self.width}fn height(&self)->u32{self.height}fn byte_len(&self)->usize{self.bytes.len()}fn byte_read_demand(&self,_:&ReadState,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:16,depth:1,..Default::default()})}fn byte_read_step(&self,c:&mut ReadState,i:usize,e:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<u8>),ValueError>{if !read_pay(e)?{return Ok((Default::default(),None))}c.active=true;if c.remaining<self.depth{c.remaining+=1;Ok((read_progress(),None))}else{c.remaining=0;Ok((read_progress(),self.bytes.get(i).copied()))}}fn byte_read_close_demand(&self,c:&ReadState)->Option<RetirementDemand>{c.active.then_some(RetirementDemand{copy_bytes:16,depth:1,..Default::default()})}fn byte_read_close(&self,c:&mut ReadState,e:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if !read_pay(e)?{return Ok(Default::default())}c.active=false;c.remaining=0;Ok(read_progress())}}
'''
tail=r'''
impl<S:PagedPngRasterSource> PagedPngEncodeWork<S>{fn output(&self)->Vec<u8>{self.data.as_ref().unwrap().output.bytes.iter().copied().collect()}}

fn grant(items:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn turn<T>(bank:&mut EffectBank,g:RetainedCloneGrant,work:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->T{let out=bank.run_outcome(g,work,|e|{let result=f(e);RetainedWorkOutcome{result,work:e.performed_work()}});let(v,p)=out.result.unwrap();assert!(p.fits(g));if out.work>0{assert_eq!(bank.take_admitted(),Some(true))}else{assert_eq!(bank.take_admitted(),None)}v}
fn bank()->EffectBank{EffectBank::new(Wallet::new(grant(1<<20),1000000))}
fn make(w:u32,h:u32,depth:usize)->PagedPngEncodeWork<Raster>{let len=w as usize*h as usize*4;PagedPngEncodeWork::new(Raster{width:w,height:h,bytes:(0..len).map(|n|(n*17)as u8).collect(),depth},100000).ok().unwrap()}
fn restore(w:&mut PagedPngEncodeWork<Raster>,b:&mut EffectBank){w.cancel();while w.writer.is_some()||w.data.as_ref().unwrap().source.byte_read_close_demand(&w.source_read).is_some(){let(poll,actual)=b.run(grant(1),1,|e|w.close_step(4096,e));assert_eq!(actual,None);let RetainedWorkPoll::Complete(out)=poll else{panic!("pending")};out.result.unwrap();if out.work>0{assert_eq!(b.take_admitted(),Some(true))}else{assert_eq!(b.take_admitted(),None)}}}
fn main(){
 for (w,h,expected) in FIXTURES {for (items,work) in [(1,1),(1024,1024)]{let mut b=bank();let mut e=make(*w,*h,0);let mut turns=0;while !e.output_ready(){turn(&mut b,grant(items),work,|e2|e.advance(4096,e2).map(|s|((),s.progress())));turns+=1;assert!(turns<100000)}assert_eq!(e.output(),*expected);println!("image={}x{} items={} work={} turns={}",w,h,items,work,turns);unsafe{ManuallyDrop::drop(&mut e.data)}}}
 let mut cuts=0;for cut in 0..300{let mut b=bank();let mut e=make(3,2,0);let mut complete=false;for _ in 0..cut{if e.output_ready(){complete=true;break}turn(&mut b,grant(1),1,|e2|e.advance(4096,e2).map(|s|((),s.progress())));}restore(&mut e,&mut b);assert!(FIXTURES[1].2.starts_with(&e.output()));unsafe{ManuallyDrop::drop(&mut e.data)};cuts+=1;if complete{break}}println!("{cuts} cancellation cuts restored output");
 let mut b=bank();let mut e=make(1,1,2);let mut turns=0;while !e.output_ready(){turn(&mut b,grant(1),1,|e2|e.advance(4096,e2).map(|s|((),s.progress())));turns+=1;assert!(turns<10000)}assert_eq!(e.output(),FIXTURES[0].2);unsafe{ManuallyDrop::drop(&mut e.data)};println!("resumable depth-two source completed in {turns} one-work turns");
}
'''
fixtures=[]
for w,h in [(1,1),(3,2),(1025,1)]:
 raw=bytes((n*17)%256 for n in range(w*h*4));data=b''.join(b'\0'+raw[y*w*4:(y+1)*w*4] for y in range(h));stream=b'\x78\x01'
 for i in range(0,len(data),4096):
  block=data[i:i+4096];n=len(block);stream+=bytes([int(i+n==len(data))])+struct.pack('<HH',n,n^65535)+block
 stream+=struct.pack('>I',zlib.adler32(data))
 def chunk(tag,body):return struct.pack('>I',len(body))+tag+body+struct.pack('>I',zlib.crc32(tag+body))
 png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6,0,0,0))+chunk(b'IDAT',stream)+chunk(b'IEND',b'')
 f=out/f'{w}-{h}.bin';f.write_bytes(png);fixtures.append(f'({w}u32,{h}u32,include_bytes!("{f}"))')
head+='const FIXTURES:&[(u32,u32,&[u8])]=&['+','.join(fixtures)+'];\n'
(out/'proof.rs').write_text(head+body+closing+tail)
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';lib=g/'owned-combined-native/libowned_byte_list.rlib';rsp=g/'owned-combined-native/deps.rsp'
subprocess.run([str(rust),'--edition=2021','-A','warnings','-C','debuginfo=0','-o',str(out/'proof'),str(out/'proof.rs'),'@'+str(rsp),'--extern','owned_byte_list='+str(lib),'-L','dependency='+str(lib.parent)],check=True,env={**os.environ,'TMPDIR':str(out)})
subprocess.run([str(out/'proof')],check=True)

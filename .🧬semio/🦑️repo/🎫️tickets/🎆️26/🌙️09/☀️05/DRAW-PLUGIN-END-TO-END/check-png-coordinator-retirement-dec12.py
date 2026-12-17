"""🧪 Exercise staged URI advance with the staged real list and a minimal paged-byte container."""
from pathlib import Path
import base64,hashlib,os,subprocess
root=Path.cwd(); ticket=Path(__file__).resolve().parent; g=ticket/'🗑️generated'; out=g/'owned-coordinator-retirement';out.mkdir(parents=True,exist_ok=True)
source=(ticket/'png-paged-uri-coordinator-dec12.rs').read_text(); assert hashlib.sha256(source.encode()).hexdigest()=='cbd21df9bd3e64e5cd3b1988b71dce5a3721b506dac72e744519ee0f63ea4ba9'; body=source[source.index('#[derive(Clone, Copy)]\nenum Turn'):source.index(' pub fn take_output(')]
transfer=source[source.index('    pub fn take_output('):source.index('    pub fn cancel(')];closing=source[source.index('    pub fn cancel('):source.index('\nimpl Drop for PagedPngUriWork')];drop_impl=source[source.index('impl Drop for PagedPngUriWork'):source.index('#[cfg(test)]')]
helpers='' 
head=r'''
use owned_byte_list::list::{PagedList,PagedByteOwnedCursor,PagedByteOwnedAppend,PagedListReservationFailure,PagedListReservationOutcome};
use semio_framework_value_testing_effect_bank::*;
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value_retirement_contract::OriginalRetirementPoll;
use semio_framework_value_clone_source_testing::drive::{drive,warm};
extern crate semio_framework_value_testing_allocator;
const PREFIX:&[u8]=b"data:image/png;base64,";
const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const WINDOW:usize=192;const ASCII_WINDOW:usize=WINDOW/3*4;const INDEX:usize=std::mem::size_of::<usize>();type Bytes=PagedBytes<{usize::MAX}>;type Reader=PagedByteOwnedCursor<{usize::MAX}>;type Writer=PagedByteOwnedAppend<{usize::MAX}>;
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn reservation_failure(error:PagedListReservationFailure)->ValueError{match error{PagedListReservationFailure::Work(error)=>error,PagedListReservationFailure::Allocation{error,copied_bytes}=>ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0||copied_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})}}
fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes&&g.maximum_depth>=d.depth}
struct PagedBytes<const N:usize>{bytes:PagedList<u8,N>}
impl<const N:usize> Default for PagedBytes<N>{fn default()->Self{Self{bytes:PagedList::default()}}}
impl<const N:usize> PagedBytes<N>{
 fn len(&self)->usize{self.bytes.len()}
 fn retained_bytes_mut(&mut self)->&mut PagedList<u8,N>{&mut self.bytes}
 fn cold_free_slots(&self)->usize{self.bytes.capacity()-self.bytes.len()}
 fn byte_backing_demand(&self)->Result<RetirementDemand,ValueError>{if self.bytes.has_reserved_slot(){return Ok(Default::default())}Ok(RetirementDemand{copy_bytes:self.bytes.next_reserve_copy_byte_demand().map_err(ValueError::from)?,capacity_bytes:self.bytes.next_allocation_bytes().map_err(ValueError::from)?,depth:self.bytes.next_reserve_depth_demand().map_err(ValueError::from)?,..Default::default()})}
 fn push_reserved_byte(&mut self,b:u8)->Result<(),ValueError>{self.bytes.push_reserved(b).map_err(|_|ValueError::invariant("octet has no backing"))}
}
struct UriData{source:Bytes,output:Bytes}
struct PagedPngDataUri{bytes:Bytes}
'''
tail=r'''
fn grant(items:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn run(w:&mut PagedPngUriWork,items:usize,units:u64){let out=drive(grant(items),units,|e|{let before=e.performed_work();let result=w.advance(4096,e).map_err(Into::into);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:e.performed_work()-before})});out.result.unwrap();}
fn make(data:&[u8],page:usize)->PagedPngUriWork{let mut bytes=PagedList::<u8,{usize::MAX}>::with_payload_page_bytes(page).unwrap();for &v in data{bytes.try_push(v).unwrap()}PagedPngUriWork::new(PagedBytes{bytes},30000).ok().unwrap()}
fn close_worker(w:&mut PagedPngUriWork)->(usize,usize,usize){w.cancel();let mut cap=0;let mut freed=0;let mut initial=None;let mut turns=0;while !w.terminal_is_empty(){if initial.is_none()&&w.reader.is_none()&&w.writer.is_none(){let data=w.data.as_ref().unwrap();initial=Some(data.source.bytes.allocated_bytes()+data.output.bytes.allocated_bytes());}let denied=drive(grant(0),0,|e|w.close_step(4096,e));assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),RetainedCloneProgress::default());let out=drive(grant(1),1,|e|w.close_step(4096,e));let p=out.result.unwrap().progress();cap+=p.retained_capacity_bytes;freed+=p.released_bytes;turns+=1;assert!(turns<100000)}assert_eq!(freed,initial.unwrap()+cap);(initial.unwrap(),cap,freed)}
fn close_uri(uri:PagedPngDataUri)->(usize,usize,usize){let initial=uri.bytes.bytes.allocated_bytes();let mut slot=Some(uri);let mut close=RetainedCloneClose::default();let mut cap=0;let mut freed=0;let mut turns=0;while slot.is_some()||!close.is_empty(){let out=drive(grant(1),1,|e|if close.is_empty(){let out=close.begin_granted(&mut slot,e);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:out.result.map(|x|x.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:out.work})}else{close.step_granted(4096,e)});let p=out.result.unwrap().progress();cap+=p.retained_capacity_bytes;freed+=p.released_bytes;turns+=1;assert!(turns<100000)}assert_eq!(freed,initial+cap);(initial,cap,freed)}
fn main(){warm();let (_,calibration)=semio_framework_value_testing_allocator::observe_retirement_allocations(||{let v=Vec::<u8>::with_capacity(123);std::hint::black_box(v);});assert_eq!(calibration,(123,123));let input:Vec<u8>=(0..257).map(|i|(i*17)as u8).collect();for cut in [0,1,25,100,200,1000]{let mut w=make(&input,2);for _ in 0..cut{if w.output_ready(){break}run(&mut w,1,1);}let result=close_worker(&mut w);println!("cancel cut={cut} source/output initial={} close_alloc={} released={}",result.0,result.1,result.2);}let mut w=make(&input,2);while !w.output_ready(){run(&mut w,1024,1024);}let uri=w.take_output(grant(1)).result.unwrap().unwrap().0;let a=close_worker(&mut w);let u=close_uri(uri);println!("transfer worker initial={} close_alloc={} released={}; URI initial={} close_alloc={} released={}",a.0,a.1,a.2,u.0,u.1,u.2);let large:Vec<u8>=(0..8193).map(|i|(i*17)as u8).collect();let mut cancelled=make(&large,4096);while cancelled.at<5000&&!cancelled.output_ready(){run(&mut cancelled,1024,1024);}let cancelled_at=cancelled.at;let c=close_worker(&mut cancelled);println!("large cancellation at={} initial={} close_alloc={} released={}",cancelled_at,c.0,c.1,c.2);let mut w=make(&large,4096);while !w.output_ready(){run(&mut w,1024,1024);}let uri=w.take_output(grant(1)).result.unwrap().unwrap().0;let a=close_worker(&mut w);let u=close_uri(uri);println!("large transfer worker initial={} close_alloc={} released={}; URI initial={} close_alloc={} released={}",a.0,a.1,a.2,u.0,u.1,u.2);}

'''

adapter=(ticket/'png-uri-staged-retirement-adapter-dec12.rs').read_text()
(out/'proof.rs').write_text(head+adapter+body+transfer+closing+drop_impl+tail)
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'; lib=g/'owned-combined-native/libowned_byte_list.rlib'; rsp=g/'owned-combined-native/deps.rsp'
base=root/'.cache/b/r/m/u/l/p43afb/debug/build';name='semio_framework_value_testing_effect_bank';ident='d87f3495a4daac6c';dep=base/name.replace('_','-')/ident/'out'/('lib'+name+'-'+ident+'.rlib')
value=base/'semio-framework-value/c2fd20ac28986b25/out/libsemio_framework_value-c2fd20ac28986b25.rlib';alloc=base/'semio-framework-value-testing-allocator/1b785073283427e0/out/libsemio_framework_value_testing_allocator-1b785073283427e0.rlib';driver=base/'semio-framework-value-clone-source-testing/de874a2c54c94169/out/libsemio_framework_value_clone_source_testing-de874a2c54c94169.rlib'
extra=[]
for name,path in [('semio_framework_value',value),('semio_framework_value_testing_allocator',alloc),('semio_framework_value_clone_source_testing',driver)]:
 extra+=['--extern',name+'='+str(path.with_suffix('.rmeta')),'--extern',name+'='+str(path)]
cmd=[str(rust),'--edition=2021','-A','warnings','-C','debuginfo=0','-o',str(out/'proof'),str(out/'proof.rs'),'@'+str(rsp),'--extern','owned_byte_list='+str(lib),'-L','dependency='+str(lib.parent)]+extra
subprocess.run(cmd,check=True,env={**os.environ,'TMPDIR':str(out)})
subprocess.run([str(out/'proof')],check=True)

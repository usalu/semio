"""🧪 Exercise staged URI advance with the staged real list and a minimal paged-byte container."""
from pathlib import Path
import base64,os,subprocess
root=Path.cwd(); ticket=Path(__file__).resolve().parent; g=ticket/'🗑️generated'; out=g/'owned-uri-proof';out.mkdir(parents=True,exist_ok=True)
source=(ticket/'png-paged-uri-owned.DRAFT.rs').read_text(); body=source[source.index('pub struct PagedPngUriWork<'):source.index(' pub fn take_output(')]
body=body.replace('close:RetainedCloneClose,','').replace('close:Default::default(),','')
helpers=source[source.index('fn extra('):source.index('fn fault(')]
head=r'''
use owned_byte_list::list::{PagedList,PagedByteOwnedCursor,PagedListReservationFailure,PagedListReservationOutcome};
use semio_framework_value_testing_effect_bank::*;
use std::mem::ManuallyDrop;
const PREFIX:&[u8]=b"data:image/png;base64,";
const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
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
struct PagedUriData<const N:usize>{source:PagedBytes<N>,output:PagedBytes<{usize::MAX}>}
'''
tail=r'''
 fn proof_cancel(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let Some(cursor)=&mut self.cursor else{return Ok(Default::default())};cursor.cancel();
  if cursor.ready(){let (done,p)=cursor.return_into(self.data.as_mut().unwrap().source.retained_bytes_mut(),effect)?;if done{self.cursor=None}Ok(p)}else{cursor.step(&mut [],effect).map(|x|x.0)}
 }
 fn proof_source(&self)->Vec<u8>{self.data.as_ref().unwrap().source.bytes.iter().copied().collect()}
 fn proof_output(&self)->Vec<u8>{self.data.as_ref().unwrap().output.bytes.iter().copied().collect()}
}
fn grant(items:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn bank()->EffectBank{EffectBank::new(Wallet::new(grant(1<<20),1000000))}
fn turn<T>(bank:&mut EffectBank,g:RetainedCloneGrant,w:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->T{let result=bank.run_outcome(g,w,|e|{let result=f(e);RetainedWorkOutcome{result,work:e.performed_work()}});let (value,p)=result.result.unwrap();assert!(p.fits(g));if result.work>0{assert_eq!(bank.take_admitted(),Some(true))}else{assert_eq!(bank.take_admitted(),None)}value}
fn make(data:&[u8])->PagedPngUriWork<16384>{let mut bytes=PagedList::with_payload_page_bytes(2).unwrap();for &v in data{bytes.try_push(v).unwrap()}PagedPngUriWork::new(PagedBytes{bytes},30000).ok().unwrap()}
fn cleanup(w:&mut PagedPngUriWork<16384>,bank:&mut EffectBank){while w.cursor.is_some(){turn(bank,grant(1),1,|e|w.proof_cancel(e).map(|p|((),p)));}assert_eq!(w.cursor.is_none(),true)}
fn main(){
 for (data,expected) in FIXTURES {
  for (items,work) in [(1,1),(1024,1024)]{let mut b=bank();let mut w=make(data);let identity=w.data.as_ref().unwrap().source.bytes.get(0).map(|p|p as *const u8);let mut turns=0;while !w.output_ready(){let before=(w.at,w.read,w.group_len,w.group_at,w.proof_output());turn(&mut b,grant(items),0,|e|w.advance(4096,e).map(|s|{assert_eq!(s.progress(),RetainedCloneProgress::default());((),s.progress())}));assert_eq!(before,(w.at,w.read,w.group_len,w.group_at,w.proof_output()));turn(&mut b,grant(items),work,|e|w.advance(4096,e).map(|s|((),s.progress())));turns+=1;assert!(turns<1000000)}if data.len()==8193{println!("large input items={items} work={work}: turns={turns} cumulative_work={}",1000000-b.wallet().remaining_work());}assert_eq!(w.proof_output(),expected.as_bytes());assert_eq!(w.proof_source(),*data);assert_eq!(w.data.as_ref().unwrap().source.bytes.get(0).map(|p|p as *const u8),identity);unsafe{ManuallyDrop::drop(&mut w.data)};}
 }
 let data:Vec<u8>=(0..60).map(|n|(n*17)as u8).collect();let mut cuts=0;
 for cut in 0..500{let mut b=bank();let mut w=make(&data);let identity=w.data.as_ref().unwrap().source.bytes.get(0).unwrap() as *const u8;let mut complete=false;for _ in 0..cut{if w.output_ready(){complete=true;break}turn(&mut b,grant(1),1,|e|w.advance(4096,e).map(|s|((),s.progress())));}cleanup(&mut w,&mut b);assert_eq!(w.proof_source(),data);assert_eq!(w.data.as_ref().unwrap().source.bytes.get(0).unwrap() as *const u8,identity);unsafe{ManuallyDrop::drop(&mut w.data)};cuts+=1;if complete{break}}
 println!("{} fixture lengths, one-unit and wider grants, {cuts} cancellation cuts",FIXTURES.len());
}
'''
fixtures=[]
for n in [*range(41),8193]:
 data=bytes((i*17)%256 for i in range(n));expected='data:image/png;base64,'+base64.b64encode(data).decode();fixtures.append('(&['+','.join(map(str,data))+'],"'+expected+'")')
head+='const FIXTURES:&[(&[u8],&str)]=&['+','.join(fixtures)+'];\n'
(out/'proof.rs').write_text(head+helpers+body+tail)
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'; lib=g/'png-cursor-native/libowned_byte_list.rlib'; rsp=g/'png-cursor-native/deps.rsp'
base=root/'.cache/b/r/m/u/l/p43afb/debug/build';name='semio_framework_value_testing_effect_bank';ident='d87f3495a4daac6c';dep=base/name.replace('_','-')/ident/'out'/('lib'+name+'-'+ident+'.rlib')
cmd=[str(rust),'--edition=2021','-A','warnings','-C','debuginfo=0','-o',str(out/'proof'),str(out/'proof.rs'),'@'+str(rsp),'--extern','owned_byte_list='+str(lib),'--extern',name+'='+str(dep).replace('.rlib','.rmeta'),'--extern',name+'='+str(dep),'-L','dependency='+str(lib.parent)]
subprocess.run(cmd,check=True,env={**os.environ,'TMPDIR':str(out)})
subprocess.run([str(out/'proof')],check=True)

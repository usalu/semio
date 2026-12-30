"""🧪 Exercise actual ByteReadSource contracts with segmented mock storage."""
from pathlib import Path
import subprocess
import sys
root=Path.cwd()
ticket=Path(__file__).parent
paged=root/'🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read'
trait=(paged/'🎟️.rs').read_text(encoding='utf-8')
trait='\n'.join(line for line in trait.splitlines() if not line.startswith('//!'))
implementation=(paged/'🦀️.rs').read_text(encoding='utf-8')
implementation='\n'.join(line for line in implementation.splitlines() if not line.startswith('//!') and not line.startswith('pub use '))
pre=r'''
mod paged {
 pub struct PagedBytes<const N:usize> { pub pages:Vec<Vec<u8>> }
 impl<const N:usize> PagedBytes<N> {
  pub fn len(&self)->usize { self.pages.iter().map(Vec::len).sum() }
  pub fn retained_bytes(&self)->&Self { self }
  pub fn contiguous_at(&self,offset:usize)->Option<&[u8]> { let mut n=offset;for p in &self.pages { if n<p.len(){return Some(&p[n..])}n-=p.len();}None }
  pub fn get(&self,offset:usize)->Option<&u8> { self.contiguous_at(offset).and_then(|x|x.first()) }
 }
 pub mod read { use crate::ByteReadSource; IMPLEMENTATION }
}
'''.replace('IMPLEMENTATION',implementation)
media=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media'
guest=(media/'🛂️guest.rs').read_text(encoding='utf-8')
loan=(media/'🎟️loan.rs').read_text(encoding='utf-8')
loan=loan[loan.index('#[derive('):loan.index('pub(crate) fn media_type_valid')]
validation=guest[guest.index('pub(crate) fn validate_source('):guest.index('pub(crate) fn run<R>')]
method=guest[guest.index('    pub fn current_input('):guest.index('    pub fn close_demand(')]
stubs=r'''
#[derive(Clone,Copy)] struct OriginalSourceBinding(u8);
struct StepContext<'a>{source:u8,cancelled:bool,yielded:bool,marker:std::marker::PhantomData<&'a ()>}
struct Parent;
impl Parent { fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(())} }
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,OriginalTurnFailure>{Ok(Parent)} fn is_cancelled(&self)->bool{self.cancelled} fn should_yield(&self)->bool{self.yielded}}
impl OriginalSourceBinding {fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.source}}
#[derive(Debug)] struct OriginalTurnFailure;
struct ValueError;enum ValueRefusalKind{OwnershipLimit,Canceled}
impl ValueError{fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
struct OriginalMediaFormatInput<T,const N:usize>{target:T,bytes:paged::PagedBytes<N>,loan:OriginalMediaLoan<'static>}
impl<T,const N:usize> OriginalMediaFormatInput<T,N>{fn admits_origin(&self,live:OriginalMediaLoan<'_>)->bool{self.loan==live}}
struct OriginalGuestMediaInput<T,const N:usize>{source:OriginalSourceBinding,input:OriginalMediaFormatInput<T,N>,cancelled:bool}
'''
pre+=loan+stubs+validation+'\nimpl<T,const N:usize> OriginalGuestMediaInput<T,N>{\n'+method+'\n}\n'
post=r'''
fn main(){
 let revision=Box::leak(Box::new([0xab;32]));
 let live=OriginalMediaLoan{operation_id:31,generation:7,instance_id:4,document_id:"pdf",base_revision:revision};
 let cx=StepContext{source:1,cancelled:false,yielded:false,marker:std::marker::PhantomData};
 let guest=OriginalGuestMediaInput{source:OriginalSourceBinding(1),input:OriginalMediaFormatInput{target:9,bytes:paged::PagedBytes::<8388608>{pages:vec![vec![1,2],vec![3,4]]},loan:live},cancelled:false};
 let pointer=guest.input.bytes.pages[0].as_ptr();let mut donor=Some(guest);let mut recipient=None;
 let paid=false;if paid {recipient=donor.take();}assert!(donor.is_some()&&recipient.is_none());
 let paid=true;if paid {recipient=donor.take();}assert!(donor.is_none());let mut held=recipient.unwrap();
 {let input=held.current_input(live,&cx).unwrap().unwrap();assert_eq!(input.target,9);let reader:&dyn ByteReadSource=&input.bytes;assert_eq!(reader.byte_len(),4);assert_eq!(reader.contiguous_fragment(0).unwrap().as_ptr(),pointer);assert_eq!(reader.byte_at(3),Some(4));}
 let wrong=OriginalMediaLoan{generation:8,..live};assert!(held.current_input(wrong,&cx).is_err());assert!(held.current_input(live,&cx).is_err());assert_eq!(held.input.bytes.pages[0].as_ptr(),pointer);
 let alternate=Box::leak(Box::new([0xac;32]));
 let stale=[OriginalMediaLoan{operation_id:32,..live},OriginalMediaLoan{generation:8,..live},OriginalMediaLoan{instance_id:5,..live},OriginalMediaLoan{document_id:"other",..live},OriginalMediaLoan{base_revision:alternate,..live}];
 for changed in stale {
  let mut fresh=OriginalGuestMediaInput{source:OriginalSourceBinding(1),input:OriginalMediaFormatInput{target:9,bytes:paged::PagedBytes::<8388608>{pages:vec![vec![1,2],vec![3,4]]},loan:live},cancelled:false};
  assert!(fresh.current_input(changed,&cx).is_err());assert!(fresh.current_input(live,&cx).is_err());
 }
 let mut fresh=OriginalGuestMediaInput{source:OriginalSourceBinding(1),input:OriginalMediaFormatInput{target:9,bytes:paged::PagedBytes::<8388608>{pages:vec![vec![1,2]]},loan:live},cancelled:false};
 let foreign=StepContext{source:2,cancelled:false,yielded:false,marker:std::marker::PhantomData};assert!(fresh.current_input(live,&foreign).is_err());
 let yielded=StepContext{source:1,cancelled:false,yielded:true,marker:std::marker::PhantomData};assert!(fresh.current_input(live,&yielded).unwrap().is_none());
 let cancelled=StepContext{source:1,cancelled:true,yielded:false,marker:std::marker::PhantomData};assert!(fresh.current_input(live,&cancelled).is_err());assert!(fresh.current_input(live,&cx).is_err());
 let a:Vec<u8>=(0..4096).map(|i|(i%251)as u8).collect();
 let b:Vec<u8>=(0..113).map(|i|((i+3)%251)as u8).collect();
 let source=paged::PagedBytes::<8388608>{pages:vec![a,b]};
 let first=source.pages[0].as_ptr();let second=source.pages[1].as_ptr();
 let reader:&dyn ByteReadSource=&source;assert_eq!(reader.byte_len(),4209);
 assert_eq!(reader.contiguous_fragment(4095).unwrap().as_ptr(),unsafe{first.add(4095)});
 assert_eq!(reader.contiguous_fragment(4096).unwrap().as_ptr(),second);
 assert_eq!(reader.contiguous_fragment(4208).unwrap().len(),1);assert!(reader.contiguous_fragment(4209).is_none());
 let mut bytes=[0u8;3];assert_eq!(reader.read_bytes(4095,&mut bytes),3);assert_eq!(bytes,[(4095%251)as u8,3,4]);
 let window=ByteReadRange::new(reader,4095,3).unwrap();assert_eq!(window.byte_len(),3);assert_eq!(window.contiguous_fragment(0).unwrap().len(),1);
 assert!(ByteReadRange::new(reader,4208,2).is_none());assert_eq!(source.pages[0].as_ptr(),first);assert_eq!(source.pages[1].as_ptr(),second);
 println!("actual current_input and ByteReadSource extraction: mocked authority, loan mismatches, page edges, and backing identity passed");
}
'''
gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
src=gen/'picked-bridge-read.rs';binary=gen/('picked-bridge-read.exe' if sys.platform=='win32' else 'picked-bridge-read')
try:
 subprocess.run([sys.executable,str(ticket/'oracle.py')],check=True)
 src.write_text(trait+'\n'+pre+'\n'+post,encoding='utf-8')
 subprocess.run(['rustup.exe' if sys.platform=='win32' else 'rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary)],check=True)
finally:
 src.unlink(missing_ok=True);binary.unlink(missing_ok=True)

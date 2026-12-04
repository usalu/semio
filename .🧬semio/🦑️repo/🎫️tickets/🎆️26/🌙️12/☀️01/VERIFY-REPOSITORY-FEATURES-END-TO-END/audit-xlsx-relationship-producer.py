"""🧪 Exercise paid relationship staging, publication and source-free close."""
from pathlib import Path
fixture=Path(__file__).with_name('audit-xlsx-relationship-frame.py')
s=fixture.read_text()
marker="base=scope['source'].parent"
assert s.count(marker)==1
extra=r"""
s=s.replace('pub struct RetirementDemand{pub copy_bytes:usize,pub depth:usize}','pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}')
s=s.replace('pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}','pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}')
s=s.replace('copied_bytes:self.copied_bytes+v.copied_bytes}}','copied_bytes:self.copied_bytes+v.copied_bytes,retained_capacity_bytes:self.retained_capacity_bytes+v.retained_capacity_bytes,released_bytes:self.released_bytes+v.released_bytes}}')
s=s.replace('pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}','#[derive(Clone,Copy)]pub struct Grant{pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize}pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl RetainedCloneStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Progress(v)|Self::Complete(v)=>v}}}')
s=s.replace("{bytes:usize,units:u64,work:u128,issuer:u64,_p:","{actual:Option<usize>,bytes:usize,units:u64,work:u128,issuer:u64,_p:")
s=s.replace('fn grant(&self)->usize{self.bytes}','fn grant(&self)->Grant{Grant{maximum_copy_bytes:self.bytes,maximum_capacity_bytes:self.bytes,maximum_release_bytes:self.bytes}}pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual}')
s=s.replace('RetainedAllocationEffect{bytes,units,work:0,issuer,','RetainedAllocationEffect{actual:None,bytes,units,work:0,issuer,')
s=s.replace('pub fn retained_clone_grant_admits(g:usize,d:crate::RetirementDemand)->bool{g>=d.copy_bytes}','pub fn retained_clone_grant_admits(g:crate::Grant,d:crate::RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}')
s=s.replace('_:usize,f:impl FnOnce', '_:crate::Grant,f:impl FnOnce')
s=s.replace('crate::RetirementDemand{copy_bytes:8,depth:1}', 'crate::RetirementDemand{copy_bytes:8,depth:1,..Default::default()}')
s=s.replace('crate::RetainedCloneProgress{copied_items:1,copied_bytes:8}', 'crate::RetainedCloneProgress{copied_items:1,copied_bytes:8,..Default::default()}')
"""
s=s.replace(marker,extra+'\n'+marker)
marker='s+=r"""\nimpl RelationshipInverseMutation'
assert s.count(marker)==1
s=s.replace(marker,"s+='\\n#[path='+scope['q'](str((base/'relationship-producer.rs').resolve()))+']mod producer;use producer::*;use frame as relationship_frame;\\n'\n"+marker)
needle=' let mut inputs=RelationshipFrameInputs::<Mutation>::default();'
assert s.count(needle)==1
insert=r"""
 for cut in 0..220{let mut producer=None;RelationshipFrameProducer::receive(selection,mr,sr,&sources(),&mut producer,&mut fx(usize::MAX,1,9)).unwrap();for _ in 0..cut{if producer.as_ref().unwrap().ready(){break}let(q,w)=producer.as_ref().unwrap().quote(&sources()).unwrap();let(a,b)=producer.as_ref().unwrap().quote_original(mr,sr).unwrap();assert_eq!((q.copy_bytes,q.capacity_bytes,q.release_bytes,q.depth,w),(a.copy_bytes,a.capacity_bytes,a.release_bytes,a.depth,b));let mut denied=fx(0,w,9);producer.as_mut().unwrap().advance(mr,sr,&sources(),&mut denied).unwrap();assert_eq!(denied.work,0);producer.as_mut().unwrap().advance(mr,sr,&sources(),&mut fx(usize::MAX,w,9)).unwrap();}assert!(producer.as_mut().unwrap().begin_close(&mut fx(usize::MAX,1,10)).is_err());producer.as_mut().unwrap().begin_close(&mut fx(usize::MAX,1,9)).unwrap();while producer.is_some(){let(q,w)=producer.as_ref().unwrap().close_quote().unwrap();let mut denied=fx(0,w,9);RelationshipFrameProducer::close(&mut producer,&mut denied).unwrap();assert_eq!(denied.work,0);let progress=RelationshipFrameProducer::close(&mut producer,&mut fx(usize::MAX,w,9)).unwrap().progress();assert_eq!(progress.released_bytes,q.release_bytes);}}
 let mut producer=None;RelationshipFrameProducer::receive(selection,mr,sr,&sources(),&mut producer,&mut fx(usize::MAX,1,9)).unwrap();for _ in 0..10000{if producer.as_ref().unwrap().ready(){break}let(_,w)=producer.as_ref().unwrap().quote(&sources()).unwrap();producer.as_mut().unwrap().advance(mr,sr,&sources(),&mut fx(usize::MAX,w,9)).unwrap();}assert!(producer.as_ref().unwrap().ready());let(mut pdiff,mut pinverse)=(None,None);let(q,w)=RelationshipFrameProducer::<Mutation>::publish_quote().unwrap();RelationshipFrameProducer::publish(&mut producer,selection,mr,sr,sources(),&mut pdiff,&mut pinverse,&mut fx(q.copy_bytes,w-1,9)).unwrap();assert!(producer.is_some()&&pdiff.is_none());RelationshipFrameProducer::publish(&mut producer,selection,mr,sr,sources(),&mut pdiff,&mut pinverse,&mut fx(q.copy_bytes,w,9)).unwrap();assert!(producer.is_none()&&pdiff.is_some()&&pinverse.as_ref().unwrap().len()==1);
"""
s=s.replace(needle,insert+'\n'+needle)
exec(compile(s,str(fixture),'exec'),{'__file__':str(fixture),'__name__':'__main__'})

print("actual relationship producer: paid staging, publication and source-free close cuts passed")

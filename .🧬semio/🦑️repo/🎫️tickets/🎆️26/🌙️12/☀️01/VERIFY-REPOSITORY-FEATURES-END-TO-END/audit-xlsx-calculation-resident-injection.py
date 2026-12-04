resident=(retained/"resident.rs").resolve()
s=s.replace("pub mod retained_clone{", "pub mod retained_clone{pub use crate::RetainedCursorRelease;")
s+=r'''
use preparation::{RetainedCalculation,RetainedCalculationMutation};
pub struct RetainedCursorRelease<C>(fn(&C)->bool);
impl<C> RetainedCursorRelease<C> {pub const unsafe fn native(check:fn(&C)->bool)->Self{Self(check)}}
pub struct NativeProjectionBacking<C> {
    template: NativeSeedTemplate<C>, storage: Option<Box<std::mem::MaybeUninit<C>>>,
    owner: Option<Box<C>>, part: usize, bound: bool,
}
impl<C> NativeProjectionBacking<C> {
    pub fn new_resident(template:NativeSeedTemplate<C>)->Self{Self{template,storage:None,owner:None,part:0,bound:false}}
    pub fn get(&self)->Option<&C>{self.owner.as_deref()}
    pub fn get_mut(&mut self)->Option<&mut C>{self.owner.as_deref_mut()}
    fn quote(copy_bytes:usize,capacity_bytes:usize,release_bytes:usize)->RetirementDemand{
        RetirementDemand{copy_bytes,capacity_bytes,release_bytes,depth:1,..Default::default()}
    }
    pub fn birth_demand(&self)->Result<RetirementDemand,ValueError>{
        if self.owner.is_some(){return Ok(Default::default())}
        if let Some(slot)=self.storage.as_ref(){
            let bytes=unsafe{self.template.part_size(&**slot as *const _ as *mut _,self.part)}.ok_or(ValueError)?;
            return Ok(Self::quote(bytes.max(1),0,0))
        }
        Ok(Self::quote(8,if self.bound{std::mem::size_of::<C>()}else{0},0))
    }
    pub fn birth_retirement_into<'r>(&mut self,fx:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        let q=self.birth_demand()?;
        if fx.grant().maximum_copy_bytes<q.copy_bytes||fx.grant().maximum_capacity_bytes<q.capacity_bytes||!fx.performed(1)?{
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))
        }
        if !self.bound{self.bound=true}
        else if let Some(slot)=self.storage.as_mut(){
            assert!(unsafe{self.template.write_part(&mut **slot,self.part)});self.part+=1;
            if self.part==self.template.part_count(){self.owner=Some(unsafe{self.storage.take().unwrap().assume_init()});}
        }else{self.storage=Some(Box::new(std::mem::MaybeUninit::uninit()));}
        let p=RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,retained_capacity_bytes:q.capacity_bytes,..Default::default()};
        Ok(reply.complete(Ok(if self.owner.is_some(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})))
    }
    pub fn release_demand(&self,proof:Option<&RetainedCursorRelease<C>>)->Result<RetirementDemand,ValueError>{
        if let Some(owner)=self.owner.as_ref(){if !proof.is_some_and(|proof|(proof.0)(owner)){return Err(ValueError)}}
        Ok(Self::quote(8,0,if self.storage.is_some()||self.owner.is_some(){std::mem::size_of::<C>()}else{0}))
    }
    pub fn release_retirement_into<'r>(&mut self,proof:Option<RetainedCursorRelease<C>>,fx:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{
        let q=self.release_demand(proof.as_ref())?;
        if fx.grant().maximum_copy_bytes<q.copy_bytes||!fx.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
        if self.storage.is_some()||self.owner.is_some(){self.storage=None;self.owner=None;self.part=0;}else{self.bound=false}
        let p=RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,released_bytes:q.release_bytes,..Default::default()};
        Ok(reply.complete(Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})))
    }
    pub fn terminal_is_empty(&self)->bool{!self.bound&&self.storage.is_none()&&self.owner.is_none()}
}
#[path="RESIDENT"] mod resident;
fn resident_calculation_law(){
    use retained_clone::RetainedCloneRef;
    let snapshot=workbook_source::XlsxSnapshot{part:workbook_source::Part{path:"x".into()},root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![a("calcMode","manual")],vec![])])};
    let mutation=MutationRow{path:"x".into(),node:Some(e("calcPr",vec![a("calcMode","auto")],vec![])),index:None};
    let sr=RetainedCloneRef{value:&snapshot,id:(1,9,9,9)};
    let mr=RetainedCloneRef{value:&mutation,id:(1,1,1,1)};
    let other=RetainedCloneRef{value:&snapshot,id:(2,9,9,9)};
    assert!(std::mem::size_of::<resident::ResidentCalculation<MutationRow>>()<512);
    for cut in 0..100{
        let mut owner=resident::ResidentCalculation::<MutationRow>::new();
        let mut complete=false;
        for n in 0..cut{
            let q=owner.decision_demand(mr,sr,4096,4096).unwrap();
            let work=owner.decision_work_demand(mr,sr,4096,4096).unwrap();
            assert!(q.copy_bytes<=4096 && work>0);
            if n>0{
                assert!(owner.decision_demand(mr,other,4096,4096).is_err());
                assert!(owner.decide_reply(mr,sr,4096,4096,&mut effect(usize::MAX,work,6),Reply::new(),false).is_err());
            }
            if q.copy_bytes>0{
                let denied=owner.decide_reply(mr,sr,4096,4096,&mut effect(0,work,7),Reply::new(),false).unwrap();
                assert!(matches!(denied,Some(Ok(RetainedCloneStep::Progress(_)))));
            }
            let mut fx=effect(q.copy_bytes.max(q.capacity_bytes),work,7);
            let step=owner.decide_reply(mr,sr,4096,4096,&mut fx,Reply::new(),false).unwrap();
            if step.is_none(){
                let mut recover=effect(0,0,7);recover.recover=true;
                let _=owner.decide_reply(mr,sr,4096,4096,&mut recover,Reply::new(),true).unwrap();
                assert_eq!(recover.work,0);
            }else if matches!(step,Some(Ok(RetainedCloneStep::Complete(_)))){complete=true;break}
        }
        if cut==99{assert!(complete)}
        if complete{
            let diff=match owner.take_decision(){RetainedMutationDecision::Admitted(d,_)=>d,_=>panic!()};
            let patch=RetainedCloneRef{value:&diff,id:(5,6,7,8)};
            let q=owner.inverse_demand(mr,sr,patch,4096,4096).unwrap();
            let work=owner.inverse_work_demand(mr,sr,patch,4096,4096).unwrap();
            owner.inverse_reply(mr,sr,patch,4096,4096,&mut effect(q.copy_bytes,work,7),Reply::new(),false).unwrap();
            assert_eq!(owner.take_inverse().len(),1);
        }
        owner.begin_close_paid(&mut effect(usize::MAX,owner.begin_close_work_demand(),7)).result.unwrap();
        for _ in 0..1000{
            if owner.terminal_is_empty(){break}
            let ctx=RetainedMutationCloseContext(std::marker::PhantomData);
            let q=owner.close_demand(ctx,4096).unwrap();
            let ctx=RetainedMutationCloseContext(std::marker::PhantomData);
            let work=owner.close_work_demand(ctx,4096).unwrap();
            let ctx=RetainedMutationCloseContext(std::marker::PhantomData);
            let step=owner.close_reply(ctx,None,4096,&mut effect(q.copy_bytes.max(q.release_bytes),work,7),Reply::new(),false).unwrap();
            assert_eq!(matches!(step,Some(Ok(RetainedCloneStep::Complete(_)))),owner.terminal_is_empty());
        }
        assert!(owner.terminal_is_empty(),"cutoff {cut}");
    }
    println!("resident calculation: bounded birth, wrong-source denial, publication, inverse and 100 close cutoffs passed");
}
'''.replace("RESIDENT",str(resident))
s=s.replace("preparation_law();refusal_preparation_law();","preparation_law();refusal_preparation_law();resident_calculation_law();",1)

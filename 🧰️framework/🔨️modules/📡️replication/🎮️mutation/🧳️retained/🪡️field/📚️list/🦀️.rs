//! 📚️ A funded list of cloned rows: the caller names one source reference per element, each element is cloned in bounded turns through one reusable field slot, mapped into a row of the list the diff wants, and the list closes to empty at any turn.
use super::lib::{Done,Flight,Reply};
use super::lib::{conclude,native_child,RetainedFieldPreparation};
use super::lib::value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetireOwned,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind};
use super::lib::value::retained_clone::{RetainedClone,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits};
use std::mem::{ManuallyDrop,size_of};

const ADVANCE:u8=1;const SLOT_CLOSE:u8=2;const ROWS_CLOSE:u8=3;

const RESERVE:u8=0;const CLONE:u8=1;const TAKE:u8=2;const SETTLE:u8=3;const DONE:u8=4;

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field list custody changed")}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn nested(mut d:RetirementDemand,head:usize)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(head).ok_or_else(invalid)?;d.depth=d.depth.checked_add(1).ok_or_else(invalid)?;Ok(d)}
fn child(g:RetainedCloneGrant,head:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes-head,maximum_depth:g.maximum_depth-1,..g}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn paid(mut p:RetainedCloneProgress,head:usize)->RetainedCloneProgress{p.copied_items=p.copied_items.max(1);p.copied_bytes+=head;p}
fn stalled(p:RetainedCloneProgress,ready:bool)->Result<(),ValueError>{if p==RetainedCloneProgress::default()&&!ready{Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field list child made no progress"))}else{Ok(())}}

/// 📚️ Clones `expected` rows one element at a time into a reserved `Vec<R>`; an element costs a clone phase, one take, and the close of its slot, each a bounded turn whose work does not depend on `expected`.
///
/// The caller owns the selection: before every clone turn it passes the reference of the next chosen source (see [`Self::needs_source`]); the other turns pass `None`.
pub struct RetainedFieldList<T:RetainedClone,R:RetireOwned>{
    slot:Option<RetainedFieldPreparation<T>>,
    rows:ManuallyDrop<Option<Vec<R>>>,
    retirement:RetainedCloneClose,
    flight:Flight,
    expected:usize,
    tag:Option<usize>,
    state:u8,
    closing:bool,
}

impl<T:RetainedClone,R:RetireOwned> RetainedFieldList<T,R>{
    /// 🌱️ A list that will hold `expected` rows.
    pub fn new(expected:usize)->Self{Self{slot:None,rows:ManuallyDrop::new(None),retirement:Default::default(),flight:Default::default(),expected,tag:None,state:RESERVE,closing:false}}
    /// 🌱️ The birth work of the embedded slot.
    pub fn birth_work()->Result<u64,ValueError>{RetainedFieldPreparation::<T>::embedded_birth_work()}
    /// 🔢️ How many rows are finished.
    pub fn len(&self)->usize{self.rows.as_ref().map_or(0,Vec::len)}
    /// 🏷️ Whether a push is in flight and holds its tag.
    pub fn tag_held(&self)->bool{self.tag.is_some()}
    /// 🔢️ How many rows the list was told to hold.
    pub fn expected(&self)->usize{self.expected}
    /// 🔎️ Whether the next turn clones an element and therefore needs its source reference.
    pub fn needs_source(&self)->bool{self.state==CLONE&&!self.closing}
    /// ✅️ Whether every row is finished and awaits [`Self::take_rows`].
    pub fn is_done(&self)->bool{self.state==DONE&&self.rows.is_some()}
    /// 📤️ Moves the finished rows out (no allocation).
    pub fn take_rows(&mut self)->Option<Vec<R>>{if self.is_done(){self.rows.take()}else{None}}

    fn head(&self)->usize{size_of::<R>()}
    fn slot(&self)->Result<&RetainedFieldPreparation<T>,ValueError>{self.slot.as_ref().ok_or_else(invalid)}
    fn after_reserve(&self)->u8{if self.expected==0{DONE}else{CLONE}}

    /// 🎟️ The next turn's quote.
    pub fn demand(&self,source:Option<RetainedCloneRef<'_,T>>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{
        if self.closing||self.state==DONE{return Err(invalid())}
        let inner=body.saturating_sub(1).max(1);
        Ok(match self.state{
            RESERVE=>RetirementDemand{capacity_bytes:self.expected.checked_mul(size_of::<R>()).ok_or_else(invalid)?,..fixed(size_of::<Vec<R>>())},
            CLONE=>nested(self.slot()?.demand(source.ok_or_else(invalid)?,inner,max.saturating_sub(1))?,1)?,
            TAKE=>nested(self.slot()?.exchange_demand()?,self.head())?,
            SETTLE=>{let s=self.slot()?;if s.close_started(){s.close_demand(body)?}else{s.begin_close_demand()}},
            _=>return Err(invalid()),
        })
    }
    /// ⏱️ The next turn's work quote; zero means the turn is not fundable under `max`.
    pub fn work_demand(&self,source:Option<RetainedCloneRef<'_,T>>,body:usize,max:u64)->Result<u64,ValueError>{
        self.demand(source,body,max)?;
        let inner=body.saturating_sub(1).max(1);
        let work=match self.state{
            CLONE=>self.slot()?.advance_work_demand(source.ok_or_else(invalid)?,inner,max.saturating_sub(1))?.checked_add(1),
            TAKE=>Some(2),
            SETTLE=>{let s=self.slot()?;if s.close_started(){Some(s.close_work_demand(body)?)}else{Some(s.begin_close_work_demand())}},
            _=>Some(1),
        }.ok_or_else(invalid)?;
        Ok(if work>0&&work<=max{work}else{0})
    }

    /// 🔁️ Runs one funded turn; `map` turns the finished clone and the caller's `tag` of this push (for example its index in the base document) into the row. A push spans several turns and every one of them must carry the same tag: a changed tag is refused without any effect. `map` must move the clone into the row: it must not allocate or free.
    pub fn advance_reply<'r>(&mut self,source:Option<RetainedCloneRef<'_,T>>,tag:usize,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,original:Option<&mut OriginalRetirementCloseLoan<'_>>,map:fn(T,usize)->R)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work:u128=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            if self.tag.is_some_and(|held|held!=tag){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field list push changed its tag").into())}
            let d=if recover{Default::default()}else{
                let d=self.demand(source,body,max)?;
                if !retained_clone_grant_admits(g,d)||self.work_demand(source,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            let inner=body.saturating_sub(1).max(1);
            let child_max=max.saturating_sub(1);
            let mut p=progress(d);
            if self.state==CLONE{self.tag.get_or_insert(tag);}
            match self.state{
                RESERVE=>{
                    work+=1;
                    let mut rows=Vec::new();
                    let allocated=rows.try_reserve_exact(self.expected);
                    p.retained_capacity_bytes=rows.capacity()*size_of::<R>();
                    *self.rows=Some(rows);
                    if allocated.is_err()||!p.fits(g){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"retained field list reservation refused").with_retained_progress(p).into())}
                    self.state=self.after_reserve();
                    if self.state==CLONE{self.slot=Some(Default::default())}
                    if self.state==DONE{return Ok(RetainedCloneStep::Complete(p))}
                },
                CLONE=>{
                    let src=source.ok_or_else(invalid)?;
                    let slot=self.slot.as_mut().ok_or_else(invalid)?;
                    let q=super::lib::retained_routed!(self.flight,effect,recover,ADVANCE,inner,child_max,None,work,|reply|
                        slot.advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply),
                        slot.recover_advance_into(src,inner,child_max,&mut effect.nested(child(g,1)),reply)
                    ).map_err(RetirementPollExit::from)?.progress();
                    stalled(q,slot.value().is_some())?;p=paid(q,1);work+=1;
                    if slot.value().is_some(){self.state=TAKE}
                },
                TAKE=>{
                    let mut v=None;
                    let head=self.head();
                    let q=native_child(effect,&mut work,|e,r|self.slot.as_mut().ok_or_else(invalid)?.take_into(&mut v,&mut e.nested(child(g,head)),r))??.progress();
                    let rows=self.rows.as_mut().ok_or_else(invalid)?;
                    rows.push(map(v.ok_or_else(invalid)?,self.tag.ok_or_else(invalid)?));
                    p=paid(q,head);work+=1;
                    self.state=SETTLE;
                },
                SETTLE=>{
                    let slot=self.slot.as_mut().ok_or_else(invalid)?;
                    if !slot.close_started(){
                        let turn=slot.begin_close_paid(effect);
                        work+=u128::from(turn.work);
                        p=turn.result?;
                    }else{
                        let step=slot_close(slot,&mut self.flight,original,body,effect,recover,&mut work)?;
                        p=step.progress();
                        if slot.terminal_is_empty(){
                            self.tag=None;
                            if self.len()==self.expected{self.state=DONE;return Ok(RetainedCloneStep::Complete(p))}
                            self.slot=Some(Default::default());
                            self.state=CLONE;
                        }
                    }
                },
                _=>return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }

    /// 🧹️ Starts the closure: no further element is cloned.
    pub fn begin_close(&mut self){self.closing=true;}
    /// 🧹️ Whether the closure started.
    pub fn close_started(&self)->bool{self.closing}
    /// 🧹️ The next closing turn's quote.
    pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if let Some(s)=self.slot.as_ref().filter(|s|!s.terminal_is_empty()){return if s.close_started(){s.close_demand(body)}else{Ok(s.begin_close_demand())}}
        if !self.retirement.is_empty()||self.rows.is_some(){return self.retirement.next_owner_demands::<Vec<R>>(self.rows.is_some(),&None,body)}
        Ok(Default::default())
    }
    /// 🧹️ The next closing turn's work quote.
    pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
        if let Some(s)=self.slot.as_ref().filter(|s|!s.terminal_is_empty()){return if s.close_started(){s.close_work_demand(body)}else{Ok(s.begin_close_work_demand())}}
        if !self.retirement.is_empty()||self.rows.is_some(){return self.retirement.next_owner_work::<Vec<R>>(self.rows.is_some(),&None,body)}
        Ok(0)
    }
    /// 🧹️ Whether closing needs the original birth.
    pub fn requires_original_birth(&self)->bool{
        if !self.flight.idle(){return false}
        if let Some(s)=self.slot.as_ref().filter(|s|!s.terminal_is_empty()){return s.close_started()&&s.requires_original_birth()}
        !self.retirement.is_empty()&&self.retirement.requires_original_birth()
    }
    /// 👶️ Continues the selected birth on the original controller: the slot's while one is in flight, otherwise the finished rows'.
    pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !self.requires_original_birth(){return super::lib::value::RetainedWorkPoll::Complete(super::lib::value::RetainedWorkOutcome{result:Err(ValueError::invariant("retained field list birth is not selected").into()),work:0})}
        if let Some(s)=self.slot.as_mut().filter(|s|!s.terminal_is_empty()){return s.close_original_birth_step(original,grant)}
        self.retirement.step_original_birth(original,grant)
    }
    /// 🧹️ Whether closing needs the original control.
    pub fn requires_original_control(&self)->bool{
        if let Some(loaned)=self.flight.loaned(){return loaned}
        if let Some(s)=self.slot.as_ref().filter(|s|!s.terminal_is_empty()){return s.close_started()&&s.requires_original_control()}
        !self.retirement.is_empty()&&self.retirement.requires_original_control()
    }
    /// 🧹️ One closing turn: first the slot in flight, then the finished rows as one owner.
    pub fn close_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let start=effect.performed_work();
        let g=effect.grant();
        let mut work:u128=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            if !self.closing{return Err(invalid().into())}
            let d=if recover{Default::default()}else{
                let d=self.close_demand(body)?;
                if !retained_clone_grant_admits(g,d)||self.close_work_demand(body)?>effect.remaining_work_units()?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                d
            };
            if let Some(slot)=self.slot.as_mut().filter(|s|!s.terminal_is_empty()){
                if !slot.close_started(){
                    let turn=slot.begin_close_paid(effect);
                    work+=u128::from(turn.work);
                    return Ok(RetainedCloneStep::Progress(turn.result?));
                }
                return slot_close(slot,&mut self.flight,original,body,effect,recover,&mut work);
            }
            if !self.retirement.is_empty()||self.rows.is_some(){
                let retirement=&mut self.retirement;
                let rows=&mut self.rows;
                let flight=&mut self.flight;
                if !retirement.is_empty(){
                    return poll_close(flight,ROWS_CLOSE,original,body,effect,recover,&mut work,|original,effect|if let Some(original)=original{retirement.step_original(original,body,effect)}else{retirement.step_granted(body,effect)});
                }
                let turn=retirement.begin_granted(&mut **rows,effect);
                work+=u128::from(turn.work);
                return Ok(turn.result?.unwrap_or(RetainedCloneStep::Complete(Default::default())));
            }
            let _=original.take();
            Ok(RetainedCloneStep::Complete(progress(d)))
        })();
        conclude(effect,start,result,work,|step|step.progress(),reply)
    }
    /// 🧹️ Whether nothing is retained.
    pub fn terminal_is_empty(&self)->bool{self.slot.as_ref().is_none_or(RetainedFieldPreparation::terminal_is_empty)&&self.rows.is_none()&&self.retirement.is_empty()}
}

fn slot_close<T:RetainedClone>(slot:&mut RetainedFieldPreparation<T>,flight:&mut Flight,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=SLOT_CLOSE{return Err(invalid().into())}}else{flight.start(effect,SLOT_CLOSE,body,0,original.as_deref_mut())?;}
    let before=effect.performed_work();
    let mut stored=None;
    let reply=super::lib::value::retained_clone::OriginalEffectReply::borrow(&mut stored)?;
    drop(match (recover,original){
        (false,None)=>slot.close_into(body,effect,reply),
        (true,None)=>slot.recover_close_into(body,effect,reply),
        (false,Some(loan))=>slot.close_original_into(loan,body,effect,reply),
        (true,Some(loan))=>slot.recover_close_original_into(loan,body,effect,reply),
    }?);
    *work+=effect.performed_work().saturating_sub(before);
    flight.settle(&mut stored).ok_or(RetirementPollExit::Pending(0))?.map_err(Into::into)
}

fn poll_close(flight:&mut Flight,route:u8,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,recover:bool,work:&mut u128,action:impl FnOnce(Option<&mut OriginalRetirementCloseLoan<'_>>,&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<RetainedCloneStep,RetirementPollExit>{
    if recover{if flight.resume(effect,body,0,original.as_deref_mut())?!=route{return Err(invalid().into())}}else{flight.start(effect,route,body,0,original.as_deref_mut())?;}
    match action(original,effect){
        super::lib::value::RetainedWorkPoll::Complete(turn)=>{*work+=turn.work;flight.settle(&mut Some(()));turn.result.map_err(Into::into)},
        super::lib::value::RetainedWorkPoll::Pending{work:performed}=>{*work+=performed;Err(RetirementPollExit::Pending(0))},
    }
}

impl<T:RetainedClone,R:RetireOwned> Drop for RetainedFieldList<T,R>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"retained field list requires exact closure");}}

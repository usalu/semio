//! 📥 Stages one original diagnostic argument in admitted, UTF-8-safe turns.
use super::{number::DiagnosticNumber, TextReadView, RETAINED_DIAGNOSTIC_NUMBER_BYTES};
use semio_framework_replication_retained_field::{conclude, field::{Done, Flight, Reply}, retained_mutation_demand_fits, retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use semio_framework_value_paged_text::paged_text::TextReadCursor;
use std::{mem::{ManuallyDrop, size_of}, task::Poll};

const WINDOW:usize=1024;

#[derive(Clone,Copy,PartialEq,Eq)]
enum SourceIdentity { Text(semio_framework_value_paged_text::paged_text::TextReadIdentity), Number(u64) }

/// 🔑 Identifies one typed source without storing a borrowed argument in the slot.
#[derive(Clone,Copy)]
pub(super) enum DiagnosticSlotSource<'a> { Text(TextReadView<'a>), Number(f64) }

impl DiagnosticSlotSource<'_> {
    fn identity(self)->SourceIdentity {
        match self { Self::Text(text)=>SourceIdentity::Text(text.identity()), Self::Number(number)=>SourceIdentity::Number(number.to_bits()) }
    }
}

fn invalid()->ValueError { ValueError::invariant("diagnostic slot Source or custody changed") }
fn fixed(copy_bytes:usize)->RetirementDemand { RetirementDemand { copy_bytes,depth:1,..Default::default() } }

/// 🧺 Stages one owned string without allocating or dropping without a grant.
#[derive(Default)]
pub(super) struct DiagnosticSlot {
    text:ManuallyDrop<Option<String>>,
    identity:Option<SourceIdentity>,
    number:Option<DiagnosticNumber>,
    cursor:TextReadCursor,
    offset:usize,
    carry:[u8;3],
    carry_len:usize,
    complete:bool,
    closing:bool,
    retirement:RetainedCloneClose,
    flight:Flight,
}

impl DiagnosticSlot {
    fn metadata_bytes()->usize {
        size_of::<Option<SourceIdentity>>()+size_of::<Option<DiagnosticNumber>>()+size_of::<TextReadCursor>()+2*size_of::<usize>()+size_of::<[u8;3]>()
    }

    fn source_len(&self,source:DiagnosticSlotSource<'_>)->Result<usize,ValueError> {
        match source { DiagnosticSlotSource::Text(text)=>Ok(text.len()), DiagnosticSlotSource::Number(_)=>self.number.as_ref().map(|number|number.as_str().len()).ok_or_else(invalid) }
    }

    fn render_pending(&self,source:DiagnosticSlotSource<'_>)->bool {
        matches!(source,DiagnosticSlotSource::Number(_))&&self.number.is_none()
    }

    /// 🧷 Checks the original source again before transferring its staged value.
    pub(super) fn check_source(&self,source:DiagnosticSlotSource<'_>)->Result<(),ValueError> {
        if self.identity.is_some_and(|identity|identity!=source.identity()){Err(invalid())}else{Ok(())}
    }

    fn copy_len(&self,length:usize,body:usize,max:u64)->Result<usize,ValueError> {
        Ok(length.checked_sub(self.offset).ok_or_else(invalid)?.min(body.max(1)).min(WINDOW).min(usize::try_from(max.saturating_sub(1)).unwrap_or(usize::MAX)))
    }

    /// 📐 Quotes the next render, reservation or byte window.
    pub(super) fn demand(&self,source:DiagnosticSlotSource<'_>,body:usize,max:u64)->Result<RetirementDemand,ValueError> {
        if self.closing||self.complete{return Err(invalid())}
        self.check_source(source)?;
        if self.render_pending(source){return Ok(fixed(size_of::<Option<DiagnosticNumber>>()+size_of::<Option<SourceIdentity>>()))}
        let length=self.source_len(source)?;
        if self.text.is_none(){return Ok(RetirementDemand{capacity_bytes:length,..fixed(size_of::<String>()+size_of::<Option<SourceIdentity>>())})}
        Ok(fixed(Self::metadata_bytes()-size_of::<Option<DiagnosticNumber>>()+self.copy_len(length,body,max)?))
    }

    /// ⏱ Quotes the work of the same turn and yields when no byte fits.
    pub(super) fn work_demand(&self,source:DiagnosticSlotSource<'_>,body:usize,max:u64)->Result<u64,ValueError> {
        self.demand(source,body,max)?;
        let work=if self.render_pending(source){RETAINED_DIAGNOSTIC_NUMBER_BYTES as u64}else if self.text.is_none(){1}else{
            let bytes=self.copy_len(self.source_len(source)?,body,max)?;
            if bytes==0{return Ok(0)}
            1+bytes as u64
        };
        Ok(if work<=max{work}else{0})
    }

    fn copy_step(&mut self,source:DiagnosticSlotSource<'_>,maximum:usize)->Result<usize,ValueError> {
        let mut bytes=[0u8;WINDOW+3];
        bytes[..self.carry_len].copy_from_slice(&self.carry[..self.carry_len]);
        let out=&mut bytes[self.carry_len..self.carry_len+maximum];
        let copied=match source {
            DiagnosticSlotSource::Text(text)=>match self.cursor.copy_step(text,self.offset,out)?{Poll::Pending=>return Ok(0),Poll::Ready(copied)=>copied},
            DiagnosticSlotSource::Number(_)=>{
                let number=self.number.as_ref().ok_or_else(invalid)?.as_str().as_bytes();
                out.copy_from_slice(number.get(self.offset..self.offset+maximum).ok_or_else(invalid)?);
                maximum
            }
        };
        let received=&bytes[..self.carry_len+copied];
        let valid=match std::str::from_utf8(received){
            Ok(text)=>text,
            Err(error) if error.error_len().is_none()=>std::str::from_utf8(&received[..error.valid_up_to()]).map_err(|_|invalid())?,
            Err(_)=>return Err(invalid()),
        };
        let rest=&received[valid.len()..];
        self.carry.get_mut(..rest.len()).ok_or_else(invalid)?.copy_from_slice(rest);
        self.carry_len=rest.len();
        let text=self.text.as_mut().ok_or_else(invalid)?;
        if text.capacity()-text.len()<valid.len(){return Err(invalid())}
        text.push_str(valid);
        self.offset+=copied;
        Ok(copied)
    }

    /// ▶ Runs the next funded source turn.
    pub(super) fn advance_into<'r>(&mut self,source:DiagnosticSlotSource<'_>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> {
        let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;
        let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
            let demand=self.demand(source,body,max)?;
            if !retained_mutation_demand_fits(demand,grant)||self.work_demand(source,body,max)?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            if let DiagnosticSlotSource::Number(value)=source { if self.render_pending(source) {
                let number=DiagnosticNumber::render(value).map_err(|_|invalid())?;
                work=number.as_str().len() as u128;
                if !progress.fits(grant){return Err(invalid().into())}
                self.number=Some(number);self.identity=Some(source.identity());
                return Ok(RetainedCloneStep::Progress(progress));
            }}
            let length=self.source_len(source)?;
            work=1;
            if self.text.is_none(){
                let mut text=String::new();
                text.try_reserve_exact(length).map_err(|_|ValueError::literal(ValueRefusalKind::OwnershipLimit,"diagnostic slot allocation refused"))?;
                progress.retained_capacity_bytes=text.capacity();
                *self.text=Some(text);self.identity=Some(source.identity());
            }else{
                let maximum=self.copy_len(length,body,max)?;
                let copied=self.copy_step(source,maximum)?;
                progress.copied_bytes-=maximum-copied;work+=copied as u128;
            }
            if !progress.fits(grant){return Err(invalid().with_retained_progress(progress).into())}
            self.complete=self.offset==length&&self.carry_len==0;
            Ok(if self.complete{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
        })();
        if let Ok(step)=&result{if step.progress().retained_capacity_bytes!=0&&effect.actual().is_none(){*effect.actual()=Some(step.progress().retained_capacity_bytes)}}
        conclude(effect,base,result,work,|step|step.progress(),reply)
    }

    /// ↪ Refuses recovery of an acquisition that owns no pending nested call.
    pub(super) fn recover_advance_into<'r>(&mut self,_source:DiagnosticSlotSource<'_>,_body:usize,_max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> {
        let base=effect.performed_work();
        conclude(effect,base,Err(invalid().into()),0,|step:&RetainedCloneStep|step.progress(),reply)
    }

    /// 📦 Quotes transfer of the finished string and its source metadata.
    pub(super) fn take_demand()->RetirementDemand { fixed(size_of::<String>()+Self::metadata_bytes()) }

    /// 📤 Transfers the staged string on funded completion.
    pub(super) fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(String,RetainedCloneProgress)>,ValueError> {
        if self.closing||!self.complete{return Err(invalid())}
        let demand=Self::take_demand();
        if !retained_mutation_demand_fits(demand,grant){return Ok(None)}
        let text=self.text.take().ok_or_else(invalid)?;
        self.clear_source();
        Ok(Some((text,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }

    fn clear_source(&mut self){self.identity=None;self.number=None;self.cursor=Default::default();self.offset=0;self.carry_len=0;self.complete=false;}

    pub(super) fn is_done(&self)->bool { self.complete }
    pub(super) fn begin_close(&mut self) { self.closing=true; }
    pub(super) fn terminal_is_empty(&self)->bool { self.identity.is_none()&&self.text.is_none()&&self.retirement.is_empty()&&self.flight.idle() }

    pub(super) fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError> {
        if !self.closing{return Err(invalid())}
        if !self.retirement.is_empty()||self.text.is_some(){return self.retirement.next_owner_demands::<String>(self.text.is_some(),&None,body)}
        Ok(if self.identity.is_some(){fixed(Self::metadata_bytes())}else{Default::default()})
    }

    pub(super) fn close_work_demand(&self,body:usize)->Result<u64,ValueError> {
        self.close_demand(body)?;
        if !self.retirement.is_empty()||self.text.is_some(){return self.retirement.next_owner_work::<String>(self.text.is_some(),&None,body)}
        Ok(u64::from(self.identity.is_some()))
    }

    pub(super) fn requires_original_birth(&self)->bool { self.retirement.requires_original_birth() }
    pub(super) fn requires_original_control(&self)->bool { self.flight.loaned().unwrap_or_else(||self.retirement.requires_original_control()) }
    pub(super) fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll { self.retirement.step_original_birth(original,grant) }

    pub(super) fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.close(None,body,effect,reply,false) }
    pub(super) fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.close(None,body,effect,reply,true) }
    pub(super) fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.close(Some(original),body,effect,reply,false) }
    pub(super) fn recover_close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.close(Some(original),body,effect,reply,true) }

    fn close<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError> {
        let base=effect.performed_work();let grant=effect.grant();let mut work=0u128;
        let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
            if !self.closing{return Err(invalid().into())}
            if !recover {
                let demand=self.close_demand(body)?;
                if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
                if self.requires_original_birth()||(self.requires_original_control()&&original.is_none()){return Err(invalid().into())}
                if self.retirement.is_empty(){
                    if self.text.is_some(){
                        let turn=self.retirement.begin_granted(&mut self.text,effect);work+=turn.work;
                        return Ok(RetainedCloneStep::Progress(turn.result?.map(|step|step.progress()).unwrap_or_default()));
                    }
                    let progress=if self.identity.is_some(){self.clear_source();work=1;RetainedCloneProgress{copied_items:1,copied_bytes:Self::metadata_bytes(),..Default::default()}}else{Default::default()};
                    return Ok(RetainedCloneStep::Complete(progress));
                }
            }
            let route=if recover{self.flight.route().ok_or_else(invalid)?}else if self.requires_original_control(){2}else{1};
            let loan=if route==2{original.as_deref_mut()}else{None};
            let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|reply|match route{
                1=>self.retirement.step_into(body,effect,reply),2=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,reply),_=>Err(invalid())
            },match route{
                1=>self.retirement.recover_step_into(body,effect,reply),2=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(invalid)?,body,effect,reply),_=>Err(invalid())
            })?;
            Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())})
        })();
        conclude(effect,base,result,work,|step|step.progress(),reply)
    }
}

impl Drop for DiagnosticSlot {
    fn drop(&mut self) {
        let empty=self.terminal_is_empty();
        assert!(std::thread::panicking()||empty,"diagnostic slot requires paid retirement");
        if empty { unsafe { ManuallyDrop::drop(&mut self.text); } }
    }
}

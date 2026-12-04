//! 🧩 Bounded UTF-8 chunks from one original TXT byte source.
use semio_framework_value::{ByteReadSource,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::size_of;

const CHUNK:usize=256;
type Identity=(u64,usize,usize,usize);
fn changed()->ValueError{ValueError::invariant("TXT paged chunk source or issuer changed")}

pub(super) struct TxtChunkCursor{source:Option<Identity>,issuer:Option<OriginalSourceTurnIssuerIdentity>,position:usize,start:usize,end:usize,bytes:[u8;CHUNK],length:usize,ready:bool}
impl Default for TxtChunkCursor{fn default()->Self{Self{source:None,issuer:None,position:0,start:0,end:0,bytes:[0;CHUNK],length:0,ready:false}}}
impl TxtChunkCursor{
    pub(super) fn quote(&self,body:usize)->RetirementDemand{
        let metadata=if self.source.is_none(){size_of::<Option<Identity>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+3*size_of::<usize>()}else if self.ready{size_of::<usize>()*2+size_of::<bool>()}else{size_of::<usize>()+size_of::<bool>()};
        let bytes=if self.source.is_some()&&!self.ready{body.saturating_sub(metadata).min(CHUNK).min(self.end.saturating_sub(self.position.saturating_add(self.length)))}else{0};
        RetirementDemand{copy_bytes:metadata+bytes,depth:1,..Default::default()}
    }

    pub(super) fn work_quote(&self,body:usize,maximum:u64)->u64{
        if maximum==0{return 0}
        if self.source.is_none()||self.ready{return 1}
        let prior=self.length as u64;let metadata=size_of::<usize>()+size_of::<bool>();
        let available=body.saturating_sub(metadata).min(CHUNK-self.length).min(self.end.saturating_sub(self.position.saturating_add(self.length))).min((maximum.saturating_sub(prior)/3).min(usize::MAX as u64) as usize);
        if available==0{0}else{(available as u64)*3+prior}
    }

    pub(super) fn advance<S:ByteReadSource+?Sized>(&mut self,source:RetainedCloneRef<'_,S>,start:usize,end:usize,body:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();
            if self.source.is_some_and(|id|id!=source.reference_identity())||self.issuer.is_some_and(|id|id!=issuer){return Err(changed())}
            if self.ready{return Err(changed())}
            if self.source.is_none(){
                if start>end{return Err(changed())}
                let d=self.quote(body);if body<d.copy_bytes||!retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
                if end>source.get().byte_len(){return Err(changed())}
                self.source=Some(source.reference_identity());self.issuer=Some(issuer);self.position=start;self.start=start;self.end=end;
                return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
            }
            if self.start!=start||self.end!=end{return Err(changed())}
            if self.position==self.end{return Ok(None)}
            let metadata=size_of::<usize>()+size_of::<bool>();let prior=self.length;
            let remaining=effect.remaining_work_units()?.saturating_sub(prior as u64);
            let available=body.saturating_sub(metadata).min(effect.grant().maximum_copy_bytes.saturating_sub(metadata)).min(CHUNK-prior).min(self.end-self.position-prior).min((remaining / 3).min(usize::MAX as u64) as usize);
            if available==0||effect.grant().maximum_items==0||effect.grant().maximum_depth==0{return Ok(None)}
            if !effect.performed((available as u64)*3+prior as u64)?{return Ok(None)}
            let mut local=[0u8;CHUNK];local[..prior].copy_from_slice(&self.bytes[..prior]);
            let copied=source.get().read_bytes(self.position+prior,&mut local[prior..prior+available]);
            if copied!=available{return Err(changed())}
            let total=prior+copied;
            let valid=match std::str::from_utf8(&local[..total]){Ok(_)=>total,Err(error) if error.error_len().is_none()&&self.position+total<self.end=>error.valid_up_to(),Err(_)=>return Err(ValueError::invariant("TXT chunk has invalid UTF-8"))};
            let added=if valid==0{copied}else{valid.checked_sub(prior).ok_or_else(changed)?};
            let d=RetirementDemand{copy_bytes:metadata+added,depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),d){return Ok(None)}
            self.bytes[prior..prior+added].copy_from_slice(&local[prior..prior+added]);
            self.length=if valid==0{total}else{valid};self.ready=valid!=0;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    pub(super) fn close_quote(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Identity>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+4*size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}}
    pub(super) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if self.source.is_none(){return Ok(None)}
            if effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(changed())}
            let d=self.close_quote();if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
            self.source=None;self.issuer=None;self.position=0;self.start=0;self.end=0;self.length=0;self.ready=false;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

    pub(super) fn chunk(&self)->Option<&str>{self.ready.then(||std::str::from_utf8(&self.bytes[..self.length]).expect("validated TXT chunk"))}
    pub(super) fn done(&self)->bool{self.source.is_some()&&!self.ready&&self.position==self.end}
    pub(super) fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.issuer.is_none()&&!self.ready}
    pub(super) fn consume<S:ByteReadSource+?Sized>(&mut self,source:RetainedCloneRef<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if !self.ready||self.source!=Some(source.reference_identity())||effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(changed())}
            let d=RetirementDemand{copy_bytes:size_of::<usize>()*2+size_of::<bool>(),depth:1,..Default::default()};
            if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
            self.position=self.position.checked_add(self.length).ok_or_else(changed)?;self.length=0;self.ready=false;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}

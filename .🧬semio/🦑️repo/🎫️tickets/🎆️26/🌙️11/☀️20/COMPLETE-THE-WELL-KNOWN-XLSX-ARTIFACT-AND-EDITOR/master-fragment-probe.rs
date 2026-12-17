//! 🧷 Paid one-fragment probe over a preadmitted master formula alias.
use super::formula_output::{fund,pending};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity=(u64,usize,usize,usize);
/// 🚦 One original formula fragment selection turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum FragmentStatus{Progress,Single,Fallback}
/// 🧷 Retains only source identity and a child coordinate, never a raw string pointer.
pub(super) struct MasterFragmentProbe{source:Identity,turn:OriginalSourceTurnIdentity,child:usize,selected:Option<usize>,status:FragmentStatus}
impl MasterFragmentProbe{
    /// 📥 Binds the caller-preadmitted formula under the current original Source turn.
    pub(super) fn receive(source:RetainedCloneRef<'_,XmlNode>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            if out.is_some(){return Err(fault())}
            let turn=effect.work_source_turn().ok_or_else(fault)?;
            let Some(mark)=fund(effect,fixed(size_of::<Option<Self>>()),1)? else{return Ok(pending())};
            if !matches!(source.get(),XmlNode::Element{..}){return Err(fault().with_retained_progress(mark))}
            *out=Some(Self{source:source.reference_identity(),turn,child:0,selected:None,status:FragmentStatus::Progress});
            Ok(RetainedCloneStep::Complete(mark))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn check(&self,source:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.source!=source.reference_identity()||effect.work_source_turn()!=Some(self.turn){return Err(fault())}Ok(())
    }
    /// ⏭ Inspects one immediate child; multiple nonempty text nodes select fallback.
    pub(super) fn advance(&mut self,source:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(FragmentStatus,RetainedCloneProgress)>{
        let before=effect.performed_work();
        let result=(||{
            self.check(source,effect)?;
            if self.status!=FragmentStatus::Progress{return Ok((self.status,Default::default()))}
            let Some(mark)=fund(effect,fixed(size_of::<usize>()+size_of::<Option<usize>>()+size_of::<FragmentStatus>()),1)? else{return Ok((FragmentStatus::Progress,Default::default()))};
            let XmlNode::Element{children,..}=source.get()else{return Err(fault().with_retained_progress(mark))};
            match children.get(self.child){
                Some(XmlNode::Text{text}|XmlNode::CData{text}) if !text.is_empty()=>{
                    if self.selected.is_some(){self.status=FragmentStatus::Fallback}else{self.selected=Some(self.child);self.child+=1;}
                },
                Some(_)=>self.child+=1,
                None=>self.status=if self.selected.is_some(){FragmentStatus::Single}else{FragmentStatus::Fallback},
            }
            Ok((self.status,mark))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🌿 Pays and borrows the exact selected original string under the same lease.
    pub(super) fn project<'a>(&self,source:RetainedCloneRef<'a,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,str>,RetainedCloneProgress)>>{
        let before=effect.performed_work();
        let result=(||{
            self.check(source,effect)?;
            if self.status!=FragmentStatus::Single||effect.invocation().is_none(){return Err(fault())}
            let child=self.selected.ok_or_else(fault)?;
            let demand=RetainedCloneRef::<XmlNode>::projection_demand::<str>();
            let work=RetainedCloneRef::<XmlNode>::projection_work_demand(1)?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
            let turn=source.project_paid(child,1,work,effect.grant(),move |node|{
                let result=(||{
                    let XmlNode::Element{children,..}=node else{return Err(fault())};
                    match children.get(child){Some(XmlNode::Text{text}|XmlNode::CData{text}) if !text.is_empty()=>Ok(text.as_str()),_=>Err(fault())}
                })();
                RetainedWorkOutcome{result,work:1}
            });
            let work=u64::try_from(turn.work).map_err(|_|fault())?;
            if !effect.performed(work)?{return Err(fault())}
            turn.result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the fixed probe while retaining the caller-owned formula alias.
    pub(super) fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            let Some(owner)=out.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()))};
            if effect.work_source_turn()!=Some(owner.turn){return Err(fault())}
            let Some(mark)=fund(effect,fixed(size_of::<Option<Self>>()),1)? else{return Ok(pending())};
            *out=None;Ok(RetainedCloneStep::Complete(mark))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("master fragment source or turn changed")}

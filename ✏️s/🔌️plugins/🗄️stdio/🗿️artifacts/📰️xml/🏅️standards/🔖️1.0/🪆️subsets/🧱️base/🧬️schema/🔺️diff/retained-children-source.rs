//! 🪢 Original retained element to owned child-vector projection.
use super::XmlNode;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIssuerIdentity,RetainedCloneBinding,RetainedCloneRef,RetainedOwnedProjectionAdmission,retained_clone_grant_admits}};
use std::{mem::size_of,ptr::NonNull};

/// 🌿 Binds the exact original XML element and Work Source issuer.
pub struct RetainedXmlChildrenSource{source:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity}
impl RetainedXmlChildrenSource{
    /// 📏 Quotes fixed source-witness placement.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Captures one real element source without copying its children.
    pub fn receive(source:RetainedCloneRef<'_,XmlNode>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("XML children source output occupied"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML children source requires original Source"))?.issuer();
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if !matches!(source.get(),XmlNode::Element{..}){return Err(ValueError::invariant("XML children source is not an element"));}
            if !effect.performed(1)?{return Ok(None);}*output=Some(Self{source:source.reference_identity(),issuer});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the genuine source alias and resident vector pointer.
    pub fn demand(&self,source:RetainedCloneRef<'_,XmlNode>,output:&RetainedOwnedProjectionAdmission<Vec<XmlNode>>)->Result<RetirementDemand,ValueError>{
        if !output.terminal_is_empty(){return Err(ValueError::invariant("XML children projection output occupied"));}
        let mut demand=source.binding_demand(&None::<RetainedCloneBinding>)?.ok_or_else(||ValueError::invariant("XML children projection binding occupied"))?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<NonNull<Vec<XmlNode>>>>()).ok_or_else(||ValueError::invariant("XML children projection extent overflow"))?;Ok(demand)
    }
    /// ⛽ Quotes original source verification, native field access and alias admission.
    pub fn work_demand(&self,source:RetainedCloneRef<'_,XmlNode>,output:&RetainedOwnedProjectionAdmission<Vec<XmlNode>>)->Result<u64,ValueError>{
        self.demand(source,output)?;source.binding_work_demand(&None::<RetainedCloneBinding>)?.checked_add(2).ok_or_else(||ValueError::invariant("XML children projection work overflow"))
    }
    /// 📥 Admits the actual child-vector alias into the framework's retained projection owner.
    pub fn admit_into<'r>(&self,source:RetainedCloneRef<'_,XmlNode>,output:&mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
        let demand=self.demand(source,output)?;let work=self.work_demand(source,output)?;
        let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML children projection requires original Source"))?.issuer();
        if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("XML children source check exceeded work"));}
        if issuer!=self.issuer||source.reference_identity()!=self.source{return Ok(reply.complete(Err(ValueError::invariant("XML children original source changed"))));}
        if !effect.performed(1)?{return Err(ValueError::invariant("XML children field selection exceeded work"));}
        if !matches!(source.get(),XmlNode::Element{..}){return Ok(reply.complete(Err(ValueError::invariant("XML children original element changed"))));}
        let children=source.project(0,|node|match node{XmlNode::Element{children,..}=>children,_=>unreachable!("checked immutable XML element")});
        output.admit(children,effect,reply)
    }
    /// 🔁 Recovers the already invoked native alias admission without repeating its getter.
    pub fn recover_into<'r>(&self,output:&mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{output.recover_admit(reply)}
    /// ♻️ Returns the metadata witness while its separately owned alias follows native close.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=output.as_ref() else{return Ok(None);};let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML children retirement requires original Source"))?.issuer();let demand=Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}if issuer!=current.issuer{return Err(ValueError::invariant("XML children retirement source changed"));}
            if !effect.performed(1)?{return Ok(None);}*output=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}

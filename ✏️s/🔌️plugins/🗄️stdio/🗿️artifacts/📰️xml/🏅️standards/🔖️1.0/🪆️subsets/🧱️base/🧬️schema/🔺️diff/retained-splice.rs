//! 🪡 Paid, source-bound insertion into one already-owned XML child vector.
use super::XmlNode;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::size_of;

/// 📦 Owns one staged child while an unpublished element vector is edited.
pub struct RetainedXmlChildInsertion{issuer:OriginalSourceTurnIssuerIdentity,source:(u64,usize,usize,usize),slot:usize,backing:usize,capacity:usize,len:usize,index:usize,position:usize,stage:u8,canceling:bool,released:bool,child:Option<XmlNode>}
impl Drop for RetainedXmlChildInsertion{fn drop(&mut self){assert!(std::thread::panicking()||self.released&&self.child.is_none(),"XML insertion requires paid completion or rollback");}}
impl RetainedXmlChildInsertion{
    /// ⛽ Quotes one bounded source check and one fixed native action.
    pub const fn work_demand()->u64{2}
    /// 📏 Quotes movement of the original staged child and its fixed cursor.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<XmlNode>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the exact original element, unpublished vector, insertion index and staged child.
    pub fn receive(source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,index:usize,child:&mut Option<XmlNode>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some()||child.is_none(){return Err(ValueError::invariant("XML insertion inputs unavailable"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML insertion requires original Source"))?.issuer();
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            let XmlNode::Element{children,..}=source.get() else{return Err(ValueError::invariant("XML insertion original is not an element"));};
            if index>target.len()||children.len()!=target.len()||target.capacity()==target.len(){return Err(ValueError::invariant("XML insertion needs the matching original length and admitted spare capacity"));}
            if !effect.performed(1)?{return Ok(None);}
            *output=Some(Self{issuer,source:source.reference_identity(),slot:std::ptr::from_ref(target) as usize,backing:target.as_ptr() as usize,capacity:target.capacity(),len:target.len(),index,position:target.len(),stage:0,canceling:false,released:false,child:child.take()});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn check(&self,source:RetainedCloneRef<'_,XmlNode>,target:&Vec<XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML insertion requires original Source"))?.issuer();
        let length=if self.stage==0{self.len}else{self.len.checked_add(1).ok_or_else(||ValueError::invariant("XML insertion length overflow"))?};
        if issuer!=self.issuer||source.reference_identity()!=self.source||std::ptr::from_ref(target) as usize!=self.slot||target.as_ptr() as usize!=self.backing||target.capacity()!=self.capacity||target.len()!=length{return Err(ValueError::invariant("XML insertion original owner changed"));}Ok(())
    }
    /// 📏 Quotes a single native child-header move and cursor update.
    pub fn step_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<XmlNode>()+size_of::<Option<XmlNode>>()+size_of::<usize>()+2*size_of::<u8>(),depth:1,..Default::default()}}
    /// ✅ Reports a complete private insertion awaiting paid handback.
    pub fn ready(&self)->bool{self.stage==2&&!self.canceling}
    /// ⏭️ Moves one staged header or swaps one neighboring pair without allocating.
    pub fn advance(&mut self,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::step_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}self.check(source,target,effect)?;if self.canceling{return Err(ValueError::invariant("XML insertion is canceling"));}if self.stage==2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if self.stage==0{target.push(self.child.take().ok_or_else(||ValueError::invariant("XML insertion staged child missing"))?);self.stage=1;}
            else if self.position>self.index{target.swap(self.position-1,self.position);self.position-=1;}else{self.stage=2;}
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the fixed cursor removal after publication or cancellation.
    pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<XmlNode>>(),depth:1,..Default::default()}}
    /// 📤 Releases a complete private insertion to its already-owned target.
    pub fn finish(owner:&mut Option<Self>,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=owner.as_ref() else{return Ok(None);};let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}current.check(source,target,effect)?;if !current.ready()||current.child.is_some(){return Err(ValueError::invariant("XML insertion is not ready"));}
            if !effect.performed(1)?{return Ok(None);}owner.as_mut().expect("checked XML insertion").released=true;*owner=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Seals cancellation, reverses one swap, or returns the exact staged child.
    pub fn cancel(owner:&mut Option<Self>,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,child:&mut Option<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=owner.as_mut() else{return Ok(None);};
            let terminal=current.canceling&&(current.stage==0||current.position==current.len);let demand=if terminal{Self::finish_demand()}else{Self::step_demand()};
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}current.check(source,target,effect)?;if child.is_some(){return Err(ValueError::invariant("XML insertion return slot occupied"));}if !effect.performed(1)?{return Ok(None);}
            if !current.canceling{current.canceling=true;}
            else if current.stage!=0&&current.position<current.len{target.swap(current.position,current.position+1);current.position+=1;}
            else{*child=if current.stage==0{current.child.take()}else{target.pop()};current.released=true;*owner=None;}
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}

/// 📦 Owns one removed unpublished child until paid transfer or rollback.
pub struct RetainedXmlChildRemoval{issuer:OriginalSourceTurnIssuerIdentity,source:(u64,usize,usize,usize),slot:usize,backing:usize,capacity:usize,len:usize,index:usize,position:usize,removed:Option<XmlNode>,canceling:bool,released:bool}
impl Drop for RetainedXmlChildRemoval{fn drop(&mut self){assert!(std::thread::panicking()||self.released&&self.removed.is_none(),"XML removal requires paid completion or rollback");}}
impl RetainedXmlChildRemoval{
    /// ⛽ Quotes one bounded source check and one fixed native action.
    pub const fn work_demand()->u64{2}
    /// 📏 Quotes fixed metadata admission.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds the exact original element, unpublished vector and removal index.
    pub fn receive(source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if output.is_some(){return Err(ValueError::invariant("XML removal output occupied"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML removal requires original Source"))?.issuer();
            let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            let XmlNode::Element{children,..}=source.get() else{return Err(ValueError::invariant("XML removal original is not an element"));};
            if index>=target.len()||children.len()!=target.len(){return Err(ValueError::invariant("XML removal needs the matching original length and existing index"));}
            if !effect.performed(1)?{return Ok(None);}
            *output=Some(Self{issuer,source:source.reference_identity(),slot:std::ptr::from_ref(target) as usize,backing:target.as_ptr() as usize,capacity:target.capacity(),len:target.len(),index,position:index,removed:None,canceling:false,released:false});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn check(&self,source:RetainedCloneRef<'_,XmlNode>,target:&Vec<XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("XML removal requires original Source"))?.issuer();
        let length=self.len-usize::from(self.removed.is_some());
        if issuer!=self.issuer||source.reference_identity()!=self.source||std::ptr::from_ref(target) as usize!=self.slot||target.as_ptr() as usize!=self.backing||target.capacity()!=self.capacity||target.len()!=length{return Err(ValueError::invariant("XML removal original owner changed"));}Ok(())
    }
    /// 📏 Quotes one native child-header move and cursor update.
    pub fn step_demand()->RetirementDemand{RetainedXmlChildInsertion::step_demand()}
    /// 📏 Quotes fixed cursor and removed-node handback.
    pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<XmlNode>>(),depth:1,..Default::default()}}
    /// ✅ Reports a removed unpublished child awaiting its paid transfer.
    pub fn ready(&self)->bool{self.removed.is_some()&&!self.canceling}
    /// ⏭️ Swaps one neighboring pair or takes the last child without allocating.
    pub fn advance(&mut self,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let demand=Self::step_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}self.check(source,target,effect)?;if self.canceling{return Err(ValueError::invariant("XML removal is canceling"));}if self.removed.is_some(){return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}
            if self.position+1<self.len{target.swap(self.position,self.position+1);self.position+=1;}else{self.removed=target.pop();}
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📤 Transfers the removed unpublished node for controlled retirement.
    pub fn finish(owner:&mut Option<Self>,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,removed:&mut Option<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=owner.as_ref() else{return Ok(None);};let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}current.check(source,target,effect)?;if !current.ready()||removed.is_some(){return Err(ValueError::invariant("XML removal handback is not ready"));}
            if !effect.performed(1)?{return Ok(None);}let current=owner.as_mut().expect("checked XML removal");*removed=current.removed.take();current.released=true;*owner=None;
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Seals cancellation, restores the held node, reverses one swap, or releases metadata.
    pub fn cancel(owner:&mut Option<Self>,source:RetainedCloneRef<'_,XmlNode>,target:&mut Vec<XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            let Some(current)=owner.as_mut() else{return Ok(None);};let terminal=current.canceling&&current.removed.is_none()&&current.position==current.index;
            let demand=if terminal{Self::finish_demand()}else{Self::step_demand()};if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}
            if !effect.performed(1)?{return Ok(None);}current.check(source,target,effect)?;if !effect.performed(1)?{return Ok(None);}
            if !current.canceling{current.canceling=true;}
            else if let Some(node)=current.removed.take(){target.push(node);}
            else if current.position>current.index{target.swap(current.position-1,current.position);current.position-=1;}
            else{current.released=true;*owner=None;}
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}

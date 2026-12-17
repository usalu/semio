//! 🧰️ Incremental original-funded construction of a retained plan request.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,retained_clone::RetainedCloneGrant};
use super::archive_plan::PlanBytes;
/// 📦️ Keeps every partial String until complete transfer or controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct ArchivePlanPreparation{snapshot:bool,packet:Option<PlanBytes>,extension:Option<String>,capability:Option<String>,body:Option<String>}
impl ArchivePlanPreparation{
    pub fn new(packet:PlanBytes,snapshot:bool)->Self{Self{snapshot,packet:Some(packet),extension:None,capability:None,body:None}}
    pub fn is_ready(&self)->bool{self.extension.is_some()&&self.capability.is_some()&&self.body.is_some()}
    /// 📏️ Quotes the next string admission under the original source.
    pub fn step_demand(&self)->Result<semio_framework_value::RetirementDemand,ValueError>{
        use semio_framework_value::RetirementDemand;if self.is_ready(){return Ok(RetirementDemand{depth:1,..Default::default()})}
        let len=if self.extension.is_none(){PlanBytes::extension().as_bytes().len()}else if self.capability.is_none(){if self.snapshot{PlanBytes::snapshot_capability()}else{PlanBytes::capability()}.as_bytes().len()}else{self.packet.as_ref().ok_or_else(||ValueError::invariant("archive plan preparation lost its packet"))?.as_bytes().len()};
        Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<String>>()+len,capacity_bytes:len,depth:2,..Default::default()})
    }
    /// 📥️ Funds and transfers at most one exact String allocation per source turn.
    pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        if self.is_ready(){return Ok(Default::default())}let overhead=std::mem::size_of::<Option<String>>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<overhead||!effect.performed(64)?{return Ok(Default::default())}let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-overhead,..grant};
        let value=if self.extension.is_none(){PlanBytes::extension().to_owned_funded(&mut effect.nested(child))?}else if self.capability.is_none(){if self.snapshot{PlanBytes::snapshot_capability()}else{PlanBytes::capability()}.to_owned_funded(&mut effect.nested(child))?}else{self.packet.as_ref().ok_or_else(||ValueError::invariant("archive plan preparation lost its packet"))?.to_owned_funded(&mut effect.nested(child))?};
        let Some((value,mut progress))=value else{return Ok(Default::default())};if self.extension.is_none(){self.extension=Some(value)}else if self.capability.is_none(){self.capability=Some(value)}else{self.body=Some(value)}progress.copied_bytes=progress.copied_bytes.checked_add(overhead).ok_or_else(||ValueError::invariant("archive plan preparation receipt overflow"))?;Ok(progress)
    }
    /// 🎟️ Transfers the complete request only under its exact inline movement grant.
    pub fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<((String,String,String),RetainedCloneProgress)>,ValueError>{
        if !self.is_ready(){return Ok(None)}let bytes=3*std::mem::size_of::<Option<String>>()+std::mem::size_of::<Option<PlanBytes>>()+std::mem::size_of::<(String,String,String)>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(None)}let tuple=(self.extension.take().unwrap(),self.capability.take().unwrap(),self.body.take().unwrap());self.packet.take();Ok(Some((tuple,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    pub fn terminal_is_empty(&self)->bool{self.packet.is_none()&&self.extension.is_none()&&self.capability.is_none()&&self.body.is_none()}
}

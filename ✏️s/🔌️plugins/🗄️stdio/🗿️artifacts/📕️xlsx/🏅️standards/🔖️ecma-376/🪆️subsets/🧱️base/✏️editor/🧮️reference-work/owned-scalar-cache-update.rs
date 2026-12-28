//! 📬 Paid scalar cache authoring from an owned post-insertion revision.
use super::{cache::ArrayCacheRows,cache_address::CacheAddressBuilder,cache_mutation::OwnedCacheMutationBuilder,cell_owned_revision::OwnedCellRevisionOutput};
use semio_framework_value::{RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxCellAddress,XlsxMutation};

enum Action{ReceiveAddress,WriteAddress,TakeAddress,ReceiveUpdate,Compare,Finish,Done}
/// 📦 Owns the successor address and scalar update until handoff or retirement.
#[derive(Default)]
pub struct OwnedScalarCacheUpdate{address_builder:Option<CacheAddressBuilder>,update_builder:Option<OwnedCacheMutationBuilder>,address:Option<XlsxCellAddress>}
impl OwnedScalarCacheUpdate{
    fn action(&self)->Action{if let Some(update)=self.update_builder.as_ref(){if update.finished(){Action::Done}else if update.complete(){Action::Finish}else{Action::Compare}}else if self.address.is_some(){Action::ReceiveUpdate}else if let Some(address)=self.address_builder.as_ref(){if address.is_complete(){Action::TakeAddress}else{Action::WriteAddress}}else{Action::ReceiveAddress}}
    /// 📏 Quotes the next selected authoring operation.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{Ok(match self.action(){Action::ReceiveAddress=>CacheAddressBuilder::birth_demand(),Action::WriteAddress=>self.address_builder.as_ref().unwrap().demand()?,Action::TakeAddress=>CacheAddressBuilder::finish_demand(),Action::ReceiveUpdate=>OwnedCacheMutationBuilder::birth_demand(),Action::Compare=>OwnedCacheMutationBuilder::demand(),Action::Finish=>OwnedCacheMutationBuilder::finish_demand(),Action::Done=>RetirementDemand::default()})}
    /// ⏭️ Advances one authenticated address, comparison or mutation transfer.
    pub fn advance(&mut self,proof:&OwnedCellRevisionOutput,cache:&mut Option<ArrayCacheRows>,output:&mut Option<XlsxMutation>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if output.is_some(){return Err(ValueError::invariant("scalar cache mutation output occupied").into())}
        match self.action(){
            Action::ReceiveAddress=>{CacheAddressBuilder::receive(proof,&mut self.address_builder,cx)?;},
            Action::WriteAddress=>{self.address_builder.as_mut().unwrap().advance(proof,cx)?;},
            Action::TakeAddress=>{self.address_builder.as_mut().unwrap().finish(proof,&mut self.address,cx)?;},
            Action::ReceiveUpdate=>{OwnedCacheMutationBuilder::receive(proof,&mut self.address,cache,&mut self.update_builder,cx)?;},
            Action::Compare=>{self.update_builder.as_mut().unwrap().advance(proof,cx)?;},
            Action::Finish=>return self.update_builder.as_mut().unwrap().finish(proof,output,cx),
            Action::Done=>return Err(ValueError::invariant("scalar cache mutation already transferred").into()),
        }Ok(false)
    }
    /// 📉 Quotes the next reverse-order original return.
    pub fn close_demand(&self)->RetirementDemand{if self.update_builder.is_some(){OwnedCacheMutationBuilder::close_demand()}else if self.address.is_some(){CacheAddressBuilder::finish_demand()}else{self.address_builder.as_ref().map_or_else(Default::default,CacheAddressBuilder::close_demand)}}
    /// ♻️ Returns one owned input before retiring the revision proof.
    pub fn close(&mut self,proof:&OwnedCellRevisionOutput,cache:&mut Option<ArrayCacheRows>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if self.update_builder.is_some(){OwnedCacheMutationBuilder::close(&mut self.update_builder,proof,&mut self.address,cache,cx)?;}
        else if self.address.is_some(){self.address_builder.as_mut().ok_or_else(||ValueError::invariant("scalar cache address builder missing"))?.reclaim(&mut self.address,proof,cx)?;}
        else if self.address_builder.is_some(){CacheAddressBuilder::close(&mut self.address_builder,proof,cx)?;}
        Ok(self.is_empty())
    }
    /// ✅ Reports complete retirement of the authoring state.
    pub fn is_empty(&self)->bool{self.update_builder.is_none()&&self.address_builder.is_none()&&self.address.is_none()}
}

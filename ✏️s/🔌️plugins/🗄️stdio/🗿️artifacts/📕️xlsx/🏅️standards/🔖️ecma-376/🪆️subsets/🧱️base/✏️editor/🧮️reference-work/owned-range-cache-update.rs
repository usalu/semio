//! 📬 Authoring and rollback for one retained range-cache update.

use super::{
    cache_address::CacheAddressBuilder,
    cache_mutation::{CacheMutationBuilder, CacheMutationInput},
    cell_owned_revision::OwnedCellRevisionOutput,
    owned_formula_presence::NoFormulaCertificate,
};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxCellAddress, XlsxMutation};
use semio_s_artifact_stdio_xlsx_base_range_cache::RangeCacheCertificate;

enum Action { ReceiveAddress, WriteAddress, TakeAddress, ReceiveUpdate, CompareAddress, WriteUpdate }

/// 📦 Owns the anchor address through certified mutation authoring and cancellation.
#[derive(Default)]
pub struct OwnedRangeCacheUpdate {
    address_builder: Option<CacheAddressBuilder>,
    update_builder: Option<CacheMutationBuilder>,
    address: Option<XlsxCellAddress>,
}

impl OwnedRangeCacheUpdate {
    fn next_action(&self) -> Action {
        if let Some(update) = &self.update_builder {
            if update.complete() { Action::WriteUpdate } else { Action::CompareAddress }
        } else if self.address.is_some() {
            Action::ReceiveUpdate
        } else if let Some(address) = &self.address_builder {
            if address.is_complete() { Action::TakeAddress } else { Action::WriteAddress }
        } else {
            Action::ReceiveAddress
        }
    }

    /// 📏 Quotes the next selected authoring action.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(match self.next_action() {
            Action::ReceiveAddress => CacheAddressBuilder::birth_demand(),
            Action::WriteAddress => self.address_builder.as_ref().unwrap().demand()?,
            Action::TakeAddress => CacheAddressBuilder::finish_demand(),
            Action::ReceiveUpdate => CacheMutationBuilder::birth_demand(),
            Action::CompareAddress => CacheMutationBuilder::demand(),
            Action::WriteUpdate => RangeCacheCertificate::update_demand(),
        })
    }

    /// ⏭ Performs one paid action linking the cache and exact post-insertion revision.
    pub fn advance(&mut self, proof: &OwnedCellRevisionOutput, absence: &NoFormulaCertificate, cache: &mut RangeCacheCertificate, output: &mut Option<XlsxMutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("range cache mutation output is occupied").into()); }
        match self.next_action() {
            Action::ReceiveAddress => { CacheAddressBuilder::receive(proof, &mut self.address_builder, cx)?; }
            Action::WriteAddress => { self.address_builder.as_mut().unwrap().advance(proof, cx)?; }
            Action::TakeAddress => { self.address_builder.as_mut().unwrap().finish(proof, &mut self.address, cx)?; }
            Action::ReceiveUpdate => { CacheMutationBuilder::receive(proof, absence, &mut self.address, CacheMutationInput::Range(cache), &mut self.update_builder, cx)?; }
            Action::CompareAddress => { self.update_builder.as_mut().unwrap().advance(proof, cx)?; }
            Action::WriteUpdate => return self.update_builder.as_mut().unwrap().finish_range(proof, cache, output, cx),
        }
        Ok(false)
    }

    /// 📉 Quotes the next original-source return of the address or builder.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.update_builder.is_some() { return CacheMutationBuilder::close_demand(); }
        if self.address.is_some() { return CacheAddressBuilder::finish_demand(); }
        self.address_builder.as_ref().map_or_else(Default::default, CacheAddressBuilder::close_demand)
    }

    /// ♻️ Returns one grant-backed owner before the original revision can retire.
    pub fn close(&mut self, proof: &OwnedCellRevisionOutput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.update_builder.is_some() {
            CacheMutationBuilder::close(&mut self.update_builder, proof, &mut self.address, &mut None, cx)?;
        } else if self.address.is_some() {
            let builder = self.address_builder.as_mut().ok_or_else(|| ValueError::invariant("range cache address builder missing"))?;
            builder.reclaim(&mut self.address, proof, cx)?;
        } else if self.address_builder.is_some() {
            CacheAddressBuilder::close(&mut self.address_builder, proof, cx)?;
        }
        Ok(self.is_empty())
    }

    /// ✅ Reports complete retirement of the address authoring state.
    pub fn is_empty(&self) -> bool {
        self.update_builder.is_none() && self.address_builder.is_none() && self.address.is_none()
    }
}

//! 🌱 Funds exact outer storage for a verified private relationship-owner insertion.

use super::{relationship_owner_post::OpcRelationshipOwnerPostCheck, relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight}, relationship_preflight::OpcRelationshipPreflightSource, row_storage_growth::{GrowthBacking, PaidRowGrowth}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::ApplyCapability;
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners};
use std::mem::size_of;

type Owner = (String, Vec<OpcRelationship>);
type Identity = (u64, usize, usize, usize);

/// 🧺 Retains detached outer backing until the owner insertion settles or is discarded.
pub struct OpcRelationshipOwnerGrowth {
    selected: OpcRelationshipOwnerIndexEdit,
    diff: Identity,
    before: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    storage: PaidRowGrowth<Owner>,
}

impl OpcRelationshipOwnerGrowth {
    /// 📏 Quotes custody of the original backing witness.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits the exact full-capacity original owner backing.
    pub fn begin<D: OpcRelationshipPreflightSource>(
        verification: &OpcRelationshipOwnerPostCheck, scan: &OpcRelationshipOwnerPreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(changed()); }
        let selected = verification.check_candidate(scan, diff, before, post, effect)?;
        if !matches!(selected, OpcRelationshipOwnerIndexEdit::Insert(_)) || post.owner_count() < post.owner_capacity() {
            return Err(changed());
        }
        let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
        let demand = Self::birth_demand();
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)?
        { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *output = Some(Self {
            selected, diff: diff.reference_identity(), before: before.reference_identity(),
            issuer, storage: PaidRowGrowth::new(post.as_rows()),
        });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ✅ Reports completion of the private backing installation.
    pub fn installed(&self) -> bool { self.storage.installed() }

    /// 📏 Quotes one native allocation, owned row transport or backing exchange.
    pub fn quote(&self) -> Result<(RetirementDemand, u64), ValueError> { self.storage.quote() }

    /// ⏭ Moves one whole owner without cloning nested relationships or touching published state.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, capability: ApplyCapability, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check_issuer(effect)?;
        self.storage.advance(&mut OwnerBacking { post, capability }, || (String::new(), Vec::new()), effect)
    }

    /// 📏 Quotes one bounded compensation while private Post custody is available.
    pub fn reverse_quote(&self) -> Result<(RetirementDemand, u64), ValueError> { self.storage.reverse_quote() }

    /// ↩️ Restores exact original backing and owner order one paid turn at a time.
    pub fn reverse(&mut self, post: &mut OpcRelationshipOwners, capability: ApplyCapability, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check_issuer(effect)?;
        self.storage.reverse(&mut OwnerBacking { post, capability }, effect)
    }

    /// 📏 Quotes one nested release, empty inner backing and key, or outer backing.
    pub fn discard_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        self.storage.discard_nested_quote(owner_release_demand)
    }

    /// ♻ Retires one detached allocation under the original issuing turn.
    pub fn discard(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check_issuer(effect)?;
        self.storage.discard_nested(owner_release_demand, |owner| owner.1.pop().is_none(), effect)
    }

    pub(crate) fn validates_rebind(
        &self, selected: OpcRelationshipOwnerIndexEdit, rows: (usize, usize), diff: Identity, before: Identity,
        post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<bool, ValueError> {
        self.check_issuer(effect)?;
        Ok(self.selected == selected && self.diff == diff && self.before == before
            && self.storage.verifies_backing_install(rows.0, rows.1, post.as_rows(), post.owner_capacity()))
    }

    fn check_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        Ok(())
    }
}

struct OwnerBacking<'a> {
    post: &'a mut OpcRelationshipOwners,
    capability: ApplyCapability,
}

impl GrowthBacking<Owner> for OwnerBacking<'_> {
    fn rows(&self) -> &[Owner] { self.post.as_rows() }

    fn replace(&mut self, index: usize, row: Owner) -> Result<Owner, Owner> {
        self.post.replace_owner_row_for_apply(index, row, self.capability)
    }

    fn exchange(&mut self, replacement: &mut Vec<Owner>) {
        self.post.exchange_owner_backing_for_apply(replacement, self.capability);
    }
}

pub(crate) fn owner_release_demand((key, rows): &Owner) -> Result<RetirementDemand, ValueError> {
    let (copy_bytes, release_bytes) = if let Some(row) = rows.last() {
        let bytes = row.id.capacity().checked_add(row.rel_type.capacity()).and_then(|n| n.checked_add(row.target.capacity())).ok_or_else(changed)?;
        (2 * size_of::<OpcRelationship>() + size_of::<usize>(), bytes)
    } else {
        let bytes = rows.capacity().checked_mul(size_of::<OpcRelationship>()).and_then(|n| n.checked_add(key.capacity())).ok_or_else(changed)?;
        (2 * size_of::<Owner>() + size_of::<usize>(), bytes)
    };
    Ok(RetirementDemand { copy_bytes, release_bytes, depth: 1, ..Default::default() })
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship owner capacity changed its original Post") }

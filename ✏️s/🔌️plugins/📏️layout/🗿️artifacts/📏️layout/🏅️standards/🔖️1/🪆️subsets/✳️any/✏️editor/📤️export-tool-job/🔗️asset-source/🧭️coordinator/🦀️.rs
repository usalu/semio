//! 🧭️ Original snapshot link ordering and bounded deduplication for Package assets.
use super::*;
use semio_s_artifact_layout_layout_engine_export::{LayoutPackageAssets, MAX_LAYOUT_EXPORT_LINKS};
use std::mem::size_of;

#[path = "🗃️tables/🦀️.rs"]
pub mod tables;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Select, Scan, Missing, Compare, Emit, Commit, RetireMember, Done }

/// 🪪️ Identifies an exact original retained source and projection.
pub type AssetSourceIdentity = (u64, usize, usize, usize);

/// 🪢️ A provider keeps each admitted original source alive through coordinator retirement.
/// Its stable identity follows the owner when moved; a relend is allocation-free, bounded,
/// and addresses the admitted source rather than resolving the current mutable link again.
pub trait RetainedPackageAssetProvider: PackageAssetProvider {
    /// 🪪️ Returns the stable identity of this provider's live original owner.
    fn retained_provider_identity(&self) -> u64;
    /// 👁️ Reborrows the exact still-owned original source without advancing the producer.
    fn borrow_retained<'a>(&'a self, request: &PackageAssetRequest<'_>, identity: AssetSourceIdentity) -> Result<RetainedCloneRef<'a, Self::Bytes>, ValueError>;
}

/// 📦️ Coordinates one original snapshot and provider with source-funded owned tables.
pub struct PackageAssetCoordinator<const N: usize = MAX_LAYOUT_EXPORT_LINKS> {
    identity: usize,
    parent_identity: AssetSourceIdentity,
    provider_identity: u64,
    link_count: usize,
    revision: [u8; 32],
    operation: OperationId,
    generation: Generation,
    binding: Option<OriginalSourceBinding>,
    tables: tables::PackageAssetTables<N>,
    link: usize,
    count: usize,
    compare: usize,
    member: PackageAssetMember,
    source: Option<AssetSourceIdentity>,
    source_transfer_paid: bool,
    pending: Option<AssetEntry>,
    transfer_paid: bool,
    phase: Phase,
    close_link: usize,
    close_entry: usize,
    closed: bool,
}

fn paid(cx: &mut StepContext<'_>, bytes: usize, retirement: bool, action: impl FnOnce()) -> Result<bool, OriginalTurnFailure> {
    if (if retirement { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() }) || cx.fuel_remaining() == 0 { return Ok(false); }
    let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: 0, release_bytes: 0, depth: 1 };
    if !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<bool, ValueError> {
        if !effect.performed(1)? { return Ok(false); }
        action();
        Ok(true)
    })? else { return Ok(false) };
    cx.consume_work(work);
    if result? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; return Ok(true); }
    Ok(false)
}

/// ⏱️ Borrows the real owners only for one export callback.
pub struct PackageAssetTurn<'a, P: RetainedPackageAssetProvider, const N: usize> {
    coordinator: &'a mut PackageAssetCoordinator<N>,
    parent: RetainedCloneRef<'a, LayoutSnapshot>,
    provider: &'a P,
    authority: Option<&'a crate::drawing::ParentSource>,
    store_generation: u64,
}

impl<const N: usize> PackageAssetCoordinator<N> {
    /// 🌱️ Creates an empty seed; table backing is admitted incrementally by `advance`.
    pub fn new<P: RetainedPackageAssetProvider>(parent: RetainedCloneRef<'_, LayoutSnapshot>, provider: &P, revision: [u8; 32], operation: OperationId, generation: Generation) -> Result<Self, ValueError> {
        let length = parent.get().links.len();
        if length > MAX_LAYOUT_EXPORT_LINKS || length > N { return Err(ValueError::invariant("package asset tables are too small")); }
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        let identity=NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|next|next.checked_add(1)).map_err(|_|ValueError::invariant("package asset owner identities exhausted"))?;
        Ok(Self { identity, parent_identity: parent.reference_identity(), provider_identity: provider.retained_provider_identity(), link_count: length, revision, operation, generation, binding: None, tables: tables::PackageAssetTables::new()?, link: 0, count: 0, compare: 0, member: PackageAssetMember::default(), source: None, source_transfer_paid: false, pending: None, transfer_paid: false, phase: Phase::Select, close_link: 0, close_entry: 0, closed: false })
    }
    fn bind_sources<'a, P: RetainedPackageAssetProvider>(&'a mut self, parent: RetainedCloneRef<'a, LayoutSnapshot>, provider: &'a P, authority: Option<&'a crate::drawing::ParentSource>, store_generation: u64) -> Result<PackageAssetTurn<'a, P, N>, ValueError> {
        if parent.reference_identity() != self.parent_identity || parent.get().links.len() != self.link_count || provider.retained_provider_identity() != self.provider_identity { return Err(ValueError::invariant("package asset owner changed")); }
        Ok(PackageAssetTurn { coordinator: self, parent, provider, authority, store_generation })
    }
    /// 🪢️ Reborrows the exact Store-issued parent and revalidates its publication at every use.
    pub fn with_authority<'a, P: RetainedPackageAssetProvider>(&'a mut self, parent: &'a crate::drawing::ParentSource, provider: &'a P, operation: &semio_plugin::AppOperationContext) -> Result<PackageAssetTurn<'a, P, N>, ValueError> {
        if operation.canonical_base_revision != self.revision { return Err(ValueError::invariant("package asset revision changed")); }
        let source = parent.try_borrow()?;
        let turn = self.bind_sources(source, provider, Some(parent), operation.generation)?;
        turn.validate_current()?;
        Ok(turn)
    }
    #[cfg(test)]
    fn with_sources<'a, P: RetainedPackageAssetProvider>(&'a mut self, parent: RetainedCloneRef<'a, LayoutSnapshot>, provider: &'a P) -> Result<PackageAssetTurn<'a, P, N>, ValueError> {
        self.bind_sources(parent, provider, None, 0)
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.closed || self.operation != cx.operation() || self.generation != cx.generation() || self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("package asset coordinator changed original source")); }
        Ok(())
    }
    fn request<'a>(&self, parent: RetainedCloneRef<'a, LayoutSnapshot>) -> PackageAssetRequest<'a> { PackageAssetRequest { parent, link_index: self.link, revision: self.revision, operation: self.operation, generation: self.generation } }
    /// 📏️ Quotes the next coordinator and table retirement step.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.closed { return Ok(RetirementDemand::default()); }
        if !self.member.scan.closed { return Ok(RetirementDemand { copy_bytes: size_of::<PackageAssetScan>() * 2, depth: 1, ..Default::default() }); }
        if self.tables.ready() && self.close_link < self.link_count { return Ok(RetirementDemand { copy_bytes: size_of::<Option<usize>>() * 2, depth: 1, ..Default::default() }); }
        if self.tables.ready() && self.close_entry < self.count { return Ok(RetirementDemand { copy_bytes: size_of::<Option<AssetEntry>>() * 2, depth: 1, ..Default::default() }); }
        if !self.tables.terminal_is_empty() { return self.tables.close_demand(); }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>() * 2, depth: 1, ..Default::default() })
    }
    /// 🏁️ Reports that the coordinator and both physical table owners have retired.
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.tables.terminal_is_empty() }
    /// 🧹️ Clears mappings and retires the original table allocations under the same Source.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closed {
            if self.operation != cx.operation() || self.generation != cx.generation() || self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("package asset close changed original source").into()); }
            return Ok(true);
        }
        self.validate(cx)?;
        if !self.member.scan.closed { self.member.close(cx)?; return Ok(false); }
        if self.tables.ready() && self.close_link < self.link_count { let index = self.close_link; paid(cx, size_of::<Option<usize>>() * 2, true, || { *self.tables.link_slot(index).expect("admitted link slot") = None; self.close_link += 1; })?; return Ok(false); }
        if self.tables.ready() && self.close_entry < self.count { let index = self.close_entry; paid(cx, size_of::<Option<AssetEntry>>() * 2, true, || { *self.tables.entry_slot(index).expect("admitted entry slot") = None; self.close_entry += 1; })?; return Ok(false); }
        if !self.tables.terminal_is_empty() { self.tables.close(cx)?; return Ok(false); }
        paid(cx, size_of::<Self>() * 2, true, || { self.pending = None; self.source = None; self.closed = true; })
    }
}

impl<const N: usize> PackageAssetCoordinator<N> {
    /// 📍️ Returns the link whose original may be required in the current scan.
    pub fn required_source(&self) -> Option<usize> { (self.phase == Phase::Scan && self.link < self.link_count).then_some(self.link) }
    /// 🔗️ Returns the current link while the coordinator owns it.
    pub fn current_link(&self) -> Option<usize> { (self.phase != Phase::Done && self.link < self.link_count).then_some(self.link) }
    /// 📏️ Quotes the fixed source-table reads made by one archive lookup.
    pub fn lookup_demand(&self, _: ()) -> Result<(RetirementDemand, ()), ValueError> {
        if self.phase != Phase::Done { return Err(ValueError::invariant("package asset lookup before completion")); }
        Ok((RetirementDemand { copy_bytes: semio_s_artifact_layout_layout_engine_export::package_asset_lookup_copy_bytes(), depth: 1, ..Default::default() }, ()))
    }
    /// 📏️ Adds the admitted original page path to an asset turn quote.
    pub fn demand_with_source_depth(&self, output: &ChunkRope, depth: usize) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.demand(output)?;
        if matches!(self.phase, Phase::Scan | Phase::Emit) { demand.depth = demand.depth.max(depth); }
        Ok(demand)
    }
    /// 📏️ Quotes the next owned asset turn.
    pub fn demand(&self, output: &ChunkRope) -> Result<RetirementDemand, ValueError> {
        if self.binding.is_none() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<OriginalSourceBinding>>() * 2, depth: 1, ..Default::default() }); }
        if !self.tables.ready() { return self.tables.demand(); }
        let extent = if self.phase == Phase::Emit { self.member.output_extent() } else { 0 };
        if extent != 0 && !output.has_room(extent) { return output.prepare_demand(extent); }
        let bytes = match self.phase {
            Phase::Done => 0,
            Phase::Select | Phase::Missing => size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2,
            Phase::Compare => size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2 + size_of::<AssetEntry>() * 2 + size_of::<PackageAssetDigest>() * 2,
            Phase::Commit => size_of::<Option<AssetEntry>>() * 2 + size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2,
            Phase::RetireMember if !self.member.scan.closed => size_of::<PackageAssetScan>() * 2,
            Phase::RetireMember => size_of::<PackageAssetMember>() * 2 + size_of::<Option<AssetSourceIdentity>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2,
            Phase::Scan | Phase::Emit => 8192,
        };
        Ok(RetirementDemand { copy_bytes: bytes, depth: if extent == 0 { 1 } else { output.write_depth()?.max(1) }, ..Default::default() })
    }
    fn advance<P: RetainedPackageAssetProvider>(&mut self, parent: RetainedCloneRef<'_, LayoutSnapshot>, provider: &P, metadata: &ZipState, archive: &mut ZipAssetState, output: &mut ChunkRope, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if archive.asset_count() as usize != self.count + usize::from(self.pending.is_some()) { return Err(ValueError::invariant("package asset archive count changed").into()); }
        if self.binding.is_none() { let binding = OriginalSourceBinding::borrow(cx); paid(cx, size_of::<Option<OriginalSourceBinding>>() * 2, false, || self.binding = Some(binding))?; return Ok(false); }
        if !self.tables.ready() { self.tables.advance(cx)?; return Ok(false); }
        match self.phase {
            Phase::Select => {
                if self.link == self.link_count { paid(cx, size_of::<Phase>() * 2, false, || self.phase = Phase::Done)?; }
                else if parent.get().links[self.link].state.as_deref() == Some("missing") { paid(cx, size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2, false, || { *self.tables.link_slot(self.link).expect("admitted link slot") = None; self.link += 1; })?; }
                else { paid(cx, size_of::<Phase>() * 2, false, || self.phase = Phase::Scan)?; }
            },
            Phase::Scan => {
                if let Some(digest) = self.member.scan.result {
                    let link = &parent.get().links[self.link];
                    let mut matches_address = false;
                    let demand = size_of::<PackageAssetDigest>() * 2 + size_of::<Phase>() * 2 + size_of::<usize>() * 2;
                    let advanced = paid(cx, demand, false, || {
                        matches_address = digest.matches_content_address(&link.hash);
                        if matches_address {
                            self.compare = 0;
                            self.phase = Phase::Compare;
                        }
                    })?;
                    if advanced && !matches_address {
                        return Err(ValueError::invariant("package asset bytes do not match the retained link address").into());
                    }
                }
                else if let Some(identity) = self.source {
                    let source = provider.borrow_retained(&self.request(parent), identity)?;
                    if source.reference_identity() != identity { return Err(ValueError::invariant("package asset retained source changed").into()); }
                    self.member.scan.advance(source, cx)?;
                }
                else if !self.source_transfer_paid { paid(cx, size_of::<Option<AssetSourceIdentity>>() * 2 + size_of::<Phase>() * 2, false, || self.source_transfer_paid = true)?; }
                else {
                    match read_original_asset(provider, &self.request(parent), cx)? {
                        PackageAssetRead::Pending => {},
                        PackageAssetRead::Missing => { self.phase = Phase::Missing; },
                        PackageAssetRead::Ready(source) => { self.source = Some(source.reference_identity()); },
                    }
                }
            },
            Phase::Missing => { paid(cx, size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2, false, || { *self.tables.link_slot(self.link).expect("admitted link slot") = None; self.link += 1; self.source_transfer_paid = false; self.phase = Phase::Select; })?; },
            Phase::Compare => {
                let bytes = size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2 + size_of::<AssetEntry>() * 2 + size_of::<PackageAssetDigest>() * 2;
                let mut fault = None;
                paid(cx, bytes, false, || {
                    let Some(digest) = self.member.scan.result else { fault = Some("package asset digest disappeared"); return; };
                    if self.compare == self.count { self.phase = Phase::Emit; return; }
                    let Some(entry) = self.tables.entry(self.compare) else { fault = Some("package asset entry disappeared"); return; };
                    if entry.digest() == digest.sha256 {
                        if entry.size() != digest.length || entry.crc() != digest.crc32 { fault = Some("package asset digest metadata conflicts"); return; }
                        *self.tables.link_slot(self.link).expect("admitted link slot") = Some(self.compare); self.phase = Phase::RetireMember;
                    } else { self.compare += 1; }
                })?;
                if let Some(message) = fault { return Err(ValueError::invariant(message).into()); }
            },
            Phase::Emit => {
                let extent = self.member.output_extent();
                if extent != 0 && !output.has_room(extent) {
                    let grant = cx.retained_grant();
                    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| output.prepare_one(extent, effect))? else { return Ok(false) };
                    cx.consume_work(work);
                    let progress = match &result { Ok(step) => step.progress(), Err(error) => error.retained_progress() };
                    cx.consume_retained(progress)?; result?; return Ok(false);
                }
                if matches!(self.member.phase, MemberPhase::Finish) && !self.transfer_paid {
                    paid(cx, size_of::<Option<AssetEntry>>() * 2 + size_of::<Phase>() * 2, false, || self.transfer_paid = true)?;
                    return Ok(false);
                }
                let identity = self.source.ok_or_else(|| ValueError::invariant("package asset original source is absent"))?;
                let source = provider.borrow_retained(&self.request(parent), identity)?;
                if source.reference_identity() != identity { return Err(ValueError::invariant("package asset retained source changed").into()); }
                if let Some(entry) = self.member.advance(source, metadata, archive, output, cx)? { self.pending = Some(entry); self.phase = Phase::Commit; }
            },
            Phase::Commit => {
                let entry = self.pending.ok_or_else(|| ValueError::invariant("package asset entry was not retained"))?;
                if entry.ordinal() as usize != self.count { return Err(ValueError::invariant("package asset ordinal changed" ).into()); }
                paid(cx, size_of::<Option<AssetEntry>>() * 2 + size_of::<Option<usize>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2, false, || { *self.tables.entry_slot(self.count).expect("admitted entry slot") = Some(entry); *self.tables.link_slot(self.link).expect("admitted link slot") = Some(self.count); self.count += 1; self.pending = None; self.phase = Phase::RetireMember; })?;
            },
            Phase::RetireMember => {
                if !self.member.scan.closed { self.member.close(cx)?; }
                else { paid(cx, size_of::<PackageAssetMember>() * 2 + size_of::<Option<AssetSourceIdentity>>() * 2 + size_of::<usize>() * 2 + size_of::<Phase>() * 2, false, || { self.member = PackageAssetMember::default(); self.source = None; self.source_transfer_paid = false; self.link += 1; self.transfer_paid = false; self.phase = Phase::Select; })?; }
            },
            Phase::Done => return Ok(true),
        }
        Ok(false)
    }
    fn member_for_link(&self, link_index: usize) -> Option<AssetEntry> { if self.phase != Phase::Done || link_index >= self.link { return None; } self.tables.link(link_index).and_then(|index| self.tables.entry(index)) }
    fn member_at(&self, ordinal: usize) -> Option<AssetEntry> { if self.phase != Phase::Done || ordinal >= self.count { return None; } self.tables.entry(ordinal) }
}

impl<P: RetainedPackageAssetProvider, const N: usize> PackageAssetTurn<'_, P, N> {
    /// 🔒️ Refuses a Store publication that became stale while this turn was borrowed.
    pub fn validate_current(&self) -> Result<(), ValueError> {
        #[cfg(test)]
        if self.authority.is_none() { return Ok(()); }
        let parent=self.authority.ok_or_else(||ValueError::invariant("package original Store authority is absent"))?;
        let read=parent.original_authority().ok_or_else(||ValueError::invariant("package original Store read is absent"))?;
        if !read.commit_authority_matches(self.store_generation,self.coordinator.revision) || !std::ptr::eq(read.get(),self.parent.get()) || parent.try_borrow()?.reference_identity()!=self.coordinator.parent_identity {
            return Err(ValueError::invariant("package original Store publication changed"));
        }
        Ok(())
    }
}

impl<P: RetainedPackageAssetProvider, const N: usize> LayoutPackageAssets for PackageAssetTurn<'_, P, N> {
    fn owner_identity(&self) -> usize { self.coordinator.identity }
    fn demand(&self, output: &ChunkRope) -> Result<RetirementDemand, ValueError> { self.validate_current()?;self.coordinator.demand(output) }
    fn advance(&mut self, metadata: &ZipState, archive: &mut ZipAssetState, output: &mut ChunkRope, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { if cx.is_cancelled()||cx.should_yield(){return Ok(false)}self.validate_current()?;self.coordinator.advance(self.parent, self.provider, metadata, archive, output, cx) }
    fn member_for_link(&self, index: usize) -> Option<AssetEntry> { self.validate_current().ok()?;self.coordinator.member_for_link(index) }
    fn member_at(&self, ordinal: usize) -> Option<AssetEntry> { self.validate_current().ok()?;self.coordinator.member_at(ordinal) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

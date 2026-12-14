//! 📥️ Collects one issued document Original into the existing paid paged source.
use super::receiver::PagedMediaSource;
use semio_framework_value::{paged::PagedBytes, retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 🧺 Retains sequential immutable pages until the complete source is donated or retired.
pub struct DocumentOriginalPagedCollector<const N: usize> {
    source: PagedMediaSource<N>,
    declared: usize,
    page_bytes: usize,
    copied: usize,
    page_identity: Option<(usize, usize)>,
}

impl<const N: usize> DocumentOriginalPagedCollector<N> {
    /// 🎟️ Creates empty storage; the caller must bind it to its issued read session.
    pub fn new(declared: usize, maximum: usize, page_bytes: usize) -> Result<Self, ValueError> {
        Ok(Self { source: PagedMediaSource::with_page_bytes(declared, maximum, page_bytes)?, declared, page_bytes, copied: 0, page_identity: None })
    }

    /// 📏️ Number of source octets already placed into paid pages.
    pub fn accepted_bytes(&self) -> usize { self.source.accepted_bytes() }
    /// ✅️ The full declared extent has arrived and no partial page remains.
    pub fn is_complete(&self) -> bool { self.accepted_bytes() == self.declared && self.copied == 0 }

    fn index(&self, offset: usize, page: &[u8]) -> Result<u32, ValueError> {
        if offset % self.page_bytes != 0 || offset.checked_add(self.copied) != Some(self.accepted_bytes()) || self.page_identity.is_some_and(|identity| identity != (page.as_ptr() as usize, page.len())) {
            return Err(ValueError::invariant("document Original page identity or offset changed"));
        }
        u32::try_from(offset / self.page_bytes).map_err(|_| ValueError::invariant("document Original page index exceeds its bound"))
    }

    /// 📐️ Quotes one bounded page backing or byte placement and the continuation metadata.
    pub fn demand(&self, offset: usize, page: &[u8]) -> Result<RetirementDemand, ValueError> {
        let index = self.index(offset, page)?;
        let mut demand = self.source.demand(index, page, self.copied)?;
        if !self.source.needs_backing() { demand.copy_bytes = demand.copy_bytes.min(63); }
        demand.copy_bytes = demand.copy_bytes.checked_add(Self::metadata_bytes()).ok_or_else(|| ValueError::invariant("document Original collector quote overflow"))?;
        Ok(demand)
    }

    fn metadata_bytes() -> usize { size_of::<usize>() + size_of::<Option<(usize, usize)>>() }

    /// 🧵️ Copies one bounded turn from the same borrowed session page into funded backing.
    pub fn append(&mut self, offset: usize, page: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let index = self.index(offset, page)?;
        let demand = self.demand(offset, page)?;
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(Default::default()); }
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - Self::metadata_bytes(), ..grant };
        let before = self.copied;
        let mut progress = self.source.append(index, page, &mut self.copied, &mut effect.nested(child))?;
        if self.copied != before {
            if self.copied == page.len() { self.copied = 0; self.page_identity = None; }
            else { self.page_identity = Some((page.as_ptr() as usize, page.len())); }
        }
        progress.copied_items = progress.copied_items.max(1);
        progress.copied_bytes = progress.copied_bytes.checked_add(Self::metadata_bytes()).ok_or_else(|| ValueError::invariant("document Original collector receipt overflow"))?;
        Ok(progress)
    }

    /// 🎁️ Transfers the fully collected page owner without concatenation.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ControlledRetirement<PagedBytes<N>>, RetainedCloneProgress)>, ValueError> {
        if !self.is_complete() { return Err(ValueError::invariant("document Original source is incomplete")); }
        self.source.take(0, effect)
    }
    /// 🛑️ Prevents additional source admission before funded retirement.
    pub fn cancel(&mut self) { self.source.cancel(); }
    pub fn terminal_is_empty(&self) -> bool { self.source.terminal_is_empty() }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.source.close_demand(body) }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Option<semio_framework_value::OriginalRetirementPoll> { self.source.close_step(body, effect) }
}

#[cfg(test)]
#[path = "../../../../../../../🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod test_effect;

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::RetainedCloneGrant;

    #[test]
    fn ordered_pages_preserve_custody_and_reject_replacement() {
        let law: serde_json::Value = serde_json::from_str(include_str!("document-collector.json")).unwrap();
        let bytes: Vec<u8> = serde_json::from_value(law["bytes"].clone()).unwrap();
        let page_bytes = law["pageBytes"].as_u64().unwrap() as usize;
        let mut owner = DocumentOriginalPagedCollector::<1024>::new(bytes.len(), 1024, page_bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        assert!(owner.demand(page_bytes, &bytes[page_bytes..]).is_err());
        for (index, page) in bytes.chunks(page_bytes).enumerate() {
            let offset = index * page_bytes;
            for _ in 0..1000 {
                if owner.accepted_bytes() == offset + page.len() { break; }
                let before = owner.accepted_bytes();
                let (progress, work) = test_effect::with_effect(grant, 64, &mut None, |effect| {
                    let progress = owner.append(offset, page, effect).unwrap();
                    (progress, effect.performed_work())
                });
                assert!(progress.fits(grant));
                assert!(work <= 64);
                if owner.accepted_bytes() > before && owner.accepted_bytes() < offset + page.len() {
                    let replacement = page.to_vec();
                    assert!(owner.demand(offset, &replacement).is_err());
                }
            }
            assert_eq!(owner.accepted_bytes(), offset + page.len());
            assert!(owner.demand(offset, page).is_err());
        }
        assert!(owner.is_complete());
        let (mut original, progress) = test_effect::with_effect(grant, 64, &mut None, |effect| owner.take(effect).unwrap().unwrap());
        assert!(progress.fits(grant));
        assert_eq!(original.original().unwrap().iter().collect::<Vec<_>>(), bytes);
        assert!(owner.terminal_is_empty());
        for _ in 0..1000 {
            if original.terminal_is_empty() { break; }
            test_effect::with_effect(grant, 64, &mut None, |effect| { original.step(grant.maximum_copy_bytes, effect); });
        }
        assert!(original.terminal_is_empty());
    }
}

extern crate self as semio_framework_value;
extern crate self as semio_framework_job;
use std::sync::Arc;

#[derive(Clone, Copy, Default)]
pub struct RetirementDemand { pub copy_bytes: usize, pub release_bytes: usize, pub capacity_bytes: usize, pub depth: usize }
#[derive(Default)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub released_bytes: usize, pub retained_capacity_bytes: usize }
#[derive(Clone, Copy)]
pub struct RetainedCloneGrant {
    pub maximum_items: usize, pub maximum_copy_bytes: usize, pub maximum_capacity_bytes: usize,
    pub maximum_release_bytes: usize, pub maximum_depth: usize,
}
pub enum InteractiveJobCloseStep { Pending { progress: RetainedCloneProgress } }
#[derive(Debug)]
pub struct ValueError;
pub enum ValueRefusalKind { OwnershipLimit, WorkLimit }
impl ValueError {
    pub fn literal(_: ValueRefusalKind, _: &str) -> Self { Self }
    pub fn invariant(_: &str) -> Self { Self }
}
pub struct RetainedAllocationEffect<'a> {
    grant: RetainedCloneGrant,
    actual: &'a mut Option<usize>,
    remaining: u64,
}
impl RetainedAllocationEffect<'_> {
    pub fn funds(&self, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
        Ok(self.grant.maximum_items > 0 && self.grant.maximum_copy_bytes >= demand.copy_bytes
            && self.grant.maximum_capacity_bytes >= demand.capacity_bytes
            && self.grant.maximum_release_bytes >= demand.release_bytes && self.grant.maximum_depth >= demand.depth
            && self.remaining >= work)
    }
    pub fn actual(&mut self) -> &mut Option<usize> { self.actual }
    pub fn performed(&mut self, work: u64) -> Result<bool, ValueError> {
        let Some(remaining) = self.remaining.checked_sub(work) else { return Ok(false); };
        self.remaining = remaining;
        Ok(true)
    }
    pub fn grant(&self) -> RetainedCloneGrant { self.grant }
}
pub mod retirement {
    use super::*;

    pub fn prepared_close_authored(
        grant: RetainedCloneGrant,
        run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep, ValueError>,
    ) -> Result<InteractiveJobCloseStep, ValueError> {
        run(&mut RetainedAllocationEffect { grant, actual: &mut None, remaining: 8 })
    }

    pub mod allocation_return {
        use super::*;
        pub fn shared_allocation_value_demand<T>() -> Result<RetirementDemand, ValueError> {
            Ok(RetirementDemand { capacity_bytes: shared_allocation_bytes::<T>(), ..Default::default() })
        }
        pub fn shared_allocation_work_demand() -> u64 { 1 }
        pub fn shared_allocation_bytes<T>() -> usize {
            std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::new::<T>()).unwrap().0.pad_to_align().size()
        }
        pub struct Turn<T> { pub result: Result<(Arc<T>, RetainedCloneProgress), (ValueError, T)> }
        pub fn admit_shared_allocation<T>(value: T, _: RetainedCloneGrant, actual: &mut Option<usize>) -> Turn<T> {
            let retained_capacity_bytes = shared_allocation_bytes::<T>();
            *actual = Some(retained_capacity_bytes);
            Turn { result: Ok((Arc::new(value), RetainedCloneProgress { retained_capacity_bytes, ..Default::default() })) }
        }
    }
}

#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧾️mesh-preview-receipt.rs"]
mod receipt;

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096,
    maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };

fn admit(identity: receipt::PreparedMeshPreviewIdentity)
    -> (receipt::PreparedMeshPreviewReceipt, receipt::PreparedMeshPreviewAcknowledger) {
    let mut effect = RetainedAllocationEffect { grant: GRANT, actual: &mut None, remaining: 8 };
    let (observed, presenter, progress) = receipt::PreparedMeshPreviewReceipt::new_funded(identity, || {}, &mut effect)
        .unwrap().unwrap();
    assert_eq!(effect.actual().unwrap(), progress.retained_capacity_bytes);
    (observed, presenter)
}

fn sequence_and_invalidation() {
    use receipt::*;
    let identity = PreparedMeshPreviewIdentity::new("@world-preview/gesture", 7, "base", 3).unwrap();
    let (observed, presenter) = admit(identity);
    assert_eq!(observed.identity(), Some(identity));
    assert_eq!(presenter.identity(), Some(identity));
    assert_eq!((identity.key(), identity.version(), identity.base_key(), identity.base_version()),
        ("@world-preview/gesture", 7, "base", 3));
    assert!(PreparedMeshPreviewIdentity::is_preview_key(identity.key()));
    assert!(!PreparedMeshPreviewIdentity::is_preview_key(identity.base_key()));
    assert_eq!(observed.status(), PreparedMeshPreviewStatus::Pending { next_page: 0 });
    assert_eq!(presenter.status(), observed.status());
    let invalid: u32 = std::env::var("MESH_PROBE_INVALID").unwrap().parse().unwrap();
    let final_page: u32 = std::env::var("MESH_PROBE_FINAL").unwrap().parse().unwrap();
    let pages: Vec<u32> = std::env::var("MESH_PROBE_PAGES").unwrap().split(',').map(|value| value.parse().unwrap()).collect();
    assert!(!presenter.acknowledge(invalid, false));
    for page in pages { assert!(presenter.acknowledge(page, page == final_page)); }
    assert_eq!(observed.status(), PreparedMeshPreviewStatus::Sealed { next_page: (final_page + 1).into() });
    assert!(!presenter.acknowledge(final_page + 1, false));
    presenter.invalidate();
    assert_eq!(observed.status(), PreparedMeshPreviewStatus::Invalid { next_page: (final_page + 1).into() });
    assert_eq!(presenter.status(), observed.status());
}

fn fork_keeps_pending_progress_and_invalidation_keeps_prefix() {
    use receipt::*;
    let identity = PreparedMeshPreviewIdentity::new("@world-preview/gesture", 1, "base", 1).unwrap();
    let (mut observed, mut presenter) = admit(identity);
    let mut fork = None;
    retirement::prepared_close_authored(GRANT, |effect| {
        let (handle, progress) = presenter.fork_step(effect)?.unwrap();
        assert_eq!(presenter, handle);
        assert_eq!(progress.retained_capacity_bytes, 0);
        fork = Some(handle);
        Ok(InteractiveJobCloseStep::Pending { progress })
    }).unwrap();
    retirement::prepared_close_authored(GRANT, |effect| {
        let progress = presenter.close_step(effect)?.unwrap();
        assert_eq!(progress.released_bytes, 0);
        Ok(InteractiveJobCloseStep::Pending { progress })
    }).unwrap();
    assert_eq!(observed.status(), PreparedMeshPreviewStatus::Pending { next_page: 0 });
    let mut fork = fork.unwrap();
    assert!(fork.acknowledge(0, false));
    fork.invalidate();
    assert!(!fork.acknowledge(1, true));
    assert_eq!(observed.status(), PreparedMeshPreviewStatus::Invalid { next_page: 1 });
    retirement::prepared_close_authored(GRANT, |effect| {
        let progress = observed.close_step(effect)?.unwrap();
        assert_eq!(progress.released_bytes, 0);
        Ok(InteractiveJobCloseStep::Pending { progress })
    }).unwrap();
    let bytes = fork.close_demand().release_bytes;
    retirement::prepared_close_authored(GRANT, |effect| {
        let progress = fork.close_step(effect)?.unwrap();
        assert_eq!(progress.released_bytes, bytes);
        Ok(InteractiveJobCloseStep::Pending { progress })
    }).unwrap();
}

fn main() {
    sequence_and_invalidation();
    fork_keeps_pending_progress_and_invalidation_keeps_prefix();
    println!("Passed ordered mesh preview and fork retirement probes");
}

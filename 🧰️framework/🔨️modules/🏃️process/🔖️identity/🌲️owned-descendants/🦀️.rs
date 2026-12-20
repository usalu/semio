//! 🧬 Holds Unix process-tree identity across bounded resident memory samples.

#[cfg(any(test, target_os = "macos"))]
use super::{Birth, OwnerObservation};

#[cfg(any(test, target_os = "macos"))]
/// 🌳 Holds the first verified child birth while sampling only its resident descendant tree.
#[derive(Default)]
pub struct OwnedChildTree {
    root: Option<(u32, Birth)>,
}

#[cfg(any(test, target_os = "macos"))]
trait Processes {
    fn owner_matches(&self, owner: OwnerObservation) -> bool;
    fn birth(&self, pid: u32) -> Option<Birth>;
    fn children(&self, pid: u32, limit: usize) -> Option<Vec<u32>>;
    fn rss(&self, pid: u32) -> Option<u64>;
}

#[cfg(any(test, target_os = "macos"))]
impl OwnedChildTree {
    fn sample(&mut self, owner: OwnerObservation, admitted_at: u64, maximum: usize, port: &impl Processes, stopped: impl Fn() -> bool) -> Option<u64> {
        if stopped() || !port.owner_matches(owner) || stopped() { return None; }
        let wrapper = u32::try_from(owner.pid).ok()?;
        let root_pid = match port.children(wrapper, 1)?.as_slice() {
            [child] if *child != wrapper => *child,
            _ => return None,
        };
        if stopped() { return None; }
        let birth = port.birth(root_pid)?;
        if stopped() || birth.parent != owner.pid || birth.start_ms < admitted_at || birth.start_ms < owner.start_ms { return None; }
        if *self.root.get_or_insert((root_pid, birth)) != (root_pid, birth) { return None; }
        let mut pending = vec![(root_pid, birth)];
        let mut members = Vec::with_capacity(maximum);
        let mut peak = 0u64;
        while let Some((pid, birth)) = pending.pop() {
            if stopped() || members.iter().any(|(seen, _, _)| *seen == pid) { return None; }
            peak = peak.checked_add(port.rss(pid)?)?;
            if stopped() { return None; }
            let children = port.children(pid, maximum.checked_sub(members.len() + pending.len() + 1)?)?;
            for &child in &children {
                if stopped() || pending.iter().any(|(seen, _)| *seen == child) { return None; }
                let identity = port.birth(child)?;
                if identity.parent != u64::from(pid) || identity.start_ms < birth.start_ms { return None; }
                pending.push((child, identity));
            }
            members.push((pid, birth, children));
        }
        for (pid, birth, children) in members {
            if stopped() || port.children(pid, children.len())? != children || stopped() || port.birth(pid)? != birth { return None; }
        }
        (!stopped() && port.children(wrapper, 1)?.as_slice() == [root_pid] && !stopped() && port.owner_matches(owner) && !stopped()).then_some(peak)
    }

    #[cfg(target_os = "macos")]
    /// 🍎 Samples local RSS after checking every process birth and the exact bounded Darwin roster.
    pub fn observe(&mut self, owner: OwnerObservation, admitted_at: u64, maximum_processes: usize, budget: std::time::Duration,
        cancelled: impl Fn() -> bool) -> Option<u64> {
        let started = std::time::Instant::now();
        if !(1..=16_384).contains(&maximum_processes) { return None; }
        self.sample(owner, admitted_at, maximum_processes, &darwin::ProcessTable, || cancelled() || started.elapsed() >= budget)
    }
}

#[cfg(target_os = "macos")]
mod darwin {
    use super::*;
    use crate::{observe, observe_process_link};

    pub(super) struct ProcessTable;

    #[repr(C)]
    struct RusageV2 { uuid: [u8; 16], before_rss: [u64; 6], resident: u64, remaining: [u64; 11] }

    unsafe extern "C" {
        fn __error() -> *mut i32;
        fn proc_listchildpids(pid: i32, buffer: *mut u32, bytes: i32) -> i32;
        fn proc_pid_rusage(pid: i32, flavor: i32, buffer: *mut RusageV2) -> i32;
    }

    impl Processes for ProcessTable {
        fn owner_matches(&self, owner: OwnerObservation) -> bool {
            observe(owner.pid).is_some_and(|current| current.pid == owner.pid &&
                current.start_ms == owner.start_ms && current.boot_at_ms == owner.boot_at_ms)
        }

        fn birth(&self, pid: u32) -> Option<Birth> { observe_process_link(u64::from(pid)) }

        fn children(&self, pid: u32, limit: usize) -> Option<Vec<u32>> {
            let mut rows = vec![0u32; limit.checked_add(1)?];
            let extent = i32::try_from(size_of_val(rows.as_slice())).ok()?;
            let pid = pid.try_into().ok()?;
            let used = unsafe {
                let error = __error();
                *error = 0;
                let used = proc_listchildpids(pid, rows.as_mut_ptr(), extent);
                if used == 0 && *error != 0 { return None; }
                used
            };
            let count = usize::try_from(used).ok()?;
            if count > limit { return None; }
            rows.truncate(count);
            rows.sort_unstable();
            (rows.first() != Some(&0) && !rows.windows(2).any(|pair| pair[0] == pair[1])).then_some(rows)
        }

        fn rss(&self, pid: u32) -> Option<u64> {
            let mut info = std::mem::MaybeUninit::<RusageV2>::zeroed();
            let status = unsafe { proc_pid_rusage(pid.try_into().ok()?, 2, info.as_mut_ptr()) };
            (status == 0).then(|| unsafe { info.assume_init() }.resident)
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

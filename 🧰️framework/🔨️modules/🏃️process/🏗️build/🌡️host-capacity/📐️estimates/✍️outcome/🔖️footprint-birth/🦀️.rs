//! 🔖️ Associates memory readings with stable Unix process births and parent edges.

use super::ProcessMemory;
use semio_framework_process_identity::Birth;
use std::collections::BTreeMap;

pub(super) struct Snapshot<Observe, Footprint> {
    observe: Observe,
    footprint: Footprint,
    births: BTreeMap<u32, Birth>,
}

impl<Observe, Footprint> Snapshot<Observe, Footprint>
where
    Observe: Fn(u32) -> Option<Birth>,
    Footprint: Fn(u32) -> Option<u64>,
{
    pub(super) fn new(observe: Observe, footprint: Footprint) -> Self {
        Self { observe, footprint, births: BTreeMap::new() }
    }

    fn birth(&mut self, pid: u32) -> Option<Birth> {
        if let Some(birth) = self.births.get(&pid) {
            return Some(*birth);
        }
        let birth = (self.observe)(pid)?;
        self.births.insert(pid, birth);
        Some(birth)
    }
}

impl<Observe, Footprint> ProcessMemory for Snapshot<Observe, Footprint>
where
    Observe: Fn(u32) -> Option<Birth>,
    Footprint: Fn(u32) -> Option<u64>,
{
    fn bytes(&mut self, pid: u32) -> Option<u64> {
        self.birth(pid)?;
        (self.footprint)(pid)
    }

    fn follows(&mut self, parent: u32, child: u32) -> Option<bool> {
        let ancestor = self.birth(parent)?;
        let descendant = self.birth(child)?;
        (descendant.parent == u64::from(parent) && ancestor.start_ms <= descendant.start_ms)
            .then_some(true)
    }

    fn stable(&self, stopped: &dyn Fn() -> bool) -> bool {
        self.births.iter().all(|(&pid, &birth)| !stopped() && (self.observe)(pid) == Some(birth))
    }
}

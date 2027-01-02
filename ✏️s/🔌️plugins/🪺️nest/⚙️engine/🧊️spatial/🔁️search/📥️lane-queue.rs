//! 📥️ Bounded ordering of the physical copies that may enter one search lane.

use super::{lane_order_group, lane_order_key, BTreeMap, BTreeSet, Context, InstanceId, Lane, LaneOrderKey};

#[derive(Default)]
enum QueuePhase { #[default] Gather, Rank, Drain }

#[derive(Default)]
pub(crate) struct LaneQueue {
    pub(crate) completed: u64,
    phase: QueuePhase,
    at: usize,
    eligible: Vec<InstanceId>,
    groups: BTreeMap<u32, f64>,
    ranked: BTreeSet<LaneOrderKey>,
}

pub(crate) struct LaneQueueInput<'a> {
    pub(crate) context: &'a Context,
    pub(crate) instances: &'a [InstanceId],
    pub(crate) fixed: &'a BTreeSet<InstanceId>,
    pub(crate) removed: &'a BTreeSet<InstanceId>,
    pub(crate) started: &'a BTreeSet<InstanceId>,
}

impl LaneQueue {
    pub(crate) fn maximum(instances: u64) -> u64 { 3 * instances + 3 }

    pub(crate) fn advance(&mut self, input: LaneQueueInput<'_>, lane: &mut Lane) -> bool {
        let LaneQueueInput { context, instances, fixed, removed, started } = input;
        self.completed += 1;
        match self.phase {
            QueuePhase::Gather => {
                if let Some(&id) = instances.get(self.at) {
                    if !fixed.contains(&id) && !removed.contains(&id) {
                        lane_order_group(context, id, lane.index, &mut self.groups);
                        self.eligible.push(id);
                    }
                    self.at += 1;
                } else {
                    self.phase = QueuePhase::Rank;
                    self.at = 0;
                }
            }
            QueuePhase::Rank => {
                if let Some(&id) = self.eligible.get(self.at) {
                    let noise = if lane.index == 0 { 0.0 } else { 0.4 };
                    let key = lane_order_key(context, id, lane.index, noise, &mut lane.rng.0, &self.groups);
                    if !started.contains(&id) { self.ranked.insert(key); }
                    self.at += 1;
                } else { self.phase = QueuePhase::Drain; }
            }
            QueuePhase::Drain => {
                if let Some(key) = self.ranked.pop_first() { lane.queue.push(key.5); }
                else { return true; }
            }
        }
        false
    }
}

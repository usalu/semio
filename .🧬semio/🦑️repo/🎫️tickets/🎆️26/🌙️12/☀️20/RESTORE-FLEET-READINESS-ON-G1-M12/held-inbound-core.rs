//! 🛬 The read-only eligibility core for an inbound rebaseline under a publication hold.

/// 🧾 Evidence the caller has independently verified, not values supplied by the rejoining writer.
#[derive(Clone, Copy, Debug, Default)]
pub struct Evidence {
    pub hold_latched: bool,
    pub marker_bound: bool,
    pub marker_preserved: bool,
    pub custody_verified: bool,
    pub cut_verified: bool,
    pub cut_current: bool,
    pub compare_present: bool,
    pub compare_done: bool,
    pub requeue_done: bool,
    pub queue_empty: bool,
    pub durable_receipt: bool,
}

/// 🚦 Readiness is distinct from authority to remove any marker or publish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness { Wait, Inspected }

/// 🧪 Reports whether all prerequisites are present without mutating state.
pub fn held_inbound_readiness(e: Evidence) -> Readiness {
    if e.hold_latched && e.marker_bound && e.marker_preserved && e.custody_verified && e.cut_verified && e.cut_current && e.compare_present && e.compare_done && e.requeue_done && e.queue_empty && e.durable_receipt { Readiness::Inspected } else { Readiness::Wait }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_missing_prerequisite_can_report_inspected() {
        let all = Evidence { hold_latched: true, marker_bound: true, marker_preserved: true, custody_verified: true, cut_verified: true, cut_current: true, compare_present: true, compare_done: true, requeue_done: true, queue_empty: true, durable_receipt: true };
        assert_eq!(held_inbound_readiness(all), Readiness::Inspected);
        let variants = [Evidence { hold_latched: false, ..all }, Evidence { marker_bound: false, ..all }, Evidence { marker_preserved: false, ..all }, Evidence { custody_verified: false, ..all }, Evidence { cut_verified: false, ..all }, Evidence { cut_current: false, ..all }, Evidence { compare_present: false, ..all }, Evidence { compare_done: false, ..all }, Evidence { requeue_done: false, ..all }, Evidence { queue_empty: false, ..all }, Evidence { durable_receipt: false, ..all }];
        for variant in variants { assert_eq!(held_inbound_readiness(variant), Readiness::Wait); }
        assert_eq!(held_inbound_readiness(Evidence::default()), Readiness::Wait);
    }
}

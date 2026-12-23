//! 🪜️ The self-contained stages of the original geometry job: input reads, result fields and the stepped sub-jobs
//! that need no knowledge of the operator selection.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError, ValueRefusalKind};

#[path = "🔎️inputs/🦀️.rs"]
pub mod inputs;
#[path = "🏷️fields/🦀️.rs"]
pub mod fields;
#[path = "🧾️topology-output/🦀️.rs"]
pub mod topology_output;
#[path = "🧊️deconstruct/🦀️.rs"]
pub mod deconstruct;
#[path = "🧭️distance-search/🦀️.rs"]
pub mod distance_search;
#[path = "🧱️step-group/🦀️.rs"]
pub mod step_group;
#[path = "🎯️hit-points/🦀️.rs"]
pub mod hit_points;
#[path = "🔪️compound-cut/🦀️.rs"]
pub mod compound_cut;

/// 🎟️ Quotes the next turn of [`write_text`].
pub fn text_demand(target: &String, source: &str) -> RetirementDemand {
    let (copy_bytes, capacity_bytes) = if target.capacity() == 0 { (0, source.len()) } else { (1, 0) };
    RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
}

/// ☝️ The receipt of one processed item.
pub fn item() -> Progress { Progress { copied_items: 1, ..Progress::default() } }

/// ✍️ Reserves, then copies `source` into `target` within one grant.
pub fn write_text(target: &mut String, source: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Progress, ValueError> {
    let grant = effect.grant();
    if target.capacity() == 0 {
        if grant.maximum_capacity_bytes < source.len() || !effect.performed(1)? { return Ok(Progress::default()); }
        target.try_reserve_exact(source.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "geometry output text allocation failed"))?;
        return Ok(Progress { retained_capacity_bytes: target.capacity(), ..item() });
    }
    let count = (source.len() - target.len()).min(grant.maximum_copy_bytes);
    if count == 0 || !effect.performed(1)? { return Ok(Progress::default()); }
    target.push_str(&source[target.len()..target.len() + count]);
    Ok(Progress { copied_bytes: count, ..item() })
}

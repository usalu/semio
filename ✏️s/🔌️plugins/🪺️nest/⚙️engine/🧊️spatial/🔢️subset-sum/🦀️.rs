//! 🔢️ Bounded volume selection for the spatial placement portfolio.

use crate::load::Context;
use crate::rules::Body;
use semio_s_plugin_nest_foundation::InstanceId;

const BINS: usize = 2048;

pub(crate) fn epsilon(limit: f64) -> f64 {
    limit * (16.0 * f64::EPSILON)
}

pub(crate) fn exceeds_limit(volume: f64, limit: f64) -> bool {
    volume - limit > epsilon(limit)
}

pub(crate) fn prioritize(context: &Context, present: &[Body], queue: &mut [InstanceId]) {
    let Some(limit) = context.model.problem.rules.volume_limit() else { return };
    let remaining = limit - present.iter().map(|b| b.solid.volume).sum::<f64>();
    if remaining <= 0.0 {
        return;
    }
    let candidates: Vec<_> = queue.iter().rev().copied().filter_map(|instance| {
        let volume = context.model.orientations[instance.part as usize][0].volume;
        (volume > 0.0 && volume - remaining <= epsilon(limit)).then_some((instance, volume))
    }).take(u128::BITS as usize).collect();
    if candidates.is_empty() {
        return;
    }
    let mut states = vec![None; BINS + 1];
    states[0] = Some((0.0, 0u128));
    let mut highest = 0;
    for (index, &(_, volume)) in candidates.iter().enumerate() {
        for bin in (0..=highest).rev() {
            let Some((sum, mask)) = states[bin] else { continue };
            let next = sum + volume;
            if next - remaining <= epsilon(limit) {
                let slot = (next / remaining * BINS as f64).round() as usize;
                let slot = slot.min(BINS);
                let entry = &mut states[slot];
                if entry.is_none_or(|(old, _)| next > old) {
                    *entry = Some((next, mask | (1 << index)));
                    highest = highest.max(slot);
                }
            }
        }
        if states[BINS].is_some_and(|(sum, _)| (remaining - sum).abs() <= epsilon(limit)) {
            break;
        }
    }
    let Some((_, mask)) = states.into_iter().rev().flatten().next() else { return };
    let chosen: std::collections::BTreeSet<_> = candidates.iter().enumerate().filter_map(|(i, &(id, _))| (mask & (1 << i) != 0).then_some(id)).collect();
    queue.sort_by_key(|id| chosen.contains(id));
}

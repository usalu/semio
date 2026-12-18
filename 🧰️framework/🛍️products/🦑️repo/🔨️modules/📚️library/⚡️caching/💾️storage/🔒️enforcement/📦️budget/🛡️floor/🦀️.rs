//! 🛡️ The host floor, budget admission, ENOSPC relief and lane admission of the repository cache budget; the twin of `🟦️.ts`, proven by the same fixtures.

/// 🛡️ `max(minimum, min(maximum, volume_percent of the volume))`, the free bytes the host always keeps.
pub fn host_floor_bytes(volume_bytes: u64, minimum_bytes: u64, volume_percent: u64, maximum_bytes: u64) -> u64 {
    minimum_bytes.max(maximum_bytes.min((u128::from(volume_bytes) * u128::from(volume_percent)).div_ceil(100) as u64))
}

/// 🛡️ Admits a write when it leaves the host at or above the floor (judged first) and the partition within its budget.
pub fn admission(budget_bytes: u64, metered_bytes: u64, incoming_bytes: u64, free_bytes: u64, floor_bytes: u64) -> &'static str {
    if free_bytes < floor_bytes.saturating_add(incoming_bytes) {
        "floor"
    } else if metered_bytes.saturating_add(incoming_bytes) > budget_bytes {
        "budget"
    } else {
        "admitted"
    }
}

/// 🛡️ The step after an attempt: done, reclaim and retry, refuse, or throw the other error.
pub fn relief_step(attempt: u64, relief_attempts: u64, outcome: &str, freed_bytes: u64) -> &'static str {
    match outcome {
        "written" => "done",
        "enospc" if attempt < relief_attempts && freed_bytes > 0 => "reclaim-retry",
        "enospc" => "refuse",
        _ => "throw",
    }
}

/// 🛡️ Admits a lane capture within the lane count and the accounted bytes.
pub fn lane_admission(lanes: u64, accounted_bytes: u64, maximum_lanes: u64, maximum_bytes: u64, capture_bytes: u64) -> &'static str {
    if lanes >= maximum_lanes {
        "lanes"
    } else if accounted_bytes.saturating_add(capture_bytes) > maximum_bytes {
        "bytes"
    } else {
        "admitted"
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

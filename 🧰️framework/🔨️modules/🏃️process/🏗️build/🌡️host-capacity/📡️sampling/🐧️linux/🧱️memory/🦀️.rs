//! 🧱 Combines the hard memory ceiling and remaining charge across a cgroup hierarchy.

pub(super) fn memory_bounds(levels: impl IntoIterator<Item = (Option<u64>, Option<u64>)>) -> (Option<u64>, Option<u64>) {
    let mut limit: Option<u64> = None;
    let mut room: Option<u64> = None;
    for (maximum, current) in levels {
        if let Some(cap) = maximum.filter(|cap| *cap < 1 << 62) {
            let remaining = cap.saturating_sub(current.unwrap_or(cap));
            limit = Some(limit.map_or(cap, |known| known.min(cap)));
            room = Some(room.map_or(remaining, |known| known.min(remaining)));
        }
    }
    (limit, room)
}

#[cfg(test)]
#[path = "../../../🧪️tests/📡️sampling/🐧️linux/🦀️.rs"]
mod tests;

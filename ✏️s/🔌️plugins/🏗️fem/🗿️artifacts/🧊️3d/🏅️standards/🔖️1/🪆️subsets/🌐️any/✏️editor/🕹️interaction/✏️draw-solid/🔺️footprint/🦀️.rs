//! ✏️ Pure transitions for a solid outline followed by zero or more opening rings.

pub(super) type Ring = Vec<[f64; 2]>;
pub(super) const MAXIMUM_POINTS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    NonFinitePoint,
    RepeatedPoint,
    PointLimit,
    IncompleteRing,
    InvalidFootprint,
}

/// 📍️ Adds one authored point to the open ring. A repeated pointer delivery is idempotent.
pub(super) fn append_point(closed: &[Ring], open: &mut Ring, point: [f64; 2]) -> Result<bool, Refusal> {
    if !point.into_iter().all(f64::is_finite) {
        return Err(Refusal::NonFinitePoint);
    }
    if open.last() == Some(&point) {
        return Ok(false);
    }
    if open.contains(&point) {
        return Err(Refusal::RepeatedPoint);
    }
    if closed.iter().map(Vec::len).sum::<usize>() + open.len() >= MAXIMUM_POINTS {
        return Err(Refusal::PointLimit);
    }
    open.push(point);
    Ok(true)
}

/// 🔐️ Closes the active ring only after the solid geometry validator accepts the candidate.
pub(super) fn close_ring(
    closed: &mut Vec<Ring>,
    open: &mut Ring,
    validate: impl FnOnce(&[Ring], &[[f64; 2]]) -> bool,
) -> Result<(), Refusal> {
    if open.len() < 3 {
        return Err(Refusal::IncompleteRing);
    }
    if !validate(closed, open) {
        return Err(Refusal::InvalidFootprint);
    }
    closed.push(std::mem::take(open));
    Ok(())
}

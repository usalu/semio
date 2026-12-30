//! 🧩 Rectangular per-host thermal partition for a staged door integration.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangle {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub id: u64,
    pub bounds: Rectangle,
    pub declared_area: f64,
}

#[derive(Debug, PartialEq)]
pub struct Partition {
    pub gross_area: f64,
    pub net_area: f64,
    pub opening_areas: Vec<(u64, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartitionError {
    InvalidHost,
    TooManyOpenings,
    InvalidOpening(u64),
    OutsideHost(u64),
    DuplicateId(u64),
    Overlap(u64, u64),
    Allocation,
}

const MAX_OPENINGS: usize = 128;
const AREA_ABSOLUTE_TOLERANCE: f64 = 1e-6;

fn area(rect: Rectangle) -> Option<f64> {
    if !rect.min.into_iter().chain(rect.max).all(f64::is_finite) { return None; }
    let width = rect.max[0] - rect.min[0];
    let height = rect.max[1] - rect.min[1];
    let result = width * height;
    (width > 0.0 && height > 0.0 && result.is_finite() && result > 0.0).then_some(result)
}

/// 🧮 Validates projected rectangles and partitions their host without clamping invalid geometry.
pub fn partition(host: Rectangle, openings: &[Opening]) -> Result<Partition, PartitionError> {
    let gross = area(host).ok_or(PartitionError::InvalidHost)?;
    if openings.len() > MAX_OPENINGS { return Err(PartitionError::TooManyOpenings); }
    let mut areas = Vec::new();
    areas.try_reserve_exact(openings.len()).map_err(|_| PartitionError::Allocation)?;
    let mut net = gross;
    for (index, opening) in openings.iter().enumerate() {
        let actual = area(opening.bounds).ok_or(PartitionError::InvalidOpening(opening.id))?;
        if !opening.declared_area.is_finite() || opening.declared_area <= 0.0 || (actual - opening.declared_area).abs() > AREA_ABSOLUTE_TOLERANCE {
            return Err(PartitionError::InvalidOpening(opening.id));
        }
        if (0..2).any(|axis| opening.bounds.min[axis] < host.min[axis] || opening.bounds.max[axis] > host.max[axis]) {
            return Err(PartitionError::OutsideHost(opening.id));
        }
        for previous in &openings[..index] {
            if previous.id == opening.id { return Err(PartitionError::DuplicateId(opening.id)); }
            if (0..2).all(|axis| opening.bounds.min[axis] < previous.bounds.max[axis] && previous.bounds.min[axis] < opening.bounds.max[axis]) {
                return Err(PartitionError::Overlap(previous.id, opening.id));
            }
        }
        net -= actual;
        if !net.is_finite() || net < 0.0 { return Err(PartitionError::InvalidOpening(opening.id)); }
        areas.push((opening.id, actual));
    }
    Ok(Partition { gross_area: gross, net_area: net, opening_areas: areas })
}

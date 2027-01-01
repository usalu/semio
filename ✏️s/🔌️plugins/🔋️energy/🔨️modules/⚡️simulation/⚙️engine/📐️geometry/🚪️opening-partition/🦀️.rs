//! 🪟️ Retained validation and area partition for rectangular openings in one host-local plane.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

const AREA_TOLERANCE: f64 = 1e-6;

/// 📐️ A rectangle in one shared host-local plane projection.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct OpeningRectangle {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl OpeningRectangle {
    fn area(self) -> Option<f64> {
        if !self.min.into_iter().chain(self.max).all(f64::is_finite) { return None; }
        let [width, height] = std::array::from_fn(|axis| self.max[axis] - self.min[axis]);
        let area = width * height;
        (width > 0.0 && height > 0.0 && area.is_finite() && area > 0.0).then_some(area)
    }
}

/// 🪪️ A window or door is identified by its family and persistent entity ID.
#[derive(Clone, Copy, Debug)]
pub struct RectangularOpening {
    pub family: u8,
    pub id: u32,
    pub bounds: OpeningRectangle,
    pub area: f64,
}

/// 🚫️ Geometry that cannot be partitioned without loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpeningPartitionError {
    InvalidHost,
    InvalidArea { family: u8, id: u32 },
    OutsideHost { family: u8, id: u32 },
    Duplicate { family: u8, id: u32 },
    Overlap { first_family: u8, first_id: u32, second_family: u8, second_id: u32 },
}

/// 📊️ Gross and remaining area in square projected units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpeningPartitionResult {
    pub gross: f64,
    pub net: f64,
}

/// ⏱️ A cursor that examines one rectangle or one earlier rectangle in each call.
#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct OpeningPartition {
    host: OpeningRectangle,
    gross: f64,
    net: f64,
    index: usize,
    prior: usize,
    area: Option<f64>,
}

impl OpeningPartition {
    /// 🏁️ Starts a partition of the validated host rectangle.
    pub fn new(host: OpeningRectangle) -> Result<Self, OpeningPartitionError> {
        let gross = host.area().ok_or(OpeningPartitionError::InvalidHost)?;
        Ok(Self { host, gross, net: gross, index: 0, prior: 0, area: None })
    }

    /// ➡️ Advances one bounded comparison; inputs remain the same for the cursor's lifetime.
    pub fn step(&mut self, openings: &[RectangularOpening]) -> Result<Option<OpeningPartitionResult>, OpeningPartitionError> {
        let Some(opening) = openings.get(self.index) else {
            return Ok(Some(OpeningPartitionResult { gross: self.gross, net: self.net }));
        };
        let invalid = || OpeningPartitionError::InvalidArea { family: opening.family, id: opening.id };
        if self.area.is_none() {
            let area = opening.bounds.area().ok_or_else(invalid)?;
            if !opening.area.is_finite() || opening.area <= 0.0 || (area - opening.area).abs() > AREA_TOLERANCE {
                return Err(invalid());
            }
            if (0..2).any(|axis| opening.bounds.min[axis] < self.host.min[axis] || opening.bounds.max[axis] > self.host.max[axis]) {
                return Err(OpeningPartitionError::OutsideHost { family: opening.family, id: opening.id });
            }
            self.area = Some(area);
            return Ok(None);
        }
        if self.prior < self.index {
            let other = &openings[self.prior];
            if (opening.family, opening.id) == (other.family, other.id) {
                return Err(OpeningPartitionError::Duplicate { family: opening.family, id: opening.id });
            }
            if (0..2).all(|axis| opening.bounds.min[axis] < other.bounds.max[axis] && other.bounds.min[axis] < opening.bounds.max[axis]) {
                return Err(OpeningPartitionError::Overlap { first_family: other.family, first_id: other.id, second_family: opening.family, second_id: opening.id });
            }
            self.prior += 1;
            return Ok(None);
        }
        let net = self.net - self.area.expect("the current rectangle has an area");
        if !net.is_finite() || net < 0.0 { return Err(invalid()); }
        self.net = net;
        self.index += 1;
        self.prior = 0;
        self.area = None;
        Ok(None)
    }
}

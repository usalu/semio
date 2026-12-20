//! 🧮 Footprint outcomes distinguish skipped, failed and successful measurements.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootprintSample { Unmeasured, Unknown, Measured(u64) }

impl FootprintSample {
    pub fn from_attempt(megabytes: Option<u64>) -> Self {
        megabytes.map_or(Self::Unknown, Self::Measured)
    }

    pub fn attributable(self, overlapping: bool) -> Option<u64> {
        match (self, overlapping) {
            (Self::Measured(megabytes), false) => Some(megabytes),
            _ => None,
        }
    }
}

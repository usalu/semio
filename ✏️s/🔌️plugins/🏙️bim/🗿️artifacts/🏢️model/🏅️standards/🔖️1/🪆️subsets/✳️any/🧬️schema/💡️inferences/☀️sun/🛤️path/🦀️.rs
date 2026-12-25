//! 🛤️ The sun-path diagram: one curve per month (the 21st) and one per civil hour over the year, sampled in chunks, plus the projections that draw them.

use super::{position, sky_vector, Date, Location};

/// 📅️ The day of each month whose path is drawn: it holds the solstices and equinoxes.
pub const PATH_DAY: u8 = 21;
/// ⏱️ Minutes between two samples of a month curve.
pub const MONTH_STEP: u32 = 10;
/// 📆️ Days between two samples of an hour curve.
pub const HOUR_STEP: u16 = 5;

//#region 🔖️Values
/// 🏷️ What a curve of the diagram shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveKind {
    Month(u8),
    Hour(u8),
}

/// 🌐️ A direction of the sky in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    pub azimuth: f64,
    pub altitude: f64,
}

/// 〰️ An unbroken stretch of a curve above the horizon.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    pub kind: CurveKind,
    pub points: Vec<Sky>,
}

/// 🗺️ How the sky dome is flattened into the plan diagram.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Projection {
    #[default]
    Stereographic,
    Equidistant,
    Orthographic,
}

impl Projection {
    /// 📏️ Distance from the diagram centre of a sky altitude, for a horizon circle of radius one.
    pub fn radius(self, altitude: f64) -> f64 {
        match self {
            Self::Stereographic => ((90.0 - altitude) / 2.0).to_radians().tan(),
            Self::Equidistant => (90.0 - altitude) / 90.0,
            Self::Orthographic => altitude.to_radians().cos(),
        }
    }

    /// 📍️ A sky direction in plan coordinates around `centre`, with the horizon circle of `radius` metres.
    pub fn plan(self, sky: Sky, true_north: f64, centre: [f64; 2], radius: f64) -> [f64; 2] {
        let [x, y, _] = sky_vector(sky.azimuth, 0.0, true_north);
        let distance = radius * self.radius(sky.altitude);
        [centre[0] + distance * x, centre[1] + distance * y]
    }
}

/// 🕸️ A sky direction on the dome of `radius` metres around `centre`.
pub fn dome(sky: Sky, true_north: f64, centre: [f64; 3], radius: f64) -> [f64; 3] {
    let vector = sky_vector(sky.azimuth, sky.altitude, true_north);
    [centre[0] + radius * vector[0], centre[1] + radius * vector[1], centre[2] + radius * vector[2]]
}

/// 🧭️ The four cardinal points with their English and German letters.
pub const CARDINALS: [(f64, &str, &str); 4] = [(0.0, "N", "N"), (90.0, "E", "O"), (180.0, "S", "S"), (270.0, "W", "W")];
//#endregion 🔖️Values

//#region 🔖️Job
/// 🚶️ Samples the diagram of one year in small steps; dropping it cancels.
#[derive(Clone, Debug)]
pub struct PathJob {
    location: Location,
    year: i32,
    utc_offset: f64,
    curve: usize,
    sample: u32,
    open: Vec<Sky>,
    previous: Option<Sky>,
    done: usize,
}

const MONTH_SAMPLES: u32 = 1440 / MONTH_STEP + 1;
const HOUR_SAMPLES: u32 = 365_u32.div_ceil(HOUR_STEP as u32) + 1;
const CURVES: usize = 12 + 24;
const TOTAL: usize = 12 * MONTH_SAMPLES as usize + 24 * HOUR_SAMPLES as usize;

impl PathJob {
    /// 🆕️ None when the location or the year is not valid.
    pub fn new(location: Location, year: i32, utc_offset: f64) -> Option<Self> {
        (location.is_valid() && utc_offset.is_finite() && Date::new(year, 1, 1).is_some()).then_some(Self { location, year, utc_offset, curve: 0, sample: 0, open: Vec::new(), previous: None, done: 0 })
    }

    /// 📊️ The share of samples taken, from 0 to 1.
    pub fn progress(&self) -> f64 {
        self.done as f64 / TOTAL as f64
    }

    /// 👣️ Takes up to `budget` samples and appends every curve stretch they close; returns whether work remains.
    pub fn step(&mut self, budget: usize, out: &mut Vec<Curve>) -> bool {
        for _ in 0..budget {
            if self.curve == CURVES {
                break;
            }
            let (kind, samples, date, minutes) = self.current();
            let sun = position(&self.location, date, minutes, self.utc_offset);
            let sky = Sky { azimuth: sun.azimuth, altitude: sun.altitude };
            self.push(kind, sky, out);
            self.done += 1;
            self.sample += 1;
            if self.sample == samples {
                self.close(kind, out);
                self.previous = None;
                self.sample = 0;
                self.curve += 1;
            }
        }
        self.curve < CURVES
    }

    fn current(&self) -> (CurveKind, u32, Date, f64) {
        if self.curve < 12 {
            let month = self.curve as u8 + 1;
            (CurveKind::Month(month), MONTH_SAMPLES, Date { year: self.year, month, day: PATH_DAY }, f64::from(self.sample * MONTH_STEP))
        } else {
            let hour = (self.curve - 12) as u8;
            let ordinal = if self.sample + 1 == HOUR_SAMPLES { 1 } else { 1 + self.sample as u16 * HOUR_STEP };
            (CurveKind::Hour(hour), HOUR_SAMPLES, date_of(self.year, ordinal), f64::from(hour) * 60.0)
        }
    }

    fn push(&mut self, kind: CurveKind, sky: Sky, out: &mut Vec<Curve>) {
        if let Some(previous) = self.previous {
            if (previous.altitude > 0.0) != (sky.altitude > 0.0) {
                let share = previous.altitude / (previous.altitude - sky.altitude);
                let turn = (sky.azimuth - previous.azimuth + 540.0).rem_euclid(360.0) - 180.0;
                self.open.push(Sky { azimuth: (previous.azimuth + share * turn).rem_euclid(360.0), altitude: 0.0 });
                if sky.altitude <= 0.0 {
                    self.close(kind, out);
                }
            }
        }
        if sky.altitude > 0.0 {
            self.open.push(sky);
        }
        self.previous = Some(sky);
    }

    fn close(&mut self, kind: CurveKind, out: &mut Vec<Curve>) {
        let points = std::mem::take(&mut self.open);
        if points.len() > 1 {
            out.push(Curve { kind, points });
        }
    }
}

fn date_of(year: i32, ordinal: u16) -> Date {
    let mut rest = ordinal;
    let mut month = 1;
    while month < 12 && rest > u16::from(super::month_length(year, month)) {
        rest -= u16::from(super::month_length(year, month));
        month += 1;
    }
    Date { year, month, day: rest as u8 }
}
//#endregion 🔖️Job

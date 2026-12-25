//! ☀️ `sun`: solar position and day events from the NOAA solar equations, the sun-path diagram and ground shadows.
//!
//! Angles are degrees unless named otherwise. Azimuth is the compass bearing clockwise from true north, altitude is above the horizon. A clock time is civil
//! minutes after local midnight together with the offset from UTC in minutes (daylight saving included by the caller). World coordinates are the project
//! coordinates of the snapshot: `z` up, `true_north` the angle of the site in radians counter-clockwise from `+y` to true north.
//! Valid from 1901 to 2099. Related: <https://gml.noaa.gov/grad/solcalc/solareqns.PDF>.

#[path = "🛤️path/🦀️.rs"]
pub mod path;
#[path = "🌑️shadows/🦀️.rs"]
pub mod shadows;

/// 🌅️ Zenith angle of sunrise and sunset: the upper limb on the horizon under standard refraction.
pub const SUNRISE_ZENITH: f64 = 90.833;

//#region 🔖️Values
/// 🌍️ Where on earth the sun is observed: the site's latitude (north positive), longitude (east positive) and true north.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
    pub true_north: f64,
}

impl Location {
    /// ✅️ Whether latitude, longitude and true north are finite and on the globe.
    pub fn is_valid(&self) -> bool {
        self.latitude.abs() <= 90.0 && self.longitude.abs() <= 180.0 && self.true_north.is_finite()
    }
}

/// 📅️ A day of the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// 📅️ The date, or none when the calendar has no such day or the year is outside 1901 to 2099.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        ((1901..=2099).contains(&year) && (1..=12).contains(&month) && day >= 1 && day <= month_length(year, month)).then_some(Self { year, month, day })
    }

    /// 🔤️ Reads `YYYY-MM-DD`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('-');
        let (year, month, day): (i32, u8, u8) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        parts.next().is_none().then(|| Self::new(year, month, day))?
    }

    /// 🔢️ The day of the year, 1 for 1 January.
    pub fn ordinal(self) -> u16 {
        (1..self.month).map(|month| u16::from(month_length(self.year, month))).sum::<u16>() + u16::from(self.day)
    }

    /// 🗓️ The Julian day at 0h UT.
    pub fn julian_day(self) -> f64 {
        let (year, month) = if self.month > 2 { (self.year, i32::from(self.month)) } else { (self.year - 1, i32::from(self.month) + 12) };
        let century = year.div_euclid(100);
        (365.25 * f64::from(year + 4716)).floor() + (30.6001 * f64::from(month + 1)).floor() + f64::from(self.day) + f64::from(2 - century + century.div_euclid(4)) - 1524.5
    }
}

/// 📅️ Days of `month` in `year`.
pub fn month_length(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// ☀️ The sun seen from a location at one moment. `altitude` is geometric, `apparent_altitude` includes refraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunPosition {
    pub azimuth: f64,
    pub altitude: f64,
    pub apparent_altitude: f64,
    pub declination: f64,
    pub equation_of_time: f64,
    pub hour_angle: f64,
}

/// 🌗️ How long the sun is up on a day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Daylight {
    Rises { sunrise: f64, sunset: f64 },
    PolarDay,
    PolarNight,
}

/// 🌞️ Solar noon and day events of one date, in local civil minutes (they may leave 0..1440 when the offset is far from the longitude).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarDay {
    pub noon: f64,
    pub noon_altitude: f64,
    pub daylight: Daylight,
}
//#endregion 🔖️Values

//#region 🔖️Setting
/// 🎚️ The sun study of one view (`🔣️.json`, `setting`): the moment shown and what is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub enabled: bool,
    pub date: String,
    pub minutes: f64,
    pub utc_offset: f64,
    pub path: bool,
    pub shadows: bool,
}

impl Setting {
    /// 🆕️ A study switched off, at solar-clock noon of the June solstice for a site at `longitude`.
    pub fn for_longitude(longitude: f64) -> Self {
        Self { enabled: false, date: "2026-06-21".to_string(), minutes: 720.0, utc_offset: nominal_utc_offset(longitude), path: true, shadows: true }
    }

    /// ☀️ The sun of the study, or none while it is off or its moment or the location is not valid.
    pub fn sun(&self, location: &Location) -> Option<SunPosition> {
        let date = Date::parse(&self.date)?;
        (self.enabled && location.is_valid() && (0.0..=1440.0).contains(&self.minutes) && (-720.0..=840.0).contains(&self.utc_offset)).then(|| position(location, date, self.minutes, self.utc_offset))
    }
}
//#endregion 🔖️Setting

//#region 🔖️Position
/// 🕛️ The whole-hour UTC offset in minutes that the longitude suggests; civil time zones and daylight saving may differ.
pub fn nominal_utc_offset(longitude: f64) -> f64 {
    (longitude / 15.0).round() * 60.0
}

fn ephemeris(julian_day: f64) -> (f64, f64) {
    let t = (julian_day - 2_451_545.0) / 36_525.0;
    let mean_longitude = (280.46646 + t * (36_000.769_83 + t * 0.000_303_2)).rem_euclid(360.0).to_radians();
    let mean_anomaly = (357.52911 + t * (35_999.050_29 - 0.000_153_7 * t)).to_radians();
    let eccentricity = 0.016_708_634 - t * (0.000_042_037 + 0.000_000_126_7 * t);
    let centre = mean_anomaly.sin() * (1.914_602 - t * (0.004_817 + 0.000_014 * t)) + (2.0 * mean_anomaly).sin() * (0.019_993 - 0.000_101 * t) + (3.0 * mean_anomaly).sin() * 0.000_289;
    let node = (125.04 - 1934.136 * t).to_radians();
    let apparent_longitude = (mean_longitude.to_degrees() + centre - 0.00569 - 0.00478 * node.sin()).to_radians();
    let mean_obliquity = 23.0 + (26.0 + (21.448 - t * (46.815 + t * (0.000_59 - t * 0.001_813))) / 60.0) / 60.0;
    let obliquity = (mean_obliquity + 0.002_56 * node.cos()).to_radians();
    let declination = (obliquity.sin() * apparent_longitude.sin()).asin();
    let y = (obliquity / 2.0).tan().powi(2);
    let equation = y * (2.0 * mean_longitude).sin() - 2.0 * eccentricity * mean_anomaly.sin() + 4.0 * eccentricity * y * mean_anomaly.sin() * (2.0 * mean_longitude).cos()
        - 0.5 * y * y * (4.0 * mean_longitude).sin()
        - 1.25 * eccentricity * eccentricity * (2.0 * mean_anomaly).sin();
    (declination.to_degrees(), 4.0 * equation.to_degrees())
}

fn refraction(altitude: f64) -> f64 {
    let tangent = altitude.to_radians().tan();
    let seconds = if altitude > 85.0 {
        0.0
    } else if altitude > 5.0 {
        58.1 / tangent - 0.07 / tangent.powi(3) + 0.000_086 / tangent.powi(5)
    } else if altitude > -0.575 {
        1735.0 + altitude * (-518.2 + altitude * (103.4 + altitude * (-12.79 + altitude * 0.711)))
    } else {
        -20.772 / tangent
    };
    seconds / 3600.0
}

/// ☀️ The sun at `minutes` of civil time on `date`.
pub fn position(location: &Location, date: Date, minutes: f64, utc_offset: f64) -> SunPosition {
    let (declination, equation_of_time) = ephemeris(date.julian_day() + (minutes - utc_offset) / 1440.0);
    let solar_time = (minutes + equation_of_time + 4.0 * location.longitude - utc_offset).rem_euclid(1440.0);
    let hour_angle = solar_time / 4.0 - 180.0;
    let (latitude, delta, hour) = (location.latitude.to_radians(), declination.to_radians(), hour_angle.to_radians());
    let altitude = (latitude.sin() * delta.sin() + latitude.cos() * delta.cos() * hour.cos()).clamp(-1.0, 1.0).asin().to_degrees();
    let azimuth = (hour.sin().atan2(hour.cos() * latitude.sin() - delta.tan() * latitude.cos()).to_degrees() + 180.0).rem_euclid(360.0);
    SunPosition { azimuth, altitude, apparent_altitude: altitude + refraction(altitude), declination, equation_of_time, hour_angle }
}

/// 🌞️ Solar noon, sunrise and sunset of `date`, each re-evaluated at its own moment.
pub fn solar_day(location: &Location, date: Date, utc_offset: f64) -> SolarDay {
    let at = |minutes: f64| ephemeris(date.julian_day() + (minutes - utc_offset) / 1440.0);
    let noon_of = |equation: f64| 720.0 - 4.0 * location.longitude - equation + utc_offset;
    let noon = (0..2).fold(noon_of(0.0), |estimate, _| noon_of(at(estimate).1));
    let latitude = location.latitude.to_radians();
    let half_arc = |declination: f64| {
        let delta = declination.to_radians();
        SUNRISE_ZENITH.to_radians().cos() / (latitude.cos() * delta.cos()) - latitude.tan() * delta.tan()
    };
    let noon_declination = at(noon).0;
    let noon_altitude = 90.0 - (location.latitude - noon_declination).abs();
    let cosine = half_arc(noon_declination);
    let daylight = if cosine > 1.0 {
        Daylight::PolarNight
    } else if cosine < -1.0 {
        Daylight::PolarDay
    } else {
        let event = |sign: f64| {
            (0..3).fold(noon + sign * 4.0 * cosine.acos().to_degrees(), |estimate, _| {
                let (declination, equation) = at(estimate);
                noon_of(equation) + sign * 4.0 * half_arc(declination).clamp(-1.0, 1.0).acos().to_degrees()
            })
        };
        Daylight::Rises { sunrise: event(-1.0), sunset: event(1.0) }
    };
    SolarDay { noon, noon_altitude, daylight }
}
//#endregion 🔖️Position

//#region 🔖️World
/// 🧭️ The unit vector from the ground towards a direction of the sky, in world coordinates.
pub fn sky_vector(azimuth: f64, altitude: f64, true_north: f64) -> [f64; 3] {
    let (bearing, height) = (azimuth.to_radians() - true_north, altitude.to_radians());
    [height.cos() * bearing.sin(), height.cos() * bearing.cos(), height.sin()]
}

/// 💡️ `azimuth` and `elevation` of the shell's `WorldSunConfig`: degrees counter-clockwise from `+x` in `0..360` with `z` up, and the apparent altitude;
/// an elevation of zero or less means there is no sun.
pub fn world_sun_angles(position: &SunPosition, true_north: f64) -> (f64, f64) {
    let [x, y, _] = sky_vector(position.azimuth, position.apparent_altitude, true_north);
    (y.atan2(x).to_degrees().rem_euclid(360.0), position.apparent_altitude)
}
//#endregion 🔖️World

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

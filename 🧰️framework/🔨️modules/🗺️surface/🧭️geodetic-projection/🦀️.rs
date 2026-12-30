//! 🧭️ Conversions between WGS84 longitude and latitude and the projected systems terrain and map files use: Web Mercator, UTM
//! (Krüger series, sub-millimetre inside a zone) and Swiss LV95 and LV03 (swisstopo's published approximate formulas, about
//! one metre). ETRS89 coordinates are taken as WGS84, they differ by less than a metre.
//! <https://www.swisstopo.admin.ch/en/transformation-calculation-services>

use std::f64::consts::{FRAC_PI_4, PI};

#[path = "📜️definitions/🦀️.rs"]
mod definitions;

const SEMI_MAJOR: f64 = 6_378_137.0;
const FLATTENING: f64 = 1.0 / 298.257_223_563;
const UTM_SCALE: f64 = 0.9996;
const UTM_FALSE_EASTING: f64 = 500_000.0;
const UTM_SOUTH_FALSE_NORTHING: f64 = 10_000_000.0;

/// 🗺️ A horizontal coordinate reference system with metre axes east and north, or WGS84 degrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateSystem {
    Geographic,
    WebMercator,
    Utm { zone: u8, south: bool },
    Lv95,
    Lv03,
}

impl CoordinateSystem {
    /// 🔢️ The system of an EPSG code: 4326 and 4258, 3857 and 900913, 326zz, 327zz and 258zz, 2056, 21781.
    pub fn from_epsg(code: u32) -> Option<Self> {
        let utm = |zone: u32, south: bool| Self::Utm { zone: zone as u8, south };
        Some(match code {
            4326 | 4258 => Self::Geographic,
            3857 | 900_913 => Self::WebMercator,
            32_601..=32_660 => utm(code - 32_600, false),
            32_701..=32_760 => utm(code - 32_700, true),
            25_828..=25_838 => utm(code - 25_800, false),
            2056 => Self::Lv95,
            21_781 => Self::Lv03,
            _ => return None,
        })
    }

    /// 🏷️ The name, equal in every language.
    pub fn name(self) -> String {
        match self {
            Self::Geographic => "WGS84".into(),
            Self::WebMercator => "Web Mercator".into(),
            Self::Utm { zone, south } => format!("UTM {zone}{}", if south { "S" } else { "N" }),
            Self::Lv95 => "LV95".into(),
            Self::Lv03 => "LV03".into(),
        }
    }

    /// 🌍️ `[longitude, latitude]` in degrees of a point `[east, north]` of this system.
    pub fn to_geographic(self, [x, y]: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Geographic => [x, y],
            Self::WebMercator => [(x / SEMI_MAJOR).to_degrees(), (2.0 * (y / SEMI_MAJOR).exp().atan() - PI / 2.0).to_degrees()],
            Self::Utm { zone, south } => utm_inverse(zone, south, [x, y]),
            Self::Lv95 => swiss_inverse([x - 2_600_000.0, y - 1_200_000.0]),
            Self::Lv03 => swiss_inverse([x - 600_000.0, y - 200_000.0]),
        }
    }

    /// 📍️ The `[east, north]` point of this system at `[longitude, latitude]` in degrees.
    pub fn from_geographic(self, [longitude, latitude]: [f64; 2]) -> [f64; 2] {
        match self {
            Self::Geographic => [longitude, latitude],
            Self::WebMercator => [SEMI_MAJOR * longitude.to_radians(), SEMI_MAJOR * (FRAC_PI_4 + latitude.to_radians() / 2.0).tan().ln()],
            Self::Utm { zone, south } => utm_forward(zone, south, [longitude, latitude]),
            Self::Lv95 => {
                let [east, north] = swiss_forward([longitude, latitude]);
                [east + 2_600_000.0, north + 1_200_000.0]
            }
            Self::Lv03 => {
                let [east, north] = swiss_forward([longitude, latitude]);
                [east + 600_000.0, north + 200_000.0]
            }
        }
    }
}

fn third_flattening() -> f64 {
    FLATTENING / (2.0 - FLATTENING)
}

fn utm_radius() -> f64 {
    let n = third_flattening();
    UTM_SCALE * SEMI_MAJOR / (1.0 + n) * (1.0 + n * n / 4.0 + n.powi(4) / 64.0)
}

fn central_meridian(zone: u8) -> f64 {
    f64::from(zone) * 6.0 - 183.0
}

fn utm_forward(zone: u8, south: bool, [longitude, latitude]: [f64; 2]) -> [f64; 2] {
    let n = third_flattening();
    let alpha = [n / 2.0 - 2.0 * n * n / 3.0 + 5.0 * n.powi(3) / 16.0, 13.0 * n * n / 48.0 - 3.0 * n.powi(3) / 5.0, 61.0 * n.powi(3) / 240.0];
    let (phi, delta) = (latitude.to_radians(), (longitude - central_meridian(zone)).to_radians());
    let eccentricity = 2.0 * n.sqrt() / (1.0 + n);
    let t = (phi.sin().atanh() - eccentricity * (eccentricity * phi.sin()).atanh()).sinh();
    let (xi, eta) = (t.atan2(delta.cos()), (delta.sin() / (1.0 + t * t).sqrt()).atanh());
    let mut east = eta;
    let mut north = xi;
    for (index, alpha) in alpha.iter().enumerate() {
        let order = 2.0 * (index + 1) as f64;
        east += alpha * (order * xi).cos() * (order * eta).sinh();
        north += alpha * (order * xi).sin() * (order * eta).cosh();
    }
    let offset = if south { UTM_SOUTH_FALSE_NORTHING } else { 0.0 };
    [UTM_FALSE_EASTING + utm_radius() * east, offset + utm_radius() * north]
}

fn utm_inverse(zone: u8, south: bool, [x, y]: [f64; 2]) -> [f64; 2] {
    let n = third_flattening();
    let beta = [n / 2.0 - 2.0 * n * n / 3.0 + 37.0 * n.powi(3) / 96.0, n * n / 48.0 + n.powi(3) / 15.0, 17.0 * n.powi(3) / 480.0];
    let gamma = [2.0 * n - 2.0 * n * n / 3.0 - 2.0 * n.powi(3), 7.0 * n * n / 3.0 - 8.0 * n.powi(3) / 5.0, 56.0 * n.powi(3) / 15.0];
    let offset = if south { UTM_SOUTH_FALSE_NORTHING } else { 0.0 };
    let (xi, eta) = ((y - offset) / utm_radius(), (x - UTM_FALSE_EASTING) / utm_radius());
    let (mut xi_prime, mut eta_prime) = (xi, eta);
    for (index, beta) in beta.iter().enumerate() {
        let order = 2.0 * (index + 1) as f64;
        xi_prime -= beta * (order * xi).sin() * (order * eta).cosh();
        eta_prime -= beta * (order * xi).cos() * (order * eta).sinh();
    }
    let chi = (xi_prime.sin() / eta_prime.cosh()).asin();
    let latitude = gamma.iter().enumerate().fold(chi, |sum, (index, gamma)| sum + gamma * (2.0 * (index + 1) as f64 * chi).sin());
    [central_meridian(zone) + eta_prime.sinh().atan2(xi_prime.cos()).to_degrees(), latitude.to_degrees()]
}

/// 🇨🇭️ `[east, north]` in metres from the old Bern observatory, from WGS84 degrees.
fn swiss_forward([longitude, latitude]: [f64; 2]) -> [f64; 2] {
    let phi = (latitude * 3600.0 - 169_028.66) / 10_000.0;
    let lambda = (longitude * 3600.0 - 26_782.5) / 10_000.0;
    let east = 72.37 + 211_455.93 * lambda - 10_938.51 * lambda * phi - 0.36 * lambda * phi * phi - 44.54 * lambda.powi(3);
    let north = 147.07 + 308_807.95 * phi + 3745.25 * lambda * lambda + 76.63 * phi * phi - 194.56 * lambda * lambda * phi + 119.79 * phi.powi(3);
    [east, north]
}

fn swiss_inverse([east, north]: [f64; 2]) -> [f64; 2] {
    let (y, x) = (east / 1_000_000.0, north / 1_000_000.0);
    let lambda = 2.677_909_4 + 4.728_982 * y + 0.791_484 * y * x + 0.1306 * y * x * x - 0.0436 * y.powi(3);
    let phi = 16.902_389_2 + 3.238_272 * x - 0.270_978 * y * y - 0.002_528 * x * x - 0.0447 * y * y * x - 0.0140 * x.powi(3);
    [lambda * 100.0 / 36.0, phi * 100.0 / 36.0]
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

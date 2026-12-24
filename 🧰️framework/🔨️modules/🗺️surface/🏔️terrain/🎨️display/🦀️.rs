//! 🎨️ Terrain display modes and colour ramps shared by every terrain renderer.
//!
//! [`🔣️.json`](./🔣️.json) holds the one definition of modes, ramp stops and labels. A vertex carries one
//! ramp coordinate (`uv`) per mode, and [`colour`] maps that coordinate to a pixel.

use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_value::FromValue;
use std::f64::consts::TAU;
use std::sync::OnceLock;

#[derive(Debug, semio_framework_value::FromValue)]
pub struct TerrainDisplayLabel {
    pub en: String,
    pub de: String,
}

#[derive(Debug, semio_framework_value::FromValue)]
pub struct TerrainDisplayOption {
    pub id: String,
    pub label: TerrainDisplayLabel,
}

#[derive(Debug, semio_framework_value::FromValue)]
pub struct TerrainColourRamp {
    pub id: String,
    pub label: TerrainDisplayLabel,
    pub stops: Vec<(f64, String)>,
    pub compass: Vec<String>,
    pub flat: String,
}

/// ☀️ Hillshade light in whole degrees: azimuth clockwise from north, altitude above the horizon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct TerrainSun {
    pub azimuth_degrees: u32,
    pub altitude_degrees: u32,
}

impl TerrainSun {
    pub fn is_valid(self) -> bool {
        self.azimuth_degrees <= 360 && self.altitude_degrees <= 90
    }
}

impl Default for TerrainSun {
    fn default() -> Self {
        catalog().sun
    }
}

#[derive(Debug, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct TerrainDisplayCatalog {
    pub modes: Vec<TerrainDisplayOption>,
    pub ramps: Vec<TerrainColourRamp>,
    pub sun: TerrainSun,
    pub slope_maximum_degrees: f64,
    pub aspect_flat_radius: f64,
}

impl TerrainDisplayCatalog {
    /// 🔎️ Finds a ramp by its persisted identifier.
    pub fn ramp(&self, id: &str) -> Option<&TerrainColourRamp> {
        self.ramps.iter().find(|ramp| ramp.id == id)
    }
}

/// 📚️ The embedded mode and ramp definitions.
pub fn catalog() -> &'static TerrainDisplayCatalog {
    static CATALOG: OnceLock<TerrainDisplayCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| from_json_str(include_str!("🔣️.json"), JsonMemberPolicy::Reject).expect("embedded terrain display catalog"))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerrainDisplayMode {
    #[default]
    Elevation,
    Slope,
    Aspect,
    Hillshade,
}

impl TerrainDisplayMode {
    pub const ALL: [Self; 4] = [Self::Elevation, Self::Slope, Self::Aspect, Self::Hillshade];

    pub fn id(self) -> &'static str {
        match self {
            Self::Elevation => "elevation",
            Self::Slope => "slope",
            Self::Aspect => "aspect",
            Self::Hillshade => "hillshade",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }
}

/// ⛰️ Slope, compass bearing of the downslope direction and sun illumination of one true surface normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainSurfaceShading {
    pub slope_degrees: f64,
    pub aspect_degrees: Option<f64>,
    pub hillshade: f64,
}

impl TerrainSurfaceShading {
    /// 🧭️ Reads an east, north, up unit normal that was computed without vertical exaggeration.
    pub fn from_normal([east, north, up]: [f64; 3], sun: TerrainSun) -> Self {
        let (azimuth, altitude) = (f64::from(sun.azimuth_degrees).to_radians(), f64::from(sun.altitude_degrees).to_radians());
        let horizontal = east.hypot(north);
        let light = east * altitude.cos() * azimuth.sin() + north * altitude.cos() * azimuth.cos() + up * altitude.sin();
        Self {
            slope_degrees: horizontal.atan2(up).to_degrees(),
            aspect_degrees: (horizontal > 1e-6).then(|| east.atan2(north).rem_euclid(TAU).to_degrees()),
            hillshade: light.clamp(0.0, 1.0),
        }
    }

    /// 📈️ Ramp coordinate of the slope mode.
    pub fn slope_uv(self) -> [f32; 2] {
        [0.5, (self.slope_degrees / catalog().slope_maximum_degrees).clamp(0.0, 1.0) as f32]
    }

    /// 🧭️ Ramp coordinate of the aspect mode: a point on the compass circle, its centre when flat.
    pub fn aspect_uv(self) -> [f32; 2] {
        self.aspect_degrees.map_or([0.5, 0.5], |degrees| {
            let (east, north) = degrees.to_radians().sin_cos();
            [(0.5 + 0.5 * east) as f32, (0.5 + 0.5 * north) as f32]
        })
    }

    /// 🌄️ Ramp coordinate of the hillshade mode.
    pub fn hillshade_uv(self) -> [f32; 2] {
        [0.5, self.hillshade as f32]
    }
}

fn rgb(hex: &str) -> [f64; 3] {
    let channel = |start| u8::from_str_radix(hex.get(start..start + 2).unwrap_or("00"), 16).map_or(0.0, f64::from);
    [channel(1), channel(3), channel(5)]
}

fn mix(from: &str, to: &str, amount: f64) -> [u8; 3] {
    let (from, to) = (rgb(from), rgb(to));
    std::array::from_fn(|index| (from[index] + (to[index] - from[index]) * amount).round() as u8)
}

fn along(stops: &[(f64, String)], value: f64) -> [u8; 3] {
    let upper = stops.iter().position(|(at, _)| *at >= value).unwrap_or(stops.len() - 1).max(1);
    let ((start, from), (end, to)) = (&stops[upper - 1], &stops[upper]);
    mix(from, to, ((value - start) / (end - start)).clamp(0.0, 1.0))
}

/// 🖍️ Colour of one ramp coordinate. Hillshade is always gray; aspect uses the ramp's compass colours.
pub fn colour(mode: TerrainDisplayMode, ramp: &TerrainColourRamp, [u, v]: [f32; 2]) -> [u8; 3] {
    let (u, v) = (f64::from(u), f64::from(v));
    match mode {
        TerrainDisplayMode::Elevation | TerrainDisplayMode::Slope => along(&ramp.stops, v.clamp(0.0, 1.0)),
        TerrainDisplayMode::Hillshade => [(v.clamp(0.0, 1.0) * 255.0).round() as u8; 3],
        TerrainDisplayMode::Aspect => {
            let (east, north) = (2.0 * u - 1.0, 2.0 * v - 1.0);
            if east.hypot(north) < catalog().aspect_flat_radius {
                return rgb(&ramp.flat).map(|channel| channel as u8);
            }
            let quarter = east.atan2(north).rem_euclid(TAU) / TAU * 4.0;
            let index = quarter.floor() as usize % 4;
            mix(&ramp.compass[index], &ramp.compass[(index + 1) % 4], quarter.fract())
        }
    }
}

/// 🖌️ One display mode painted with one catalogue ramp.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerrainPaint {
    mode: TerrainDisplayMode,
    ramp: usize,
    sun: TerrainSun,
}

impl TerrainPaint {
    /// 🔎️ Resolves persisted identifiers; an unknown one falls back to the first catalogue entry.
    pub fn from_ids(mode: &str, ramp: &str) -> Self {
        Self {
            mode: TerrainDisplayMode::from_id(mode).unwrap_or_default(),
            ramp: catalog().ramps.iter().position(|candidate| candidate.id == ramp).unwrap_or_default(),
            sun: TerrainSun::default(),
        }
    }

    /// ☀️ Lights the hillshade from `sun`; an out-of-range sun keeps the catalogue one.
    pub fn with_sun(self, sun: TerrainSun) -> Self {
        Self { sun: if sun.is_valid() { sun } else { TerrainSun::default() }, ..self }
    }

    pub fn sun(self) -> TerrainSun {
        self.sun
    }

    /// 🖍️ One opaque RGBA colour per vertex of a tile mesh.
    pub fn vertex_colours(self, mesh: &crate::TerrainTileMeshJson) -> Vec<f32> {
        let ramp = &catalog().ramps[self.ramp];
        mesh.ramp_uvs(self.mode).as_chunks::<2>().0.iter().flat_map(|uv| {
            let [red, green, blue] = colour(self.mode, ramp, *uv).map(|channel| f32::from(channel) / 255.0);
            [red, green, blue, 1.0]
        }).collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

//! 📏️ Point, distance and elevation-profile measurement on the embedded terrain grid: the sampling follows the drawn triangles.
//!
//! The React twin is `🗺️WorldTerrainLayer/📏️measure/🟦️.ts`; both answer the same JSON fixtures.

use crate::legend::{terrain_languages, terrain_number};
use crate::{missing_samples, TerrainElevationGrid};

const EARTH_MEAN_RADIUS_METRES: f64 = 6_371_008.8;
const TOLERANCE: f64 = 1e-9;

/// 📍️ WGS84 longitude and latitude in degrees.
pub type TerrainMeasurePoint = [f64; 2];

/// 📈️ One straight piece of the profile: start distance, start elevation, end distance, end elevation.
pub type TerrainProfileSegment = [f64; 4];

/// 📐️ Everything between two points, along the straight line the viewport draws between them.
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainMeasurement {
    pub distance: f64,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub difference: Option<f64>,
    pub slope_degrees: Option<f64>,
    pub slope_percent: Option<f64>,
    pub steepest_degrees: Option<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub ascent: f64,
    pub descent: f64,
    pub uncovered: f64,
    pub profile: Vec<TerrainProfileSegment>,
}

/// 🖱️ The ephemeral, viewport-local picks of the measure utility.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TerrainMeasureState {
    pub from: Option<TerrainMeasurePoint>,
    pub to: Option<TerrainMeasurePoint>,
    pub pointer: Option<TerrainMeasurePoint>,
}

impl TerrainMeasureState {
    /// 🎯️ Sets point A, then point B; a third pick starts over.
    pub fn pick(&mut self, point: TerrainMeasurePoint) {
        if self.from.is_some() && self.to.is_none() {
            self.to = Some(point);
        } else {
            self.from = Some(point);
            self.to = None;
        }
    }

    /// 🧹️ Forgets every pick.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

type Face = (usize, usize, u8);

fn extents(grid: &TerrainElevationGrid) -> Option<(usize, usize)> {
    grid.dimensions().map(|[width, height]| (width as usize, height as usize))
}

fn present(grid: &TerrainElevationGrid, (width, height): (usize, usize), row: usize, column: usize) -> bool {
    !missing_samples::is_missing(grid.missing_samples.as_deref(), (height - 1 - row) * width + column)
}

fn cell_coordinates(grid: &TerrainElevationGrid, (width, height): (usize, usize), [longitude, latitude]: TerrainMeasurePoint) -> [f64; 2] {
    let [west, south, east, north] = grid.bounds;
    [(longitude - west) / (east - west) * (width - 1) as f64, (north - latitude) / (north - south) * (height - 1) as f64]
}

fn corners((row, column, half): Face, [x, y]: [f64; 2]) -> [(usize, usize, f64); 3] {
    let (u, v) = (x - column as f64, y - row as f64);
    if half == 0 {
        [(row, column, 1.0 - u - v), (row + 1, column, v), (row, column + 1, u)]
    } else {
        [(row, column + 1, 1.0 - v), (row + 1, column, 1.0 - u), (row + 1, column + 1, u + v - 1.0)]
    }
}

fn face_at(grid: &TerrainElevationGrid, size: (usize, usize), at: [f64; 2]) -> Option<Face> {
    let (width, height) = size;
    let [x, y] = at;
    if !(x >= -TOLERANCE && x <= (width - 1) as f64 + TOLERANCE && y >= -TOLERANCE && y <= (height - 1) as f64 + TOLERANCE) {
        return None;
    }
    let cells = |value: f64, extent: usize| [value - TOLERANCE, value + TOLERANCE].map(|near| (near.floor().max(0.0) as usize).min(extent - 2));
    for row in cells(y, height) {
        for column in cells(x, width) {
            for half in [0, 1] {
                let face = (row, column, half);
                if corners(face, at).into_iter().all(|(r, c, weight)| weight >= -TOLERANCE && present(grid, size, r, c)) {
                    return Some(face);
                }
            }
        }
    }
    None
}

fn plane_elevation(grid: &TerrainElevationGrid, (_, height): (usize, usize), face: Face, at: [f64; 2]) -> f64 {
    corners(face, at).into_iter().map(|(row, column, weight)| f64::from(grid.rows_millimetres[height - 1 - row][column]) * weight).sum::<f64>() / 1_000.0
}

/// ⛰️ Elevation in metres on the drawn surface, or `None` outside it and on holes.
pub fn terrain_elevation_at(grid: &TerrainElevationGrid, point: TerrainMeasurePoint) -> Option<f64> {
    let size = extents(grid)?;
    let at = cell_coordinates(grid, size, point);
    face_at(grid, size, at).map(|face| plane_elevation(grid, size, face, at))
}

/// 🌍️ Great-circle distance in metres on the mean Earth sphere.
pub fn terrain_distance_metres([from_longitude, from_latitude]: TerrainMeasurePoint, [to_longitude, to_latitude]: TerrainMeasurePoint) -> f64 {
    let haversine = ((to_latitude - from_latitude).to_radians() / 2.0).sin().powi(2)
        + from_latitude.to_radians().cos() * to_latitude.to_radians().cos() * ((to_longitude - from_longitude).to_radians() / 2.0).sin().powi(2);
    2.0 * EARTH_MEAN_RADIUS_METRES * haversine.sqrt().min(1.0).asin()
}

fn breaks(from: [f64; 2], to: [f64; 2]) -> Vec<f64> {
    let mut fractions = vec![0.0, 1.0];
    for (start, end) in [(from[0], to[0]), (from[1], to[1]), (from[0] + from[1], to[0] + to[1])] {
        if start == end {
            continue;
        }
        let mut line = start.min(end).ceil();
        while line <= start.max(end) {
            let fraction = (line - start) / (end - start);
            if fraction > 0.0 && fraction < 1.0 {
                fractions.push(fraction);
            }
            line += 1.0;
        }
    }
    fractions.sort_by(f64::total_cmp);
    fractions.iter().enumerate().filter(|&(index, fraction)| index == 0 || fraction - fractions[index - 1] > TOLERANCE).map(|(_, &fraction)| fraction).collect()
}

/// 🧮️ Measures between two points of a valid grid; points far outside it only contribute uncovered length.
pub fn terrain_measurement(grid: &TerrainElevationGrid, from: TerrainMeasurePoint, to: TerrainMeasurePoint) -> Option<TerrainMeasurement> {
    let size = extents(grid)?;
    let distance = terrain_distance_metres(from, to);
    let start = cell_coordinates(grid, size, from);
    let end = cell_coordinates(grid, size, to);
    let at = |fraction: f64| [start[0] + (end[0] - start[0]) * fraction, start[1] + (end[1] - start[1]) * fraction];
    let fractions = breaks(start, end);
    let mut profile = Vec::new();
    let (mut ascent, mut descent, mut uncovered) = (0.0, 0.0, 0.0);
    let mut steepest: Option<f64> = None;
    for pair in fractions.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b - a) * distance;
        let Some(face) = face_at(grid, size, at((a + b) / 2.0)) else {
            uncovered += length;
            continue;
        };
        let (low, high) = (plane_elevation(grid, size, face, at(a)), plane_elevation(grid, size, face, at(b)));
        profile.push([a * distance, low, b * distance, high]);
        ascent += f64::max(high - low, 0.0);
        descent += f64::max(low - high, 0.0);
        if length > 0.01 {
            steepest = Some(steepest.unwrap_or(0.0).max(((high - low).abs() / length).atan().to_degrees()));
        }
    }
    let elevations = || profile.iter().flat_map(|segment: &TerrainProfileSegment| [segment[1], segment[3]]);
    let first = terrain_elevation_at(grid, from);
    let last = terrain_elevation_at(grid, to);
    let difference = first.zip(last).map(|(first, last)| last - first);
    let slope = difference.filter(|_| distance != 0.0).map(|difference| difference / distance);
    Some(TerrainMeasurement {
        distance,
        from: first,
        to: last,
        difference,
        slope_degrees: slope.map(|slope| slope.atan().to_degrees()),
        slope_percent: slope.map(|slope| slope * 100.0),
        steepest_degrees: steepest,
        minimum: elevations().reduce(f64::min),
        maximum: elevations().reduce(f64::max),
        ascent,
        descent,
        uncovered,
        profile,
    })
}

/// 🔎️ The profile elevation at a distance, or `None` in a hole.
pub fn terrain_profile_elevation(profile: &[TerrainProfileSegment], distance: f64) -> Option<f64> {
    let &[a, low, b, high] = profile.iter().find(|&&[a, _, b, _]| distance >= a - 1e-6 && distance <= b + 1e-6)?;
    Some(if b > a { low + (high - low) * ((distance - a) / (b - a)).clamp(0.0, 1.0) } else { low })
}

/// 🔤️ The fixed words of the measurement readout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainMeasureWord {
    Panel,
    First,
    Second,
    Third,
    Streamed,
    Pointer,
    Unknown,
    Distance,
    Difference,
    Slope,
    Steepest,
    Minimum,
    Maximum,
    Ascent,
    Descent,
    Uncovered,
    Profile,
    Clear,
}

impl TerrainMeasureWord {
    fn in_language(self, language: &str) -> &'static str {
        let (english, german) = match self {
            Self::Panel => ("Terrain measurement", "Geländemessung"),
            Self::First => ("Click the terrain to set point A.", "Auf das Gelände klicken, um Punkt A zu setzen."),
            Self::Second => ("Click to set point B.", "Klicken, um Punkt B zu setzen."),
            Self::Third => ("Click to start a new measurement. Escape clears.", "Klicken beginnt eine neue Messung. Esc löscht."),
            Self::Streamed => ("Measuring needs a terrain with an elevation grid. Create or import a grid.", "Zum Messen wird ein Gelände mit Höhenraster benötigt. Ein Raster erstellen oder importieren."),
            Self::Pointer => ("Pointer", "Zeiger"),
            Self::Unknown => ("unknown", "unbekannt"),
            Self::Distance => ("Distance", "Entfernung"),
            Self::Difference => ("Height difference", "Höhenunterschied"),
            Self::Slope => ("Mean slope", "Mittlere Neigung"),
            Self::Steepest => ("Steepest section", "Steilster Abschnitt"),
            Self::Minimum => ("Lowest point", "Tiefster Punkt"),
            Self::Maximum => ("Highest point", "Höchster Punkt"),
            Self::Ascent => ("Total ascent", "Gesamtanstieg"),
            Self::Descent => ("Total descent", "Gesamtabstieg"),
            Self::Uncovered => ("Without elevation data", "Ohne Höhendaten"),
            Self::Profile => ("Elevation profile", "Höhenprofil"),
            Self::Clear => ("Clear", "Löschen"),
        };
        if language == "de" { german } else { english }
    }
}

fn each(locale: &str, text: impl Fn(&str) -> String) -> String {
    let mut spoken: Vec<String> = terrain_languages(locale).iter().map(|language| text(language)).collect();
    spoken.dedup();
    spoken.join(" / ")
}

/// 🗣️ One fixed word in `locale`.
pub fn terrain_measure_word(word: TerrainMeasureWord, locale: &str) -> String {
    each(locale, |language| word.in_language(language).to_owned())
}

fn number(value: f64, digits: usize, locale: &str) -> String {
    each(locale, |language| terrain_number(value, digits, digits, language))
}

/// 📏️ A length or elevation in metres, or the word for unknown.
pub fn terrain_measure_metres(value: Option<f64>, locale: &str) -> String {
    value.map_or_else(|| terrain_measure_word(TerrainMeasureWord::Unknown, locale), |value| format!("{} m", number(value, 1, locale)))
}

/// 📍️ The readout of a named point: coordinates and elevation.
pub fn terrain_measure_point(name: &str, [longitude, latitude]: TerrainMeasurePoint, elevation: Option<f64>, locale: &str) -> String {
    each(locale, |language| {
        let (latitude, longitude) = (number(latitude, 5, locale), number(longitude, 5, locale));
        let elevation = terrain_measure_metres(elevation, locale);
        if language == "de" {
            format!("Punkt {name}: Breitengrad {latitude}, Längengrad {longitude}, Höhe {elevation}")
        } else {
            format!("Point {name}: latitude {latitude}, longitude {longitude}, elevation {elevation}")
        }
    })
}

/// 🧾️ The measured values as label and value pairs.
pub fn terrain_measure_rows(result: &TerrainMeasurement, locale: &str) -> Vec<(String, String)> {
    use TerrainMeasureWord as Word;
    let metres = |value| terrain_measure_metres(value, locale);
    let degrees = |value: Option<f64>| value.map_or_else(|| terrain_measure_word(Word::Unknown, locale), |value| format!("{}°", number(value, 1, locale)));
    let slope = result.slope_percent.map_or_else(|| degrees(None), |percent| format!("{} ({} %)", degrees(result.slope_degrees), number(percent, 1, locale)));
    let mut rows = vec![
        (Word::Distance, metres(Some(result.distance))),
        (Word::Difference, metres(result.difference)),
        (Word::Slope, slope),
        (Word::Steepest, degrees(result.steepest_degrees)),
        (Word::Minimum, metres(result.minimum)),
        (Word::Maximum, metres(result.maximum)),
        (Word::Ascent, metres(Some(result.ascent))),
        (Word::Descent, metres(Some(result.descent))),
    ];
    if result.uncovered > 0.05 {
        rows.push((Word::Uncovered, metres(Some(result.uncovered))));
    }
    rows.into_iter().map(|(word, value)| (terrain_measure_word(word, locale), value)).collect()
}

/// 📝️ The elevation profile in one sentence for readers who cannot see it.
pub fn terrain_measure_summary(result: &TerrainMeasurement, locale: &str) -> String {
    let metres = |value| terrain_measure_metres(value, locale);
    let (distance, from, to, minimum, maximum) = (metres(Some(result.distance)), metres(result.from), metres(result.to), metres(result.minimum), metres(result.maximum));
    each(locale, |language| {
        if language == "de" {
            format!("Auf {distance} von {from} bei A nach {to} bei B, tiefster Punkt {minimum}, höchster Punkt {maximum}.")
        } else {
            format!("Over {distance}, from {from} at A to {to} at B, lowest point {minimum}, highest point {maximum}.")
        }
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

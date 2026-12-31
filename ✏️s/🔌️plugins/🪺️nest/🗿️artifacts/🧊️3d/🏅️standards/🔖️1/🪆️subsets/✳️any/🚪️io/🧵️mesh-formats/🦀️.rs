//! 🧵️ Dependency-free mesh and packing-list codecs of `s.nest.nest3d` (mm, kg, z-up, `world = rotate(q, local) + (x, y, z)`).

use std::fmt;

#[path = "📊️csv/🦀️.rs"]
mod csv;
#[path = "🗽️obj/🦀️.rs"]
mod obj;
#[path = "📋️report/🦀️.rs"]
mod report;
#[path = "🔺️stl/🦀️.rs"]
mod stl;
#[path = "🖨️3mf/🦀️.rs"]
mod threemf;

pub use csv::export_packing_csv;
pub use obj::{export_obj, import_obj};
pub use report::{packing_report, report_json, report_text, ContainerReport, ContainerUse, Report, SubsetVolume, Unplaced};
pub use stl::{export_stl_ascii, export_stl_binary, import_stl};
pub use threemf::{export_3mf, Item3mf, Part3mf};

/// 🌐️ Language of human-readable output; every caller states one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    De,
}

/// 🕸️ Indexed triangle mesh: `positions` is flat xyz, `indices` is flat triangles, counter-clockwise outward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
}

/// 🧭️ Rigid placement: unit quaternion rotation followed by translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub qx: f64,
    pub qy: f64,
    pub qz: f64,
    pub qw: f64,
}

/// 📦️ One placed copy of a part; `centre_of_mass` is in the part's local frame.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedItem {
    pub part_id: String,
    pub copy: u32,
    pub label: Option<String>,
    pub container_id: String,
    pub container_copy: u32,
    pub pose: Pose,
    pub mass: f64,
    pub volume: f64,
    pub centre_of_mass: [f64; 3],
    pub pinned: bool,
}

/// 🚨️ Why input was refused. `at` is the zero-based element, `line` the one-based text line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    Empty,
    Truncated { expected: u64, found: u64 },
    NotUtf8,
    Syntax { line: usize, expected: &'static str },
    Number { line: usize },
    NonFinite { at: usize },
    Negative { at: usize },
    IndexOutOfRange { at: usize, index: i64 },
    BufferLength { len: usize },
    InvalidPose,
    UnknownPart { at: usize },
    UnknownContainer { at: usize },
    TooLarge,
}

impl CodecError {
    /// 💬️ Localised explanation.
    pub fn message(&self, locale: Locale) -> String {
        let t = |en: String, de: String| if locale == Locale::En { en } else { de };
        match self {
            Self::Empty => t("The input contains no triangles.".into(), "Die Eingabe enthält keine Dreiecke.".into()),
            Self::Truncated { expected, found } => t(format!("Wrong file size: expected {expected} bytes, found {found}."), format!("Falsche Dateigröße: {expected} Bytes erwartet, {found} gefunden.")),
            Self::NotUtf8 => t("The text is not valid UTF-8.".into(), "Der Text ist kein gültiges UTF-8.".into()),
            Self::Syntax { line, expected } => t(format!("Line {line}: expected {expected}."), format!("Zeile {line}: {expected} erwartet.")),
            Self::Number { line } => t(format!("Line {line}: invalid number."), format!("Zeile {line}: ungültige Zahl.")),
            Self::NonFinite { at } => t(format!("Element {at}: value is not finite."), format!("Element {at}: Wert ist nicht endlich.")),
            Self::Negative { at } => t(format!("Element {at}: value must not be negative."), format!("Element {at}: Wert darf nicht negativ sein.")),
            Self::IndexOutOfRange { at, index } => t(format!("Element {at}: vertex index {index} does not exist."), format!("Element {at}: Eckpunktindex {index} existiert nicht.")),
            Self::BufferLength { len } => t(format!("Buffer length {len} is not a multiple of three."), format!("Pufferlänge {len} ist kein Vielfaches von drei.")),
            Self::InvalidPose => t("The pose is not a finite rotation and translation.".into(), "Die Lage ist keine endliche Drehung und Verschiebung.".into()),
            Self::UnknownPart { at } => t(format!("Item {at} refers to an unknown part."), format!("Element {at} verweist auf ein unbekanntes Teil.")),
            Self::UnknownContainer { at } => t(format!("Item {at} refers to an unknown container."), format!("Element {at} verweist auf einen unbekannten Behälter.")),
            Self::TooLarge => t("The data exceeds the limits of the file format.".into(), "Die Daten überschreiten die Grenzen des Dateiformats.".into()),
        }
    }
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Locale::En))
    }
}

impl std::error::Error for CodecError {}

impl Mesh {
    /// 🧾️ Validates this mesh without moving its vertex or triangle buffers.
    pub fn validate(&self) -> Result<(), CodecError> {
        Self::validate_buffers(&self.positions, &self.indices)
    }

    /// ✅️ Buffers are triples, coordinates finite, indices in range.
    pub fn validate_buffers(positions: &[f64], indices: &[u32]) -> Result<(), CodecError> {
        for len in [positions.len(), indices.len()] {
            if len % 3 != 0 {
                return Err(CodecError::BufferLength { len });
            }
        }
        if let Some(at) = positions.iter().position(|v| !v.is_finite()) {
            return Err(CodecError::NonFinite { at: at / 3 });
        }
        let vertices = positions.len() / 3;
        if vertices > u32::MAX as usize || indices.len() / 3 > u32::MAX as usize {
            return Err(CodecError::TooLarge);
        }
        match indices.iter().enumerate().find(|&(_, &i)| i as usize >= vertices) {
            Some((at, &index)) => Err(CodecError::IndexOutOfRange { at: at / 3, index: index.into() }),
            None => Ok(()),
        }
    }

    /// 🔺️ Corner points of every triangle; requires a valid mesh.
    fn triangles(&self) -> impl Iterator<Item = [[f64; 3]; 3]> + '_ {
        self.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| point(&self.positions, t[k] as usize)))
    }

    /// 🚚️ The mesh moved into world space.
    pub fn placed(&self, pose: &Pose) -> Result<Mesh, CodecError> {
        self.validate()?;
        pose.rotation()?;
        let mut positions = Vec::with_capacity(self.positions.len());
        for i in 0..self.positions.len() / 3 {
            positions.extend(pose.apply(point(&self.positions, i))?);
        }
        Ok(Mesh { positions, indices: self.indices.clone() })
    }
}

impl Pose {
    pub const IDENTITY: Pose = Pose { x: 0.0, y: 0.0, z: 0.0, qx: 0.0, qy: 0.0, qz: 0.0, qw: 1.0 };

    /// 🔄️ Columns of the rotation matrix, from the normalised quaternion.
    pub fn rotation(&self) -> Result<[[f64; 3]; 3], CodecError> {
        let q = [self.qx, self.qy, self.qz, self.qw];
        let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !(n.is_finite() && n > 1e-12 && [self.x, self.y, self.z].iter().all(|v| v.is_finite())) {
            return Err(CodecError::InvalidPose);
        }
        let [x, y, z, w] = q.map(|v| v / n);
        Ok([
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
            [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
            [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
        ])
    }

    /// 📍️ `rotate(q, p) + (x, y, z)`.
    pub fn apply(&self, p: [f64; 3]) -> Result<[f64; 3], CodecError> {
        let c = self.rotation()?;
        let t = [self.x, self.y, self.z];
        Ok([0, 1, 2].map(|i| c[0][i] * p[0] + c[1][i] * p[1] + c[2][i] * p[2] + t[i]))
    }
}

fn point(positions: &[f64], i: usize) -> [f64; 3] {
    [positions[3 * i], positions[3 * i + 1], positions[3 * i + 2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//! 🗂️ Camera pose files: COLMAP text and binary models, NeRF / instant-ngp `transforms.json` and pose CSV.
//!
//! Every reader yields camera-to-world [`ImportedPose`]s with OpenCV/COLMAP camera axes (x right, y down, z forward)
//! and intrinsics in the pixel-corner convention. All readers are single-pass and linear in the input, never panic and
//! check every declared count against the remaining input and a fixed limit before allocating.
//! Point clouds are read through iterators, so a caller can consume them in chunks, report progress and cancel by dropping.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use semio_framework_pack_json::{array, object, parse_observing, to_string_pretty, JsonError, JsonMemberPolicy, Value};
use semio_s_artifact_remodel_remodeling_algebra::standards::v1::subsets::any::schema::algebra_internals::Mat3d;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::Quatd;

// #region 🔖️Types
/// 📏️ Largest accepted COLMAP or CSV input in bytes.
pub const MAX_FILE_BYTES: usize = 256 << 20;
/// 🧾️ Largest accepted `transforms.json` in bytes, which is parsed as one document.
pub const MAX_JSON_BYTES: usize = 64 << 20;
/// 🎞️ Largest accepted number of cameras, images, frames or CSV rows.
pub const MAX_POSES: usize = 100_000;
/// 🌌️ Largest accepted number of points.
pub const MAX_POINTS: usize = 20_000_000;

const MAX_DIMENSION: u64 = 1 << 20;
const MAX_NAME_BYTES: usize = 4096;
const ROTATION_TOLERANCE: f64 = 1e-3;

/// 🔍️ Projection model of an [`ImportedCamera`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraModel {
    Pinhole,
    BrownConrady,
    Fisheye,
}

/// 📸️ Intrinsics of a frame, pixel-corner convention. `distortion` is `[k1,k2,k3,p1,p2]` for
/// [`CameraModel::BrownConrady`], `[k1,k2,k3,k4,0]` for [`CameraModel::Fisheye`] and zero for [`CameraModel::Pinhole`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImportedCamera {
    pub width: u32,
    pub height: u32,
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    pub model: CameraModel,
    pub distortion: [f64; 5],
}

/// 📍️ One posed frame. `position` is the camera centre in world coordinates, `rotation_wxyz` the unit
/// camera-to-world quaternion with `w >= 0`, `name` the frame file name without directories.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedPose {
    pub name: String,
    pub position: [f64; 3],
    pub rotation_wxyz: [f64; 4],
    pub camera: Option<ImportedCamera>,
    pub position_sigma_m: Option<f64>,
    pub rotation_sigma_deg: Option<f64>,
    pub depth_path: Option<String>,
    pub mask_path: Option<String>,
}

/// ⚪️ One coloured point of a sparse model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImportedPoint {
    pub position: [f64; 3],
    pub color: [u8; 3],
}

/// 🗃️ Recognised pose-file formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseFileFormat {
    ColmapCamerasText,
    ColmapImagesText,
    ColmapPointsText,
    ColmapCamerasBinary,
    ColmapImagesBinary,
    ColmapPointsBinary,
    TransformsJson,
    PoseCsv,
}

/// 🚫️ Reader and writer refusals. `line` is the 1-based text line, the 1-based record of a binary file, or `0` for the whole input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseFileError {
    TooLarge { limit: usize },
    TooMany { line: usize, limit: usize },
    Encoding { line: usize },
    Length { line: usize },
    Syntax { line: usize },
    Number { line: usize },
    Rotation { line: usize },
    Model { line: usize },
    Distortion { line: usize },
    UnknownCamera { line: usize, id: u32 },
    Duplicate { line: usize },
    Header { line: usize },
    Json { line: usize },
    Transforms { frame: Option<usize>, field: &'static str },
    Cancelled,
    Unrepresentable { index: usize },
    MissingCameras,
}

impl std::fmt::Display for PoseFileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::TooLarge { limit } => write!(f, "input exceeds {limit} bytes"),
            Self::TooMany { line, limit } => write!(f, "line {line}: more than {limit} records"),
            Self::Encoding { line } => write!(f, "line {line}: text is not UTF-8"),
            Self::Length { line } => write!(f, "record {line}: binary length does not match the declared content"),
            Self::Syntax { line } => write!(f, "line {line}: missing or surplus fields"),
            Self::Number { line } => write!(f, "line {line}: invalid or out-of-range number"),
            Self::Rotation { line } => write!(f, "line {line}: not a rotation"),
            Self::Model { line } => write!(f, "line {line}: unsupported camera model"),
            Self::Distortion { line } => write!(f, "line {line}: unsupported distortion coefficients"),
            Self::UnknownCamera { line, id } => write!(f, "line {line}: unknown camera {id}"),
            Self::Duplicate { line } => write!(f, "line {line}: duplicate identifier"),
            Self::Header { line } => write!(f, "line {line}: unsupported header"),
            Self::Json { line } => write!(f, "line {line}: invalid JSON"),
            Self::Transforms { frame: Some(frame), field } => write!(f, "frame {frame}: invalid `{field}`"),
            Self::Transforms { frame: None, field } => write!(f, "invalid `{field}`"),
            Self::Cancelled => write!(f, "cancelled"),
            Self::MissingCameras => write!(f, "the cameras file of this COLMAP model is missing"),
            Self::Unrepresentable { index } => write!(f, "entry {index} cannot be written in this format"),
        }
    }
}

impl std::error::Error for PoseFileError {}
// #endregion 🔖️Types

// #region 🔖️Shared
fn canonical(q: Quatd) -> [f64; 4] {
    let q = q.normalize();
    let parts = [q.w, q.x, q.y, q.z];
    let negative = parts.iter().find(|part| **part != 0.0).is_some_and(|part| *part < 0.0);
    parts.map(|part| if negative { 0.0 - part } else { part })
}

fn quat(parts: [f64; 4]) -> Quatd {
    Quatd { w: parts[0], x: parts[1], y: parts[2], z: parts[3] }
}

fn unit(parts: [f64; 4], line: usize) -> Result<Quatd, PoseFileError> {
    let norm = quat(parts).dot(quat(parts)).sqrt();
    if !norm.is_finite() || norm < 1e-12 {
        return Err(PoseFileError::Rotation { line });
    }
    Ok(quat(parts.map(|part| part / norm)))
}

fn finite<const N: usize>(values: [f64; N], line: usize) -> Result<[f64; N], PoseFileError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(values)
    } else {
        Err(PoseFileError::Number { line })
    }
}

fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn frame_name(path: &str, line: usize) -> Result<String, PoseFileError> {
    let name = base_name(path);
    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(PoseFileError::Syntax { line });
    }
    Ok(name.to_string())
}

fn bounded(text: &str, limit: usize) -> Result<&str, PoseFileError> {
    if text.len() > limit {
        return Err(PoseFileError::TooLarge { limit });
    }
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text))
}

fn data_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(index, line)| (index + 1, line.trim())).filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
}

fn until_error<T>(items: impl Iterator<Item = Result<T, PoseFileError>>) -> impl Iterator<Item = Result<T, PoseFileError>> {
    items.scan(false, |failed, item| {
        if *failed {
            return None;
        }
        *failed = item.is_err();
        Some(item)
    })
}

fn parsed<T: std::str::FromStr>(token: Option<&str>, line: usize) -> Result<T, PoseFileError> {
    token.ok_or(PoseFileError::Syntax { line })?.parse().map_err(|_| PoseFileError::Number { line })
}

fn floats<'a, const N: usize>(tokens: &mut impl Iterator<Item = &'a str>, line: usize) -> Result<[f64; N], PoseFileError> {
    let mut values = [0.0; N];
    for value in &mut values {
        *value = parsed(tokens.next(), line)?;
    }
    finite(values, line)
}
// #endregion 🔖️Shared

// #region 🔖️ColmapModels
#[derive(Clone, Copy)]
enum ColmapModel {
    SimplePinhole,
    Pinhole,
    SimpleRadial,
    Radial,
    Opencv,
    OpencvFisheye,
    FullOpencv,
}

impl ColmapModel {
    const ALL: [(Self, &'static str, usize); 7] =
        [(Self::SimplePinhole, "SIMPLE_PINHOLE", 3), (Self::Pinhole, "PINHOLE", 4), (Self::SimpleRadial, "SIMPLE_RADIAL", 4), (Self::Radial, "RADIAL", 5), (Self::Opencv, "OPENCV", 8), (Self::OpencvFisheye, "OPENCV_FISHEYE", 8), (Self::FullOpencv, "FULL_OPENCV", 12)];

    fn camera(self, width: u64, height: u64, p: &[f64; 12], line: usize) -> Result<ImportedCamera, PoseFileError> {
        use CameraModel::{BrownConrady, Fisheye};
        let ([fx, fy, cx, cy], model, distortion) = match self {
            Self::SimplePinhole => ([p[0], p[0], p[1], p[2]], CameraModel::Pinhole, [0.0; 5]),
            Self::Pinhole => ([p[0], p[1], p[2], p[3]], CameraModel::Pinhole, [0.0; 5]),
            Self::SimpleRadial => ([p[0], p[0], p[1], p[2]], BrownConrady, [p[3], 0.0, 0.0, 0.0, 0.0]),
            Self::Radial => ([p[0], p[0], p[1], p[2]], BrownConrady, [p[3], p[4], 0.0, 0.0, 0.0]),
            Self::Opencv => ([p[0], p[1], p[2], p[3]], BrownConrady, [p[4], p[5], 0.0, p[6], p[7]]),
            Self::OpencvFisheye => ([p[0], p[1], p[2], p[3]], Fisheye, [p[4], p[5], p[6], p[7], 0.0]),
            Self::FullOpencv => {
                if p[9..12].iter().any(|k| *k != 0.0) {
                    return Err(PoseFileError::Distortion { line });
                }
                ([p[0], p[1], p[2], p[3]], BrownConrady, [p[4], p[5], p[8], p[6], p[7]])
            }
        };
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION || fx <= 0.0 || fy <= 0.0 {
            return Err(PoseFileError::Number { line });
        }
        Ok(ImportedCamera { width: width as u32, height: height as u32, fx, fy, cx, cy, model, distortion })
    }
}

fn insert_camera(cameras: &mut HashMap<u32, ImportedCamera>, id: u32, camera: ImportedCamera, line: usize) -> Result<(), PoseFileError> {
    if cameras.len() >= MAX_POSES {
        return Err(PoseFileError::TooMany { line, limit: MAX_POSES });
    }
    match cameras.insert(id, camera) {
        Some(_) => Err(PoseFileError::Duplicate { line }),
        None => Ok(()),
    }
}

fn colmap_pose(name: &str, qvec: [f64; 4], tvec: [f64; 3], camera: ImportedCamera, line: usize) -> Result<ImportedPose, PoseFileError> {
    let camera_to_world = unit(finite(qvec, line)?, line)?.conjugate();
    let position = finite(camera_to_world.rotate(finite(tvec, line)?).map(|v| 0.0 - v), line)?;
    Ok(ImportedPose { name: frame_name(name, line)?, position, rotation_wxyz: canonical(camera_to_world), camera: Some(camera), position_sigma_m: None, rotation_sigma_deg: None, depth_path: None, mask_path: None })
}
// #endregion 🔖️ColmapModels

// #region 🔖️ColmapText
fn colmap_cameras_text(text: &str) -> Result<HashMap<u32, ImportedCamera>, PoseFileError> {
    let mut cameras = HashMap::new();
    for (line, content) in data_lines(bounded(text, MAX_FILE_BYTES)?) {
        let mut tokens = content.split_ascii_whitespace();
        let id: u32 = parsed(tokens.next(), line)?;
        let label = tokens.next().ok_or(PoseFileError::Syntax { line })?;
        let (model, _, count) = ColmapModel::ALL.into_iter().find(|(_, name, _)| *name == label).ok_or(PoseFileError::Model { line })?;
        let width = parsed(tokens.next(), line)?;
        let height = parsed(tokens.next(), line)?;
        let mut params = [0.0; 12];
        for param in params.iter_mut().take(count) {
            *param = parsed(tokens.next(), line)?;
        }
        if tokens.next().is_some() {
            return Err(PoseFileError::Syntax { line });
        }
        let params = finite(params, line)?;
        insert_camera(&mut cameras, id, model.camera(width, height, &params, line)?, line)?;
    }
    Ok(cameras)
}

/// 📖️ Reads `cameras.txt` and `images.txt` of a [COLMAP model](https://colmap.github.io/format.html), converting the stored
/// world-to-camera `qvec`/`tvec` to camera centres and camera-to-world rotations. Poses keep file order.
pub fn colmap_poses_text(cameras: &str, images: &str) -> Result<Vec<ImportedPose>, PoseFileError> {
    let cameras = colmap_cameras_text(cameras)?;
    let mut lines = bounded(images, MAX_FILE_BYTES)?.lines().enumerate();
    let mut poses = Vec::new();
    let mut ids = HashSet::new();
    while let Some((index, raw)) = lines.next() {
        let (line, content) = (index + 1, raw.trim());
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        if poses.len() >= MAX_POSES {
            return Err(PoseFileError::TooMany { line, limit: MAX_POSES });
        }
        let mut rest = content;
        let mut head = [""; 9];
        for token in &mut head {
            let (first, tail) = rest.split_once(|c: char| c.is_ascii_whitespace()).ok_or(PoseFileError::Syntax { line })?;
            *token = first;
            rest = tail.trim_start();
        }
        let mut tokens = head.into_iter();
        let id: u32 = parsed(tokens.next(), line)?;
        let qvec = floats::<4>(&mut tokens, line)?;
        let tvec = floats::<3>(&mut tokens, line)?;
        let camera_id: u32 = parsed(tokens.next(), line)?;
        let camera = *cameras.get(&camera_id).ok_or(PoseFileError::UnknownCamera { line, id: camera_id })?;
        if !ids.insert(id) {
            return Err(PoseFileError::Duplicate { line });
        }
        poses.push(colmap_pose(rest, qvec, tvec, camera, line)?);
        if lines.next().is_some_and(|(_, observations)| observations.split_ascii_whitespace().count() % 3 != 0) {
            return Err(PoseFileError::Syntax { line: line + 1 });
        }
    }
    Ok(poses)
}

fn colmap_point_line(line: usize, content: &str) -> Result<ImportedPoint, PoseFileError> {
    let mut tokens = content.split_ascii_whitespace();
    let _: u64 = parsed(tokens.next(), line)?;
    let position = floats::<3>(&mut tokens, line)?;
    let mut color = [0_u8; 3];
    for channel in &mut color {
        *channel = parsed(tokens.next(), line)?;
    }
    let _: f64 = parsed(tokens.next(), line)?;
    Ok(ImportedPoint { position, color })
}

/// ☁️ Streams positions and colours of `points3D.txt`; the iterator ends after the first error.
pub fn colmap_points_text(text: &str) -> impl Iterator<Item = Result<ImportedPoint, PoseFileError>> + '_ {
    let (body, refusal) = match bounded(text, MAX_FILE_BYTES) {
        Ok(body) => (body, None),
        Err(error) => ("", Some(Err(error))),
    };
    let points = data_lines(body).enumerate().map(|(index, (line, content))| {
        if index >= MAX_POINTS {
            return Err(PoseFileError::TooMany { line, limit: MAX_POINTS });
        }
        colmap_point_line(line, content)
    });
    until_error(refusal.into_iter().chain(points))
}
// #endregion 🔖️ColmapText

// #region 🔖️ColmapBinary
struct Binary<'a> {
    bytes: &'a [u8],
    record: usize,
}

impl<'a> Binary<'a> {
    fn counted(bytes: &'a [u8], minimum_record: usize, limit: usize) -> Result<(Self, usize), PoseFileError> {
        if bytes.len() > MAX_FILE_BYTES {
            return Err(PoseFileError::TooLarge { limit: MAX_FILE_BYTES });
        }
        let mut reader = Self { bytes, record: 0 };
        let count = reader.u64()?;
        if count > limit as u64 {
            return Err(PoseFileError::TooMany { line: 0, limit });
        }
        if count > (reader.bytes.len() / minimum_record) as u64 {
            return Err(PoseFileError::Length { line: 0 });
        }
        Ok((reader, count as usize))
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], PoseFileError> {
        let (head, tail) = self.bytes.split_at_checked(count).ok_or(PoseFileError::Length { line: self.record })?;
        self.bytes = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], PoseFileError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, PoseFileError> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64, PoseFileError> {
        self.array().map(u64::from_le_bytes)
    }

    fn f64s<const N: usize>(&mut self) -> Result<[f64; N], PoseFileError> {
        let mut values = [0.0; N];
        for value in &mut values {
            *value = f64::from_le_bytes(self.array()?);
        }
        finite(values, self.record)
    }

    fn name(&mut self) -> Result<&'a str, PoseFileError> {
        let line = self.record;
        let end = self.bytes.iter().take(MAX_NAME_BYTES + 1).position(|byte| *byte == 0).ok_or(PoseFileError::Length { line })?;
        let raw = self.take(end + 1)?;
        std::str::from_utf8(&raw[..end]).map_err(|_| PoseFileError::Encoding { line })
    }

    fn skip_list(&mut self, stride: usize) -> Result<(), PoseFileError> {
        let count = self.u64()?;
        let length = usize::try_from(count).ok().and_then(|count| count.checked_mul(stride)).ok_or(PoseFileError::Length { line: self.record })?;
        self.take(length).map(|_| ())
    }

    fn end(&self) -> Result<(), PoseFileError> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(PoseFileError::Length { line: self.record })
        }
    }
}

fn colmap_cameras_binary(bytes: &[u8]) -> Result<HashMap<u32, ImportedCamera>, PoseFileError> {
    let (mut reader, count) = Binary::counted(bytes, 48, MAX_POSES)?;
    let mut cameras = HashMap::with_capacity(count);
    for record in 1..=count {
        reader.record = record;
        let id = reader.u32()?;
        let model_id = reader.u32()?;
        let (model, _, params_len) = *ColmapModel::ALL.get(model_id as usize).ok_or(PoseFileError::Model { line: record })?;
        let width = reader.u64()?;
        let height = reader.u64()?;
        let mut params = [0.0; 12];
        for param in params.iter_mut().take(params_len) {
            *param = reader.f64s::<1>()?[0];
        }
        insert_camera(&mut cameras, id, model.camera(width, height, &params, record)?, record)?;
    }
    reader.end()?;
    Ok(cameras)
}

/// 💾️ Reads `cameras.bin` and `images.bin`, the little-endian form of [`colmap_poses_text`].
pub fn colmap_poses_binary(cameras: &[u8], images: &[u8]) -> Result<Vec<ImportedPose>, PoseFileError> {
    let cameras = colmap_cameras_binary(cameras)?;
    let (mut reader, count) = Binary::counted(images, 73, MAX_POSES)?;
    let mut poses = Vec::with_capacity(count);
    let mut ids = HashSet::with_capacity(count);
    for record in 1..=count {
        reader.record = record;
        let id = reader.u32()?;
        let qvec = reader.f64s::<4>()?;
        let tvec = reader.f64s::<3>()?;
        let camera_id = reader.u32()?;
        let camera = *cameras.get(&camera_id).ok_or(PoseFileError::UnknownCamera { line: record, id: camera_id })?;
        let name = reader.name()?;
        reader.skip_list(24)?;
        if !ids.insert(id) {
            return Err(PoseFileError::Duplicate { line: record });
        }
        poses.push(colmap_pose(name, qvec, tvec, camera, record)?);
    }
    reader.end()?;
    Ok(poses)
}

fn colmap_point_record(reader: &mut Binary<'_>) -> Result<ImportedPoint, PoseFileError> {
    reader.u64()?;
    let position = reader.f64s::<3>()?;
    let color = reader.array::<3>()?;
    reader.take(8)?;
    reader.skip_list(8)?;
    Ok(ImportedPoint { position, color })
}

/// ✨️ Streams positions and colours of `points3D.bin`; the declared count is validated before the first item.
pub fn colmap_points_binary(bytes: &[u8]) -> Result<impl Iterator<Item = Result<ImportedPoint, PoseFileError>> + '_, PoseFileError> {
    let (mut reader, count) = Binary::counted(bytes, 51, MAX_POINTS)?;
    let mut record = 0;
    Ok(until_error(std::iter::from_fn(move || {
        record += 1;
        if record <= count {
            reader.record = record;
            return Some(colmap_point_record(&mut reader));
        }
        (record == count + 1).then(|| reader.end().err()).flatten().map(Err)
    })))
}
// #endregion 🔖️ColmapBinary

// #region 🔖️Transforms
fn line_at(text: &str, offset: usize) -> usize {
    1 + text.as_bytes().iter().take(offset).filter(|byte| **byte == b'\n').count()
}

fn json_error(text: &str, error: &JsonError) -> PoseFileError {
    let line = match error {
        JsonError::UnexpectedByte { offset, .. }
        | JsonError::ControlCharacterInString { offset, .. }
        | JsonError::DuplicateMember { offset, .. }
        | JsonError::InvalidNumber(offset)
        | JsonError::InvalidEscape(offset)
        | JsonError::InvalidUnicodeEscape(offset)
        | JsonError::UnpairedSurrogate(offset)
        | JsonError::TrailingData(offset) => line_at(text, *offset),
        JsonError::UnexpectedEof => line_at(text, text.len()),
        JsonError::Native(_) | JsonError::InvalidUtf8 | JsonError::MaxDepthExceeded(_) => 0,
    };
    PoseFileError::Json { line }
}

#[derive(Clone, Copy)]
struct Scope<'a> {
    top: &'a Value,
    frame: &'a Value,
    index: usize,
}

impl<'a> Scope<'a> {
    fn refuse(self, field: &'static str) -> PoseFileError {
        PoseFileError::Transforms { frame: Some(self.index), field }
    }

    fn get(self, key: &str) -> Option<&'a Value> {
        self.frame.get(key).or_else(|| self.top.get(key))
    }

    fn number(self, value: &Value, field: &'static str) -> Result<f64, PoseFileError> {
        value.as_f64().filter(|number| number.is_finite()).ok_or_else(|| self.refuse(field))
    }

    fn optional(self, key: &'static str) -> Result<Option<f64>, PoseFileError> {
        self.get(key).map(|value| self.number(value, key)).transpose()
    }

    fn focal(self, key: &'static str, angle: &'static str, extent: f64) -> Result<Option<f64>, PoseFileError> {
        for source in [self.frame, self.top] {
            if let Some(value) = source.get(key) {
                let focal = self.number(value, key)?;
                return if focal > 0.0 { Ok(Some(focal)) } else { Err(self.refuse(key)) };
            }
            if let Some(value) = source.get(angle) {
                let radians = self.number(value, angle)?;
                return if radians > 0.0 && radians < std::f64::consts::PI { Ok(Some(0.5 * extent / (0.5 * radians).tan())) } else { Err(self.refuse(angle)) };
            }
        }
        Ok(None)
    }

    fn extent(self, key: &'static str) -> Result<Option<u32>, PoseFileError> {
        match self.optional(key)? {
            None => Ok(None),
            Some(value) if (1.0..=MAX_DIMENSION as f64).contains(&value) && value.fract() == 0.0 => Ok(Some(value as u32)),
            Some(_) => Err(self.refuse(key)),
        }
    }

    fn camera(self) -> Result<Option<ImportedCamera>, PoseFileError> {
        let (Some(width), Some(height)) = (self.extent("w")?, self.extent("h")?) else { return Ok(None) };
        let Some(fx) = self.focal("fl_x", "camera_angle_x", f64::from(width))? else { return Ok(None) };
        let fy = self.focal("fl_y", "camera_angle_y", f64::from(height))?.unwrap_or(fx);
        let cx = self.optional("cx")?.unwrap_or(0.5 * f64::from(width));
        let cy = self.optional("cy")?.unwrap_or(0.5 * f64::from(height));
        let fisheye = match (self.get("is_fisheye"), self.get("camera_model")) {
            (Some(flag), _) => flag.as_bool().ok_or_else(|| self.refuse("is_fisheye"))?,
            (None, Some(model)) => model.as_str().ok_or_else(|| self.refuse("camera_model"))?.contains("FISHEYE"),
            (None, None) => false,
        };
        let [k1, k2, k3, k4, p1, p2] = [self.optional("k1")?, self.optional("k2")?, self.optional("k3")?, self.optional("k4")?, self.optional("p1")?, self.optional("p2")?];
        let distorted = [k1, k2, k3, k4, p1, p2].iter().any(Option::is_some);
        let [k1, k2, k3, k4, p1, p2] = [k1, k2, k3, k4, p1, p2].map(|k| k.unwrap_or(0.0));
        let (model, distortion) = if fisheye {
            if p1 != 0.0 || p2 != 0.0 {
                return Err(self.refuse("p1"));
            }
            (CameraModel::Fisheye, [k1, k2, k3, k4, 0.0])
        } else if k4 != 0.0 {
            return Err(self.refuse("k4"));
        } else if distorted {
            (CameraModel::BrownConrady, [k1, k2, k3, p1, p2])
        } else {
            (CameraModel::Pinhole, [0.0; 5])
        };
        Ok(Some(ImportedCamera { width, height, fx, fy, cx, cy, model, distortion }))
    }

    fn pose(self) -> Result<([f64; 3], [f64; 4]), PoseFileError> {
        let field = "transform_matrix";
        let rows = self.frame.get(field).and_then(Value::as_array).filter(|rows| rows.len() == 3 || rows.len() == 4).ok_or_else(|| self.refuse(field))?;
        let mut m = [[0.0; 4]; 3];
        for (out, row) in m.iter_mut().zip(rows) {
            let row = row.as_array().filter(|row| row.len() == 4).ok_or_else(|| self.refuse(field))?;
            for (cell, value) in out.iter_mut().zip(row) {
                *cell = self.number(value, field)?;
            }
        }
        let axes: [[f64; 3]; 3] = [[m[0][0], m[1][0], m[2][0]], [-m[0][1], -m[1][1], -m[2][1]], [-m[0][2], -m[1][2], -m[2][2]]];
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let orthonormal = (0..3).all(|i| (0..3).all(|j| (dot(axes[i], axes[j]) - f64::from(u8::from(i == j))).abs() <= ROTATION_TOLERANCE));
        let [x, y, z] = axes;
        let handedness = dot([x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]], z);
        if !orthonormal || handedness <= 0.0 {
            return Err(self.refuse(field));
        }
        Ok(([m[0][3], m[1][3], m[2][3]], canonical(Quatd::from_mat3d(&Mat3d::from_axes(x, y, z)))))
    }

    fn path(self, key: &'static str) -> Result<Option<String>, PoseFileError> {
        self.frame.get(key).map(|value| value.as_str().map(str::to_string).ok_or_else(|| self.refuse(key))).transpose()
    }
}

/// 🌐️ Reads a NeRF / [instant-ngp](https://github.com/NVlabs/instant-ngp) `transforms.json`. `transform_matrix` is
/// camera-to-world with OpenGL axes (x right, y up, z back) and is converted to OpenCV axes. Frame keys override top-level
/// keys. `name` is the base name of `file_path` as written, which may lack an extension. `camera` is `None` when the file
/// does not give image size and focal length. `cancelled` is polled while parsing and between frames.
pub fn transforms_poses(text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<ImportedPose>, PoseFileError> {
    let text = bounded(text, MAX_JSON_BYTES)?;
    let top = parse_observing(text, JsonMemberPolicy::Reject, cancelled).map_err(|error| if cancelled() { PoseFileError::Cancelled } else { json_error(text, &error) })?;
    let frames = top.get("frames").and_then(Value::as_array).ok_or(PoseFileError::Transforms { frame: None, field: "frames" })?;
    if frames.len() > MAX_POSES {
        return Err(PoseFileError::TooMany { line: 0, limit: MAX_POSES });
    }
    let mut poses = Vec::with_capacity(frames.len());
    for (index, frame) in frames.iter().enumerate() {
        if cancelled() {
            return Err(PoseFileError::Cancelled);
        }
        let scope = Scope { top: &top, frame, index };
        let path = scope.path("file_path")?.ok_or_else(|| scope.refuse("file_path"))?;
        let name = frame_name(&path, 0).map_err(|_| scope.refuse("file_path"))?;
        let (position, rotation_wxyz) = scope.pose()?;
        poses.push(ImportedPose { name, position, rotation_wxyz, camera: scope.camera()?, position_sigma_m: None, rotation_sigma_deg: None, depth_path: scope.path("depth_file_path")?, mask_path: scope.path("mask_path")? });
    }
    Ok(poses)
}

fn member(members: &mut Vec<(String, Value)>, key: &str, value: impl Into<Value>) {
    members.push((key.to_string(), value.into()));
}

fn camera_members(members: &mut Vec<(String, Value)>, camera: &ImportedCamera) {
    member(members, "w", camera.width);
    member(members, "h", camera.height);
    for (key, value) in [("fl_x", camera.fx), ("fl_y", camera.fy), ("cx", camera.cx), ("cy", camera.cy)] {
        member(members, key, value);
    }
    let d = camera.distortion;
    match camera.model {
        CameraModel::Pinhole => {}
        CameraModel::BrownConrady => {
            for (key, value) in ["k1", "k2", "k3", "p1", "p2"].into_iter().zip(d) {
                member(members, key, value);
            }
        }
        CameraModel::Fisheye => {
            member(members, "is_fisheye", true);
            for (key, value) in ["k1", "k2", "k3", "k4"].into_iter().zip(d) {
                member(members, key, value);
            }
        }
    }
}

fn writable(pose: &ImportedPose, index: usize) -> Result<Quatd, PoseFileError> {
    let refusal = PoseFileError::Unrepresentable { index };
    let numbers_finite = pose.position.iter().all(|v| v.is_finite()) && pose.camera.is_none_or(|c| [c.fx, c.fy, c.cx, c.cy].iter().chain(&c.distortion).all(|v| v.is_finite()) && (c.model != CameraModel::Pinhole || c.distortion == [0.0; 5]));
    if !numbers_finite || pose.name.is_empty() || pose.name != base_name(&pose.name) {
        return Err(refusal);
    }
    unit(pose.rotation_wxyz, 0).map_err(|_| refusal)
}

/// 📝️ Writes `transforms.json`, the inverse of [`transforms_poses`]. Intrinsics shared by all frames are written once at
/// the top level. The format has no place for the sigma fields, which are not written.
pub fn write_transforms_json(poses: &[ImportedPose]) -> Result<String, PoseFileError> {
    let shared = poses.first().and_then(|first| first.camera).filter(|camera| poses.iter().all(|pose| pose.camera == Some(*camera)));
    let mut frames = Vec::with_capacity(poses.len());
    for (index, pose) in poses.iter().enumerate() {
        let m = writable(pose, index)?.to_mat3d().cols;
        let mut rows: Vec<Value> = (0..3).map(|r| array([m[0][r], 0.0 - m[1][r], 0.0 - m[2][r], pose.position[r]].map(Value::from))).collect();
        rows.push(array([0.0, 0.0, 0.0, 1.0].map(Value::from)));
        let mut members = Vec::new();
        member(&mut members, "file_path", pose.name.as_str());
        member(&mut members, "transform_matrix", rows);
        if let (None, Some(camera)) = (shared, pose.camera) {
            camera_members(&mut members, &camera);
        }
        for (key, path) in [("depth_file_path", &pose.depth_path), ("mask_path", &pose.mask_path)] {
            if let Some(path) = path {
                member(&mut members, key, path.as_str());
            }
        }
        frames.push(object(members));
    }
    let mut top = Vec::new();
    if let Some(camera) = shared {
        camera_members(&mut top, &camera);
    }
    member(&mut top, "frames", frames);
    Ok(to_string_pretty(&object(top)))
}
// #endregion 🔖️Transforms

// #region 🔖️ColmapWriter
/// 📚️ The three files of a COLMAP text model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColmapText {
    pub cameras: String,
    pub images: String,
    pub points3d: String,
}

fn colmap_camera_line(camera: &ImportedCamera) -> String {
    let ImportedCamera { width, height, fx, fy, cx, cy, model, distortion: d } = *camera;
    let (label, extra): (&str, Vec<f64>) = match model {
        CameraModel::Pinhole => ("PINHOLE", Vec::new()),
        CameraModel::BrownConrady if d[2] == 0.0 => ("OPENCV", vec![d[0], d[1], d[3], d[4]]),
        CameraModel::BrownConrady => ("FULL_OPENCV", vec![d[0], d[1], d[3], d[4], d[2], 0.0, 0.0, 0.0]),
        CameraModel::Fisheye => ("OPENCV_FISHEYE", d[..4].to_vec()),
    };
    let mut line = format!("{label} {width} {height} {fx} {fy} {cx} {cy}");
    for value in extra {
        let _ = write!(line, " {value}");
    }
    line
}

/// 🖨️ Writes `cameras.txt`, `images.txt` and `points3D.txt`, the inverse of [`colmap_poses_text`] and
/// [`colmap_points_text`]. Every pose needs a camera; equal cameras are written once. Images carry no observations and
/// points no track or error. The format has no place for sigma, depth or mask fields, which are not written.
pub fn write_colmap_text(poses: &[ImportedPose], points: &[ImportedPoint]) -> Result<ColmapText, PoseFileError> {
    let mut cameras = String::from("# CAMERA_ID MODEL WIDTH HEIGHT PARAMS[]\n");
    let mut images = String::from("# IMAGE_ID QW QX QY QZ TX TY TZ CAMERA_ID NAME\n# POINTS2D[] as (X Y POINT3D_ID)\n");
    let mut points3d = String::from("# POINT3D_ID X Y Z R G B ERROR TRACK[]\n");
    let mut ids: HashMap<String, usize> = HashMap::new();
    for (index, pose) in poses.iter().enumerate() {
        let camera_to_world = writable(pose, index)?;
        let camera = pose.camera.ok_or(PoseFileError::Unrepresentable { index })?;
        if pose.name.trim() != pose.name || pose.name.contains(['\n', '\r']) {
            return Err(PoseFileError::Unrepresentable { index });
        }
        let next = ids.len() + 1;
        let line = colmap_camera_line(&camera);
        let camera_id = *ids.entry(line).or_insert_with_key(|line| {
            let _ = writeln!(cameras, "{next} {line}");
            next
        });
        let world_to_camera = camera_to_world.conjugate();
        let [w, x, y, z] = canonical(world_to_camera);
        let [tx, ty, tz] = world_to_camera.rotate(pose.position).map(|v| 0.0 - v);
        let _ = writeln!(images, "{} {w} {x} {y} {z} {tx} {ty} {tz} {camera_id} {}\n", index + 1, pose.name);
    }
    for (index, point) in points.iter().enumerate() {
        let [x, y, z] = point.position;
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            return Err(PoseFileError::Unrepresentable { index });
        }
        let [r, g, b] = point.color;
        let _ = writeln!(points3d, "{} {x} {y} {z} {r} {g} {b} 0", index + 1);
    }
    Ok(ColmapText { cameras, images, points3d })
}
// #endregion 🔖️ColmapWriter

// #region 🔖️Csv
const CSV_COLUMNS: [&str; 11] = ["name", "x", "y", "z", "qw", "qx", "qy", "qz", "yaw", "pitch", "roll"];
const CSV_SIGMAS: [&str; 2] = ["position_sigma_m", "rotation_sigma_deg"];

fn csv_fields(row: &str, delimiter: char) -> Option<Vec<String>> {
    let mut fields = vec![String::new()];
    let mut quoted = false;
    let mut chars = row.chars().peekable();
    while let Some(c) = chars.next() {
        let field = fields.last_mut()?;
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => field.extend(chars.next()),
            '"' if quoted => quoted = false,
            '"' if field.trim().is_empty() => {
                field.clear();
                quoted = true;
            }
            c if c == delimiter && !quoted => {
                if fields.len() >= CSV_COLUMNS.len() + CSV_SIGMAS.len() {
                    return None;
                }
                fields.push(String::new());
            }
            c => field.push(c),
        }
    }
    (!quoted).then(|| fields.into_iter().map(|field| field.trim().to_string()).collect())
}

/// 🧭️ Camera-to-world rotation of `yaw`, `pitch`, `roll` in degrees over a z-up world: at zero the camera looks along
/// world +X with an upright image; `yaw` turns counter-clockwise about world +Z seen from above, then positive `pitch`
/// looks up, then positive `roll` lowers the right side of the camera.
pub fn rotation_from_yaw_pitch_roll(yaw_deg: f64, pitch_deg: f64, roll_deg: f64) -> [f64; 4] {
    let turn = |axis: usize, degrees: f64| {
        let (sine, cosine) = (0.5 * degrees.to_radians()).sin_cos();
        let mut parts = [cosine, 0.0, 0.0, 0.0];
        parts[axis] = sine;
        quat(parts)
    };
    let level = Quatd::from_mat3d(&Mat3d::from_axes([0.0, -1.0, 0.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]));
    canonical(turn(3, yaw_deg).mul(turn(2, -pitch_deg)).mul(turn(1, roll_deg)).mul(level))
}

/// 🧮️ Reads a pose CSV. The header names `name,x,y,z` and either `qw,qx,qy,qz` or `yaw,pitch,roll`
/// (see [`rotation_from_yaw_pitch_roll`]), optionally `position_sigma_m` and `rotation_sigma_deg`, in any order.
/// Rotations and positions are **camera-to-world** (position is the camera centre). The delimiter is `;` if the header
/// contains one, which also permits decimal commas, else `,`.
pub fn csv_poses(text: &str) -> Result<Vec<ImportedPose>, PoseFileError> {
    let text = bounded(text, MAX_FILE_BYTES)?;
    let mut lines = data_lines(text);
    let (header_line, header) = lines.next().ok_or(PoseFileError::Header { line: 0 })?;
    let delimiter = if header.contains(';') { ';' } else { ',' };
    let refusal = PoseFileError::Header { line: header_line };
    let columns: Vec<String> = csv_fields(header, delimiter).ok_or(refusal)?.iter().map(|column| column.to_ascii_lowercase()).collect();
    let known = |column: &str| CSV_COLUMNS.contains(&column) || CSV_SIGMAS.contains(&column);
    if columns.iter().enumerate().any(|(i, column)| !known(column) || columns[..i].contains(column)) {
        return Err(refusal);
    }
    let at = |name: &str| columns.iter().position(|column| column == name);
    let base = [at("name"), at("x"), at("y"), at("z")];
    let quaternion = [at("qw"), at("qx"), at("qy"), at("qz")];
    let euler = [at("yaw"), at("pitch"), at("roll")];
    let use_quaternion = quaternion.iter().all(Option::is_some) && euler.iter().all(Option::is_none);
    let use_euler = euler.iter().all(Option::is_some) && quaternion.iter().all(Option::is_none);
    let [Some(name_at), Some(x_at), Some(y_at), Some(z_at)] = base else { return Err(refusal) };
    if !(use_quaternion || use_euler) {
        return Err(refusal);
    }
    let rotation: Vec<usize> = if use_quaternion { quaternion.into_iter().flatten().collect() } else { euler.into_iter().flatten().collect() };
    let sigmas = CSV_SIGMAS.map(at);
    let mut poses = Vec::new();
    for (line, content) in lines {
        if poses.len() >= MAX_POSES {
            return Err(PoseFileError::TooMany { line, limit: MAX_POSES });
        }
        let fields = csv_fields(content, delimiter).filter(|fields| fields.len() == columns.len()).ok_or(PoseFileError::Syntax { line })?;
        let number = |index: usize| {
            let field = &fields[index];
            let value: Result<f64, _> = if delimiter == ';' { field.replace(',', ".").parse() } else { field.parse() };
            value.ok().filter(|value| value.is_finite()).ok_or(PoseFileError::Number { line })
        };
        let sigma = |index: Option<usize>| match index {
            Some(index) if !fields[index].is_empty() => number(index).and_then(|value| if value >= 0.0 { Ok(Some(value)) } else { Err(PoseFileError::Number { line }) }),
            _ => Ok(None),
        };
        let mut angles = [0.0; 4];
        for (angle, &index) in angles.iter_mut().zip(&rotation) {
            *angle = number(index)?;
        }
        let rotation_wxyz = if use_quaternion { canonical(unit(angles, line)?) } else { rotation_from_yaw_pitch_roll(angles[0], angles[1], angles[2]) };
        poses.push(ImportedPose {
            name: frame_name(&fields[name_at], line)?,
            position: [number(x_at)?, number(y_at)?, number(z_at)?],
            rotation_wxyz,
            camera: None,
            position_sigma_m: sigma(sigmas[0])?,
            rotation_sigma_deg: sigma(sigmas[1])?,
            depth_path: None,
            mask_path: None,
        });
    }
    Ok(poses)
}
// #endregion 🔖️Csv

// #region 🔖️Identify
/// 🕵️ Identifies a pose file from its name and first bytes (a few KiB suffice). COLMAP files are recognised by their
/// fixed names, `transforms.json` and pose CSV also by content.
pub fn identify_pose_file(name: &str, head: &[u8]) -> Option<PoseFileFormat> {
    use PoseFileFormat::{ColmapCamerasBinary, ColmapCamerasText, ColmapImagesBinary, ColmapImagesText, ColmapPointsBinary, ColmapPointsText, PoseCsv, TransformsJson};
    let name = base_name(name).to_ascii_lowercase();
    let text = String::from_utf8_lossy(head);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let textual = !head.contains(&0);
    let binary = head.len() >= 8;
    match name.as_str() {
        "cameras.txt" => textual.then_some(ColmapCamerasText),
        "images.txt" => textual.then_some(ColmapImagesText),
        "points3d.txt" => textual.then_some(ColmapPointsText),
        "cameras.bin" => binary.then_some(ColmapCamerasBinary),
        "images.bin" => binary.then_some(ColmapImagesBinary),
        "points3d.bin" => binary.then_some(ColmapPointsBinary),
        _ if name.ends_with(".json") => {
            let marked = name.starts_with("transforms") || ["\"transform_matrix\"", "\"camera_angle_x\"", "\"fl_x\"", "\"frames\""].iter().any(|key| text.contains(key));
            (textual && text.trim_start().starts_with('{') && marked).then_some(TransformsJson)
        }
        _ if name.ends_with(".csv") || name.ends_with(".txt") => {
            let (_, header) = data_lines(text).next()?;
            let columns = csv_fields(header, if header.contains(';') { ';' } else { ',' })?;
            (textual && ["name", "x", "y", "z"].iter().all(|wanted| columns.iter().any(|column| column.eq_ignore_ascii_case(wanted)))).then_some(PoseCsv)
        }
        _ => None,
    }
}
// #endregion 🔖️Identify

// #region 🔖️Tests
#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🗂️pose-files/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

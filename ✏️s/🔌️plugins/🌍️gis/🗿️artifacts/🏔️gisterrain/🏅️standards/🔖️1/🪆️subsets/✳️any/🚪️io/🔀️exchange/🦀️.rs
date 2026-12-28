//! 🔀️ Terrain surfaces in and out of mesh files. A file holds true elevations in local metres (x east, y north, z up; glTF y up) around the grid centre and no
//! coordinate reference system; import samples the file's triangles or points into the elevation grid.

use crate::schema::snapshot::{ElevationSource, GisTerrainSnapshot, ELEVATION_MAX_SIDE, ELEVATION_MIN_SIDE};
use super::binary::{geotiff, png_heightmap};
use semio_framework_surface::terrain::{missing_samples::MissingSamples, projection};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioPrimitive, SemioTopology};

/// 📏️ The largest mesh file a picker or a drop hands over.
pub const MESH_FILE_MAXIMUM_BYTES: u32 = 4 * 1024 * 1024;
/// 📎️ The extensions a picker or a drop may hand to the mesh import.
pub const IMPORT_EXTENSIONS: [&str; 10] = [".gltf", ".glb", ".obj", ".stl", ".ply", ".las", ".dwg", ".dxf", ".json", ".txt"];
/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 13] = ["gltf", "glb", "obj", "stl", "ply", "las", "dwg", "dxf", "png", "heightmap-png", "geotiff", "json", "txt"];
/// 🧲️ Bounds that differ by less than this many degrees are the current grid's own.
const BOUNDS_SNAP_DEGREES: f64 = 1e-6;
/// 🗺️ A mesh centred further from its origin than this holds projected coordinates.
const LOCAL_LIMIT_METRES: f64 = 100_000.0;

/// 🔔️ What a file cannot hold, or what an import had to decide.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    ExaggerationNotApplied(f64),
    NoReferenceSystem { longitude: f64, latitude: f64 },
    OverlaysOmitted,
    PlacedOnCurrentGrid,
    PlacedAtZero,
    Recentred,
    Resampled { columns: usize, rows: usize },
    Overhangs(usize),
    Gaps(usize),
    Appearance,
    Skipped { kind: String, count: usize },
    Reprojected { system: String },
    HeightRange { lowest: f64, highest: f64 },
}

impl Notice {
    /// 🗣️ The notice in German or else English.
    pub fn text(&self, german: bool) -> String {
        let pick = |en: String, de: String| if german { de } else { en };
        match self {
            Self::ExaggerationNotApplied(factor) => pick(format!("Heights are true metres; the vertical exaggeration {factor} is not written."), format!("Die Höhen sind echte Meter; die Überhöhung {factor} wird nicht geschrieben.")),
            Self::NoReferenceSystem { longitude, latitude } => pick(format!("The file holds local metres around {latitude}°N {longitude}°E; no coordinate reference system is written."), format!("Die Datei enthält lokale Meter um {latitude}° N, {longitude}° O; es wird kein Koordinatenreferenzsystem geschrieben.")),
            Self::OverlaysOmitted => pick("Map overlays are not part of this file; export them as GeoJSON.".into(), "Kartenüberlagerungen sind nicht Teil dieser Datei; exportiere sie als GeoJSON.".into()),
            Self::PlacedOnCurrentGrid => pick("No coordinate reference system was read; the surface is placed around the centre of the current grid.".into(), "Es wurde kein Koordinatenreferenzsystem gelesen; die Oberfläche liegt um die Mitte des aktuellen Rasters.".into()),
            Self::PlacedAtZero => pick("No coordinate reference system was read; the surface is placed around 0°N 0°E.".into(), "Es wurde kein Koordinatenreferenzsystem gelesen; die Oberfläche liegt um 0° N, 0° O.".into()),
            Self::Recentred => pick("The coordinates look projected; the surface was moved to the grid origin.".into(), "Die Koordinaten wirken projiziert; die Oberfläche wurde auf den Rasterursprung verschoben.".into()),
            Self::Resampled { columns, rows } => pick(format!("The surface was resampled to a grid of {columns} × {rows} points."), format!("Die Oberfläche wurde auf ein Raster mit {columns} × {rows} Punkten neu abgetastet.")),
            Self::Overhangs(count) => pick(format!("{count} grid points had several heights; the highest was kept."), format!("{count} Rasterpunkte hatten mehrere Höhen; die höchste wurde übernommen.")),
            Self::Gaps(count) => pick(format!("{count} grid points are not covered by the surface and are marked missing."), format!("{count} Rasterpunkte werden von der Oberfläche nicht bedeckt und sind als fehlend markiert.")),
            Self::Appearance => pick("Colours, materials and textures were not imported.".into(), "Farben, Materialien und Texturen wurden nicht importiert.".into()),
            Self::Skipped { kind, count } => pick(format!("{count} {kind} elements carry no surface and were skipped."), format!("{count} {kind}-Elemente haben keine Fläche und wurden übersprungen.")),
            Self::Reprojected { system } => pick(format!("The grid was converted from {system} to longitude and latitude."), format!("Das Raster wurde von {system} in Längen- und Breitengrade umgerechnet.")),
            Self::HeightRange { lowest, highest } => pick(format!("Black is {lowest} m and white is {highest} m."), format!("Schwarz steht für {lowest} m und Weiß für {highest} m.")),
        }
    }
}

/// ⚠️ Why a file could not be exchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExchangeError {
    Format(String),
    Unreadable(String),
    NoElevation(String),
    NoSurface,
    Degenerate,
    Extent,
    Heights,
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(format) => write!(formatter, "unsupported terrain file format {format:?}"),
            Self::Unreadable(detail) | Self::NoElevation(detail) => formatter.write_str(detail),
            Self::NoSurface => formatter.write_str("the file holds no surface or points"),
            Self::Degenerate => formatter.write_str("the surface has no horizontal extent"),
            Self::Extent => formatter.write_str("the surface does not fit into WGS84 longitude and latitude"),
            Self::Heights => formatter.write_str("a height is not finite or exceeds the millimetre range"),
        }
    }
}

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<Notice>,
}

/// 🏔️ The terrain surface in true metres, as mesh formats carry it.
pub fn export_surface(snapshot: &GisTerrainSnapshot) -> Result<SemioMeshSnapshot, ExchangeError> {
    let true_heights = GisTerrainSnapshot { exaggeration: 1.0, ..snapshot.clone() };
    crate::gis_terrain_mesh_from_snapshot(&true_heights).map_err(|error| ExchangeError::NoElevation(error.to_string()))
}

fn unreadable(error: impl std::fmt::Display) -> ExchangeError {
    ExchangeError::Unreadable(error.to_string())
}

fn encode(mesh: &SemioMeshSnapshot, format: SemioMeshFormat) -> Result<Vec<u8>, ExchangeError> {
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(mesh, format).map_err(unreadable)
}

fn y_up(mut mesh: SemioMeshSnapshot) -> SemioMeshSnapshot {
    for primitive in mesh.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives) {
        for point in primitive.positions.iter_mut().chain(&mut primitive.normals) {
            (point.y, point.z) = (point.z, -point.y);
        }
    }
    mesh
}

/// 📦️ The bytes of the terrain in one mesh or picture format.
pub fn export_bytes(snapshot: &GisTerrainSnapshot, format: &str) -> Result<Vec<u8>, ExchangeError> {
    let semio = match format {
        "gltf" | "glb" => SemioMeshFormat::Gltf,
        "obj" => SemioMeshFormat::Obj,
        "stl" => SemioMeshFormat::Stl,
        "ply" => SemioMeshFormat::Ply,
        "las" => SemioMeshFormat::Las,
        "dwg" => SemioMeshFormat::Dwg,
        "dxf" => SemioMeshFormat::Dxf,
        "png" => return encode(&crate::gis_terrain_mesh_from_snapshot(snapshot).map_err(|error| ExchangeError::NoElevation(error.to_string()))?, SemioMeshFormat::Png),
        other => return Err(ExchangeError::Format(other.into())),
    };
    let surface = export_surface(snapshot)?;
    match format {
        "gltf" => encode(&y_up(surface), semio),
        "glb" => {
            let mut document = parse_gltf_document(&encode(&y_up(surface), semio)?).map_err(unreadable)?;
            document.document.buffers.iter_mut().for_each(|buffer| buffer.uri = None);
            encode_glb(&document).map_err(unreadable)
        }
        _ => encode(&surface, semio),
    }
}

/// 🔕️ What `format` cannot hold of this terrain.
pub fn export_notices(snapshot: &GisTerrainSnapshot, format: &str) -> Vec<Notice> {
    let mut notices = Vec::new();
    if matches!(format, "json" | "txt") {
        return notices;
    }
    if format == "heightmap-png" {
        if let Some(Ok((_, _, [lowest, highest]))) = snapshot.elevation_source.as_ref().map(png_heightmap::greys) {
            notices.push(Notice::HeightRange { lowest, highest });
        }
    }
    if !matches!(format, "png" | "heightmap-png" | "geotiff") {
        if snapshot.exaggeration != 1.0 {
            notices.push(Notice::ExaggerationNotApplied(snapshot.exaggeration));
        }
        if let Some(source) = &snapshot.elevation_source {
            let [west, south, east, north] = source.bounds;
            notices.push(Notice::NoReferenceSystem { longitude: west.midpoint(east), latitude: south.midpoint(north) });
        }
    }
    if snapshot.imported_map.is_some() {
        notices.push(Notice::OverlaysOmitted);
    }
    notices
}

fn elevation(snapshot: &GisTerrainSnapshot) -> Result<&ElevationSource, ExchangeError> {
    snapshot.elevation_source.as_ref().ok_or_else(|| ExchangeError::NoElevation("no authored elevation source".into()))
}

fn raster(error: super::elevation_raster::Error) -> ExchangeError {
    ExchangeError::NoElevation(format!("{error:?}"))
}

/// 📤️ One downloadable file in `format`.
pub fn export_file(snapshot: &GisTerrainSnapshot, format: &str) -> Result<ExportedFile, ExchangeError> {
    let document = |error: semio_framework_diagnostic::TextError| ExchangeError::Unreadable(error.to_string());
    let (mime, bytes) = match format {
        "gltf" => ("model/gltf+json", export_bytes(snapshot, format)?),
        "glb" => ("model/gltf-binary", export_bytes(snapshot, format)?),
        "obj" => ("model/obj", export_bytes(snapshot, format)?),
        "stl" => ("model/stl", export_bytes(snapshot, format)?),
        "ply" => ("application/x-ply", export_bytes(snapshot, format)?),
        "las" => ("application/vnd.las", export_bytes(snapshot, format)?),
        "dwg" => ("application/acad", export_bytes(snapshot, format)?),
        "dxf" => ("image/vnd.dxf", export_bytes(snapshot, format)?),
        "png" => ("image/png", export_bytes(snapshot, format)?),
        "json" => ("application/json", crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(snapshot).map_err(document)?),
        "txt" => ("text/plain", crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(snapshot).map_err(document)?),
        "heightmap-png" => {
            let source = elevation(snapshot)?;
            let ([columns, rows], greys, _) = png_heightmap::greys(source).map_err(raster)?;
            let picture = semio_framework_pixels::encode_png_gray16(columns as u32, rows as u32, &greys).map_err(unreadable)?;
            ("image/png", semio_framework_pixels::with_png_text(&picture, png_heightmap::BOUNDS_KEYWORD, &png_heightmap::bounds_text(source.bounds)).map_err(unreadable)?)
        }
        "geotiff" => ("image/tiff", geotiff::encode(elevation(snapshot)?).map_err(raster)?),
        other => return Err(ExchangeError::Format(other.into())),
    };
    let name = match format {
        "heightmap-png" => "terrain-heightmap.png".into(),
        "geotiff" => "terrain.tif".into(),
        _ => format!("terrain.{format}"),
    };
    Ok(ExportedFile { name, mime, bytes, notices: export_notices(snapshot, format) })
}

/// 🧊️ The triangles, or else the points, of a decoded file in local metres with z up.
#[derive(Debug, Default)]
pub struct Surface {
    points: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
}

impl Surface {
    fn add(&mut self, primitive: &SemioPrimitive, place: &impl Fn([f64; 3]) -> [f64; 3], lines: &mut usize) {
        if matches!(primitive.topology, SemioTopology::Lines | SemioTopology::LineStrip) {
            *lines += 1;
            return;
        }
        let base = self.points.len() as u32;
        self.points.extend(primitive.positions.iter().map(|point| place([point.x, point.y, point.z])));
        if primitive.topology == SemioTopology::Points {
            return;
        }
        let corners: Vec<u32> = if primitive.indices.is_empty() { (0..primitive.positions.len() as u32).collect() } else { primitive.indices.clone() };
        let count = primitive.positions.len() as u32;
        let triangles: Box<dyn Iterator<Item = [u32; 3]> + '_> = match primitive.topology {
            SemioTopology::TriangleStrip => Box::new(corners.windows(3).map(|w| [w[0], w[1], w[2]])),
            SemioTopology::TriangleFan => Box::new(corners.get(1..).unwrap_or_default().windows(2).map(|w| [corners[0], w[0], w[1]])),
            _ => Box::new(corners.chunks_exact(3).map(|w| [w[0], w[1], w[2]])),
        };
        self.triangles.extend(triangles.filter(|triangle| triangle.iter().all(|&corner| corner < count)).map(|triangle| triangle.map(|corner| corner + base)));
    }
}

/// 🚚️ The metres a local extent has to move to lie around its origin: its centre when the coordinates look projected.
pub fn recentre(low: [f64; 2], high: [f64; 2], notices: &mut Vec<Notice>) -> [f64; 2] {
    let centre = [low[0].midpoint(high[0]), low[1].midpoint(high[1])];
    if centre.iter().any(|value| value.abs() > LOCAL_LIMIT_METRES) {
        notices.push(Notice::Recentred);
        centre
    } else {
        [0.0; 2]
    }
}

/// 🧭️ The WGS84 bounds of a local metre extent without a known reference system, around the current grid centre or else
/// 0°N 0°E.
pub fn place_on_current(low: [f64; 2], high: [f64; 2], current: &GisTerrainSnapshot, notices: &mut Vec<Notice>) -> Result<[f64; 4], ExchangeError> {
    let existing = current.elevation_source.as_ref().map(|source| source.bounds);
    let origin = existing.map_or([0.0, 0.0], |[west, south, east, north]| [west.midpoint(east), south.midpoint(north)]);
    notices.push(if existing.is_some() { Notice::PlacedOnCurrentGrid } else { Notice::PlacedAtZero });
    let (west, south) = projection::local_meters_to_lonlat(low[0], low[1], origin[0], origin[1]);
    let (east, north) = projection::local_meters_to_lonlat(high[0], high[1], origin[0], origin[1]);
    let mut bounds = [west, south, east, north];
    if let Some(existing) = existing.filter(|existing| existing.iter().zip(bounds).all(|(a, b)| (a - b).abs() < BOUNDS_SNAP_DEGREES)) {
        bounds = existing;
    }
    let [west, south, east, north] = bounds;
    if !((-180.0..east).contains(&west) && east <= 180.0 && (-90.0..north).contains(&south) && north <= 90.0) {
        return Err(ExchangeError::Extent);
    }
    Ok(bounds)
}

/// 📐️ The samples per axis of a resampled lattice: `long` on the longer side of `extent`, the shorter one in proportion.
pub fn lattice_sides(long: usize, extent: [f64; 2]) -> [usize; 2] {
    let long = long.clamp(ELEVATION_MIN_SIDE, ELEVATION_MAX_SIDE);
    let longest = extent[0].max(extent[1]);
    extent.map(|side| (((long - 1) as f64 * side / longest).round() as usize + 1).clamp(ELEVATION_MIN_SIDE, ELEVATION_MAX_SIDE))
}

type Matrix = [f64; 16];

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|index| (0..4).map(|k| a[k * 4 + index % 4] * b[index / 4 * 4 + k]).sum())
}

fn node_matrix(node: &semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfNode) -> Matrix {
    if let Some(matrix) = node.matrix {
        return matrix;
    }
    let [x, y, z, w] = node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let [sx, sy, sz] = node.scale.unwrap_or([1.0; 3]);
    let [tx, ty, tz] = node.translation.unwrap_or([0.0; 3]);
    [
        (1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y + z * w) * sx, 2.0 * (x * z - y * w) * sx, 0.0,
        2.0 * (x * y - z * w) * sy, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z + x * w) * sy, 0.0,
        2.0 * (x * z + y * w) * sz, 2.0 * (y * z - x * w) * sz, (1.0 - 2.0 * (x * x + y * y)) * sz, 0.0,
        tx, ty, tz, 1.0,
    ]
}

/// 🌳️ Every mesh instance of the default scene with its world matrix; meshes without a node stay where they are.
fn mesh_instances(document: &GltfDocument) -> Vec<(usize, Matrix)> {
    let identity: Matrix = std::array::from_fn(|index| if index % 5 == 0 { 1.0 } else { 0.0 });
    let roots: Vec<usize> = match document.scenes.get(document.scene.unwrap_or(0)) {
        Some(scene) => scene.nodes.clone(),
        None => (0..document.nodes.len()).filter(|index| !document.nodes.iter().any(|node| node.children.contains(index))).collect(),
    };
    let mut pending: Vec<(usize, Matrix)> = roots.into_iter().rev().map(|node| (node, identity)).collect();
    let mut instances = Vec::new();
    let mut visited = vec![false; document.nodes.len()];
    while let Some((index, parent)) = pending.pop() {
        let Some(node) = document.nodes.get(index) else { continue };
        if std::mem::replace(&mut visited[index], true) {
            continue;
        }
        let world = multiply(&parent, &node_matrix(node));
        instances.extend(node.mesh.map(|mesh| (mesh, world)));
        pending.extend(node.children.iter().rev().map(|&child| (child, world)));
    }
    if document.nodes.iter().all(|node| node.mesh.is_none()) {
        instances = (0..document.meshes.len()).map(|mesh| (mesh, identity)).collect();
    }
    instances
}

/// 📥️ Reads the surface of one mesh file through the shared stdio codecs.
pub fn decode_surface(format: &str, bytes: &[u8]) -> Result<(Surface, Vec<Notice>), ExchangeError> {
    let semio = match format {
        "gltf" | "glb" => SemioMeshFormat::Gltf,
        "obj" => SemioMeshFormat::Obj,
        "stl" => SemioMeshFormat::Stl,
        "ply" => SemioMeshFormat::Ply,
        "las" => SemioMeshFormat::Las,
        "dwg" => SemioMeshFormat::Dwg,
        "dxf" => SemioMeshFormat::Dxf,
        other => return Err(ExchangeError::Format(other.into())),
    };
    if bytes.is_empty() {
        return Err(ExchangeError::Unreadable("the file is empty".into()));
    }
    let mesh = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, semio).map_err(unreadable)?;
    let mut notices = Vec::new();
    let mut surface = Surface::default();
    let mut lines = 0;
    if semio == SemioMeshFormat::Gltf {
        let file = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes) }.map_err(unreadable)?;
        let local = semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf::local(&file).map_err(|error| ExchangeError::Unreadable(error.to_string()))?;
        for (index, m) in mesh_instances(&file.document) {
            let place = |[x, y, z]: [f64; 3]| {
                let [x, y, z]: [f64; 3] = std::array::from_fn(|row| m[row] * x + m[4 + row] * y + m[8 + row] * z + m[12 + row]);
                [x, -z, y]
            };
            for primitive in local.meshes.get(index).into_iter().flat_map(|mesh| &mesh.primitives) {
                surface.add(primitive, &place, &mut lines);
            }
        }
    } else {
        for primitive in mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
            surface.add(primitive, &|point| point, &mut lines);
        }
    }
    if lines > 0 {
        notices.push(Notice::Skipped { kind: "line".into(), count: lines });
    }
    if !mesh.materials.is_empty() || !mesh.textures.is_empty() || mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).any(|primitive| !primitive.colors.is_empty()) {
        notices.push(Notice::Appearance);
    }
    if semio == SemioMeshFormat::Dxf {
        let text = std::str::from_utf8(bytes).map_err(unreadable)?;
        let drawing = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text).map_err(unreadable)?;
        notices.extend(semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::dxf_skipped_entities(&drawing).into_iter().map(|(kind, count)| Notice::Skipped { kind, count }));
    }
    if surface.points.is_empty() {
        return Err(ExchangeError::NoSurface);
    }
    Ok((surface, notices))
}

/// 📐️ The sample count and spacing of an axis whose coordinates already lie on a regular lattice.
fn lattice(values: impl Iterator<Item = f64>, low: f64, extent: f64) -> Option<usize> {
    let mut sorted: Vec<f64> = values.collect();
    sorted.sort_by(f64::total_cmp);
    let tolerance = (extent * 1e-5).max(1e-3);
    sorted.dedup_by(|next, previous| *next - *previous <= tolerance);
    let step = sorted.windows(2).map(|pair| pair[1] - pair[0]).fold(f64::INFINITY, f64::min);
    let count = (extent / step).round() as usize + 1;
    if !(ELEVATION_MIN_SIDE..=ELEVATION_MAX_SIDE).contains(&count) {
        return None;
    }
    let spacing = extent / (count - 1) as f64;
    sorted.iter().all(|value| {
        let steps = (value - low) / spacing;
        (steps - steps.round()).abs() * spacing <= tolerance.max(spacing * 0.01)
    }).then_some(count)
}

/// 🧮️ Samples a surface into the elevation grid in bounded steps.
pub struct SurfaceSampler {
    surface: Surface,
    notices: Vec<Notice>,
    bounds: [f64; 4],
    low: [f64; 2],
    spacing: [f64; 2],
    columns: usize,
    rows: usize,
    heights: Vec<f64>,
    conflicting: Vec<bool>,
    next: usize,
    row: usize,
}

impl SurfaceSampler {
    /// 🧭️ Places the surface around the current grid centre and chooses the sample lattice.
    pub fn new((mut surface, mut notices): (Surface, Vec<Notice>), current: &GisTerrainSnapshot) -> Result<Self, ExchangeError> {
        let mut low = [f64::INFINITY; 3];
        let mut high = [f64::NEG_INFINITY; 3];
        for point in &surface.points {
            if !point.iter().all(|value| value.is_finite()) {
                return Err(ExchangeError::Heights);
            }
            for axis in 0..3 {
                low[axis] = low[axis].min(point[axis]);
                high[axis] = high[axis].max(point[axis]);
            }
        }
        let shift = recentre([low[0], low[1]], [high[0], high[1]], &mut notices);
        if shift != [0.0; 2] {
            for point in &mut surface.points {
                point[0] -= shift[0];
                point[1] -= shift[1];
            }
            for axis in 0..2 {
                low[axis] -= shift[axis];
                high[axis] -= shift[axis];
            }
        }
        let extent = [high[0] - low[0], high[1] - low[1]];
        if extent.iter().any(|value| *value <= 1e-6) {
            return Err(ExchangeError::Degenerate);
        }
        let regular = |axis: usize| lattice(surface.points.iter().map(|point| point[axis]), low[axis], extent[axis]);
        let sides = match (regular(0), regular(1)) {
            (Some(columns), Some(rows)) => [columns, rows],
            _ => {
                let [columns, rows] = lattice_sides((surface.points.len() as f64).sqrt().ceil() as usize, extent);
                notices.push(Notice::Resampled { columns, rows });
                [columns, rows]
            }
        };
        let bounds = place_on_current([low[0], low[1]], [high[0], high[1]], current, &mut notices)?;
        let [columns, rows] = sides;
        Ok(Self {
            bounds,
            low: [low[0], low[1]],
            spacing: [extent[0] / (columns - 1) as f64, extent[1] / (rows - 1) as f64],
            columns,
            rows,
            heights: vec![f64::NEG_INFINITY; columns * rows],
            conflicting: vec![false; columns * rows],
            next: 0,
            row: 0,
            surface,
            notices,
        })
    }

    fn total(&self) -> usize {
        if self.surface.triangles.is_empty() { self.surface.points.len() } else { self.surface.triangles.len() }
    }

    /// 📊️ Elements sampled so far and in all.
    pub fn progress(&self) -> (usize, usize) {
        (self.next, self.total())
    }

    fn keep(&mut self, node: usize, height: f64) {
        let previous = self.heights[node];
        if previous.is_finite() && (previous - height).abs() > 2e-3 {
            self.conflicting[node] = true;
        }
        self.heights[node] = previous.max(height);
    }

    fn triangle(&mut self, index: usize, budget: usize) -> (usize, bool) {
        let [a, b, c] = self.surface.triangles[index].map(|corner| {
            let [x, y, z] = self.surface.points[corner as usize];
            [(x - self.low[0]) / self.spacing[0], (y - self.low[1]) / self.spacing[1], z]
        });
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return (1, true);
        }
        let range = |axis: usize, side: usize| {
            let low = (a[axis].min(b[axis]).min(c[axis]) - 1e-3).ceil().max(0.0) as usize;
            let high = (a[axis].max(b[axis]).max(c[axis]) + 1e-3).floor().min((side - 1) as f64) as usize;
            low..high + 1
        };
        let mut visited = 1;
        let rows = range(1, self.rows);
        for row in rows.start.max(self.row)..rows.end {
            for column in range(0, self.columns) {
                visited += 1;
                let [x, y] = [column as f64, row as f64];
                let first = ((b[0] - x) * (c[1] - y) - (b[1] - y) * (c[0] - x)) / area;
                let second = ((c[0] - x) * (a[1] - y) - (c[1] - y) * (a[0] - x)) / area;
                let third = 1.0 - first - second;
                if first.min(second).min(third) >= -1e-3 {
                    self.keep(row * self.columns + column, first * a[2] + second * b[2] + third * c[2]);
                }
            }
            if visited >= budget && row + 1 < rows.end {
                self.row = row + 1;
                return (visited, false);
            }
        }
        self.row = 0;
        (visited, true)
    }

    /// ✅️ Whether the whole surface is read.
    pub fn is_done(&self) -> bool {
        self.next == self.total()
    }

    /// ⏭️ Samples until about `budget` grid nodes are visited, resuming inside a large triangle, and returns the number
    /// visited: at most `budget` plus one grid row.
    pub fn step(&mut self, budget: usize) -> usize {
        let mut spent = 0;
        while !self.is_done() && spent < budget {
            let read = if self.surface.triangles.is_empty() {
                let [x, y, z] = self.surface.points[self.next];
                let column = ((x - self.low[0]) / self.spacing[0]).round().clamp(0.0, (self.columns - 1) as f64) as usize;
                let row = ((y - self.low[1]) / self.spacing[1]).round().clamp(0.0, (self.rows - 1) as f64) as usize;
                self.keep(row * self.columns + column, z);
                spent += 1;
                true
            } else {
                let (visited, read) = self.triangle(self.next, budget - spent);
                spent += visited;
                read
            };
            self.next += usize::from(read);
        }
        spent
    }

    /// 🏁️ The sampled grid in signed millimetres, south to north, with uncovered nodes marked missing.
    pub fn finish(mut self) -> Result<(ElevationSource, Vec<Notice>), ExchangeError> {
        self.step(usize::MAX);
        let mut missing = MissingSamples::new(self.heights.len()).ok_or(ExchangeError::Extent)?;
        let mut gaps = 0;
        let mut samples = Vec::with_capacity(self.heights.len());
        for (node, &height) in self.heights.iter().enumerate() {
            if height == f64::NEG_INFINITY {
                missing.mark_missing(node);
                gaps += 1;
                samples.push(0);
                continue;
            }
            let millimetres = (height * 1000.0).round();
            if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&millimetres) {
                return Err(ExchangeError::Heights);
            }
            samples.push(millimetres as i32);
        }
        if gaps == self.heights.len() {
            return Err(ExchangeError::NoSurface);
        }
        let overhangs = self.conflicting.iter().filter(|conflict| **conflict).count();
        if overhangs > 0 {
            self.notices.push(Notice::Overhangs(overhangs));
        }
        if gaps > 0 {
            self.notices.push(Notice::Gaps(gaps));
        }
        let rows_millimetres = samples.chunks(self.columns).map(<[i32]>::to_vec).collect();
        Ok((ElevationSource { rows_millimetres, bounds: self.bounds, missing_samples: missing.encode() }, self.notices))
    }
}

/// 🏷️ The lower-case extension of a file name.
pub fn extension_of(name: &str) -> String {
    name.rsplit(['/', '\\']).next().and_then(|file| file.rsplit_once('.')).map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase())
}

/// 📥️ The terrain after reading one file: a document file replaces it, a mesh or point file replaces its elevation grid.
pub fn import_snapshot(format: &str, bytes: &[u8], current: &GisTerrainSnapshot) -> Result<(GisTerrainSnapshot, Vec<Notice>), ExchangeError> {
    let document = |error: semio_framework_diagnostic::TextError| ExchangeError::Unreadable(error.to_string());
    match format {
        "json" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes).map_err(document)?, Vec::new())),
        "txt" => Ok((crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(bytes).map_err(document)?, Vec::new())),
        _ => {
            let (source, notices) = SurfaceSampler::new(decode_surface(format, bytes)?, current)?.finish()?;
            Ok((GisTerrainSnapshot { elevation_source: Some(source), ..current.clone() }, notices))
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

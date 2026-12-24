//! 🛤️ Typed io-graph edges between `s.gis.gisterrain` and the semio `mesh` and `image` hubs.
//!
//! Terrain convention: CRS84 bounds of the sample centres, elevations in millimetres, rows south to north. The mesh is in
//! metres from the centre of the bounds, x east, y north, z up and right handed, with the vertical exaggeration applied;
//! the image is a Terrarium height map (`metres = R * 256 + G + B / 256 - 32768`), north up. Neither hub has a field for a
//! georeference, so the mesh id and the image metadata name the CRS, bounds, grid size and exaggeration.

use crate::GisTerrainSnapshot;
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_surface::terrain::missing_samples::{is_missing, MissingSamples};
use semio_framework_surface::terrain::{projection, TerrainGridTopology};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use crate::schema::snapshot::{exaggeration_in_range, ElevationSource, ELEVATION_MAX_SIDE, ELEVATION_MIN_SIDE};
use semio_s_artifact_gis_gismap::hubs::{hub_dialect, invalid, unpack, warning};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageMetadataEntry, SemioImageSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use std::sync::OnceLock;

/// 🏷️ The native gisterrain dialect of every edge here.
pub const NATIVE: Dialect = Dialect { artifact_kind: "s.gis.gisterrain", standard: StandardId("1"), subset: SubsetId::ANY };
/// 🔺️ The semio mesh hub.
pub const MESH: Dialect = hub_dialect("mesh");
/// 🖼️ The semio image hub.
pub const IMAGE: Dialect = hub_dialect("image");
const MESH_PREFIX: &str = "gisterrain-surface;crs=CRS84;";
const CRS: &str = "CRS84";
const ENCODING: &str = "terrarium";

/// 🗺️ A validated grid with its dimensions.
struct Grid<'a> {
    source: &'a ElevationSource,
    width: usize,
    height: usize,
}

impl<'a> Grid<'a> {
    fn of(snapshot: &'a GisTerrainSnapshot) -> Result<Self, IoError> {
        let source = snapshot.elevation_source.as_ref().filter(|source| source.is_valid()).ok_or_else(|| invalid("the terrain has no valid elevation source"))?;
        let (width, height) = source.dimensions().ok_or_else(|| invalid("the elevation grid is not rectangular"))?;
        Ok(Self { source, width, height })
    }

    fn sample(&self, column: usize, row: usize) -> Option<i32> {
        (!is_missing(self.source.missing_samples.as_deref(), row * self.width + column)).then(|| self.source.rows_millimetres[row][column])
    }
}

/// 🧭️ The metres-from-centre frame of a mesh over CRS84 `bounds`.
struct Frame {
    bounds: [f64; 4],
    origin: [f64; 2],
}

impl Frame {
    fn of(bounds @ [west, south, east, north]: [f64; 4]) -> Self {
        Self { bounds, origin: [west.midpoint(east), south.midpoint(north)] }
    }

    fn metres(&self, [column, row]: [usize; 2], [width, height]: [usize; 2]) -> (f64, f64) {
        let [west, south, east, north] = self.bounds;
        let lon = west + (east - west) * column as f64 / (width - 1) as f64;
        let lat = south + (north - south) * row as f64 / (height - 1) as f64;
        projection::lonlat_to_local_meters(lon, lat, self.origin[0], self.origin[1])
    }

    fn index(&self, x: f64, y: f64, [width, height]: [usize; 2]) -> Option<[usize; 2]> {
        let [west, south, east, north] = self.bounds;
        let (lon, lat) = projection::local_meters_to_lonlat(x, y, self.origin[0], self.origin[1]);
        let place = |value: f64, cells: usize| {
            let rounded = value.round();
            ((value - rounded).abs() < 1.0e-3 && (0.0..=cells as f64).contains(&rounded)).then_some(rounded as usize)
        };
        Some([place((lon - west) / (east - west) * (width - 1) as f64, width - 1)?, place((lat - south) / (north - south) * (height - 1) as f64, height - 1)?])
    }
}

fn overlay(snapshot: &GisTerrainSnapshot) -> Vec<semio_framework_diagnostic::Diagnostic> {
    snapshot.imported_map.iter().map(|_| warning("gis.terrain.overlay", "the imported map overlay is not part of a surface and was dropped")).collect()
}

fn terrain(bounds: [f64; 4], [width, height]: [usize; 2], samples: Vec<Option<i32>>, exaggeration: f64) -> Result<GisTerrainSnapshot, IoError> {
    let mut missing = MissingSamples::new(samples.len()).ok_or_else(|| invalid("too many elevation samples"))?;
    samples.iter().enumerate().filter(|(_, sample)| sample.is_none()).for_each(|(ordinal, _)| missing.mark_missing(ordinal));
    let rows_millimetres = (0..height).map(|row| samples[row * width..(row + 1) * width].iter().map(|sample| sample.unwrap_or(0)).collect()).collect();
    let source = ElevationSource { rows_millimetres, bounds, missing_samples: missing.encode() };
    source.validate().map_err(IoError::from_value_error)?;
    if !exaggeration_in_range(exaggeration) {
        return Err(invalid("the vertical exaggeration is outside the range a terrain admits"));
    }
    Ok(GisTerrainSnapshot { exaggeration, elevation_source: Some(source), ..GisTerrainSnapshot::default() })
}

fn side(text: &str) -> Option<usize> {
    text.parse().ok().filter(|side| (ELEVATION_MIN_SIDE..=ELEVATION_MAX_SIDE).contains(side))
}

fn bounds_text(text: &str) -> Option<[f64; 4]> {
    let numbers: Vec<f64> = text.split(',').map(|number| number.parse().ok()).collect::<Option<_>>()?;
    numbers.try_into().ok()
}

//#region 🔺️Mesh
/// 🔺️ The elevation grid as a surface mesh: one vertex per present sample, two triangles per complete cell.
pub fn terrain_to_mesh(snapshot: &GisTerrainSnapshot) -> Result<IoOutcome<SemioMeshSnapshot>, IoError> {
    let grid = Grid::of(snapshot)?;
    let [west, south, east, north] = grid.source.bounds;
    let frame = Frame::of(grid.source.bounds);
    let size = [grid.width, grid.height];
    let mut positions = Vec::new();
    let mut vertex = vec![None; grid.width * grid.height];
    for row in 0..grid.height {
        for column in 0..grid.width {
            let Some(millimetres) = grid.sample(column, row) else { continue };
            let (x, y) = frame.metres([column, row], size);
            vertex[row * grid.width + column] = Some(positions.len() as u32);
            positions.push(SemioPoint3 { x, y, z: f64::from(millimetres) / 1000.0 * snapshot.exaggeration });
        }
    }
    let topology = TerrainGridTopology::new([grid.width as u32, grid.height as u32], grid.source.missing_samples.as_deref());
    let indices = topology
        .faces()
        .flat_map(|face| face.vertices)
        .map(|id| {
            let [column, row] = topology.sample(id);
            vertex[row as usize * grid.width + column as usize].ok_or_else(|| invalid("a terrain face uses a missing sample"))
        })
        .collect::<Result<Vec<u32>, IoError>>()?;
    let id = format!("{MESH_PREFIX}bounds={west},{south},{east},{north};size={},{};exaggeration={}", grid.width, grid.height, snapshot.exaggeration);
    let primitive = SemioPrimitive { id: "gisterrain-elevation".into(), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices, material_id: None };
    let mesh = SemioMeshSnapshot { meshes: vec![SemioMesh { id, primitives: vec![primitive] }], ..SemioMeshSnapshot::default() };
    Ok(IoOutcome { value: mesh, diagnostics: overlay(snapshot) })
}

/// 📥️ The terrain a georeferenced grid mesh describes. A mesh without the georeference of a terrain export is refused:
/// bounds, grid and elevations are not guessed.
pub fn mesh_to_terrain(mesh: &SemioMeshSnapshot) -> Result<IoOutcome<GisTerrainSnapshot>, IoError> {
    let refused = || invalid("the mesh names no CRS84 bounds, grid size and exaggeration; a terrain cannot be made from it without a georeference");
    let [surface] = mesh.meshes.as_slice() else { return Err(refused()) };
    let (mut bounds, mut width, mut height, mut exaggeration) = (None, None, None, None);
    for field in surface.id.strip_prefix(MESH_PREFIX).ok_or_else(refused)?.split(';') {
        match field.split_once('=') {
            Some(("bounds", text)) => bounds = bounds_text(text),
            Some(("size", text)) => (width, height) = text.split_once(',').map(|(w, h)| (side(w), side(h))).unwrap_or_default(),
            Some(("exaggeration", text)) => exaggeration = text.parse::<f64>().ok().filter(|factor| factor.is_finite() && *factor > 0.0),
            _ => {}
        }
    }
    let (bounds, size, exaggeration) = (bounds.ok_or_else(refused)?, [width.ok_or_else(refused)?, height.ok_or_else(refused)?], exaggeration.ok_or_else(refused)?);
    let frame = Frame::of(bounds);
    let mut samples = vec![None; size[0] * size[1]];
    for position in surface.primitives.iter().flat_map(|primitive| &primitive.positions) {
        let [column, row] = frame.index(position.x, position.y, size).ok_or_else(|| invalid("a mesh vertex is off the named terrain grid"))?;
        let millimetres = (position.z / exaggeration * 1000.0).round();
        if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&millimetres) {
            return Err(invalid("a mesh elevation is not representable in millimetres"));
        }
        if samples[row * size[0] + column].replace(millimetres as i32).is_some_and(|other| other != millimetres as i32) {
            return Err(invalid("two mesh vertices give one terrain sample different elevations"));
        }
    }
    let diagnostics = (!mesh.materials.is_empty() || !mesh.textures.is_empty()).then(|| warning("gis.terrain.material", "materials and textures were dropped")).into_iter().collect();
    Ok(IoOutcome { value: terrain(bounds, size, samples, exaggeration)?, diagnostics })
}
//#endregion 🔺️Mesh

//#region 🖼️Image
/// 🖼️ The elevation grid as a Terrarium height map with transparent missing samples.
pub fn terrain_to_image(snapshot: &GisTerrainSnapshot) -> Result<IoOutcome<SemioImageSnapshot>, IoError> {
    let grid = Grid::of(snapshot)?;
    let mut rgba8 = Vec::with_capacity(grid.width * grid.height * 4);
    let mut rounded = 0usize;
    for row in (0..grid.height).rev() {
        for column in 0..grid.width {
            let Some(millimetres) = grid.sample(column, row) else {
                rgba8.extend([0, 0, 0, 0]);
                continue;
            };
            let code = ((f64::from(millimetres) / 1000.0 + 32768.0) * 256.0).round();
            if !(0.0..16_777_216.0).contains(&code) {
                return Err(invalid("an elevation is outside the Terrarium range of -32768 to 32768 metres"));
            }
            let code = code as u32;
            rounded += usize::from(decode_millimetres(code) != millimetres);
            rgba8.extend([(code >> 16) as u8, (code >> 8) as u8, code as u8, 255]);
        }
    }
    let [west, south, east, north] = grid.source.bounds;
    let entry = |key: &str, value: String| SemioImageMetadataEntry { key: key.into(), value };
    let metadata = vec![entry("gis:crs", CRS.into()), entry("gis:bounds", format!("{west},{south},{east},{north}")), entry("gis:exaggeration", snapshot.exaggeration.to_string()), entry("gis:heightEncoding", ENCODING.into())];
    let image = SemioImageSnapshot { width: grid.width as u32, height: grid.height as u32, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], metadata, ..SemioImageSnapshot::default() };
    let mut diagnostics = overlay(snapshot);
    if rounded > 0 {
        diagnostics.push(warning("gis.terrain.quantized", format!("{rounded} elevations were rounded to the 1/256 m step of the height map")));
    }
    Ok(IoOutcome { value: image, diagnostics })
}

fn decode_millimetres(code: u32) -> i32 {
    ((f64::from(code) / 256.0 - 32768.0) * 1000.0).round() as i32
}

/// 📥️ The terrain a georeferenced Terrarium height map describes. An image without bounds or height encoding is refused:
/// pixels carry no scale of their own.
pub fn image_to_terrain(image: &SemioImageSnapshot) -> Result<IoOutcome<GisTerrainSnapshot>, IoError> {
    let value = |key: &str| image.metadata.iter().find(|entry| entry.key == key).map(|entry| entry.value.as_str());
    let refused = || invalid("the image names no `gis:bounds` and `gis:heightEncoding=terrarium`; a terrain cannot be made from it without a georeference and a height scale");
    if value("gis:heightEncoding") != Some(ENCODING) || value("gis:crs").is_some_and(|crs| crs != CRS) {
        return Err(refused());
    }
    let bounds = value("gis:bounds").and_then(bounds_text).ok_or_else(refused)?;
    let (width, height) = (image.width as usize, image.height as usize);
    let admitted = ELEVATION_MIN_SIDE..=ELEVATION_MAX_SIDE;
    let frame = image.frames.first().filter(|frame| admitted.contains(&width) && admitted.contains(&height) && frame.rgba8.len() == width * height * 4);
    let frame = frame.ok_or_else(|| invalid("a terrain height map has 2 to 129 pixels per side and one complete frame"))?;
    let samples = (0..height).rev().flat_map(|row| (0..width).map(move |column| (row * width + column) * 4)).map(|at| {
        let pixel = &frame.rgba8[at..at + 4];
        (pixel[3] != 0).then(|| decode_millimetres(u32::from_be_bytes([0, pixel[0], pixel[1], pixel[2]])))
    });
    let mut diagnostics = Vec::new();
    let exaggeration = match value("gis:exaggeration") {
        Some(text) => text.parse().map_err(|_| invalid("`gis:exaggeration` is not a number"))?,
        None => {
            diagnostics.push(warning("gis.terrain.exaggeration", "the image names no exaggeration; 1 was assumed"));
            1.0
        }
    };
    if image.frames.len() > 1 {
        diagnostics.push(warning("gis.terrain.frames", "only the first frame is a height map"));
    }
    Ok(IoOutcome { value: terrain(bounds, [width, height], samples.collect(), exaggeration)?, diagnostics })
}
//#endregion 🖼️Image

//#region 🛤️Entries
/// 🔺️ The mesh edges.
pub struct MeshHub;
impl Serializer<GisTerrainSnapshot> for MeshHub {
    const INTO: Dialect = MESH;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &GisTerrainSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = terrain_to_mesh(from)?;
        Ok(IoOutcome { value: IoPayload::Binary(<SemioMeshSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}
impl Deserializer<GisTerrainSnapshot> for MeshHub {
    const FROM: Dialect = MESH;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<GisTerrainSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        mesh_to_terrain(&unpack(payload)?)
    }
}

/// 🖼️ The height map edges.
pub struct ImageHub;
impl Serializer<GisTerrainSnapshot> for ImageHub {
    const INTO: Dialect = IMAGE;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &GisTerrainSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = terrain_to_image(from)?;
        Ok(IoOutcome { value: IoPayload::Binary(<SemioImageSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}
impl Deserializer<GisTerrainSnapshot> for ImageHub {
    const FROM: Dialect = IMAGE;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<GisTerrainSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        image_to_terrain(&unpack(payload)?)
    }
}

/// 🧾️ The gisterrain hub edges, built once.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| vec![deserializer_entry::<GisTerrainSnapshot, ImageHub>(NATIVE), deserializer_entry::<GisTerrainSnapshot, MeshHub>(NATIVE), serializer_entry::<GisTerrainSnapshot, ImageHub>(NATIVE), serializer_entry::<GisTerrainSnapshot, MeshHub>(NATIVE)]).as_slice()
}
//#endregion 🛤️Entries

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

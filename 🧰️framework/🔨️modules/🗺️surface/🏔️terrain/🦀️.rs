//! 🌐️⛰️ GIS 3D: terrain-tile engine — Terrarium DEM decode, chunked heightfield meshing, and the
//! `TerrainSessionCore` the surface browser module exports as `TerrainSession`. Mirrors the
//! General Surface TiledMap tile/session architecture, but produces renderable mesh buffers (for the
//! existing `World3d` instancing pipeline) instead of rasterized pixels.
//!
//! 🧬️ DKM doctrine classification (ticket `26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS`,
//! wave 2 exemplar): every field of [`TerrainSessionCore`] was measured against consumers before
//! authoring, not assumed. Verdict — **this module owns no authoritative (tier-a) state and
//! therefore no mutation triad applies.** `origin_lon`/`origin_lat`/`exaggeration` mirror
//! `TerrainDescriptorJson.project_origin`/`exaggeration`, an artifact snapshot owned by the gis
//! plugin (`✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/…`), re-set by the consumer once per frame
//! when ITS signature changes — the real edit, if ever authored, belongs on that snapshot, not
//! here. `elevation` is a content-addressed cache of externally-fetched DEM tile bytes, out of the
//! tier a-e table entirely (nothing here is computable from any snapshot this module owns — see
//! [`TerrainElevationTiles`]). Everything else — [`projection`], [`tiles`], [`build_terrain_tile_mesh`],
//! [`visible_tile_coords`] — is tier-(e) pure compute. See `📓️wave2-reports/terrain-report.md` for
//! the full per-field table, the empty-dispatch rationale, and the placement recommendation for the
//! sibling `paint`/`node-graph`/`tiled-map` lanes.

use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

#[path = "🗺️overlay/🦀️.rs"]
pub mod overlay;

#[path = "🎯️pick/🦀️.rs"]
pub mod pick;

#[path = "🎨️display/🦀️.rs"]
pub mod display;
pub use display::TerrainDisplayMode;

#[path = "🖌️brush/🦀️.rs"]
mod brush;
#[path = "🖌️brush/⭕️outline/🦀️.rs"]
mod brush_outline;
#[path = "🖌️brush/👁️preview/🦀️.rs"]
pub mod brush_preview;
pub use brush::{TerrainBrushAction, TerrainBrushArguments};

#[path = "🧭️legend/🦀️.rs"]
pub mod legend;

#[path = "📏️measure/🦀️.rs"]
pub mod measure;

#[path = "🚦️load-status/🦀️.rs"]
pub mod load_status;

#[path = "../🧭️geodetic-projection/🦀️.rs"]
pub mod geodetic_projection;

//#region Projection
/// 🧭️ Standard Web Mercator slippy-map tile math (Terrarium tiles are tiled this way), kept
/// independent of the "local meters" world-space used for mesh vertices below — the tile grid
/// must match the DEM source's global XYZ scheme, while placed geometry stays small-valued.
pub mod projection {
    use std::f64::consts::PI;

    pub fn lonlat_to_tile_xy(lon: f64, lat: f64, z: u32) -> (f64, f64) {
        let lat_rad = lat.clamp(-85.051_128_78, 85.051_128_78).to_radians();
        let n = 2f64.powi(z as i32);
        let x = (lon + 180.0) / 360.0 * n;
        let y = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / PI) / 2.0 * n;
        (x, y)
    }

    pub fn tile_xy_to_lonlat(x: f64, y: f64, z: u32) -> (f64, f64) {
        let n = 2f64.powi(z as i32);
        let lon = x / n * 360.0 - 180.0;
        let lat_rad = (PI * (1.0 - 2.0 * y / n)).sinh().atan();
        (lon, lat_rad.to_degrees())
    }

    /// 📐️ Tangent-plane equirectangular approximation around a project origin — adequate for a
    /// single terrain viewport (a few tiles wide), and keeps mesh-vertex coordinates small
    /// (meters from the project origin) rather than global Web Mercator meters.
    pub fn lonlat_to_local_meters(lon: f64, lat: f64, origin_lon: f64, origin_lat: f64) -> (f64, f64) {
        const M_PER_DEG_LAT: f64 = 111_320.0;
        let m_per_deg_lon = M_PER_DEG_LAT * origin_lat.to_radians().cos();
        ((lon - origin_lon) * m_per_deg_lon, (lat - origin_lat) * M_PER_DEG_LAT)
    }

    pub fn local_meters_to_lonlat(x: f64, y: f64, origin_lon: f64, origin_lat: f64) -> (f64, f64) {
        const M_PER_DEG_LAT: f64 = 111_320.0;
        let m_per_deg_lon = M_PER_DEG_LAT * origin_lat.to_radians().cos();
        (origin_lon + x / m_per_deg_lon.max(1e-9), origin_lat + y / M_PER_DEG_LAT)
    }
}
//#endregion Projection

//#region Tiles
pub mod tiles {
    pub const TERRAIN_TILE_MIN_ZOOM: u32 = 6;
    pub const TERRAIN_TILE_MAX_ZOOM: u32 = 14;
    /// 🧮️ Fixed visible-tile radius around the camera target — bounded (at most 5x5 = 25 tiles),
    /// deliberately simple rather than frustum-exact; refine only if it proves too coarse.
    pub const TERRAIN_TILE_RADIUS: i64 = 2;

    pub fn tile_key(z: u32, x: u32, y: u32) -> String {
        format!("{z}/{x}/{y}")
    }

    pub fn parse_tile_key(key: &str) -> Option<(u32, u32, u32)> {
        let mut parts = key.split('/');
        let z = parts.next()?.parse().ok()?;
        let x = parts.next()?.parse().ok()?;
        let y = parts.next()?.parse().ok()?;
        Some((z, x, y))
    }

    /// 🔎️ Picks a DEM zoom level from camera-to-target distance (meters): closer camera -> higher
    /// zoom (finer DEM resolution), halving the reference distance per zoom level.
    pub fn pick_zoom(distance_m: f64) -> u32 {
        pick_zoom_in_range(distance_m, TERRAIN_TILE_MIN_ZOOM, TERRAIN_TILE_MAX_ZOOM)
    }

    pub(super) fn pick_zoom_in_range(distance_m: f64, min_zoom: u32, max_zoom: u32) -> u32 {
        const REFERENCE_DISTANCE_M: f64 = 400.0;
        let max_zoom = max_zoom.min(u32::BITS - 1);
        let min_zoom = min_zoom.min(max_zoom);
        let levels_down = (distance_m.max(1.0) / REFERENCE_DISTANCE_M).log2().floor();
        (f64::from(TERRAIN_TILE_MAX_ZOOM) - levels_down).clamp(f64::from(min_zoom), f64::from(max_zoom)) as u32
    }

    pub fn visible_tiles(center_lon: f64, center_lat: f64, zoom: u32) -> Vec<(u32, u32, u32)> {
        let (cx, cy) = super::projection::lonlat_to_tile_xy(center_lon, center_lat, zoom);
        let n = 2i64.pow(zoom);
        let cx = cx.floor() as i64;
        let cy = cy.floor() as i64;
        let mut out = Vec::new();
        for dy in -TERRAIN_TILE_RADIUS..=TERRAIN_TILE_RADIUS {
            for dx in -TERRAIN_TILE_RADIUS..=TERRAIN_TILE_RADIUS {
                let x = cx + dx;
                let y = cy + dy;
                if x < 0 || y < 0 || x >= n || y >= n {
                    continue;
                }
                out.push((zoom, x as u32, y as u32));
            }
        }
        out.sort_by_key(|&(_, x, y)| (i64::from(x) - cx).pow(2) + (i64::from(y) - cy).pow(2));
        out
    }
}
//#endregion Tiles

//#region ElevationDecode
const TERRARIUM_TILE_PX: u32 = 256;
/// 🕸️ Vertex-grid resolution per DEM tile mesh (33x33 verts = 32x32 quads) — coarse enough to
/// keep per-tile JSON payloads and triangle counts small, fine enough to read as terrain relief.
const TERRAIN_GRID_RESOLUTION: u32 = 33;

//#region ⚠️ Errors
/// ⚠️ Terrain DEM tile decode errors.
#[derive(Debug)]
pub enum FrameworkSurfaceTerrainError {
    Image(semio_framework_pixels::RasterError),
}

impl std::fmt::Display for FrameworkSurfaceTerrainError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Image(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for FrameworkSurfaceTerrainError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Image(error) => Some(error),
        }
    }
}

impl From<semio_framework_pixels::RasterError> for FrameworkSurfaceTerrainError {
    fn from(error: semio_framework_pixels::RasterError) -> Self {
        Self::Image(error)
    }
}
//#endregion ⚠️ Errors

/// 🎨️ Elevation decoded from a Mapzen/AWS "Terrarium" RGB-encoded PNG: `R*256 + G + B/256 - 32768`.
/// Uses the first-party `semio-framework-pixels` PNG codec (no third-party runtime dependency) —
/// replaces the `image`/`png` crate family repo-wide for this unconditionally-compiled, path-mounted
/// file. RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS (26/09/01).
fn decode_terrarium_png(bytes: &[u8]) -> Result<semio_framework_pixels::RasterImage, FrameworkSurfaceTerrainError> {
    Ok(semio_framework_pixels::decode_png(bytes)?)
}

fn sample_elevation(image: &semio_framework_pixels::RasterImage, px: f32, py: f32) -> f32 {
    let x = px.round().clamp(0.0, (image.width.saturating_sub(1)) as f32) as u32;
    let y = py.round().clamp(0.0, (image.height.saturating_sub(1)) as f32) as u32;
    let idx = ((y * image.width + x) * 4) as usize;
    let (r, g, b) = (image.pixels[idx] as f32, image.pixels[idx + 1] as f32, image.pixels[idx + 2] as f32);
    (r * 256.0 + g + b / 256.0) - 32768.0
}
//#endregion ElevationDecode

//#region TerrainTileMesh
struct DecodedElevationTile {
    z: u32,
    x: u32,
    y: u32,
    image: semio_framework_pixels::RasterImage,
}

/// 🧊️ Renderer buffers: `normals` follow the exaggerated surface for lighting, while every `*uvs` array is
/// a [`display`] ramp coordinate per vertex, `uvs` for elevation and the others from the true surface.
#[derive(Clone, Default, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Deserialize), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct TerrainTileMeshJson {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub indices: Vec<u32>,
    pub uvs: Vec<f32>,
    pub slope_uvs: Vec<f32>,
    pub aspect_uvs: Vec<f32>,
    pub hillshade_uvs: Vec<f32>,
}

#[path = "🕳️missing-samples/🦀️.rs"]
pub mod missing_samples;

/// 🏔️ Rectangular WGS84 sample-centre bounds in west, south, east, north order.
/// Elevation rows run south to north, with each row ordered west to east in signed millimetres.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerrainElevationGrid {
    pub bounds: [f64; 4],
    pub rows_millimetres: Vec<Vec<i32>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub missing_samples: Option<String>,
}

impl TerrainElevationGrid {
    /// 📐️ Returns validated sample dimensions in column, row order.
    pub fn dimensions(&self) -> Option<[u32; 2]> {
        let height = self.rows_millimetres.len();
        let width = self.rows_millimetres.first()?.len();
        let sides = 2..=missing_samples::MAX_GRID_SIDE;
        if !sides.contains(&width) || !sides.contains(&height)
            || self.rows_millimetres.iter().any(|row| row.len() != width) {
            return None;
        }
        Some([width as u32, height as u32])
    }

    /// 🗺️ Validates geographic extent and the bounded rectangular sample shape.
    pub fn is_valid(&self) -> bool {
        let [west, south, east, north] = self.bounds;
        (-180.0..east).contains(&west) && east <= 180.0
            && (-90.0..north).contains(&south) && north <= 90.0
            && self.dimensions().is_some_and(|[columns, rows]| {
                missing_samples::is_valid(self.missing_samples.as_deref(), (columns * rows) as usize, self.rows_millimetres.iter().flatten().copied())
            })
    }

    /// 📏️ Lowest and highest sample in metres among those carrying faces: the ends of the elevation ramp.
    pub fn elevation_range(&self) -> Option<[f64; 2]> {
        if !self.is_valid() { return None; }
        let [width, height] = self.dimensions()?;
        let topology = TerrainGridTopology::new([width, height], self.missing_samples.as_deref());
        topology.faces().flat_map(|face| face.vertices).map(|vertex| {
            let [column, row] = topology.sample(vertex);
            f64::from(self.rows_millimetres[row as usize][column as usize]) / 1_000.0
        }).fold(None, |range, sample| Some(range.map_or([sample, sample], |[low, high]: [f64; 2]| [low.min(sample), high.max(sample)])))
    }

    /// 🧊️ Builds the same grid triangles drawn in the viewport and published as artifact geometry.
    pub fn mesh(&self, origin_lon: f64, origin_lat: f64, exaggeration: f64) -> Option<TerrainTileMeshJson> {
        self.mesh_lit(origin_lon, origin_lat, exaggeration, display::TerrainSun::default())
    }

    /// ☀️ [`Self::mesh`] with its hillshade coordinates lit from `sun`.
    pub fn mesh_lit(&self, origin_lon: f64, origin_lat: f64, exaggeration: f64, sun: display::TerrainSun) -> Option<TerrainTileMeshJson> {
        let maximum_exaggeration = f64::from(f32::MAX) / (f64::from(i32::MIN.unsigned_abs()) / 1_000.0);
        if !self.is_valid() || !(-180.0..=180.0).contains(&origin_lon) || !(-90.0..=90.0).contains(&origin_lat)
            || !(0.0..=maximum_exaggeration).contains(&exaggeration) {
            return None;
        }
        let dimensions = self.dimensions()?;
        let heights = self.rows_millimetres.iter().rev().flatten().map(|&sample| f64::from(sample) / 1_000.0).collect::<Vec<_>>();
        Some(build_terrain_grid_mesh(&heights, self.bounds, [origin_lon, origin_lat], exaggeration, dimensions, self.missing_samples.as_deref(), sun))
    }

    /// 🗜️ Keeps just the vertices addressed by faces for artifact and workflow exchange.
    pub fn compact_mesh(&self, origin_lon: f64, origin_lat: f64, exaggeration: f64) -> Option<TerrainTileMeshJson> {
        let mut mesh = self.mesh(origin_lon, origin_lat, exaggeration)?;
        if self.missing_samples.is_some() && !mesh.indices.is_empty() {
            mesh.compact_vertices();
        }
        Some(mesh)
    }
}

fn build_terrain_tile_mesh(tile: &DecodedElevationTile, origin_lon: f64, origin_lat: f64, exaggeration: f64, sun: display::TerrainSun) -> TerrainTileMeshJson {
    let n = TERRAIN_GRID_RESOLUTION;
    let (min_lon, max_lat) = projection::tile_xy_to_lonlat(tile.x as f64, tile.y as f64, tile.z);
    let (max_lon, min_lat) = projection::tile_xy_to_lonlat((tile.x + 1) as f64, (tile.y + 1) as f64, tile.z);

    let mut heights = vec![0.0_f64; (n * n) as usize];
    for row in 0..n {
        for col in 0..n {
            let px = (col as f32 / (n - 1) as f32) * (TERRARIUM_TILE_PX - 1) as f32;
            let py = (row as f32 / (n - 1) as f32) * (TERRARIUM_TILE_PX - 1) as f32;
            heights[(row * n + col) as usize] = f64::from(sample_elevation(&tile.image, px, py));
        }
    }
    build_terrain_grid_mesh(&heights, [min_lon, min_lat, max_lon, max_lat], [origin_lon, origin_lat], exaggeration, [n, n], None, sun)
}

#[path = "📐️grid-projection/🦀️.rs"]
mod grid_projection;
pub use grid_projection::TerrainGridMeshProjection;
#[path = "🔺️grid-topology/🦀️.rs"]
mod grid_topology;
pub use grid_topology::{TerrainGridFace, TerrainGridTopology};

fn build_terrain_grid_mesh(heights: &[f64], bounds: [f64; 4], origin: [f64; 2], exaggeration: f64, dimensions: [u32; 2], missing_samples: Option<&str>, sun: display::TerrainSun) -> TerrainTileMeshJson {
    let [width, rows] = dimensions;
    let projection = TerrainGridMeshProjection::from_bounds(bounds, origin, exaggeration, dimensions);
    let height = |row, column| heights[(row * width + column) as usize];
    let topology = TerrainGridTopology::new(dimensions, missing_samples);
    let mut indices = Vec::with_capacity(((width - 1) * (rows - 1) * 6) as usize);
    indices.extend(topology.faces().flat_map(|face| face.vertices));
    if indices.is_empty() {
        return TerrainTileMeshJson::default();
    }
    let mut used = vec![false; heights.len()];
    for &index in &indices { used[index as usize] = true; }
    let referenced = |row: u32, column: u32| used[(row * width + column) as usize];
    let used_heights = heights.iter().copied().zip(used.iter().copied()).filter_map(|(sample, used)| used.then_some(sample));
    let (minimum, maximum) = used_heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), sample| {
        (min.min(sample), max.max(sample))
    });
    let mut positions = Vec::with_capacity(heights.len() * 3);
    let mut normals = Vec::with_capacity(heights.len() * 3);
    let mut uvs = Vec::with_capacity(heights.len() * 2);
    let mut slope_uvs = Vec::with_capacity(heights.len() * 2);
    let mut aspect_uvs = Vec::with_capacity(heights.len() * 2);
    let mut hillshade_uvs = Vec::with_capacity(heights.len() * 2);
    let true_projection = TerrainGridMeshProjection::from_bounds(bounds, origin, 1.0, dimensions);
    for row in 0..rows {
        for column in 0..width {
            let sample = if referenced(row, column) { height(row, column) } else { minimum };
            positions.extend(projection.position(row, column, sample));
            normals.extend(projection.normal_present(row, column, |r, c| referenced(r, c).then(|| height(r, c))));
            uvs.extend(TerrainGridMeshProjection::uv(sample, minimum, maximum));
            let normal = true_projection.normal_present(row, column, |r, c| referenced(r, c).then(|| height(r, c)));
            let shading = display::TerrainSurfaceShading::from_normal(normal.map(f64::from), sun);
            slope_uvs.extend(shading.slope_uv());
            aspect_uvs.extend(shading.aspect_uv());
            hillshade_uvs.extend(shading.hillshade_uv());
        }
    }
    TerrainTileMeshJson { positions, normals, indices, uvs, slope_uvs, aspect_uvs, hillshade_uvs }
}

impl TerrainTileMeshJson {
    /// 🎨️ The per-vertex ramp coordinates of one display mode.
    pub fn ramp_uvs(&self, mode: TerrainDisplayMode) -> &[f32] {
        match mode {
            TerrainDisplayMode::Elevation => &self.uvs,
            TerrainDisplayMode::Slope => &self.slope_uvs,
            TerrainDisplayMode::Aspect => &self.aspect_uvs,
            TerrainDisplayMode::Hillshade => &self.hillshade_uvs,
        }
    }

    fn compact_vertices(&mut self) {
        let mut remap = vec![u32::MAX; self.positions.len() / 3];
        for &vertex in &self.indices { remap[vertex as usize] = 0; }
        let mut next = 0;
        for (old, new) in remap.iter_mut().enumerate().filter(|(_, index)| **index != u32::MAX) {
            self.positions.copy_within(old * 3..old * 3 + 3, next * 3);
            self.normals.copy_within(old * 3..old * 3 + 3, next * 3);
            for uvs in [&mut self.uvs, &mut self.slope_uvs, &mut self.aspect_uvs, &mut self.hillshade_uvs] {
                uvs.copy_within(old * 2..old * 2 + 2, next * 2);
            }
            *new = next as u32;
            next += 1;
        }
        self.positions.truncate(next * 3);
        self.normals.truncate(next * 3);
        for uvs in [&mut self.uvs, &mut self.slope_uvs, &mut self.aspect_uvs, &mut self.hillshade_uvs] {
            uvs.truncate(next * 2);
        }
        for vertex in &mut self.indices { *vertex = remap[*vertex as usize]; }
    }
}

fn normalize3(x: f64, y: f64, z: f64) -> (f64, f64, f64) {
    let length = (x * x + y * y + z * z).sqrt().max(1e-9);
    (x / length, y / length, z / length)
}
//#endregion TerrainTileMesh

//#region VisibleTileQuery
#[derive(Default, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
struct CameraRecord {
    position: Option<[f64; 3]>,
    target: Option<[f64; 3]>,
    min_zoom: Option<u32>,
    max_zoom: Option<u32>,
}

#[derive(semio_framework_value::ToValue)]
struct VisibleTileRow {
    z: u32,
    x: u32,
    y: u32,
    key: String,
}

/// 🔭️ Tier-(e) pure compute: which DEM tiles a camera can see, given a project origin. Neither
/// argument is state this module owns — `camera` is per-frame ephemeral view state, `origin_lon`/
/// `origin_lat` mirror a snapshot field owned by the gis plugin's `TerrainDescriptorJson` artifact —
/// so this is deliberately a free function rather than an `InferredField`: there is no snapshot
/// here for a `DepHash` to key off, and the render loop already recomputes it every frame (see
/// `♾️infinite/🌍️world/🦀️.rs`'s `sync_terrain_state`), which a dep-hash cache would not help.
fn visible_tile_coords(camera: &CameraRecord, origin_lon: f64, origin_lat: f64) -> Vec<(u32, u32, u32)> {
    let target = camera.target.unwrap_or([0.0, 0.0, 0.0]);
    let position = camera.position.unwrap_or([0.0, 0.0, 100.0]);
    let dx = position[0] - target[0];
    let dy = position[1] - target[1];
    let dz = position[2] - target[2];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt().max(1.0);
    let zoom = tiles::pick_zoom_in_range(distance, camera.min_zoom.unwrap_or(tiles::TERRAIN_TILE_MIN_ZOOM), camera.max_zoom.unwrap_or(tiles::TERRAIN_TILE_MAX_ZOOM));
    let (center_lon, center_lat) = projection::local_meters_to_lonlat(target[0], target[1], origin_lon, origin_lat);
    tiles::visible_tiles(center_lon, center_lat, zoom)
}
//#endregion VisibleTileQuery

//#region TerrainSession
/// 🗃️ Cache of decoded DEM tile images, keyed by tile coordinate. NOT tier-(d): a tier-(d)
/// `EngineRep` must be wholly rebuildable from a snapshot (`EngineRep::build(&P)`), and this cache
/// cannot be — its contents arrive as externally-fetched PNG bytes (`fetch_pending_terrain_tiles` in
/// `♾️infinite/🦀️.rs`) that no artifact snapshot captures. It is analogous to
/// `World3dState.meshes`/`pending_glb_urls` in the same consumer: a per-viewer materialized cache of
/// an external resource, outside the tier a-e table entirely. Open question for the coordinator/W1
/// owner (see `📓️wave2-reports/terrain-report.md`): whether decode+mesh-build should instead route
/// through the frozen host `EngineCache` (`◻️2d/🧮️compute`) — its docstring scopes it to
/// "the wasm guest↔host boundary", and whether this consumer crosses that boundary is unconfirmed.
#[derive(Default)]
struct TerrainElevationTiles {
    by_key: HashMap<String, DecodedElevationTile>,
}

/// 🖥️ The browser-facing session: uploads decoded elevation tiles, reports which DEM tiles are
/// currently visible for a given camera, and produces per-tile mesh buffers on demand. Mirrors
/// General Surface's `MapSession`, but yields mesh JSON rather than driving a canvas itself — actual
/// rendering happens via the existing `World3d`/three.js instancing pipeline in React.
///
/// 🧬️ Despite the "session + setters" shape, this struct owns NO tier-(a) authoritative state — see
/// the module docstring and `📓️wave2-reports/terrain-report.md` for the full classification. No
/// `🧬️mutations` triad exists for it: there is nothing here for one to edit.
pub struct TerrainSessionCore {
    origin_lon: f64,
    origin_lat: f64,
    exaggeration: f64,
    sun: display::TerrainSun,
    elevation: TerrainElevationTiles,
    elevation_grid: Option<TerrainElevationGrid>,
    elevation_grid_mesh: OnceLock<Option<TerrainTileMeshJson>>,
}

impl Default for TerrainSessionCore {
    fn default() -> Self {
        Self { origin_lon: 0.0, origin_lat: 0.0, exaggeration: 1.0, sun: display::TerrainSun::default(), elevation: TerrainElevationTiles::default(), elevation_grid: None, elevation_grid_mesh: OnceLock::new() }
    }
}

const ELEVATION_GRID_TILE: (u32, u32, u32) = (0, 0, 0);

impl TerrainSessionCore {
    /// 🪞 Mirrors `TerrainDescriptorJson.project_origin` (gis-owned artifact field, tier-a there —
    /// see the module docstring) into this render-support cache. Kept as a setter rather than
    /// threading `origin_lon`/`origin_lat` through every call for API compatibility with the current
    /// `♾️infinite/🌍️world` consumer, which this file does not own; see the report's recommended
    /// target shape (drop the setter, pass origin as a parameter) as a `sharedFileRequests` patch.
    pub fn set_project_origin(&mut self, lon: f64, lat: f64) {
        if [lon, lat] != [self.origin_lon, self.origin_lat] {
            self.elevation_grid_mesh.take();
            self.origin_lon = lon;
            self.origin_lat = lat;
        }
    }

    /// 🪞 Mirrors `TerrainDescriptorJson.exaggeration` (gis-owned, tier-a there) — same rationale as
    /// [`Self::set_project_origin`].
    pub fn set_exaggeration(&mut self, exaggeration: f64) {
        let exaggeration = exaggeration.max(0.0);
        if self.exaggeration != exaggeration {
            self.elevation_grid_mesh.take();
            self.exaggeration = exaggeration;
        }
    }

    /// ☀️ Mirrors the window's hillshade sun; decoded elevation tiles are kept.
    pub fn set_sun(&mut self, sun: display::TerrainSun) {
        if self.sun != sun && sun.is_valid() {
            self.elevation_grid_mesh.take();
            self.sun = sun;
        }
    }

    /// 🗺️ Mirrors the scene's embedded elevation grid into this render cache.
    pub fn set_elevation_grid(&mut self, grid: Option<TerrainElevationGrid>) -> bool {
        if grid.as_ref().is_some_and(|grid| !grid.is_valid()) {
            return false;
        }
        if self.elevation_grid != grid {
            self.elevation_grid_mesh.take();
            self.elevation_grid = grid;
        }
        true
    }

    /// 🌐️ Decodes the bounded scene grid at the browser component boundary.
    pub fn set_elevation_grid_json(&mut self, json: &str) -> bool {
        let Ok(grid) = from_json_str(json, JsonMemberPolicy::Reject) else { return false };
        self.set_elevation_grid(Some(grid))
    }

    /// 🔭️ JSON-wrapping shim over the tier-(e) [`visible_tile_coords`] — kept `&self` for API
    /// compatibility; the actual query is pure and argument-driven, not a method of this struct's
    /// mutable state.
    pub fn visible_terrain_tiles_json(&self, camera_json: &str) -> String {
        let camera: CameraRecord = from_json_str(camera_json, JsonMemberPolicy::Reject).unwrap_or_default();
        let coordinates = if self.elevation_grid.is_some() { vec![ELEVATION_GRID_TILE] } else { visible_tile_coords(&camera, self.origin_lon, self.origin_lat) };
        let rows: Vec<VisibleTileRow> = coordinates.into_iter().map(|(z, x, y)| VisibleTileRow { z, x, y, key: tiles::tile_key(z, x, y) }).collect();
        to_json_string(&rows)
    }

    /// 📥️ Decodes and stores one externally-fetched DEM tile — see [`TerrainElevationTiles`] for
    /// why this is an out-of-doctrine resource cache, not tier-(d)/(c) state.
    pub fn upload_elevation_tile(&mut self, z: u32, x: u32, y: u32, bytes: &[u8]) -> bool {
        match decode_terrarium_png(bytes) {
            Ok(image) => {
                self.elevation.by_key.insert(tiles::tile_key(z, x, y), DecodedElevationTile { z, x, y, image });
                true
            }
            Err(_) => false,
        }
    }

    /// 🗑️ Drops one cached tile — a cache eviction, not a `delete-*` mutation: nothing here is
    /// authoritative, so there is nothing to capture for an inverse.
    pub fn evict_terrain_tile(&mut self, z: u32, x: u32, y: u32) {
        self.elevation.by_key.remove(&tiles::tile_key(z, x, y));
    }

    /// 🧭 Check if a decoded elevation tile is ready to build.
    pub fn has_elevation_tile(&self, z: u32, x: u32, y: u32) -> bool {
        if self.elevation_grid.is_some() {
            return (z, x, y) == ELEVATION_GRID_TILE;
        }
        self.elevation.by_key.contains_key(&tiles::tile_key(z, x, y))
    }

    fn tile_mesh(&self, z: u32, x: u32, y: u32) -> Option<Cow<'_, TerrainTileMeshJson>> {
        if let Some(grid) = &self.elevation_grid {
            if (z, x, y) != ELEVATION_GRID_TILE {
                return None;
            }
            let mesh = self.elevation_grid_mesh.get_or_init(|| grid.mesh_lit(self.origin_lon, self.origin_lat, self.exaggeration, self.sun));
            return mesh.as_ref().map(Cow::Borrowed);
        }
        let tile = self.elevation.by_key.get(&tiles::tile_key(z, x, y))?;
        Some(Cow::Owned(build_terrain_tile_mesh(tile, self.origin_lon, self.origin_lat, self.exaggeration, self.sun)))
    }

    /// 🏗️ Supplies owned renderer buffers for native mesh publication.
    pub fn terrain_tile_mesh(&self, z: u32, x: u32, y: u32) -> Option<TerrainTileMeshJson> {
        self.tile_mesh(z, x, y).map(Cow::into_owned)
    }

    /// 🕸️ Publishes terrain buffers across the browser WASM boundary.
    pub fn terrain_tile_mesh_json(&self, z: u32, x: u32, y: u32) -> String {
        self.tile_mesh(z, x, y).map_or_else(|| "null".to_owned(), |mesh| to_json_string(mesh.as_ref()))
    }
}
//#endregion TerrainSession


//#region Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion Tests

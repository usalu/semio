//! 🔎️ A display-sized copy of a large textured mesh for an interactive view; storage and export keep the original.
use super::views::placed_point;
use super::{jpg_engine, png_bytes_from_semio_image, remodeling_display_mesh, semio_image_from_png_bytes, RemodelingDisplay, SemioImageFromJpg};
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{dense_cloud_colours, remodeling_texture_layout, resolve_remodeling_result_mesh, sparse_cloud_colours, MeshSource, RemodelingSnapshot};
use semio_plugin::ArtifactDeserializer;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 🔺️ Triangles of the displayed mesh, delivered as content in window resource pages.
pub const REMODELING_VIEW_TRIANGLES_MAX: usize = 60_000;
/// 🖼️ Longest edge of the displayed colour texture.
pub const REMODELING_VIEW_TEXTURE_EDGE_MAX: u32 = 1024;
/// ☁️ Points of one displayed cloud; a larger cloud is shown evenly thinned.
pub const REMODELING_VIEW_CLOUD_POINTS_MAX: usize = 20_000;
/// 🔺️ Triangles of the coarse mesh a receiver without window resources gets inline in the surface itself.
pub const REMODELING_VIEW_INLINE_TRIANGLES_MAX: usize = 2_000;
/// ☁️ Points of one cloud such a receiver gets.
pub const REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX: usize = 2_000;
/// 🖼️ Longest edge of the texture the coarse mesh takes its vertex colours from.
const SKETCH_COLOUR_EDGE: u32 = 256;

type Bounds = ([f64; 3], [f64; 3]);

/// 👁️ What a Model window shows of a reconstruction: the result mesh and every point layer in their World3d wire form, and the region to frame.
pub struct RemodelingViewData {
    /// 🧊️ The `data` object of the result mesh; `None` while no mesh was reconstructed or imported.
    pub mesh_json: Option<Arc<str>>,
    pub sparse_layer: Option<String>,
    pub dense_layer: Option<String>,
    pub camera_layer: Option<String>,
    pub gcp_layer: Option<String>,
    /// 📦️ The mesh when there is one, otherwise the clouds, otherwise the cameras and control points.
    pub bounds: Option<Bounds>,
    /// 🔁️ Changes exactly when `bounds` or the mesh does.
    pub revision: u32,
}

/// 📐️ Axis bounds of packed points, ignoring the outermost two percent per side of a large set.
fn bounds_of(points: &[f32]) -> Option<Bounds> {
    let mut low = [0.0; 3];
    let mut high = [0.0; 3];
    for axis in 0..3 {
        let mut values: Vec<f32> = points.iter().skip(axis).step_by(3).copied().filter(|value| value.is_finite()).collect();
        values.sort_unstable_by(f32::total_cmp);
        let trim = if values.len() < 100 { 0 } else { values.len() / 50 };
        low[axis] = f64::from(*values.get(trim)?);
        high[axis] = f64::from(values[values.len() - 1 - trim]);
    }
    Some((low, high))
}

/// 📍️ Packed points where the placement puts them.
fn placed_points(mut points: Vec<f32>, scene: &RemodelingSnapshot) -> Vec<f32> {
    if !scene.placement.is_default() {
        for point in points.as_chunks_mut::<3>().0 {
            *point = placed_point(&scene.placement, *point);
        }
    }
    points
}

/// 📦️ The axis-aligned box of the placed corners of `bounds`.
fn placed_bounds((low, high): Bounds, scene: &RemodelingSnapshot) -> Bounds {
    let mut out = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for corner in 0..8 {
        let point = scene.placement.world(std::array::from_fn(|axis| if corner & (1 << axis) == 0 { low[axis] } else { high[axis] }));
        for axis in 0..3 {
            out.0[axis] = out.0[axis].min(point[axis]);
            out.1[axis] = out.1[axis].max(point[axis]);
        }
    }
    out
}

/// 🎨️ A cloud without photo colours, as a running reconstruction publishes it: a tone that reads on light and dark.
const UNCOLOURED_CLOUD_RGB: [u8; 3] = [64, 120, 190];

fn point_layer(id: &str, points: &[f32], colors: Option<&[u8]>, size: f64, points_max: usize) -> Option<String> {
    let count = points.len() / 3;
    if count == 0 {
        return None;
    }
    let stride = count.div_ceil(points_max);
    let positions: Vec<u8> = (0..count).step_by(stride).flat_map(|index| points[index * 3..index * 3 + 3].iter().flat_map(|value| value.to_le_bytes())).collect();
    let coloured = colors.filter(|colors| colors.len() == count * 3).map(|colors| (0..count).step_by(stride).flat_map(|index| colors[index * 3..index * 3 + 3].iter().copied()).collect::<Vec<u8>>());
    let colors = coloured.or_else(|| matches!(id, "remodeling-sparse" | "remodeling-dense").then(|| UNCOLOURED_CLOUD_RGB.repeat(positions.len() / 12)));
    Some(serde_json::json!({ "id": id, "positionsB64": base64_codec::base64_standard_encode(positions), "colorsB64": colors.map(base64_codec::base64_standard_encode), "size": size, "sizeAttenuation": false }).to_string())
}

/// 🎨️ Converts the native RGB channel to the World3d RGBA wire shape without changing an existing RGBA channel.
fn world_mesh_colours<'a>(positions: &[f32], colors: &'a [f32]) -> std::borrow::Cow<'a, [f32]> {
    if !colors.is_empty() && positions.len() % 3 == 0 && colors.len() == positions.len() {
        std::borrow::Cow::Owned(colors.chunks_exact(3).flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 1.0]).collect())
    } else {
        std::borrow::Cow::Borrowed(colors)
    }
}

/// 🧊️ The World3d wire shape of one mesh, numbers written at their `f32` precision.
pub fn remodeling_mesh_data_json(mesh: &MeshData) -> String {
    let floats = |values: &[f32]| serde_json::to_string(values).unwrap_or_else(|_| "[]".into());
    let indices = serde_json::to_string(&mesh.indices).unwrap_or_else(|_| "[]".into());
    let texture = serde_json::to_string(&mesh.paint_texture_base64).unwrap_or_else(|_| "null".into());
    let faces = match mesh.face_ids.is_empty() {
        true => String::new(),
        false => format!(r#","faceIds":{}"#, serde_json::to_string(&mesh.face_ids).unwrap_or_else(|_| "[]".into())),
    };
    format!(r#"{{"positions":{},"normals":{},"colors":{},"indices":{indices},"uvs":{},"paintTextureBase64":{texture}{faces}}}"#, floats(&mesh.positions), floats(&mesh.normals), floats(&world_mesh_colours(&mesh.positions, &mesh.colors)), floats(&mesh.uvs))
}

/// 🗃️ The displayed forms of the latest result mesh, the windowed one and the coarse inline one, derived once per stored content and display mode.
fn view_mesh(scene: &RemodelingSnapshot, display: RemodelingDisplay) -> Option<(Arc<str>, Arc<str>, Bounds)> {
    static LATEST: [Mutex<Option<(String, Arc<str>, Arc<str>, Bounds)>>; 4] = [const { Mutex::new(None) }; 4];
    let result = &scene.results.mesh;
    let texture = result.texture_asset_id.as_deref().and_then(|id| scene.assets.get(id)).map_or("", |handle| handle.child_id.as_str());
    let key = format!("{}|{texture}", result.mesh.child_id);
    let mut latest = LATEST[display as usize].lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, json, sketch, bounds)) = latest.as_ref().filter(|(cached, ..)| *cached == key) {
        return Some((json.clone(), sketch.clone(), *bounds));
    }
    let mesh = resolve_remodeling_result_mesh(scene)?;
    let mut bounds = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for position in mesh.positions.as_chunks::<3>().0 {
        for axis in 0..3 {
            bounds.0[axis] = bounds.0[axis].min(f64::from(position[axis]));
            bounds.1[axis] = bounds.1[axis].max(f64::from(position[axis]));
        }
    }
    let mut preview = remodeling_mesh_preview(&mesh, REMODELING_VIEW_TRIANGLES_MAX, REMODELING_VIEW_TEXTURE_EDGE_MAX);
    preview.face_ids = (0..(preview.indices.len() / 3) as u32).collect();
    let json = displayed_json(preview, display);
    let sketch = displayed_json(remodeling_mesh_sketch(&mesh, REMODELING_VIEW_INLINE_TRIANGLES_MAX), display);
    *latest = Some((key, json.clone(), sketch.clone(), bounds));
    Some((json, sketch, bounds))
}

/// 🎨️ The wire form of `mesh` as `display` shows it.
fn displayed_json(mut mesh: MeshData, display: RemodelingDisplay) -> Arc<str> {
    remodeling_display_mesh(&mut mesh, display);
    remodeling_mesh_data_json(&mesh).into()
}

/// 👁️ The view data of `scene` for a receiver with window resources; the placeholder mesh is never part of it.
pub fn remodeling_view_data(scene: &RemodelingSnapshot, display: RemodelingDisplay) -> RemodelingViewData {
    view_data(scene, display, REMODELING_VIEW_CLOUD_POINTS_MAX, false)
}

/// 🫳️ The view data a receiver without window resources gets inline: the coarse mesh and thinned clouds.
pub fn remodeling_inline_view_data(scene: &RemodelingSnapshot, display: RemodelingDisplay) -> RemodelingViewData {
    view_data(scene, display, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX, true)
}

/// 🪶️ [`remodeling_inline_view_data`] made `steps` times coarser, each step a quarter of the triangles and points, for a view that does not fit one publication.
pub fn remodeling_coarser_view_data(scene: &RemodelingSnapshot, display: RemodelingDisplay, steps: u32) -> RemodelingViewData {
    let mut view = view_data(scene, display, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX >> (2 * steps), true);
    if steps > 0 && view.mesh_json.is_some() {
        view.mesh_json = resolve_remodeling_result_mesh(scene).map(|mesh| displayed_json(remodeling_mesh_sketch(&mesh, REMODELING_VIEW_INLINE_TRIANGLES_MAX >> (2 * steps)), display));
    }
    view
}

/// 🎨️ Redraws the sparse layer of `view` in `colours`, one RGB triple per stored point, thinned to `points_max` like
/// the layer it replaces; colours of another count leave the view as it is.
pub fn remodeling_recolour_sparse(view: &mut RemodelingViewData, scene: &RemodelingSnapshot, colours: &[u8], points_max: usize) {
    let Some(cloud) = scene.results.sparse.as_ref() else { return };
    let points = placed_points(cloud.points.to_f32_vec_from(&scene.durable_artifacts), scene);
    if colours.len() == points.len() {
        view.sparse_layer = point_layer("remodeling-sparse", &points, Some(colours), 3.0, points_max);
    }
}

fn view_data(scene: &RemodelingSnapshot, display: RemodelingDisplay, points_max: usize, inline: bool) -> RemodelingViewData {
    let store = &scene.durable_artifacts;
    let results = &scene.results;
    let colours = sparse_cloud_colours(scene);
    let sparse = results.sparse.as_ref().map(|cloud| (placed_points(cloud.points.to_f32_vec_from(store), scene), colours.as_deref()));
    let dense_colours = dense_cloud_colours(scene);
    let dense = results.dense.as_ref().map(|cloud| (placed_points(cloud.positions.to_f32_vec_from(store), scene), dense_colours.as_deref()));
    let cameras: Vec<f32> = results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).flat_map(|pose| placed_point(&scene.placement, pose.translation)).collect();
    let gcps: Vec<f32> = scene.gcps.iter().flat_map(|gcp| gcp.world_position.map(|coordinate| coordinate as f32)).collect();
    let mesh = view_mesh(scene, display);
    let clouds: Vec<f32> = sparse.iter().chain(&dense).flat_map(|(points, _)| points.iter().copied()).collect();
    let bounds = mesh.as_ref().map(|(.., bounds)| placed_bounds(*bounds, scene)).or_else(|| bounds_of(&clouds)).or_else(|| bounds_of(&[cameras.as_slice(), gcps.as_slice()].concat()));
    let revision = framing_identity(scene).bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    RemodelingViewData {
        sparse_layer: sparse.as_ref().and_then(|(points, colors)| point_layer("remodeling-sparse", points, *colors, 3.0, points_max)),
        dense_layer: dense.as_ref().and_then(|(points, colors)| point_layer("remodeling-dense", points, *colors, 3.0, points_max)),
        camera_layer: point_layer("remodeling-camera-poses", &cameras, None, 6.0, points_max),
        gcp_layer: point_layer("remodeling-gcps", &gcps, None, 10.0, points_max),
        mesh_json: mesh.map(|(json, sketch, _)| if inline { sketch } else { json }),
        bounds,
        revision,
    }
}

/// 🎯️ What a camera framing belongs to: an imported mesh, else the media being reconstructed. It holds while a run grows
/// its result, so a camera the person has moved is not framed again.
fn framing_identity(scene: &RemodelingSnapshot) -> String {
    if scene.results.mesh.source == MeshSource::Imported {
        return scene.results.mesh.mesh.child_id.clone();
    }
    scene.streams.iter().map(|stream| format!("{}:{};", stream.id, stream.frames.len())).collect()
}

/// 🧮️ Connected pieces of the index graph; one piece owns one region of the texture atlas.
fn charts(mesh: &MeshData) -> Vec<u32> {
    fn find(parent: &mut [u32], mut at: u32) -> u32 {
        while parent[at as usize] != at {
            parent[at as usize] = parent[parent[at as usize] as usize];
            at = parent[at as usize];
        }
        at
    }
    let mut parent: Vec<u32> = (0..(mesh.positions.len() / 3) as u32).collect();
    for triangle in mesh.indices.as_chunks::<3>().0 {
        for other in &triangle[1..] {
            let (a, b) = (find(&mut parent, triangle[0]), find(&mut parent, *other));
            parent[a as usize] = b;
        }
    }
    (0..parent.len() as u32).map(|at| find(&mut parent, at)).collect()
}

/// 🕸️ Vertex clustering on a `resolution`-cell grid: positions are shared per cell so charts stay closed, texture coordinates per cell and chart.
/// Beside the clustered mesh: for every triangle of `mesh` the clustered triangle that stands for it, `u32::MAX` for a
/// triangle that collapsed to a line or a point.
fn clustered(mesh: &MeshData, chart: &[u32], resolution: u32) -> (MeshData, Vec<u32>) {
    let mut low = [f32::INFINITY; 3];
    let mut high = [f32::NEG_INFINITY; 3];
    for position in mesh.positions.as_chunks::<3>().0 {
        for axis in 0..3 {
            low[axis] = low[axis].min(position[axis]);
            high[axis] = high[axis].max(position[axis]);
        }
    }
    let size = (0..3).map(|axis| high[axis] - low[axis]).fold(f32::EPSILON, f32::max) / resolution as f32;
    let mut cells: HashMap<[u32; 3], u32> = HashMap::new();
    let mut sums: Vec<([f32; 3], u32)> = Vec::new();
    let cell_of: Vec<u32> = mesh
        .positions
        .as_chunks::<3>()
        .0
        .iter()
        .map(|position| {
            let key = std::array::from_fn(|axis| ((position[axis] - low[axis]) / size) as u32);
            let next = sums.len() as u32;
            let cell = *cells.entry(key).or_insert(next);
            if cell == next {
                sums.push(([0.0; 3], 0));
            }
            let sum = &mut sums[cell as usize];
            for axis in 0..3 {
                sum.0[axis] += position[axis];
            }
            sum.1 += 1;
            cell
        })
        .collect();
    let textured = mesh.uvs.len() / 2 == mesh.positions.len() / 3;
    let coloured = mesh.colors.len() == mesh.positions.len();
    let mut out = MeshData::default();
    let mut vertices: HashMap<(u32, u32), u32> = HashMap::new();
    let mut faces: HashMap<[u32; 3], u32> = HashMap::new();
    let mut owners = Vec::with_capacity(mesh.indices.len() / 3);
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let corners = triangle.map(|index| cell_of[index as usize]);
        if corners[0] == corners[1] || corners[1] == corners[2] || corners[2] == corners[0] {
            owners.push(u32::MAX);
            continue;
        }
        let mut key = corners;
        key.sort_unstable();
        let next_face = (out.indices.len() / 3) as u32;
        let face = *faces.entry(key).or_insert(next_face);
        owners.push(face);
        if face != next_face {
            continue;
        }
        for &index in triangle {
            let index = index as usize;
            let cell = cell_of[index];
            let next = (out.positions.len() / 3) as u32;
            let vertex = *vertices.entry((cell, chart[index])).or_insert(next);
            if vertex == next {
                let (sum, count) = sums[cell as usize];
                out.positions.extend(sum.map(|value| value / count as f32));
                if textured {
                    out.uvs.extend_from_slice(&mesh.uvs[index * 2..index * 2 + 2]);
                }
                if coloured {
                    out.colors.extend_from_slice(&mesh.colors[index * 3..index * 3 + 3]);
                }
            }
            out.indices.push(vertex);
        }
    }
    out.compute_normals();
    (out, owners)
}

/// 🪜️ [`clustered`] on ever coarser grids until at most `max_triangles` triangles remain or the grid cannot get coarser.
fn reduced(mesh: &MeshData, chart: &[u32], max_triangles: usize) -> (MeshData, Vec<u32>) {
    let mut resolution = (max_triangles as f32).sqrt().ceil() as u32;
    let mut out = clustered(mesh, chart, resolution);
    while out.0.indices.len() / 3 > max_triangles && resolution > 2 {
        resolution = resolution * 4 / 5;
        out = clustered(mesh, chart, resolution);
    }
    out
}

/// 🧩️ Gives every collapsed triangle the displayed face of the nearest triangle it reaches over shared corner positions;
/// a part that collapsed as a whole keeps `u32::MAX` and cannot be picked.
fn adopted(mesh: &MeshData, mut owners: Vec<u32>) -> Vec<u32> {
    let mut points: HashMap<[u32; 3], usize> = HashMap::new();
    let point: Vec<usize> = mesh
        .positions
        .as_chunks::<3>()
        .0
        .iter()
        .map(|position| {
            let next = points.len();
            *points.entry(position.map(|value| (value + 0.0).to_bits())).or_insert(next)
        })
        .collect();
    let triangles = mesh.indices.as_chunks::<3>().0;
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); points.len()];
    for (face, corners) in triangles.iter().enumerate() {
        for &corner in corners {
            around[point[corner as usize]].push(face as u32);
        }
    }
    let mut queue: std::collections::VecDeque<usize> = (0..triangles.len()).filter(|&face| owners[face] != u32::MAX).collect();
    let mut spent = vec![false; points.len()];
    while let Some(face) = queue.pop_front() {
        for &corner in &triangles[face] {
            let at = point[corner as usize];
            if std::mem::replace(&mut spent[at], true) {
                continue;
            }
            for &neighbour in &around[at] {
                if owners[neighbour as usize] == u32::MAX {
                    owners[neighbour as usize] = owners[face];
                    queue.push_back(neighbour as usize);
                }
            }
        }
    }
    owners
}

/// 🪞️ The geometry of the displayed copy of the result mesh and, for every stored triangle, the displayed face that stands
/// for it.
pub struct RemodelingDisplayFaces {
    pub positions: Vec<f32>,
    pub indices: Vec<u32>,
    pub owners: Vec<u32>,
}

/// 🔺️ The faces of [`remodeling_mesh_preview`] of `mesh` at [`REMODELING_VIEW_TRIANGLES_MAX`], without its texture.
pub fn remodeling_display_faces(mesh: &MeshData) -> RemodelingDisplayFaces {
    let count = mesh.indices.len() / 3;
    if count <= REMODELING_VIEW_TRIANGLES_MAX {
        return RemodelingDisplayFaces { positions: mesh.positions.clone(), indices: mesh.indices.clone(), owners: (0..count as u32).collect() };
    }
    let bare = MeshData { positions: mesh.positions.clone(), indices: mesh.indices.clone(), ..Default::default() };
    let (mut shown, mut owners) = reduced(&bare, &charts(&bare), REMODELING_VIEW_TRIANGLES_MAX);
    if shown.indices.len() / 3 > REMODELING_VIEW_TRIANGLES_MAX {
        (shown, owners) = reduced(&bare, &vec![0; bare.positions.len() / 3], REMODELING_VIEW_TRIANGLES_MAX);
    }
    RemodelingDisplayFaces { owners: adopted(&bare, owners), positions: shown.positions, indices: shown.indices }
}

/// 🗂️ [`remodeling_display_faces`] of the stored result mesh, derived once per stored content.
pub fn remodeling_result_faces(scene: &RemodelingSnapshot) -> Option<Arc<RemodelingDisplayFaces>> {
    static LATEST: Mutex<Option<(String, Arc<RemodelingDisplayFaces>)>> = Mutex::new(None);
    let key = &scene.results.mesh.mesh.child_id;
    let mut latest = LATEST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, faces)) = latest.as_ref().filter(|(cached, _)| cached == key) {
        return Some(faces.clone());
    }
    let faces = Arc::new(remodeling_display_faces(&resolve_remodeling_result_mesh(scene)?));
    *latest = Some((key.clone(), faces.clone()));
    Some(faces)
}

/// 🎨️ The pixels of a PNG or JPEG texture.
fn texture_pixels(bytes: &[u8]) -> Option<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot> {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        semio_framework_async::poll::resolve_ready(SemioImageFromJpg::deserialize(&jpg_engine::decode_jpg(bytes).ok()?)).ok()
    } else {
        semio_image_from_png_bytes(bytes).ok()
    }
}

/// 🧮️ RGBA pixels averaged over squares of `factor` pixels, with the new width and height; `None` for short pixels.
pub(super) fn box_filtered(source: &[u8], width: usize, height: usize, factor: usize) -> Option<(usize, usize, Vec<u8>)> {
    let (columns, rows) = (width.div_ceil(factor), height.div_ceil(factor));
    let mut pixels = vec![0u8; columns * rows * 4];
    for row in 0..rows {
        for column in 0..columns {
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for y in row * factor..((row + 1) * factor).min(height) {
                for x in column * factor..((column + 1) * factor).min(width) {
                    let at = (y * width + x) * 4;
                    let pixel = source.get(at..at + 4)?;
                    for channel in 0..4 {
                        sum[channel] += u32::from(pixel[channel]);
                    }
                    count += 1;
                }
            }
            for channel in 0..4 {
                pixels[(row * columns + column) * 4 + channel] = (sum[channel] / count) as u8;
            }
        }
    }
    Some((columns, rows, pixels))
}

/// 🖼️ Box-filters a PNG or JPEG down until neither edge exceeds `max_edge`, in its own format; a texture that cannot
/// be read is dropped.
pub fn downscaled(data: &str, max_edge: u32) -> Option<String> {
    let bytes = base64_codec::base64_standard_decode(data.as_bytes()).ok()?;
    downscaled_bytes(&bytes, max_edge, Some(data))
}

/// 🖼️ Reduces encoded original bytes without an intermediate base64 round trip.
pub(super) fn downscaled_bytes(bytes: &[u8], max_edge: u32, original: Option<&str>) -> Option<String> {
    let (mime, width, height) = remodeling_texture_layout(bytes)?;
    let factor = width.max(height).div_ceil(max_edge) as usize;
    if factor <= 1 { return Some(original.map_or_else(|| base64_codec::base64_standard_encode(bytes), str::to_owned)); }
    let mut image = texture_pixels(bytes)?;
    let (width, height) = (image.width as usize, image.height as usize);
    let frame = image.frames.first_mut()?;
    let (columns, rows, pixels) = box_filtered(&frame.rgba8, width, height, factor)?;
    let encoded = if mime == "image/jpeg" {
        let snapshot = semio_s_artifact_stdio_jpg::JpgSnapshot { image: semio_s_artifact_stdio_jpg::JpgImage { width: columns as u32, height: rows as u32, pixels, ..Default::default() }, ..Default::default() };
        jpg_engine::encode_jpg(&snapshot, &jpg_engine::JpgEncodeOptions { quality: 90, ..Default::default() }).ok()?
    } else {
        frame.rgba8 = pixels;
        image.width = columns as u32;
        image.height = rows as u32;
        png_bytes_from_semio_image(&image).ok()?
    };
    Some(base64_codec::base64_standard_encode(encoded))
}

/// 🔎️ `mesh` with at most `max_triangles` triangles and a texture of at most `max_texture_edge` pixels per side. A
/// surface whose charts do not let it shrink that far is shown as its untextured sketch instead.
pub fn remodeling_mesh_preview(mesh: &MeshData, max_triangles: usize, max_texture_edge: u32) -> MeshData {
    let mut preview = if mesh.indices.len() / 3 <= max_triangles {
        mesh.clone()
    } else {
        let mut preview = reduced(mesh, &charts(mesh), max_triangles).0;
        if preview.indices.len() / 3 > max_triangles {
            return remodeling_mesh_sketch(mesh, max_triangles);
        }
        preview.paint_texture_base64 = mesh.paint_texture_base64.clone();
        preview
    };
    preview.paint_texture_base64 = preview.paint_texture_base64.as_deref().and_then(|data| downscaled(data, max_texture_edge));
    preview
}

/// ✏️ `mesh` with at most `max_triangles` triangles and no texture, its colours kept per vertex: the first picture a
/// view shows where the textured preview does not fit.
pub fn remodeling_mesh_sketch(mesh: &MeshData, max_triangles: usize) -> MeshData {
    let mut source = MeshData { positions: mesh.positions.clone(), indices: mesh.indices.clone(), colors: vertex_colours(mesh), ..Default::default() };
    if source.indices.len() / 3 <= max_triangles {
        source.compute_normals();
        return source;
    }
    reduced(&source, &vec![0; source.positions.len() / 3], max_triangles).0
}

/// 🎨️ One colour per vertex: the texture at its coordinates (`v` counted from the bottom), else the mesh's own colours.
fn vertex_colours(mesh: &MeshData) -> Vec<f32> {
    let vertices = mesh.positions.len() / 3;
    let painted = mesh.paint_texture_base64.as_deref().filter(|_| mesh.uvs.len() == vertices * 2).and_then(|data| downscaled(data, SKETCH_COLOUR_EDGE)).and_then(|data| texture_pixels(&base64_codec::base64_standard_decode(data.as_bytes()).ok()?));
    let Some((width, height, frame)) = painted.as_ref().and_then(|image| Some((image.width as usize, image.height as usize, image.frames.first()?))).filter(|(width, height, frame)| *width > 0 && *height > 0 && frame.rgba8.len() == width * height * 4) else {
        return if mesh.colors.len() == mesh.positions.len() { mesh.colors.clone() } else { Vec::new() };
    };
    mesh.uvs
        .as_chunks::<2>()
        .0
        .iter()
        .flat_map(|uv| {
            let x = ((uv[0] * width as f32) as usize).min(width - 1);
            let y = (((1.0 - uv[1]) * height as f32) as usize).min(height - 1);
            let at = (y * width + x) * 4;
            [0, 1, 2].map(|channel| f32::from(frame.rgba8[at + channel]) / 255.0)
        })
        .collect()
}

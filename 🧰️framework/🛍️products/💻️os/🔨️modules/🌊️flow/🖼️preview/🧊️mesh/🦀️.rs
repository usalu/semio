//! 🧊️ Domain-neutral preview meshes: the tolerance ladder, the geometry kernel address, shared mesh identities, fit bounds, the marker meshes of inline geometry and the show modes.

use crate::PreviewInlineGeometry;
use semio_framework::MeshData;
use semio_framework_artifact_flow_flow::{widget_id_for, Widget};

/// 🌊️ The flow-domain id of the geometry extension whose kernel tessellates every preview handle; the host resolves the invocation address through [`geometry_extension_address`].
pub const PREVIEW_GEOMETRY_EXTENSION_ID: &str = "brep";

/// 🔬️ The deflection one LOD step asks the kernel for — the ONE mapping both surfaces read, so an
/// editor mesh and a viewer mesh of the same handle at the same LOD are byte-identical.
pub fn preview_tolerance(lod_mode: &str) -> f64 {
    match lod_mode {
        "coarse" => 0.15,
        "fine" => 0.02,
        _ => 0.05,
    }
}

/// 🪞️ The mesh show mode a display setting (`solid`, `wireframe`, `both`) names.
pub fn preview_show_mode(display: &str) -> &'static str {
    match display {
        "wireframe" => "wireframe",
        "both" => "shaded+edges",
        _ => "solid",
    }
}

/// 🐇️ The tessellation tolerance a quality setting asks for: `automatic` is coarse while a value is being dragged and fine at rest.
pub fn preview_quality_tolerance(quality: &str, moving: bool) -> f64 {
    preview_tolerance(match quality {
        "coarse" | "fine" => quality,
        _ if moving => "coarse",
        _ => "fine",
    })
}

/// ➕️ The geometry kernel's invocation address, resolved through the one translation surface every
/// producer and every status projection shares. Both callers own the same typed miss, so an
/// unaddressable kernel reaches a preview window as `phase: "faulted"` with its own English/German
/// label instead of a per-tick `eprintln!` nobody reads.
pub fn geometry_extension_address() -> Result<String, semio_os_flow::FlowExtensionAddressMiss> {
    semio_os_flow::flow_extension_invocation_address(PREVIEW_GEOMETRY_EXTENSION_ID)
}

#[derive(PartialEq, Eq, Hash)]
enum InlinePreviewMeshKey<'eval> {
    Point([u64; 3]),
    Vector([u64; 3]),
    Plane([u64; 3], [u64; 3]),
    Mesh(&'eval str, &'eval str),
}

impl<'eval> PreviewInlineGeometry<'eval> {
    fn mesh_key(&self) -> InlinePreviewMeshKey<'eval> {
        let coordinates = |values: [f64; 3]| values.map(|value| if value == 0.0 { 0 } else { value.to_bits() });
        match self {
            Self::Point { x, y, z } => InlinePreviewMeshKey::Point(coordinates([*x, *y, *z])),
            Self::Vector { x, y, z } => InlinePreviewMeshKey::Vector(coordinates([*x, *y, *z])),
            Self::Plane { origin, normal } => InlinePreviewMeshKey::Plane(coordinates(*origin), coordinates(*normal)),
            Self::Mesh { preview, data } => InlinePreviewMeshKey::Mesh(preview, data),
        }
    }
}

struct NativePreviewGeometry<'mesh>(&'mesh MeshData);

fn preview_coordinate_bits(value: f32) -> u32 {
    if value == 0.0 { 0 } else { value.to_bits() }
}

impl PartialEq for NativePreviewGeometry<'_> {
    fn eq(&self, other: &Self) -> bool {
        let equal_coordinates = |left: &[f32], right: &[f32]| {
            left.iter().copied().map(preview_coordinate_bits).eq(right.iter().copied().map(preview_coordinate_bits))
        };
        self.0.indices == other.0.indices
            && equal_coordinates(&self.0.positions, &other.0.positions)
            && equal_coordinates(&self.0.edge_positions, &other.0.edge_positions)
    }
}

impl Eq for NativePreviewGeometry<'_> {}

impl std::hash::Hash for NativePreviewGeometry<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.indices.hash(state);
        for coordinates in [&self.0.positions, &self.0.edge_positions] {
            coordinates.len().hash(state);
            for &coordinate in coordinates { preview_coordinate_bits(coordinate).hash(state); }
        }
    }
}

/// 🧩️ Reuses rendered meshes that share an exact retained handle or structured geometric value.
#[derive(Default)]
pub struct PreviewMeshIds<'eval, 'mesh> {
    native: std::collections::HashMap<String, String>,
    inline: std::collections::HashMap<InlinePreviewMeshKey<'eval>, String>,
    native_geometry: std::collections::HashMap<NativePreviewGeometry<'mesh>, String>,
    hover_aliases: std::collections::HashMap<String, String>,
}

impl<'eval, 'mesh> PreviewMeshIds<'eval, 'mesh> {
    /// 🕵️ Resolves the mesh already emitted for a geometry source.
    pub fn get(&self, native: Option<&str>, inline: Option<&PreviewInlineGeometry<'eval>>) -> Option<&String> {
        if let Some(native) = native {
            self.native.get(native)
        } else {
            self.inline.get(&inline?.mesh_key())
        }
    }

    /// 📌️ Records the emitted mesh id against its source.
    pub fn insert(&mut self, native: Option<&str>, inline: Option<&PreviewInlineGeometry<'eval>>, id: String) {
        if let Some(native) = native {
            self.native.insert(native.to_owned(), id);
        } else if let Some(inline) = inline {
            self.inline.insert(inline.mesh_key(), id);
        }
    }
    /// 🪢️ Shares hover across equal native geometry while preserving each mesh's own buffer and identity.
    pub fn track_native_hover(&mut self, mesh: &'mesh MeshData, id: &str) {
        use std::collections::hash_map::Entry;
        match self.native_geometry.entry(NativePreviewGeometry(mesh)) {
            Entry::Occupied(entry) => { self.hover_aliases.insert(id.to_owned(), entry.get().clone()); }
            Entry::Vacant(entry) => { entry.insert(id.to_owned()); }
        }
    }

    /// 📚️ Returns distinct mesh IDs that share an exact pick surface at the preview's identity pose.
    pub fn into_hover_aliases(self) -> std::collections::HashMap<String, String> {
        self.hover_aliases
    }
}

pub fn mesh_has_preview_geometry(data: &MeshData) -> bool {
    (!data.indices.is_empty() && data.positions.len() >= 9) || data.edge_positions.len() >= 6 || (data.positions.len() >= 3 && data.indices.is_empty())
}

/// 🏷️ Every role a published preview mesh may declare, in the order a reader ranks them: a body
/// with triangles, a body that is only a polyline, the axis cross of a point channel, the arrow of
/// a vector channel.
pub const PREVIEW_MESH_ROLES: [&str; 4] = ["solid", "wire", "point", "vector"];

/// 📢️ What ONE published preview mesh is, stamped into the payload beside its geometry so a reader
/// never has to re-derive it from the arrays.
///
/// ⚖️ Geometry on either side of a preview-enabled node gets a world instance. Instances sharing
/// a retained source handle use the same mesh buffer, and the role describes that buffer.
///
/// 🎨️ The role is what the payload CARRIES, not what the channel was named: `apply_show_mode_mesh`
/// strips triangles in `wireframe` mode, and a solid published without them really is a wire on
/// screen. The inline markers keep their own role because their arrays are indistinguishable from a
/// tessellated polyline.
pub fn preview_mesh_role(inline: Option<&PreviewInlineGeometry<'_>>, data: &MeshData) -> &'static str {
    match inline {
        Some(PreviewInlineGeometry::Point { .. }) => "point",
        Some(PreviewInlineGeometry::Vector { .. }) => "vector",
        Some(PreviewInlineGeometry::Plane { .. }) => "wire",
        _ if !data.indices.is_empty() => "solid",
        _ if !data.edge_positions.is_empty() => "wire",
        _ => "point",
    }
}

/// 📦️ The finite world-space limits of the visible buffer lanes.
pub type PreviewBounds = ([f64; 3], [f64; 3]);

/// 📏️ Accumulates fit bounds directly from the same vertex and edge buffers the viewport receives.
pub struct PreviewMeshBounds {
    minimum: [f32; 3],
    maximum: [f32; 3],
}

impl Default for PreviewMeshBounds {
    fn default() -> Self {
        Self { minimum: [f32::INFINITY; 3], maximum: [f32::NEG_INFINITY; 3] }
    }
}

impl PreviewMeshBounds {
    pub fn include(&mut self, mesh: &MeshData) {
        for point in mesh.positions.chunks_exact(3).chain(mesh.edge_positions.chunks_exact(3)) {
            self.include_point([point[0], point[1], point[2]]);
        }
    }

    pub fn include_point(&mut self, point: [f32; 3]) {
        if point.iter().all(|value| value.is_finite()) {
            for (axis, value) in point.into_iter().enumerate() {
                self.minimum[axis] = self.minimum[axis].min(value);
                self.maximum[axis] = self.maximum[axis].max(value);
            }
        }
    }

    pub fn finish(self) -> Option<PreviewBounds> {
        self.minimum[0].is_finite().then(|| (self.minimum.map(f64::from), self.maximum.map(f64::from)))
    }
}

/// 🎯️ Headroom the preview leaves around the delivered bounds — the render hosts' own margin rides
/// on top of the exact fitting distance, so this padding only has to say "do not hug the box".
pub const PREVIEW_FIT_PADDING: f64 = 1.12;

/// 📄️ Which DOCUMENT the preview is framing, as a number the render hosts key their one-shot fit on.
///
/// ⚖️ Hashed over the graph's TOPOLOGY (widget ids, their kinds, the synapse wiring) and never over
/// parameter values: switching example replaces the whole graph, while dragging a slider keeps it,
/// so this is exactly the line between "frame the example the user just opened" and "yank the camera
/// out from under an edit". Every re-evaluation of one example answers the same revision, which is
/// what makes the hosts' framing one-shot at all
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️boot-camera-framing-2026-09-15.md`).
pub fn preview_fit_revision(host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot) -> u32 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |text: &str| {
        for byte in text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    eat(&host_snapshot.schema);
    for widget in &host_snapshot.widgets {
        eat(widget_id_for(widget));
        eat(widget_kind_tag(widget));
    }
    for synapse in &host_snapshot.synapses {
        eat(&synapse.from);
        eat(&synapse.from_port);
        eat(&synapse.to);
        eat(&synapse.to_port);
    }
    (hash >> 32) as u32
}

/// 🔑️ The kind tag [`preview_fit_revision`] hashes per widget — what the node IS, never what it is
/// currently set to.
fn widget_kind_tag(widget: &Widget) -> &str {
    match widget {
        Widget::Neuron { neuron_kind, .. } => neuron_kind.as_str(),
        Widget::InputSlider { .. } => "input.slider",
        Widget::OutputPreview { .. } => "output.preview",
        _ => "widget",
    }
}

/// 🌍️ The `World3dScene.fit_json` every generation3d preview window publishes: frame the delivered
/// bounds once per document, never again while that document is on screen.
pub fn preview_fit_json(host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, bounds: Option<PreviewBounds>) -> String {
    semio_ui_declaration::ui::world3d_fit_json(preview_fit_revision(host_snapshot), PREVIEW_FIT_PADDING, bounds)
}

/// ✏️ Half-extent (world units) of the axis cross drawn for a [`PreviewInlineGeometry::Point`].
const PREVIEW_POINT_MARKER_HALF_EXTENT: f64 = 0.05;

/// 🌀️ A small axis cross at `(x, y, z)` — the point-channel preview marker, built without a kernel
/// round-trip when the coordinates fit in the renderer's vertex format. Carries both `positions`
/// (so `"points"` show mode still has something to draw once
/// [`apply_show_mode_mesh`] strips `edge_positions`) and the cross itself as edges.
pub fn point_marker_mesh(x: f64, y: f64, z: f64) -> MeshData {
    let [x, y, z] = [x, y, z].map(|value| value as f32);
    if ![x, y, z].into_iter().all(f32::is_finite) { return MeshData::default(); }
    let e = PREVIEW_POINT_MARKER_HALF_EXTENT as f32;
    MeshData { positions: vec![x, y, z], edge_positions: vec![x - e, y, z, x + e, y, z, x, y - e, z, x, y + e, z, x, y, z - e, x, y, z + e], ..Default::default() }
}

/// 🧭️ Returns orthonormal tangent axes for a unit direction.
fn marker_tangent_basis(direction: [f64; 3]) -> [[f64; 3]; 2] {
    let [a, b, c] = direction;
    let side = if a.abs() > c.abs() { [-b, a, 0.0] } else { [0.0, -c, b] };
    let norm = side[0].hypot(side[1]).hypot(side[2]);
    let side = side.map(|v| v / norm);
    let [i, j, k] = side;
    let up = [b * k - c * j, c * i - a * k, a * j - b * i];
    [side, up]
}

/// ➡️ Draws a shaft and four fins that meet at the spatial vector's tip, or a cross at the origin
/// when the tip rounds to zero in the renderer's vertex format.
pub fn vector_marker_mesh(x: f64, y: f64, z: f64) -> MeshData {
    let tip = [x, y, z];
    let rendered_tip = tip.map(|value| value as f32);
    if !rendered_tip.into_iter().all(f32::is_finite) { return MeshData::default(); }
    if rendered_tip == [0.0; 3] { return point_marker_mesh(0.0, 0.0, 0.0); }
    let length = x.hypot(y).hypot(z);
    let direction = tip.map(|v| v / length);
    let [side, up] = marker_tangent_basis(direction);
    let mut positions = vec![0.0, 0.0, 0.0];
    positions.extend(rendered_tip);
    let mut edge_positions = positions.clone();
    for axis in [side, up] {
        for sign in [-1.0, 1.0] {
            let base: [f32; 3] = std::array::from_fn(|i| (0.8 * tip[i] + sign * 0.07 * length * axis[i]) as f32);
            edge_positions.extend(rendered_tip);
            edge_positions.extend(base);
            positions.extend(base);
        }
    }
    MeshData { positions, edge_positions, ..Default::default() }
}

/// 📐️ Draws a finite outline and normal for a spatial plane channel.
fn plane_marker_mesh(origin: [f64; 3], normal: [f64; 3]) -> Option<MeshData> {
    if origin.iter().any(|value| !(*value as f32).is_finite()) || normal.iter().any(|value| !value.is_finite()) {
        return None;
    }
    let component = normal.iter().map(|value| value.abs()).fold(0.0_f64, f64::max);
    if component == 0.0 { return None; }
    let scaled = normal.map(|value| value / component);
    let length = scaled[0].hypot(scaled[1]).hypot(scaled[2]);
    let direction = scaled.map(|value| value / length);
    let [side, up] = marker_tangent_basis(direction);
    let corners: [[f32; 3]; 4] = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(u, v)|
        std::array::from_fn(|axis| (origin[axis] + u * side[axis] + v * up[axis]) as f32));
    let [nx, ny, nz] = direction.map(|value| 0.35 * value);
    let normal = vector_marker_mesh(nx, ny, nz);
    let mut positions = Vec::with_capacity(12 + normal.positions.len());
    let mut edge_positions = Vec::with_capacity(24 + normal.edge_positions.len());
    for (corner, next) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        positions.extend(corner);
        edge_positions.extend(corner);
        edge_positions.extend(next);
    }
    let shift = |(i, coordinate): (usize, f32)| (f64::from(coordinate) + origin[i % 3]) as f32;
    positions.extend(normal.positions.into_iter().enumerate().map(shift));
    edge_positions.extend(normal.edge_positions.into_iter().enumerate().map(shift));
    Some(MeshData { positions, edge_positions, ..Default::default() })
}

/// 🧷️ Produces the viewport representation of a structured spatial value.
pub fn inline_preview_mesh(inline: &PreviewInlineGeometry<'_>) -> Option<MeshData> {
    match inline {
        PreviewInlineGeometry::Point { x, y, z } => Some(point_marker_mesh(*x, *y, *z)),
        PreviewInlineGeometry::Vector { x, y, z } => Some(vector_marker_mesh(*x, *y, *z)),
        PreviewInlineGeometry::Plane { origin, normal } => plane_marker_mesh(*origin, *normal),
        PreviewInlineGeometry::Mesh { preview, .. } => decode_preview_mesh_pack(preview),
    }
}

/// 👁️ The shading mode decides which mesh channels survive into the payload at all, so
/// wireframe/points really are cheaper.
pub fn apply_show_mode_mesh(mut data: MeshData, show_mode: &str) -> MeshData {
    let show_mode = match show_mode {
        "solid" | "shaded" | "shaded+edges" | "wireframe" | "points" => show_mode,
        _ => "shaded",
    };
    if matches!(show_mode, "wireframe" | "shaded+edges") && data.edge_positions.is_empty() {
        let mut edges = std::collections::BTreeSet::new();
        for triangle in data.indices.chunks_exact(3) {
            for (a, b) in [(triangle[0], triangle[1]), (triangle[1], triangle[2]), (triangle[2], triangle[0])] {
                if !edges.insert((a.min(b), a.max(b))) { continue; }
                let point = |index: u32| (index as usize).checked_mul(3).and_then(|start| start.checked_add(3).and_then(|end| data.positions.get(start..end)));
                if let (Some(a), Some(b)) = (point(a), point(b)) {
                    data.edge_positions.extend_from_slice(a);
                    data.edge_positions.extend_from_slice(b);
                }
            }
        }
    }
    if !matches!(show_mode, "wireframe" | "points") { return data; }
    let points_only = data.edge_positions.is_empty() && data.indices.is_empty();
    let wireframe = show_mode == "wireframe" && !points_only;
    if wireframe {
        data.component_references.retain_domains(|kind| kind == "edge");
        return MeshData {
            edge_positions: data.edge_positions, edge_ids: data.edge_ids,
            edge_uvs: data.edge_uvs, edge_is_seam: data.edge_is_seam,
            component_references: data.component_references, ..Default::default()
        };
    }
    if data.positions.is_empty() { data.positions = data.edge_positions; }
    data.component_references.retain_domains(|kind| kind == "vertex");
    MeshData {
        positions: data.positions, vertex_ids: data.vertex_ids,
        component_references: data.component_references, ..Default::default()
    }
}

/// 🎒️ Decodes a base64 `pack` mesh body the extension shipped back — the single decode seam every
/// preview reader goes through.
pub fn decode_preview_mesh_pack(base64_body: &str) -> Option<MeshData> {
    let bytes = semio_os_flow::mesh::decode_base64(base64_body).ok()?;
    semio_os_flow::mesh::decode_mesh_pack(&bytes).ok()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️settings/🦀️.rs"]
mod settings_tests;

//! 🔀️ Puzzle pieces and connections to and from the `s.stdio.semio@v1` hub snapshots. Every puzzle artifact maps its snapshot onto [`Assembly`] and back; this crate owns the hub side once.
//!
//! Convention: 3D coordinates and quaternions `[x, y, z, w]` are passed through verbatim (puzzle space is right-handed and Z-up); diagram coordinates are y-down like a `drawing` page.

pub use pack::snapshot::ArtifactPack;
pub use semio_framework_diagnostic::Diagnostic as HubDiagnostic;
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
pub use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
pub use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::SemioGraphSnapshot;
pub use semio_s_artifact_stdio_semio_kit_snapshot::schema::snapshot::SemioKitSnapshot;
pub use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::SemioMeshSnapshot;
pub use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;

use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioQuaternion, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, PathSegment};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind};
use semio_s_artifact_stdio_semio_kit_snapshot::schema::snapshot::{SemioKitConnection, SemioKitDesign, SemioKitPiece, SemioKitType};
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMesh, SemioPrimitive, SemioTopology};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

/// 🧬️ Media type of a representation whose url embeds one `mesh` hub snapshot pack as base64.
pub const MESH_MIME: &str = "application/vnd.semio.mesh";

/// 🔗️ Prefix of a representation url that carries its own geometry.
pub const MESH_DATA_PREFIX: &str = "data:application/vnd.semio.mesh;base64,";

/// 🔘️ One connection point of a piece, in the piece's local frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Port {
    pub id: String,
    pub kind: String,
    pub position: [f64; 3],
    pub direction: [f64; 3],
    pub angle: f64,
}

/// 🧱️ One placed piece: a 3D pose, a diagram placement and its connection points.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
    pub at: [f64; 2],
    pub width: f64,
    pub height: f64,
    pub round: bool,
    pub ports: Vec<Port>,
    pub mesh: String,
}

impl Default for Piece {
    fn default() -> Self {
        Self { id: String::new(), kind: String::new(), label: String::new(), position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3], at: [0.0; 2], width: 48.0, height: 48.0, round: true, ports: Vec::new(), mesh: String::new() }
    }
}

impl Piece {
    /// 📍️ A local point in world space: scaled, rotated, then translated.
    pub fn place(&self, point: [f64; 3]) -> [f64; 3] {
        let turned = rotate(self.rotation, [point[0] * self.scale[0], point[1] * self.scale[1], point[2] * self.scale[2]]);
        [turned[0] + self.position[0], turned[1] + self.position[1], turned[2] + self.position[2]]
    }
}

/// 🔌️ One connection; `from_port` and `to_port` keep the artifact's endpoint strings, `params` are gap, shift, rise, rotation, turn, tilt, x and y.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Link {
    pub id: String,
    pub kind: String,
    pub from: String,
    pub from_port: String,
    pub to: String,
    pub to_port: String,
    pub params: [f64; 8],
}

/// 🏷️ One piece type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kind {
    pub id: String,
    pub name: String,
    pub category: String,
}

/// 🧩️ The content the hubs can hold: types, placed pieces and connections.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Assembly {
    pub kinds: Vec<Kind>,
    pub pieces: Vec<Piece>,
    pub links: Vec<Link>,
}

impl Assembly {
    /// 🧭️ The piece that owns an endpoint: the piece itself, the piece holding that port, or the piece named before the first `:`.
    pub fn owner(&self, endpoint: &str) -> String {
        let named = |id: &str| self.pieces.iter().find(|piece| piece.id == id);
        named(endpoint)
            .or_else(|| self.pieces.iter().find(|piece| piece.ports.iter().any(|port| port.id == endpoint)))
            .or_else(|| endpoint.split_once(':').and_then(|(head, _)| named(head)))
            .map_or_else(|| endpoint.to_string(), |piece| piece.id.clone())
    }

    /// 🏷️ Declared types followed by every type a piece names without declaring it.
    fn all_kinds(&self) -> Vec<Kind> {
        let mut kinds = self.kinds.clone();
        for piece in &self.pieces {
            if !piece.kind.is_empty() && !kinds.iter().any(|kind| kind.id == piece.kind) {
                kinds.push(Kind { id: piece.kind.clone(), name: piece.kind.clone(), category: String::new() });
            }
        }
        kinds
    }
}

/// ⚠️ A warning naming information an edge dropped or could not find.
pub fn warning(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message.into());
    diagnostic.severity = Severity::Warning;
    diagnostic
}

fn rotate(quaternion: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let length = quaternion.iter().map(|part| part * part).sum::<f64>().sqrt();
    if length == 0.0 {
        return v;
    }
    let [x, y, z, w] = quaternion.map(|part| part / length);
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]
}

fn point3(value: [f64; 3]) -> SemioPoint3 {
    SemioPoint3 { x: value[0], y: value[1], z: value[2] }
}

fn array3(value: &SemioPoint3) -> [f64; 3] {
    [value.x, value.y, value.z]
}

//#region 🧰️Kit
/// 🧰️ Types plus one design holding every piece and connection.
pub fn to_kit(assembly: &Assembly) -> (SemioKitSnapshot, Vec<Diagnostic>) {
    let mut kit = SemioKitSnapshot::default();
    kit.types = assembly.all_kinds().into_iter().map(|kind| SemioKitType { id: kind.id, name: kind.name, category: kind.category }).collect();
    if !assembly.pieces.is_empty() {
        kit.designs = vec![SemioKitDesign {
            id: "design".into(),
            name: "design".into(),
            pieces: assembly.pieces.iter().map(|piece| SemioKitPiece {
                id: piece.id.clone(),
                type_id: piece.kind.clone(),
                transform: SemioTransform { translation: point3(piece.position), rotation: SemioQuaternion { x: piece.rotation[0], y: piece.rotation[1], z: piece.rotation[2], w: piece.rotation[3] }, scale: point3(piece.scale) },
            }).collect(),
            connections: assembly.links.iter().map(|link| SemioKitConnection { id: link.id.clone(), connecting_piece_id: link.from.clone(), connecting_port: link.from_port.clone(), connected_piece_id: link.to.clone(), connected_port: link.to_port.clone() }).collect(),
        }];
    }
    let mut diagnostics = Vec::new();
    if assembly.pieces.iter().any(|piece| !piece.ports.is_empty() || !piece.mesh.is_empty() || !piece.label.is_empty()) {
        diagnostics.push(warning("puzzle.kit.piece-detail-dropped", "kit keeps piece type and transform; port geometry, representations, labels and diagram placement are dropped"));
    }
    if assembly.links.iter().any(|link| link.params.iter().any(|value| *value != 0.0) || !link.kind.is_empty()) {
        diagnostics.push(warning("puzzle.kit.connection-detail-dropped", "kit keeps connected ports; connection types, offsets and angles are dropped"));
    }
    (kit, diagnostics)
}

/// 🧰️ The pieces of every design; design ids prefix piece ids only when several designs would collide.
pub fn from_kit(kit: &SemioKitSnapshot) -> (Assembly, Vec<Diagnostic>) {
    let mut assembly = Assembly { kinds: kit.types.iter().map(|kind| Kind { id: kind.id.clone(), name: kind.name.clone(), category: kind.category.clone() }).collect(), ..Assembly::default() };
    let several = kit.designs.len() > 1;
    let mut diagnostics = Vec::new();
    for design in &kit.designs {
        let scoped = |id: &str| if several { format!("{}/{id}", design.id) } else { id.to_string() };
        for piece in &design.pieces {
            let t = &piece.transform;
            assembly.pieces.push(Piece { id: scoped(&piece.id), kind: piece.type_id.clone(), position: array3(&t.translation), rotation: [t.rotation.x, t.rotation.y, t.rotation.z, t.rotation.w], scale: array3(&t.scale), at: [t.translation.x, t.translation.y], ..Piece::default() });
        }
        for link in &design.connections {
            assembly.links.push(Link { id: scoped(&link.id), from: scoped(&link.connecting_piece_id), from_port: link.connecting_port.clone(), to: scoped(&link.connected_piece_id), to_port: link.connected_port.clone(), ..Link::default() });
        }
    }
    if several {
        diagnostics.push(warning("puzzle.kit.designs-merged", "several kit designs were merged into one puzzle"));
    }
    if !kit.objects.is_empty() || !kit.models.is_empty() || kit.properties.is_some() || !kit.representations.is_empty() {
        diagnostics.push(warning("puzzle.kit.links-dropped", "kit objects, models, properties and representation links were not imported"));
    }
    if !assembly.pieces.is_empty() {
        diagnostics.push(warning("puzzle.kit.ports-missing", "a kit carries no port geometry or piece representations"));
    }
    (assembly, diagnostics)
}
//#endregion 🧰️Kit

//#region 🕸️Graph
fn text(value: &str) -> SemioValue {
    SemioValue::Str { value: value.to_string() }
}

fn number(value: f64) -> SemioValue {
    SemioValue::Float { lexeme: value.to_string() }
}

fn numbers(values: &[f64]) -> SemioValue {
    SemioValue::List { items: values.iter().map(|value| number(*value)).collect() }
}

fn entry(key: &str, value: SemioValue) -> SemioValueEntry {
    SemioValueEntry { key: key.to_string(), value }
}

fn find<'a>(entries: &'a [SemioValueEntry], key: &str) -> Option<&'a SemioValue> {
    entries.iter().find(|entry| entry.key == key).map(|entry| &entry.value)
}

fn as_number(value: &SemioValue) -> Option<f64> {
    match value {
        SemioValue::Float { lexeme } | SemioValue::Int { lexeme } => lexeme.parse().ok(),
        _ => None,
    }
}

fn read<const N: usize>(entries: &[SemioValueEntry], key: &str, default: [f64; N]) -> [f64; N] {
    let Some(SemioValue::List { items }) = find(entries, key) else { return default };
    let values: Vec<f64> = items.iter().filter_map(as_number).collect();
    values.try_into().unwrap_or(default)
}

fn read_text(entries: &[SemioValueEntry], key: &str) -> String {
    match find(entries, key) {
        Some(SemioValue::Str { value }) => value.clone(),
        _ => String::new(),
    }
}

/// 🕸️ One node per piece with its ports, one edge per connection; poses and offsets travel as properties.
pub fn to_graph(assembly: &Assembly) -> SemioGraphSnapshot {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = assembly.pieces.iter().map(|piece| SemioGraphNode {
        id: GraphNodeId::new(piece.id.clone()),
        kind: piece.kind.clone(),
        label: piece.label.clone(),
        position: SemioPoint2 { x: piece.at[0], y: piece.at[1] },
        width: piece.width,
        height: piece.height,
        ports: piece.ports.iter().map(|port| SemioGraphPort { name: port.id.clone(), kind: SemioGraphPortKind::InOut, category: port.kind.clone(), properties: vec![entry("position", numbers(&port.position)), entry("direction", numbers(&port.direction)), entry("angle", numbers(&[port.angle]))] }).collect(),
        properties: vec![entry("position", numbers(&piece.position)), entry("rotation", numbers(&piece.rotation)), entry("scale", numbers(&piece.scale)), entry("round", SemioValue::Bool { value: piece.round }), entry("mesh", text(&piece.mesh))],
    }).collect();
    graph.edges = assembly.links.iter().map(|link| SemioGraphEdge {
        id: GraphEdgeId::new(link.id.clone()),
        source: GraphNodeId::new(link.from.clone()),
        target: GraphNodeId::new(link.to.clone()),
        kind: link.kind.clone(),
        label: String::new(),
        source_port: Some(link.from_port.clone()).filter(|port| !port.is_empty()),
        target_port: Some(link.to_port.clone()).filter(|port| !port.is_empty()),
        properties: vec![entry("params", numbers(&link.params))],
    }).collect();
    graph
}

/// 🕸️ Pieces from nodes and connections from edges; a node without a pose lies flat at its diagram position.
pub fn from_graph(graph: &SemioGraphSnapshot) -> (Assembly, Vec<Diagnostic>) {
    let mut diagnostics = Vec::new();
    let mut posed = true;
    let pieces = graph.nodes.iter().map(|node| {
        posed &= find(&node.properties, "position").is_some();
        let base = Piece::default();
        Piece {
            id: node.id.value.clone(),
            kind: node.kind.clone(),
            label: node.label.clone(),
            position: read(&node.properties, "position", [node.position.x, node.position.y, 0.0]),
            rotation: read(&node.properties, "rotation", base.rotation),
            scale: read(&node.properties, "scale", base.scale),
            at: [node.position.x, node.position.y],
            width: node.width,
            height: node.height,
            round: !matches!(find(&node.properties, "round"), Some(SemioValue::Bool { value: false })),
            ports: node.ports.iter().map(|port| Port { id: port.name.clone(), kind: port.category.clone(), position: read(&port.properties, "position", [0.0; 3]), direction: read(&port.properties, "direction", [0.0; 3]), angle: read(&port.properties, "angle", [0.0])[0] }).collect(),
            mesh: read_text(&node.properties, "mesh"),
        }
    }).collect();
    let links = graph.edges.iter().map(|edge| Link {
        id: edge.id.value.clone(),
        kind: edge.kind.clone(),
        from: edge.source.value.clone(),
        from_port: edge.source_port.clone().unwrap_or_else(|| edge.source.value.clone()),
        to: edge.target.value.clone(),
        to_port: edge.target_port.clone().unwrap_or_else(|| edge.target.value.clone()),
        params: read(&edge.properties, "params", [0.0; 8]),
    }).collect();
    if !posed {
        diagnostics.push(warning("puzzle.graph.pose-missing", "nodes without a 3D pose lie flat at their diagram position"));
    }
    if graph.edges.iter().any(|edge| !edge.label.is_empty()) {
        diagnostics.push(warning("puzzle.graph.edge-label-dropped", "puzzle connections carry no labels"));
    }
    (Assembly { kinds: Vec::new(), pieces, links }, diagnostics)
}
//#endregion 🕸️Graph

//#region 📊️Table
/// 📊️ One row per piece: id, type, label, pose, diagram position and representation url.
pub fn to_table(assembly: &Assembly) -> (SemioTableSnapshot, Vec<Diagnostic>) {
    let strings = ["id", "type", "label"];
    let numbers = ["x", "y", "z", "qx", "qy", "qz", "qw", "sx", "sy", "sz", "u", "v"];
    let column = |name: &str, kind: SemioTableCellKind| SemioTableColumn { name: name.to_string(), kind };
    let mut table = SemioTableSnapshot::default();
    table.columns = strings.iter().map(|name| column(name, SemioTableCellKind::Str)).chain(numbers.iter().map(|name| column(name, SemioTableCellKind::Float))).chain([column("representation", SemioTableCellKind::Str)]).collect();
    table.rows = assembly.pieces.iter().map(|piece| SemioTableRow {
        cells: [text(&piece.id), text(&piece.kind), text(&piece.label)].into_iter().chain(piece.position.iter().chain(&piece.rotation).chain(&piece.scale).chain(&piece.at).map(|value| number(*value))).chain([text(&piece.mesh)]).collect(),
    }).collect();
    let dropped = !assembly.links.is_empty() || assembly.pieces.iter().any(|piece| !piece.ports.is_empty());
    (table, dropped.then(|| warning("puzzle.table.connections-dropped", "a piece list holds no connections or ports")).into_iter().collect())
}
//#endregion 📊️Table

//#region 🔺️Mesh
/// 🎁️ A representation url that embeds `mesh`.
pub fn embed_mesh(mesh: &SemioMeshSnapshot) -> String {
    format!("{MESH_DATA_PREFIX}{}", semio_framework_io_base64::base64_standard_encode(mesh.encode_pack()))
}

/// 🎁️ The geometry a representation url embeds; `None` for every other url.
pub fn embedded_mesh(url: &str) -> Option<Result<SemioMeshSnapshot, String>> {
    let encoded = url.strip_prefix(MESH_DATA_PREFIX)?;
    Some(semio_framework_io_base64::base64_standard_decode(encoded).map_err(|_| "representation url is not base64".to_string()).and_then(|bytes| SemioMeshSnapshot::decode_pack(&bytes).map_err(|_| "representation url holds no mesh pack".to_string())))
}

fn placed(piece: &Piece, primitive: &SemioPrimitive) -> SemioPrimitive {
    let mut out = primitive.clone();
    out.id = format!("{}/{}", piece.id, primitive.id);
    out.positions = primitive.positions.iter().map(|p| point3(piece.place(array3(p)))).collect();
    out.normals = primitive.normals.iter().map(|n| {
        let turned = rotate(piece.rotation, [n.x / piece.scale[0], n.y / piece.scale[1], n.z / piece.scale[2]]);
        let length = turned.iter().map(|part| part * part).sum::<f64>().sqrt();
        point3(if length > 0.0 { turned.map(|part| part / length) } else { turned })
    }).collect();
    if piece.scale.iter().product::<f64>() < 0.0 && out.topology == SemioTopology::Triangles {
        if out.indices.is_empty() {
            out.indices = (0..out.positions.len() as u32).collect();
        }
        out.indices.chunks_exact_mut(3).for_each(|triangle| triangle.swap(1, 2));
    }
    out.material_id = primitive.material_id.as_ref().map(|id| format!("{}/{id}", piece.id));
    out
}

/// 🔺️ One mesh per piece in world coordinates. A piece without embedded geometry contributes its origin and port points and a warning.
pub fn to_mesh<E>(assembly: &Assembly, checkpoint: &mut dyn FnMut() -> Result<(), E>) -> Result<(SemioMeshSnapshot, Vec<Diagnostic>), E> {
    let mut out = SemioMeshSnapshot::default();
    let mut diagnostics = Vec::new();
    for piece in &assembly.pieces {
        checkpoint()?;
        let source = match embedded_mesh(&piece.mesh) {
            Some(Ok(source)) => Some(source),
            Some(Err(reason)) => {
                diagnostics.push(warning("puzzle.mesh.representation-unreadable", format!("piece {:?}: {reason}", piece.id)));
                None
            }
            None => None,
        };
        let primitives = match source {
            Some(source) => {
                out.materials.extend(source.materials.into_iter().map(|mut material| {
                    material.id = format!("{}/{}", piece.id, material.id);
                    for texture in [&mut material.base_color_texture, &mut material.metallic_roughness_texture, &mut material.normal_texture, &mut material.occlusion_texture, &mut material.emissive_texture] {
                        *texture = texture.as_ref().map(|id| format!("{}/{id}", piece.id));
                    }
                    material
                }));
                out.textures.extend(source.textures.into_iter().map(|mut texture| {
                    texture.id = format!("{}/{}", piece.id, texture.id);
                    texture
                }));
                source.meshes.iter().flat_map(|mesh| mesh.primitives.iter().map(|primitive| placed(piece, primitive))).collect()
            }
            None => {
                let points = std::iter::once([0.0; 3]).chain(piece.ports.iter().map(|port| port.position)).map(|p| point3(piece.place(p))).collect();
                diagnostics.push(warning("puzzle.mesh.geometry-not-embedded", format!("piece {:?}: the document holds no geometry for representation {:?}; only its origin and connection points are placed", piece.id, piece.mesh)));
                vec![SemioPrimitive { id: format!("{}/points", piece.id), topology: SemioTopology::Points, positions: points, ..SemioPrimitive::default() }]
            }
        };
        out.meshes.push(SemioMesh { id: piece.id.clone(), primitives });
    }
    if !assembly.links.is_empty() {
        diagnostics.push(warning("puzzle.mesh.connections-dropped", "a mesh holds no connections"));
    }
    Ok((out, diagnostics))
}

/// 🔺️ One type and one piece per mesh; the type's representation embeds that mesh, so the geometry survives.
pub fn from_mesh(mesh: &SemioMeshSnapshot) -> (Assembly, Vec<Diagnostic>) {
    let mut assembly = Assembly::default();
    for (index, part) in mesh.meshes.iter().enumerate() {
        let id = if part.id.is_empty() || assembly.pieces.iter().any(|piece| piece.id == part.id) { format!("mesh-{index}") } else { part.id.clone() };
        let mut single = SemioMeshSnapshot::default();
        single.meshes = vec![part.clone()];
        single.materials = mesh.materials.iter().filter(|material| part.primitives.iter().any(|primitive| primitive.material_id.as_deref() == Some(&material.id))).cloned().collect();
        single.textures = mesh.textures.iter().filter(|texture| single.materials.iter().any(|material| [&material.base_color_texture, &material.metallic_roughness_texture, &material.normal_texture, &material.occlusion_texture, &material.emissive_texture].into_iter().any(|used| used.as_deref() == Some(texture.id.as_str())))).cloned().collect();
        assembly.kinds.push(Kind { id: id.clone(), name: id.clone(), category: String::new() });
        assembly.pieces.push(Piece { id: id.clone(), kind: id, mesh: embed_mesh(&single), ..Piece::default() });
    }
    let diagnostics = if assembly.pieces.is_empty() { Vec::new() } else { vec![warning("puzzle.mesh.structure-missing", "a mesh holds no connection points, connections or piece poses; each mesh became one piece at the origin")] };
    (assembly, diagnostics)
}
//#endregion 🔺️Mesh

//#region 🖊️Drawing
type Affine = [f64; 6];

fn apply(m: Affine, p: &SemioPoint2) -> [f64; 2] {
    [m[0] * p.x + m[2] * p.y + m[4], m[1] * p.x + m[3] * p.y + m[5]]
}

fn compose(outer: Affine, t: &SemioTransform) -> Affine {
    let angle = 2.0 * t.rotation.z.atan2(t.rotation.w);
    let (sin, cos) = angle.sin_cos();
    let inner = [cos * t.scale.x, sin * t.scale.x, -sin * t.scale.y, cos * t.scale.y, t.translation.x, t.translation.y];
    [
        outer[0] * inner[0] + outer[2] * inner[1],
        outer[1] * inner[0] + outer[3] * inner[1],
        outer[0] * inner[2] + outer[2] * inner[3],
        outer[1] * inner[2] + outer[3] * inner[3],
        outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
        outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
    ]
}

struct Outline {
    center: [f64; 2],
    width: f64,
    height: f64,
    round: bool,
}

fn outline(segments: &[PathSegment], matrix: Affine) -> Option<Outline> {
    let mut points: Vec<[f64; 2]> = Vec::new();
    let mut radius = None;
    let (mut arcs, mut straight, mut closed) = (0, 0, false);
    for segment in segments {
        match segment {
            PathSegment::MoveTo { to } => points.push(apply(matrix, to)),
            PathSegment::LineTo { to } => {
                straight += 1;
                points.push(apply(matrix, to));
            }
            PathSegment::CubicTo { c1, c2, to } => {
                straight += 1;
                points.extend([apply(matrix, c1), apply(matrix, c2), apply(matrix, to)]);
            }
            PathSegment::QuadTo { c, to } => {
                straight += 1;
                points.extend([apply(matrix, c), apply(matrix, to)]);
            }
            PathSegment::ArcTo { rx, ry, to, .. } => {
                arcs += 1;
                radius = (rx == ry).then(|| *rx * matrix[0].hypot(matrix[1]));
                points.push(apply(matrix, to));
            }
            PathSegment::Close => closed = true,
        }
    }
    let first = *points.first()?;
    closed |= points.len() > 2 && points.last() == Some(&first);
    if !closed {
        return None;
    }
    let (min, max) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let center = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    if let (2, 0, Some(radius)) = (arcs, straight, radius) {
        return Some(Outline { center, width: 2.0 * radius, height: 2.0 * radius, round: true });
    }
    let (width, height) = (max[0] - min[0], max[1] - min[1]);
    (width > 0.0 && height > 0.0).then_some(Outline { center, width, height, round: arcs > 0 })
}

/// 🖊️ One piece per closed outline, placed at its box centre. Text, images, open lines and frames are not guessed into structure.
pub fn from_drawing<E>(drawing: &SemioDrawingSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), E>) -> Result<(Assembly, Vec<Diagnostic>), E> {
    let mut assembly = Assembly::default();
    let (mut texts, mut images, mut lines, mut frames) = (0usize, 0usize, 0usize, 0usize);
    let mut stack: Vec<(&DrawNode, Affine)> = drawing.layers.iter().rev().filter(|layer| layer.visible).map(|layer| (&layer.root, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0])).collect();
    while let Some((node, matrix)) = stack.pop() {
        checkpoint()?;
        match node {
            DrawNode::Group { transform, children } => {
                let matrix = compose(matrix, transform);
                stack.extend(children.iter().rev().map(|child| (child, matrix)));
            }
            DrawNode::Text { .. } => texts += 1,
            DrawNode::Image { .. } => images += 1,
            DrawNode::Path { style, .. } if style.as_deref() == Some("diagram-frame") => frames += 1,
            DrawNode::Path { segments, .. } => match outline(segments, matrix) {
                Some(shape) => {
                    let id = format!("shape-{}", assembly.pieces.len() + 1);
                    assembly.pieces.push(Piece { id, position: [shape.center[0], shape.center[1], 0.0], at: shape.center, width: shape.width, height: shape.height, round: shape.round, ..Piece::default() });
                }
                None => lines += 1,
            },
        }
    }
    let diagnostics = [(texts, "text runs"), (images, "images"), (lines, "open or degenerate paths"), (frames, "diagram frames")]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| warning("puzzle.drawing.content-dropped", format!("{count} {what} were not imported")))
        .chain((!assembly.pieces.is_empty()).then(|| warning("puzzle.drawing.structure-missing", "a drawing holds no piece types or connections")))
        .collect();
    Ok((assembly, diagnostics))
}
//#endregion 🖊️Drawing

//#region 🚪️Edges
/// 📤️ A lossy `IoEntry` serializer into one dialect: `$convert` maps the snapshot to the target snapshot and its warnings.
#[macro_export]
macro_rules! hub_export {
    ($name:ident, $snapshot:ty => $target:ty, ($kind:literal, $standard:literal, $subset:literal), $convert:expr) => {
        pub struct $name;
        impl semio_os_kernel::io::io_mechanism::Serializer<$snapshot> for $name {
            const INTO: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: $kind, standard: semio_framework_artifact_reference::StandardId($standard), subset: semio_framework_artifact_reference::SubsetId($subset) };
            const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Lossy;
            async fn serialize(from: &$snapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
                control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
                let convert: fn(&$snapshot, &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> Result<($target, Vec<$crate::HubDiagnostic>), semio_framework_value::ValueError> = $convert;
                let (value, diagnostics) = convert(from, control).map_err(semio_framework::io_schema::IoError::from_value_error)?;
                Ok(semio_framework::io_schema::IoOutcome { value: semio_framework::io_schema::IoPayload::Binary($crate::ArtifactPack::encode_pack(&value)), diagnostics })
            }
        }
    };
}

/// 📥️ A lossy `IoEntry` deserializer from one dialect: `$convert` maps the decoded source snapshot to the artifact snapshot and its warnings.
#[macro_export]
macro_rules! hub_import {
    ($name:ident, $source:ty => $snapshot:ty, ($kind:literal, $standard:literal, $subset:literal), $convert:expr) => {
        impl semio_os_kernel::io::io_mechanism::Deserializer<$snapshot> for $name {
            const FROM: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: $kind, standard: semio_framework_artifact_reference::StandardId($standard), subset: semio_framework_artifact_reference::SubsetId($subset) };
            const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Lossy;
            async fn deserialize(payload: &semio_framework::io_schema::IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<$snapshot> {
                control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
                let refused = |message: String| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message));
                let semio_framework::io_schema::IoPayload::Binary(bytes) = payload else { return Err(refused(concat!("expected a binary ", $subset, " pack").to_string())) };
                let source = <$source as $crate::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(format!("{error:?}")))?;
                let convert: fn($source, &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> Result<($snapshot, Vec<$crate::HubDiagnostic>), semio_framework_value::ValueError> = $convert;
                let (value, diagnostics) = convert(source, control).map_err(semio_framework::io_schema::IoError::from_value_error)?;
                Ok(semio_framework::io_schema::IoOutcome { value, diagnostics })
            }
        }
    };
}
//#endregion 🚪️Edges

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

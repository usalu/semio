//! 🎛️ Pure mesh editing operations. Every operation takes a mesh, a [`MeshSelection`] and typed parameters and returns a new mesh
//! or a [`MeshFault`]; the input is never touched, so a live preview and the confirmed edit are the same call. Operations work on a
//! polygon view that carries the provenance of every vertex, corner, edge and face, so UVs, seams, attributes, materials,
//! textures and shading of untouched faces survive every edit.

use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, MeshModelingStep, VertexId};

#[path = "⛽️stepping/🦀️.rs"]
mod stepping;
#[path = "🧱️polygon/🦀️.rs"]
mod polygon;
#[path = "✂️extrude/🦀️.rs"]
mod extrude;
#[path = "🪚️bevel/🦀️.rs"]
mod bevel;
#[path = "🔳️subdivide/🦀️.rs"]
mod subdivide;
#[path = "🧲️weld/🦀️.rs"]
mod weld;
#[path = "🔪️cut/🦀️.rs"]
mod cut;
#[path = "🪶️decimate/🦀️.rs"]
mod decimate;
#[path = "🎯️select/🦀️.rs"]
mod select;
#[path = "🧊️primitives/🦀️.rs"]
mod primitives;
#[path = "🗿️object/🦀️.rs"]
mod object;

pub use bevel::{bevel, BevelParams};
pub use cut::{element_points, knife_path, bridge, fill_holes, knife, recalculate_normals, triangulate, triangulate_stepped, KnifeParams};
pub use decimate::{decimate, decimate_stepped, DecimateParams};
pub use extrude::{extrude, inset, ExtrudeParams, InsetParams};
pub use object::{join, join_stepped, place, statistics, MeshStatistics, Placement};
pub use primitives::{primitive, PrimitiveKind, PrimitiveParams};
pub use select::{grow, invert_selection, linked, loop_selection, ring_selection, select_all, select_similar, shrink, SimilarBy};
pub use stepping::{Fuel, Stepped, FUEL_CHUNK};
pub use subdivide::{loop_cut, subdivide, subdivide_stepped, LoopCutParams, SubdivideParams};
pub use weld::{delete, dissolve, merge, mirror, MergeMode, MergeParams, MirrorParams};

use polygon::Poly;

//#region 🔖️Selection
/// 🎯️ What an operation works on. Edge ids are half-edge ids, either of the pair names the edge.
#[derive(Clone, Debug, PartialEq)]
pub enum MeshSelection {
    All,
    Vertices(Vec<VertexId>),
    Edges(Vec<EdgeId>),
    Faces(Vec<FaceId>),
}

impl MeshSelection {
    /// 🫥️ Whether no element is named.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::All => false,
            Self::Vertices(ids) => ids.is_empty(),
            Self::Edges(ids) => ids.is_empty(),
            Self::Faces(ids) => ids.is_empty(),
        }
    }
}

/// 📦️ The result of one operation: the new mesh and the elements to select after confirming.
#[derive(Clone, Debug)]
pub struct MeshEdit {
    pub mesh: HalfedgeMesh,
    pub selection: MeshSelection,
}

/// 🚦️ The result of every operation.
pub type MeshOperationResult = Result<MeshEdit, MeshFault>;
//#endregion 🔖️Selection

/// 🎯️ The vertices a selection names, in kernel ids.
pub fn selected_vertices(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<Vec<u32>, MeshFault> {
    Ok(Poly::load(mesh).vertices_of(selection)?.into_iter().map(|vertex| vertex as u32).collect())
}

/// 🎯️ The faces a selection names: the named faces, or those whose whole boundary is selected.
pub fn selected_faces(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Result<Vec<u32>, MeshFault> {
    Ok(Poly::load(mesh).faces_of(selection)?.into_iter().map(|face| face as u32).collect())
}

//#region 🔖️Fault
/// 🚨️ Why an operation refused, with a localized cause and remedy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshFault {
    NothingSelected,
    NeedFaces,
    NeedEdges,
    NeedVertices,
    NeedTwoVertices,
    UnknownElement,
    InvalidParameter,
    NoChange,
    AmountTooLarge,
    NonManifold,
    Degenerate,
    NeedInteriorEdge,
    NeedQuad,
    NeedHole,
    NeedTwoLoops,
    MirrorOverlap,
    TooLarge,
    Empty,
    KnifeNoSurface,
    MaterialConflict,
}

impl MeshFault {
    /// 🔖️ Stable language-neutral code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NothingSelected => "nothing-selected",
            Self::NeedFaces => "need-faces",
            Self::NeedEdges => "need-edges",
            Self::NeedVertices => "need-vertices",
            Self::NeedTwoVertices => "need-two-vertices",
            Self::UnknownElement => "unknown-element",
            Self::InvalidParameter => "invalid-parameter",
            Self::NoChange => "no-change",
            Self::AmountTooLarge => "amount-too-large",
            Self::NonManifold => "non-manifold",
            Self::Degenerate => "degenerate",
            Self::NeedInteriorEdge => "need-interior-edge",
            Self::NeedQuad => "need-quad",
            Self::NeedHole => "need-hole",
            Self::NeedTwoLoops => "need-two-loops",
            Self::MirrorOverlap => "mirror-overlap",
            Self::TooLarge => "too-large",
            Self::Empty => "empty-mesh",
            Self::KnifeNoSurface => "knife-off-surface",
            Self::MaterialConflict => "material-conflict",
        }
    }

    /// 🌐️ Cause and remedy in English and German.
    pub const fn message(&self) -> (&'static str, &'static str) {
        match self {
            Self::NothingSelected => ("Nothing is selected. Select something first.", "Nichts ist ausgewählt. Wählen Sie zuerst etwas aus."),
            Self::NeedFaces => ("No face is selected. Switch to face mode and select faces.", "Keine Fläche ist ausgewählt. Wechseln Sie in den Flächenmodus und wählen Sie Flächen aus."),
            Self::NeedEdges => ("No edge is selected. Switch to edge mode and select edges.", "Keine Kante ist ausgewählt. Wechseln Sie in den Kantenmodus und wählen Sie Kanten aus."),
            Self::NeedVertices => ("No vertex is selected. Switch to vertex mode and select vertices.", "Kein Eckpunkt ist ausgewählt. Wechseln Sie in den Eckpunktmodus und wählen Sie Eckpunkte aus."),
            Self::NeedTwoVertices => ("Merging needs at least two vertices. Select more vertices.", "Zum Verschmelzen sind mindestens zwei Eckpunkte nötig. Wählen Sie weitere Eckpunkte aus."),
            Self::UnknownElement => ("The selection names elements that no longer exist. Select again.", "Die Auswahl nennt Elemente, die es nicht mehr gibt. Wählen Sie neu aus."),
            Self::InvalidParameter => ("A value is out of range. Enter a positive, finite number.", "Ein Wert liegt außerhalb des Bereichs. Geben Sie eine positive, endliche Zahl ein."),
            Self::NoChange => ("The operation would not change anything. Change the selection or the values.", "Die Operation würde nichts ändern. Ändern Sie die Auswahl oder die Werte."),
            Self::AmountTooLarge => ("The amount is too large for this geometry. Use a smaller value.", "Der Betrag ist für diese Geometrie zu groß. Verwenden Sie einen kleineren Wert."),
            Self::NonManifold => ("The result would have an edge shared by more than two faces. Change the selection.", "Das Ergebnis hätte eine Kante mit mehr als zwei Flächen. Ändern Sie die Auswahl."),
            Self::Degenerate => ("The geometry here is degenerate. Merge or remove collapsed elements first.", "Die Geometrie ist hier entartet. Verschmelzen oder entfernen Sie zuerst zusammengefallene Elemente."),
            Self::NeedInteriorEdge => ("Only edges between two faces can be used here. Select inner edges.", "Hier gehen nur Kanten zwischen zwei Flächen. Wählen Sie innere Kanten aus."),
            Self::NeedQuad => ("A loop cut needs an edge of a four-sided face. Select such an edge.", "Ein Schleifenschnitt braucht eine Kante einer viereckigen Fläche. Wählen Sie eine solche Kante aus."),
            Self::NeedHole => ("There is no open boundary to fill. Select edges around a hole.", "Es gibt keinen offenen Rand zum Füllen. Wählen Sie Kanten um ein Loch aus."),
            Self::NeedTwoLoops => ("Bridging needs two faces or two boundary loops. Select exactly two.", "Zum Verbinden sind zwei Flächen oder zwei Randschleifen nötig. Wählen Sie genau zwei aus."),
            Self::MirrorOverlap => ("The mirrored copy would overlap the mesh. Turn bisect on or move the mesh to one side.", "Die gespiegelte Kopie würde das Netz überlappen. Schalten Sie das Halbieren ein oder verschieben Sie das Netz auf eine Seite."),
            Self::TooLarge => ("The result would be too large. Use smaller values or fewer elements.", "Das Ergebnis wäre zu groß. Verwenden Sie kleinere Werte oder weniger Elemente."),
            Self::Empty => ("The mesh is empty. Add geometry first.", "Das Netz ist leer. Fügen Sie zuerst Geometrie hinzu."),
            Self::MaterialConflict => ("Two objects use one material or texture name for different content. Rename one of them before joining.", "Zwei Objekte verwenden einen Material- oder Texturnamen für verschiedene Inhalte. Benennen Sie eines davon vor dem Verbinden um."),
            Self::KnifeNoSurface => ("The cut needs points on edges or corners, and each pair must lie on one face. Pick points along the surface.", "Der Schnitt braucht Punkte auf Kanten oder Ecken, und jedes Paar muss auf einer Fläche liegen. Wählen Sie Punkte entlang der Oberfläche."),
        }
    }
}

impl std::fmt::Display for MeshFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}
//#endregion 🔖️Fault

/// 📏️ Largest face count an operation may produce.
pub const MAXIMUM_FACES: usize = 200_000;

/// 🧭️ Rebuilds the normals of a finished mesh in the retained surface job, one chunk per unit of fuel.
async fn stepping_normals(fuel: &Fuel, mesh: HalfedgeMesh) -> Result<HalfedgeMesh, MeshFault> {
    let mut job = mesh.recompute_normals_job_owned().map_err(|_| MeshFault::Degenerate)?;
    loop {
        fuel.burn().await;
        match job.step(1).map_err(|_| MeshFault::Degenerate)? {
            MeshModelingStep::Done(mesh) => return Ok(mesh),
            MeshModelingStep::Working(_) => {}
            MeshModelingStep::Cancelled(_) => return Err(MeshFault::Degenerate),
        }
    }
}

fn finite(values: &[f32]) -> Result<(), MeshFault> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or(MeshFault::InvalidParameter)
}

fn positive(value: f32) -> Result<(), MeshFault> {
    (value.is_finite() && value > 0.0).then_some(()).ok_or(MeshFault::InvalidParameter)
}

//#region 🔖️Elements
/// 🔁️ Flips the orientation of the selected faces.
pub fn flip_faces(mesh: &HalfedgeMesh, selection: &MeshSelection) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    for &face in &faces {
        poly.flip(face);
    }
    poly.finish_faces(faces)
}

/// 🪡️ Marks or clears texture seams on the selected edges.
pub fn mark_seam(mesh: &HalfedgeMesh, selection: &MeshSelection, seam: bool) -> MeshOperationResult {
    let poly = Poly::load(mesh);
    let edges = poly.edges_of(selection)?;
    let mut marked = mesh.clone();
    let halves = poly.halfedges_by_edge();
    let ids: Vec<EdgeId> = edges.iter().flat_map(|key| halves.get(key).into_iter().flatten().copied()).map(EdgeId).collect();
    if ids.iter().all(|id| mesh.is_uv_seam(*id) == seam) {
        return Err(MeshFault::NoChange);
    }
    marked.mark_uv_seam(&ids, seam);
    Ok(MeshEdit { mesh: marked, selection: selection.clone() })
}

/// 🌗️ Sets smooth or flat shading on the selected faces.
pub fn set_shading(mesh: &HalfedgeMesh, selection: &MeshSelection, smooth: bool) -> MeshOperationResult {
    let mut poly = Poly::load(mesh);
    let faces = poly.faces_of(selection)?;
    if faces.iter().all(|&face| poly.faces[face].smooth == smooth) {
        return Err(MeshFault::NoChange);
    }
    for &face in &faces {
        poly.faces[face].smooth = smooth;
        poly.faces[face].dirty = true;
    }
    poly.finish_faces(faces)
}
//#endregion 🔖️Elements

//#region 🔖️Transform
/// 🧲️ A scale, rotation and translation about a pivot, applied in that order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformParams {
    pub translate: [f32; 3],
    pub rotate_axis: [f32; 3],
    pub angle: f32,
    pub scale: [f32; 3],
    pub pivot: Option<[f32; 3]>,
}

impl Default for TransformParams {
    fn default() -> Self {
        Self { translate: [0.0; 3], rotate_axis: [0.0, 1.0, 0.0], angle: 0.0, scale: [1.0; 3], pivot: None }
    }
}

/// 🎯️ The centre of the selected vertices.
pub fn selection_center(mesh: &HalfedgeMesh, selection: &MeshSelection) -> Option<[f32; 3]> {
    let poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection).ok()?;
    Some(polygon::narrow(poly.center(&vertices)))
}

/// 🧲️ Moves, rotates and scales the vertices of the selection.
pub fn transform_selection(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &TransformParams) -> MeshOperationResult {
    finite(&params.translate)?;
    finite(&params.rotate_axis)?;
    finite(&params.scale)?;
    finite(&[params.angle])?;
    if params.scale.contains(&0.0) {
        return Err(MeshFault::InvalidParameter);
    }
    let mut poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection)?;
    let pivot = params.pivot.map_or_else(|| poly.center(&vertices), polygon::widen);
    let axis = polygon::unit(polygon::widen(params.rotate_axis));
    if params.angle != 0.0 && axis == [0.0; 3] {
        return Err(MeshFault::InvalidParameter);
    }
    let (sin, cos) = f64::from(params.angle).sin_cos();
    for &vertex in &vertices {
        let local: [f64; 3] = std::array::from_fn(|i| (poly.points[vertex][i] - pivot[i]) * f64::from(params.scale[i]));
        let turned = if params.angle == 0.0 {
            local
        } else {
            let cross = polygon::cross(axis, local);
            let dot = polygon::dot(axis, local);
            std::array::from_fn(|i| local[i] * cos + cross[i] * sin + axis[i] * dot * (1.0 - cos))
        };
        poly.points[vertex] = std::array::from_fn(|i| pivot[i] + turned[i] + f64::from(params.translate[i]));
    }
    poly.touch(&vertices);
    poly.finish(selection.clone())
}

/// 🧮️ World-space grid snapping for an object with the given transform (rotation in radians, applied X then Y then Z).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapParams {
    pub grid: f32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for SnapParams {
    fn default() -> Self {
        Self { grid: 0.25, position: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3] }
    }
}

/// 🧮️ Rounds the selected vertices to the world grid.
pub fn snap(mesh: &HalfedgeMesh, selection: &MeshSelection, params: &SnapParams) -> MeshOperationResult {
    positive(params.grid)?;
    finite(&params.position)?;
    finite(&params.rotation)?;
    finite(&params.scale)?;
    if params.scale.contains(&0.0) {
        return Err(MeshFault::InvalidParameter);
    }
    let mut poly = Poly::load(mesh);
    let vertices = poly.vertices_of(selection)?;
    let matrix = polygon::euler(params.rotation);
    let grid = f64::from(params.grid);
    let mut moved = Vec::new();
    for &vertex in &vertices {
        let local = poly.points[vertex];
        let scaled: [f64; 3] = std::array::from_fn(|i| local[i] * f64::from(params.scale[i]));
        let world: [f64; 3] = std::array::from_fn(|i| polygon::dot(matrix[i], scaled) + f64::from(params.position[i]));
        let snapped: [f64; 3] = world.map(|value| (value / grid).round() * grid);
        if snapped.iter().zip(&world).all(|(a, b)| (a - b).abs() < 1e-6) {
            continue;
        }
        let relative: [f64; 3] = std::array::from_fn(|i| snapped[i] - f64::from(params.position[i]));
        poly.points[vertex] = std::array::from_fn(|i| (matrix[0][i] * relative[0] + matrix[1][i] * relative[1] + matrix[2][i] * relative[2]) / f64::from(params.scale[i]));
        moved.push(vertex);
    }
    if moved.is_empty() {
        return Err(MeshFault::NoChange);
    }
    poly.touch(&moved);
    poly.finish(selection.clone())
}
//#endregion 🔖️Transform

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

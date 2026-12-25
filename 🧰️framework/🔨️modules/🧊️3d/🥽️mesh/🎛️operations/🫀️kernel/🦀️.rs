//! 🫀️ What every mesh editing operation shares: selections, faults, the budgeted stepping fuel and the provenance-keeping polygon view.

use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, MeshModelingStep, VertexId};

#[path = "../⛽️stepping/🦀️.rs"]
pub mod stepping;
#[path = "../🧱️polygon/🦀️.rs"]
pub mod polygon;

use polygon::Poly;
pub use stepping::{Fuel, Stepped, FUEL_CHUNK};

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
pub async fn stepping_normals(fuel: &Fuel, mesh: HalfedgeMesh) -> Result<HalfedgeMesh, MeshFault> {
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

/// 🔢️ Refuses a parameter that is not a finite number.
pub fn finite(values: &[f32]) -> Result<(), MeshFault> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or(MeshFault::InvalidParameter)
}

/// ➕️ Refuses a parameter that is not a positive finite number.
pub fn positive(value: f32) -> Result<(), MeshFault> {
    (value.is_finite() && value > 0.0).then_some(()).ok_or(MeshFault::InvalidParameter)
}

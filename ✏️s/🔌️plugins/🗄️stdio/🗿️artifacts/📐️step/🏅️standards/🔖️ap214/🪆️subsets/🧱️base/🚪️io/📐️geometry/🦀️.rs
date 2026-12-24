//! 📐️ STEP Part-21 geometry codec consuming the general computational representation.
/// 🚨️ Hand-rolled ISO 10303-21 (STEP) reader/writer failure modes.
#[derive(Clone, Debug, PartialEq)]
pub enum StepError {
    /// 🚨️ The Part-21 lexer/parser rejected the input text.
    Syntax(String),
    /// 🚨️ An instance reference (`#123`) does not resolve to any parsed entity.
    UnresolvedReference(u64),
    /// 🚨️ An entity type is recognized but not translatable by this subset reader.
    Unsupported(String),
}

impl std::fmt::Display for StepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StepError::Syntax(msg) => write!(f, "syntax error: {msg}"),
            StepError::UnresolvedReference(id) => write!(f, "unresolved reference #{id}"),
            StepError::Unsupported(name) => write!(f, "unsupported entity: {name}"),
        }
    }
}

/// 🪢 Degree, control-point identifiers, multiplicities, and knots.
pub type BsplineCurveAttributes = (usize, Vec<u64>, Vec<u32>, Vec<f64>);

use std::collections::HashMap;
use std::fmt::Write as _;

use {semio_framework_3d_brep_construction::euler::{add_face, add_shell, add_solid, make_edge, make_vertex}, semio_framework_3d_brep_representation::topology::make_loop};
use semio_framework_3d_brep_representation::arena::{ArenaId, Curve3Id, EdgeId, FaceId, SolidId, SurfaceId, VertexId};
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::Curve3;

use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

// #region 🔖️Api

/// 📄 Serializes one or more manifold solids from `body` to STEP Part 21 (AP203 subset).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn write_step(body: &Body, solids: &[SolidId]) -> Result<String, StepError> {
    write_step_with_length_prefix(body, solids, &[], ".MILLI.")
}

fn write_step_with_length_prefix(body: &Body, solids: &[SolidId], wires: &[Vec<EdgeId>], length_prefix: &'static str) -> Result<String, StepError> {
    let mut write = StepTextWrite::new(solids.to_vec(), wires.to_vec(), length_prefix);
    loop {
        if let Some(text) = write.step(body)? {
            return Ok(text);
        }
    }
}

/// 📄 Parses STEP Part 21 text into a fresh [`Body`] containing every `MANIFOLD_SOLID_BREP` found.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn read_step(text: &str) -> Result<Body, StepError> {
    let mut build = StepBuild::new(parse_step_entities(text)?);
    while !build.step()? {}
    Ok(build.body)
}

// #endregion 🔖️Api

#[path = "📏️import-contract/🦀️.rs"]
mod import_contract;
pub use import_contract::{StepAdjustment, MIXED_LENGTH_UNITS, TOO_MANY_SOLIDS, UNSUPPORTED_LENGTH_UNIT};

#[path = "✍️writer/🦀️.rs"]
mod writer;
use writer::*;

#[path = "📝️retained-write/🦀️.rs"]
mod retained_write;
pub use retained_write::{StepLengthUnit, StepWrite, StepWriteSource};

#[path = "📤️delivery/🦀️.rs"]
mod delivery;
pub use delivery::{StepDelivery, StepDeliveryStep};

#[path = "📥️retained-read/🦀️.rs"]
mod retained_read;
pub use retained_read::{StepSolid, StepSolidDecode};

#[path = "📖️entity-parsing/🦀️.rs"]
mod entity_parsing;
use entity_parsing::*;

#[path = "🏗️solid-builder/🦀️.rs"]
mod solid_builder;
use solid_builder::*;

// #region 🔖️Tests

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

// #endregion 🔖️Tests

/// 📤️ STEP format-owned geometry writer over the general mathematical engine.
pub fn export_step(kernel: &semio_framework_3d_brep_engine::Brep, shapes: &[semio_framework_3d_brep_engine::GeometryHandle]) -> Result<String,semio_framework_3d_brep_engine::BrepError> {
    export_step_with_length_prefix(kernel, shapes, ".MILLI.")
}

/// 🪜️ [`export_step`] one face or wire per turn; the whole export is its drain.
pub struct StepExport {
    write: StepTextWrite,
}

impl StepExport {
    /// 🌱️ Resolves the solids and wires behind `shapes` of a millimetre model.
    pub fn new(kernel: &semio_framework_3d_brep_engine::Brep, shapes: &[semio_framework_3d_brep_engine::GeometryHandle]) -> Result<Self,semio_framework_3d_brep_engine::BrepError> {
        Self::with_length_prefix(kernel, shapes, ".MILLI.")
    }

    /// 🌱️ [`StepExport::new`] for a model whose coordinates are metres.
    pub fn metres(kernel: &semio_framework_3d_brep_engine::Brep, shapes: &[semio_framework_3d_brep_engine::GeometryHandle]) -> Result<Self,semio_framework_3d_brep_engine::BrepError> {
        Self::with_length_prefix(kernel, shapes, "$")
    }

    fn with_length_prefix(kernel: &semio_framework_3d_brep_engine::Brep, shapes: &[semio_framework_3d_brep_engine::GeometryHandle], length_prefix: &'static str) -> Result<Self,semio_framework_3d_brep_engine::BrepError> {
        let (mut solids, mut wires) = (Vec::new(), Vec::new());
        for shape in shapes {
            match kernel.geometry_solids(shape) {
                Ok(members) => for solid in members {
                    if !solids.contains(&solid) { solids.push(solid); }
                },
                Err(refused) => wires.push(kernel.wire_edge_ids(shape).map_err(|_| refused)?),
            }
        }
        Ok(Self { write: StepTextWrite::new(solids, wires, length_prefix) })
    }

    /// 📈️ Turns still known to be ahead.
    pub fn remaining(&self) -> usize {
        self.write.remaining()
    }

    /// 👣️ Writes the next face or wire; answers the document once.
    pub fn step(&mut self, kernel: &semio_framework_3d_brep_engine::Brep) -> Result<Option<String>,semio_framework_3d_brep_engine::BrepError> {
        self.write.step(kernel.representation()).map_err(|error| semio_framework_3d_brep_engine::BrepError::Operation(error.to_string()))
    }
}

fn export_step_with_length_prefix(kernel: &semio_framework_3d_brep_engine::Brep, shapes: &[semio_framework_3d_brep_engine::GeometryHandle], length_prefix: &'static str) -> Result<String,semio_framework_3d_brep_engine::BrepError> {
    let mut export = StepExport::with_length_prefix(kernel, shapes, length_prefix)?;
    loop {
        if let Some(text) = export.step(kernel)? {
            return Ok(text);
        }
    }
}
/// 📥️ STEP format-owned reader into a millimetre model; previously issued geometry handles stay valid.
pub fn import_step(kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str) -> Result<Vec<semio_framework_3d_brep_engine::GeometryHandle>,semio_framework_3d_brep_engine::BrepError> {
    import_step_in(kernel, text, StepLengthUnit::Millimetres)
}

/// 📥️ The registered shapes of a STEP document and what was adjusted to read them.
#[derive(Debug)]
pub struct StepImport {
    pub shapes: Vec<semio_framework_3d_brep_engine::GeometryHandle>,
    pub adjustments: Vec<StepAdjustment>,
}

/// 📏️ [`import_step`] into a model in `unit`: coordinates follow the length unit each solid's representation context declares, or are kept when the document declares none. A unit without a readable factor is refused here, because nothing can be reported; see [`import_step_reported`].
pub fn import_step_in(kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str, unit: StepLengthUnit) -> Result<Vec<semio_framework_3d_brep_engine::GeometryHandle>,semio_framework_3d_brep_engine::BrepError> {
    let document = read_document(text)?;
    if document.units.iter().any(|declared| matches!(declared, Some(None))) {
        return Err(semio_framework_3d_brep_engine::BrepError::InvalidInput(UNSUPPORTED_LENGTH_UNIT.to_string()));
    }
    merge_document(kernel, document, unit).map(|imported| imported.shapes)
}

/// 🧾️ [`import_step_in`] together with what was adjusted; a unit without a readable factor is read as millimetres.
pub fn import_step_reported(kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str, unit: StepLengthUnit) -> Result<StepImport,semio_framework_3d_brep_engine::BrepError> {
    let document = read_document(text)?;
    merge_document(kernel, document, unit)
}

/// 🧊️ The one shape of a document in a millimetre model: its solid, or the compound of all its solids, which is reported.
pub fn import_step_solid(kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str) -> Result<(semio_framework_3d_brep_engine::GeometryHandle,Vec<StepAdjustment>),semio_framework_3d_brep_engine::BrepError> {
    let mut import = StepSolidImport::default();
    loop {
        if let Some(imported) = import.step(kernel, text)? {
            return Ok(imported);
        }
    }
}

/// 🪜️ [`import_step_solid`] one face per turn; the live model changes only in the last turn.
#[derive(Default)]
pub struct StepSolidImport {
    build: Option<StepBuild>,
}

impl StepSolidImport {
    /// 📈️ Turns still known to be ahead.
    pub fn remaining(&self) -> usize {
        self.build.as_ref().map_or(2, |build| build.remaining() + 1)
    }

    /// 👣️ Parses the entities of the same `text`, then builds one face, then publishes; answers the shape once.
    pub fn step(&mut self, kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str) -> Result<Option<(semio_framework_3d_brep_engine::GeometryHandle,Vec<StepAdjustment>)>,semio_framework_3d_brep_engine::BrepError> {
        let operation = |error: StepError| semio_framework_3d_brep_engine::BrepError::Operation(error.to_string());
        let Some(build) = self.build.as_mut() else {
            self.build = Some(StepBuild::new(parse_step_entities(text).map_err(operation)?));
            return Ok(None);
        };
        if !build.step().map_err(operation)? {
            return Ok(None);
        }
        let document = built_document(self.build.take().expect("built above"));
        let StepImport { mut shapes, mut adjustments } = merge_document(kernel, document, StepLengthUnit::Millimetres)?;
        if shapes.len() > 1 {
            adjustments.push(StepAdjustment::SolidsCombined { count: shapes.len() });
            return Ok(Some((kernel.compound_sync(&shapes)?, adjustments)));
        }
        let solid = shapes.pop().ok_or(semio_framework_3d_brep_engine::BrepError::EmptyResult)?;
        Ok(Some((solid, adjustments)))
    }
}

fn built_document(build: StepBuild) -> StepDocument {
    let placements = build.entities.values().filter(|entity| entity.entity_type == "MAPPED_ITEM").count();
    let units = solid_units(&build.entities);
    StepDocument { body: build.body, units, placements }
}

fn import_step_document(kernel: &mut semio_framework_3d_brep_engine::Brep, text: &str) -> Result<Vec<semio_framework_3d_brep_engine::GeometryHandle>,semio_framework_3d_brep_engine::BrepError> {
    let body = read_step(text).map_err(|error| semio_framework_3d_brep_engine::BrepError::Operation(error.to_string()))?;
    Ok(kernel.merge_representation(body))
}

/// 📐️ What the length unit of one solid says: nothing, an unreadable unit, or its name and millimetres.
type DeclaredUnit = Option<Option<(String, f64)>>;

struct StepDocument {
    body: Body,
    units: Vec<DeclaredUnit>,
    placements: usize,
}

fn read_document(text: &str) -> Result<StepDocument, semio_framework_3d_brep_engine::BrepError> {
    let operation = |error: StepError| semio_framework_3d_brep_engine::BrepError::Operation(error.to_string());
    let mut build = StepBuild::new(parse_step_entities(text).map_err(operation)?);
    while !build.step().map_err(operation)? {}
    Ok(built_document(build))
}

/// 📏️ The length unit of every solid in build order: the one its representation context assigns, else the first unit the document declares for itself.
fn solid_units(entities: &HashMap<u64, StepEntity>) -> Vec<DeclaredUnit> {
    let lookup = |id: u64| entities.get(&id).map(|entity| entity.attrs.as_str());
    let declarations: Vec<(u64, &str)> = entities.iter().filter(|(_, entity)| entity.entity_type.is_empty() && import_contract::is_length_unit(&entity.attrs)).map(|(&id, entity)| (id, entity.attrs.as_str())).collect();
    let bases: std::collections::HashSet<u64> = declarations.iter().filter_map(|(_, instance)| import_contract::conversion_base(instance, &lookup)).collect();
    let fallback = declarations.iter().filter(|(id, _)| !bases.contains(id)).min_by_key(|(id, _)| *id).map(|(_, instance)| *instance);
    let mut assigned: HashMap<u64, &str> = HashMap::new();
    let mut representations: Vec<(u64, &StepEntity)> = entities.iter().filter(|(_, entity)| entity.entity_type.ends_with("SHAPE_REPRESENTATION")).map(|(&id, entity)| (id, entity)).collect();
    representations.sort_unstable_by_key(|(id, _)| *id);
    for (_, representation) in representations {
        let mut items = parse_refs(&representation.attrs);
        let Some(context) = items.pop().and_then(lookup) else { continue };
        let Some((_, units)) = context.split_once("GLOBAL_UNIT_ASSIGNED_CONTEXT") else { continue };
        let units = units.split_once(')').map_or(units, |(units, _)| units);
        let Some(instance) = parse_refs(units).into_iter().filter_map(lookup).find(|instance| import_contract::is_length_unit(instance)) else { continue };
        for item in items {
            assigned.entry(item).or_insert(instance);
        }
    }
    solid_ids(entities).iter().map(|id| assigned.get(id).copied().or(fallback).map(|instance| import_contract::length_unit(instance, &lookup, 8))).collect()
}

fn merge_document(kernel: &mut semio_framework_3d_brep_engine::Brep, document: StepDocument, unit: StepLengthUnit) -> Result<StepImport, semio_framework_3d_brep_engine::BrepError> {
    let mut adjustments = Vec::new();
    if document.placements > 0 {
        adjustments.push(StepAdjustment::PlacementsNotApplied { count: document.placements });
    }
    let factors: Vec<f64> = document.units.iter().map(|declared| {
        let Some(declared) = declared else { return 1.0 };
        let millimetres = declared.as_ref().map_or(1.0, |(_, millimetres)| *millimetres);
        let factor = millimetres / unit.millimetres();
        let adjustment = match declared {
            None => Some(StepAdjustment::LengthUnitAssumed),
            Some((name, _)) => (factor != 1.0).then(|| StepAdjustment::LengthUnitConverted { unit: name.clone(), millimetres }),
        };
        if let Some(adjustment) = adjustment.filter(|adjustment| !adjustments.contains(adjustment)) {
            adjustments.push(adjustment);
        }
        factor
    }).collect();
    if factors.iter().all(|factor| *factor == 1.0) {
        return Ok(StepImport { shapes: kernel.merge_representation(document.body), adjustments });
    }
    let mut staging = semio_framework_3d_brep_engine::Brep::new();
    let shapes = staging.merge_representation(document.body).iter().zip(factors).map(|(handle, factor)| {
        let scaled = if factor == 1.0 { handle.clone() } else { staging.scale_sync(handle, factor, [0.0; 3])? };
        kernel.import_shape(&staging.export_shape(&scaled)?)
    }).collect::<Result<_, _>>()?;
    Ok(StepImport { shapes, adjustments })
}
/// 📤️ Owner-supplied STEP solid export codec.
pub struct StepSolidExporter;
/// 🌐️ Writes solids whose model coordinates are expressed in metres.
pub struct StepMetresSolidExporter;
/// 📥️ Owner-supplied STEP solid import codec; coordinates stay in the unit of the document and the caller applies it.
pub struct StepSolidImporter;
impl semio_framework_3d_brep_engine_solid_exchange::SolidExporter for StepSolidExporter {
    async fn format_kind(&self) -> &'static str { "step" }
    async fn export(&self,kernel:&semio_framework_3d_brep_engine::Brep,shapes:&[semio_framework_3d_brep_engine::GeometryHandle],_:f64) -> Result<Vec<u8>,semio_framework_3d_brep_engine::BrepError> { export_step(kernel,shapes).map(String::into_bytes) }
}
impl semio_framework_3d_brep_engine_solid_exchange::SolidExporter for StepMetresSolidExporter {
    async fn format_kind(&self) -> &'static str { "step" }
    async fn export(&self,kernel:&semio_framework_3d_brep_engine::Brep,shapes:&[semio_framework_3d_brep_engine::GeometryHandle],_:f64) -> Result<Vec<u8>,semio_framework_3d_brep_engine::BrepError> {
        export_step_with_length_prefix(kernel,shapes,"$").map(String::into_bytes)
    }
}
impl semio_framework_3d_brep_engine_solid_exchange::SolidImporter for StepSolidImporter {
    async fn format_kind(&self) -> &'static str { "step" }
    async fn import(&self,kernel:&mut semio_framework_3d_brep_engine::Brep,bytes:&[u8],_:f64) -> Result<Vec<semio_framework_3d_brep_engine::GeometryHandle>,semio_framework_3d_brep_engine::BrepError> {
        let text=std::str::from_utf8(bytes).map_err(|error|semio_framework_3d_brep_engine::BrepError::InvalidInput(error.to_string()))?;
        import_step_document(kernel,text)
    }
}

#[path = "🌊️session/🦀️.rs"]
pub mod session;

/// 📐️ Exact STEP geometry operation identities owned by this codec.
pub const STEP_GEOMETRY_OPERATIONS: &[&str] = &["export_step","import_step"];
/// 📏️ Format fidelity for the closed STEP geometry operation table.
pub fn operation_quality(method:&str) -> semio_framework_3d_brep_representation::contract::OpQuality {
    if STEP_GEOMETRY_OPERATIONS.contains(&method) { semio_framework_3d_brep_representation::contract::OpQuality::ExactAnalytic } else { semio_framework_3d_brep_representation::contract::OpQuality::Unsupported }
}

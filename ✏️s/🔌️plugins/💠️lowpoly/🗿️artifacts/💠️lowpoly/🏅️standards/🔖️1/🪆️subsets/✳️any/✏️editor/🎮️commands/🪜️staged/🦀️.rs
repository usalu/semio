//! 🪜️ Lowpoly play app commands that can take long, as staged work: `decimate`, `subdivide`, `triangulate`, `unwrapActive`,
//! `joinObjects`, `paintFill`, `fillBucket`, `importMeshFile` and the fill a paint gesture opens. Preparing reads the document, [`StagedWork::advance`] does one unit of bounded work
//! without publishing anything, and [`StagedWork::publish`] emits the one edit of the command. Dropping the work cancels it. Every
//! operation is the one the synchronous handler runs.

use crate::media::{media_fault, parsed_mutations};
use crate::object::join_objects;
use crate::mesh_edit::{self, component_selection, decimate, subdivide, target_object};
use crate::paint::FillSteps;
use semio_framework_3d::mesh::operations::{decimate_stepped, join_stepped, subdivide_stepped, triangulate_stepped, MeshFault, MeshOperationResult, Stepped, FUEL_CHUNK};
use semio_framework_3d::mesh::{HalfedgeMesh, MeshModelingStep, MeshSurfaceJob};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_io::exchange::{read_import, Parsed};
use semio_s_artifact_lowpoly_lowpoly_io::scene::SceneError;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::map_kernel_err, editor::lowpoly::session::paint_uv_from_command, editor::lowpoly::session::LowpolyScratch};

/// 📤️ What a finished command emits.
pub type StagedEdit = Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault>;

/// 🔥️ Most fuel one call of [`StagedWork::advance`] takes from a chunked operation, so cancel and the turn's deadline are seen between calls.
const CHUNKS_PER_CALL: u64 = 8;

/// 🔥️ Most pixels one call of [`StagedWork::advance`] floods.
const PIXELS_PER_CALL: u64 = 4_096;

/// 📶️ Progress texts of one phase in ten steps.
pub type Previews = [&'static [u8]; 10];

macro_rules! previews {
    ($en:literal, $de:literal) => { previews!(@ $en, $de, "0", "10", "20", "30", "40", "50", "60", "70", "80", "90") };
    (@ $en:literal, $de:literal, $($percent:literal),+) => { [$(concat!("{\"en\":\"", $en, " (", $percent, " %)\",\"de\":\"", $de, " (", $percent, " %)\"}").as_bytes()),+] };
}

const DECIMATE: Previews = previews!("Reducing triangles", "Dreiecke werden reduziert");
const SUBDIVIDE: Previews = previews!("Subdividing faces", "Flächen werden unterteilt");
const TRIANGULATE: Previews = previews!("Triangulating faces", "Flächen werden trianguliert");
const JOIN: Previews = previews!("Joining objects", "Objekte werden verbunden");
const UNWRAP: Previews = previews!("Unwrapping texture coordinates", "Texturkoordinaten werden abgewickelt");
const FILL: Previews = previews!("Filling texture", "Textur wird gefüllt");
const DECODE: Previews = previews!("Reading file", "Datei wird gelesen");
const PARSE: Previews = previews!("Parsing file", "Datei wird ausgewertet");

fn preview(previews: &Previews, done: u64, total: u64) -> &'static [u8] {
    previews[(done.saturating_mul(10) / total.max(1)).min(9) as usize]
}

/// 🪜️ One long command between its preparation and its single publication.
pub trait StagedWork: Send {
    /// 📶️ The stage and progress text of the unit still to run; `None` once the work is ready to publish.
    fn pending(&self) -> Option<(&'static str, &'static [u8])>;
    /// 🔥️ Does work for at most `fuel` units (at least one is offered) and returns the units spent. A unit pays for one flooded
    /// pixel, one kernel chunk of at most [`FUEL_CHUNK`] elements, or one step of a file import.
    fn advance(&mut self, fuel: u64) -> Result<u64, Fault>;
    /// 📤️ Emits the command's one edit.
    fn publish(self: Box<Self>, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> StagedEdit;
    /// 🧵️ The leaf a paint gesture takes over instead of a publication.
    fn leaf(&self) -> Result<Option<LowpolyMutation>, Fault> {
        Err(LowpolyFaultKind::Internal.fault("lowpoly-staged-work-has-no-gesture-leaf"))
    }
}

//#region 🔖️Kernel
struct Kernel<T: Send> {
    job: Stepped<T>,
    result: Option<T>,
    estimate: u64,
    stage: &'static str,
    previews: &'static Previews,
    install: fn(&ArtifactView<'_, LowpolySnapshot>, &ConfigView<'_, LowpolyConfig>, &mut LowpolyScratch, T) -> StagedEdit,
}

impl<T: Send + 'static> StagedWork for Kernel<T> {
    fn pending(&self) -> Option<(&'static str, &'static [u8])> {
        self.result.is_none().then(|| (self.stage, preview(self.previews, self.job.spent(), self.estimate)))
    }

    fn advance(&mut self, fuel: u64) -> Result<u64, Fault> {
        let before = self.job.spent();
        if self.job.step(fuel.min(CHUNKS_PER_CALL)) {
            self.result = self.job.take();
        }
        Ok(self.job.spent() - before)
    }

    fn publish(self: Box<Self>, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> StagedEdit {
        let result = self.result.ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-staged-published-early"))?;
        (self.install)(doc, cfg, ctx, result)
    }
}

fn install_edit(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, edit: MeshOperationResult) -> StagedEdit {
    mesh_edit::apply(doc, cfg, ctx, move |_, _, _| edit)
}

fn install_join(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, joined: Result<HalfedgeMesh, MeshFault>) -> StagedEdit {
    join_objects::publish(doc, cfg, ctx, joined)
}

fn units(faces: usize, passes: usize) -> u64 {
    (faces * passes / FUEL_CHUNK + passes) as u64
}

/// 🪶️ Staged `decimate`.
pub fn decimate(payload: &decimate::Decimate, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    let mesh = cached_mesh(target_object(doc.snapshot, cfg.snapshot, ctx)?)?.halfedge.clone();
    let estimate = units(mesh.face_count(), 40);
    let job = decimate_stepped(mesh, component_selection(ctx.current_selection()), decimate::params(payload, cfg.snapshot));
    Ok(Box::new(Kernel { job, result: None, estimate, stage: "lowpoly-decimate", previews: &DECIMATE, install: install_edit }))
}

/// 🔳️ Staged `subdivide`.
pub fn subdivide(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    let mesh = cached_mesh(target_object(doc.snapshot, cfg.snapshot, ctx)?)?.halfedge.clone();
    let params = subdivide::params(cfg.snapshot);
    let estimate = units(mesh.face_count() << (2 * params.levels.min(4)), 14);
    let job = subdivide_stepped(mesh, component_selection(ctx.current_selection()), params);
    Ok(Box::new(Kernel { job, result: None, estimate, stage: "lowpoly-subdivide", previews: &SUBDIVIDE, install: install_edit }))
}

/// 🔺️ Staged `triangulate`.
pub fn triangulate(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    let mesh = cached_mesh(target_object(doc.snapshot, cfg.snapshot, ctx)?)?.halfedge.clone();
    let estimate = units(mesh.face_count(), 16);
    let job = triangulate_stepped(mesh, component_selection(ctx.current_selection()));
    Ok(Box::new(Kernel { job, result: None, estimate, stage: "lowpoly-triangulate", previews: &TRIANGULATE, install: install_edit }))
}

/// 🧩️ Staged `joinObjects`.
pub fn join(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    let (parts, into) = join_objects::prepare(doc, cfg, ctx)?;
    let estimate = units(parts.iter().map(|(mesh, _)| mesh.face_count()).sum(), 12);
    Ok(Box::new(Kernel { job: join_stepped(parts, into), result: None, estimate, stage: "lowpoly-join", previews: &JOIN, install: install_join }))
}
//#endregion 🔖️Kernel

//#region 🔖️Unwrap
struct Unwrap {
    job: MeshSurfaceJob,
    mesh: Option<HalfedgeMesh>,
}

impl StagedWork for Unwrap {
    fn pending(&self) -> Option<(&'static str, &'static [u8])> {
        let progress = self.job.progress();
        self.mesh.is_none().then(|| ("lowpoly-unwrap", preview(&UNWRAP, progress.units_done as u64, progress.units_total as u64)))
    }

    fn advance(&mut self, fuel: u64) -> Result<u64, Fault> {
        let mut spent = 0;
        while self.mesh.is_none() && spent < fuel.min(CHUNKS_PER_CALL) {
            match self.job.step(1).map_err(|error| LowpolyFaultKind::OperationRefused.fault(map_kernel_err(error)))? {
                MeshModelingStep::Done(mesh) => self.mesh = Some(mesh),
                MeshModelingStep::Working(_) => {}
                MeshModelingStep::Cancelled(_) => return Err(LowpolyFaultKind::Internal.fault("lowpoly-unwrap-cancelled")),
            }
            spent += 1;
        }
        Ok(spent)
    }

    fn publish(self: Box<Self>, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> StagedEdit {
        let mesh = self.mesh.ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-staged-published-early"))?;
        crate::uv::unwrap_active::publish(doc, cfg, ctx, mesh)
    }
}

/// 🗺️ Staged `unwrapActive`, `packUvIslands` and `averageUvScale`.
pub fn unwrap(work: crate::uv::UvWork, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    let object = target_object(doc.snapshot, cfg.snapshot, ctx)?;
    let mesh = cached_mesh(object)?;
    Ok(Box::new(Unwrap { job: crate::uv::uv_job(work, &mesh.halfedge, cfg.snapshot, object.texture_side())?, mesh: None }))
}
//#endregion 🔖️Unwrap

//#region 🔖️Fill
struct Fill {
    steps: Option<FillSteps>,
    verb: &'static str,
}

impl StagedWork for Fill {
    fn leaf(&self) -> Result<Option<LowpolyMutation>, Fault> {
        Ok(self.steps.as_ref().and_then(FillSteps::leaf))
    }

    fn pending(&self) -> Option<(&'static str, &'static [u8])> {
        let steps = self.steps.as_ref().filter(|steps| !steps.done())?;
        Some(("lowpoly-fill", preview(&FILL, steps.visited() as u64, steps.extent() as u64)))
    }

    fn advance(&mut self, fuel: u64) -> Result<u64, Fault> {
        Ok(self.steps.as_mut().map_or(0, |steps| steps.step(fuel.min(PIXELS_PER_CALL) as usize) as u64))
    }

    fn publish(self: Box<Self>, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> StagedEdit {
        match self.steps {
            Some(steps) => steps.publish(self.verb, doc),
            None => Ok(Emit::default()),
        }
    }
}

/// 🪣️ The staged flood a paint gesture opens at its press point `(u, v)`.
pub fn fill_at(object_id: &str, point: (f32, f32), doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>) -> Result<Box<dyn StagedWork>, Fault> {
    Ok(Box::new(Fill { steps: FillSteps::new(Some(object_id), Some(point), doc.snapshot, cfg.snapshot)?, verb: "paint" }))
}

/// 🪣️ Staged `paintFill` and `fillBucket`.
pub fn fill(verb: &'static str, object_id: Option<&str>, u: Option<f32>, v: Option<f32>, x: Option<f32>, y: Option<f32>, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>) -> Result<Box<dyn StagedWork>, Fault> {
    let steps = FillSteps::new(object_id, paint_uv_from_command(u, v, x, y), doc.snapshot, cfg.snapshot)?;
    Ok(Box::new(Fill { steps, verb }))
}
//#endregion 🔖️Fill

//#region 🔖️Import
/// 📏️ Base64 characters one unit of fuel decodes.
const IMPORT_CHARS_PER_UNIT: usize = 4 * 16_384;

struct Import {
    name: String,
    payload: String,
    replace: bool,
    offset: usize,
    bytes: Vec<u8>,
    scene: Option<Parsed>,
}

impl Import {
    /// 🧵️ The base64 body of a data url; `None` for raw text.
    fn base64_body(&self) -> Option<&str> {
        let (header, body) = self.payload.strip_prefix("data:")?.split_once(',')?;
        header.ends_with(";base64").then(|| body.trim())
    }
}

impl StagedWork for Import {
    fn pending(&self) -> Option<(&'static str, &'static [u8])> {
        if self.scene.is_some() {
            return None;
        }
        match self.base64_body() {
            Some(body) if self.offset < body.len() => Some(("lowpoly-import-read", preview(&DECODE, self.offset as u64, body.len() as u64))),
            _ => Some(("lowpoly-import-parse", PARSE[0])),
        }
    }

    fn advance(&mut self, _fuel: u64) -> Result<u64, Fault> {
        let unreadable = |cause: String| media_fault(SceneError::unreadable(cause));
        if let Some(body) = self.base64_body() {
            if self.offset < body.len() {
                let end = (self.offset + IMPORT_CHARS_PER_UNIT).min(body.len());
                let chunk = body.as_bytes()[self.offset..end].to_vec();
                self.bytes.extend(base64_codec::base64_standard_decode(&chunk).map_err(|error| unreadable(error.to_string()))?);
                self.offset = end;
                return Ok(1);
            }
        } else {
            self.bytes = crate::media::opened_file_bytes(&self.payload)?;
        }
        self.scene = Some(read_import(&self.name, &self.bytes).map_err(media_fault)?);
        Ok(1)
    }

    fn publish(self: Box<Self>, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> StagedEdit {
        let scene = self.scene.ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-staged-published-early"))?;
        let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        let (mutations, _) = parsed_mutations(doc.snapshot, scene, self.replace, seed).map_err(media_fault)?;
        Ok(Emit { artifact_mutations: mutations, ..Default::default() })
    }
}

/// 📥️ Staged `importMeshFile`.
pub fn import(name: &str, payload: &str, mode: Option<&str>) -> Box<dyn StagedWork> {
    Box::new(Import { name: name.to_string(), payload: payload.to_string(), replace: mode == Some("replace"), offset: 0, bytes: Vec::new(), scene: None })
}
//#endregion 🔖️Import

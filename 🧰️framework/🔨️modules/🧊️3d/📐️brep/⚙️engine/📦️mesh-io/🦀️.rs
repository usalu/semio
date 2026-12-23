//! 📦 STL/OBJ/GLB/mesh mesh import/export bridged to native B-Rep.
//!
//! Triangle soups interchange through `semio_framework_mesh_engine` codecs where available; solids
//! tessellate via [`semio_framework_3d_brep_tessellation`] and import as
//! one planar face per triangle with shared vertices and edges, returning an open shell or a
//! closed solid. `export_mesh`/`import_mesh`/`export_solid_mesh`/`import_mesh_to_body` take their mesh
//! codec as a `MeshExporter`/`MeshImporter` parameter (ticket
//! `26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME` wave 1): `semio_s_artifact_stdio_dwg` is a SEPARATE
//! artifact, and this kernel-layer file must not import another artifact directly — the caller
//! (`⚙️engine/🦀️.rs`, the contract façade that legitimately bridges artifacts) supplies the real
//! `DwgExporter`/`DwgImporter`.
//!
//! Moved from `🧰️framework/🔨️modules/🧊️3d/📐️brep/📦️mesh-io` in ticket 26/08/12/
//! DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS wave DEDUP: this file's sole
//! production consumer was already `🧊️brep/🧬️schema/⚙️engine`'s own `use semio_framework_3d::
//! brep::mesh_io::{…}` (the "forward edge" this whole file is a leaf of), and its mesh calls were
//! the last framework-tier caller of the old `semio_framework::mesh_to_dwg_drawing`/`dwg_from_bytes`/
//! `dwg_to_bytes`/`dwg_drawing_to_mesh` re-exports (`🔺️mesh`, deleted this same wave). Moving this
//! file here — rather than repointing it at stdio's real `dwg` artifact from across a framework→
//! plugin edge, which would be a real crate cycle since `stdio → semio-framework-3d` already exists
//! for the algorithm forward-edge above — dissolves that edge instead: the mesh calls become
//! same-crate `semio_s_artifact_stdio_dwg::{…}`, and the framework-3d algorithm imports become the same
//! external `semio_framework_3d::engine::*` forward-edge pattern the parent `engine/component.rs`
//! used at the time. `MeshTransfer` moved again in ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME
//! wave 1 (W1-A): the parent's own `engine::contract` module now owns it same-crate.

use semio_framework_3d_brep_construction::euler::{add_shell, add_solid};
use semio_framework_3d_brep_kernel_contract::{BrepError, BrepKernel, GeometryHandle};
use semio_framework_3d_brep_representation::contract::MeshTransfer;
use semio_framework_value::{ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep},retirement::controlled::ControlledRetirement};
use semio_framework_mesh_engine::HistoryFoldIndex;
use semio_framework_3d_brep_tessellation::{TessellationInput, TessellationJob};
use semio_framework_3d_brep_representation::arena::SolidId;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::{Body, EntityRef};
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use semio_framework_mesh_engine::{MeshData};
use semio_framework_mesh_engine::io::text::{mesh_to_obj, ObjTextReader};
use semio_framework_mesh_engine::io::binary::{mesh_to_stl, BinaryStlReader};
use semio_framework_mesh_engine::io::{GlbExporter, GlbImporter, MeshExporter, MeshImporter};

#[path = "🖼️primitive-preview/🦀️.rs"]
mod primitive_preview;
pub use primitive_preview::PrimitivePreviewJob;
#[path = "📥️original-obj/🦀️.rs"]
mod original_obj;
pub use original_obj::ObjDecode;
#[path = "📥️original-stl/🦀️.rs"]
mod original_stl;
pub use original_stl::StlDecode;
#[path = "📥️original-decoder/🦀️.rs"]
mod original_decoder;
pub use original_decoder::MeshDecode;
#[path = "📥️triangle-read/🦀️.rs"]
mod triangle_read;
pub use triangle_read::TriangleRead;
#[path = "📤️mesh-text-export/🦀️.rs"]
mod mesh_text_export;
pub use mesh_text_export::{MeshTextExport, MeshTextFormat};
#[path = "🧲️weld/🦀️.rs"]
mod weld;
pub use weld::{WeldReport, AUTOMATIC_WELD};
#[path = "🏗️original-import/🦀️.rs"]
mod original_import;
#[path = "📥️mesh-publication/🦀️.rs"]
mod mesh_publication;
pub use mesh_publication::MeshImportDraft;

// #region 🔖️Types

/// 📦 Indexed triangle soup in kernel world units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TriangleMesh {
    pub positions: Vec<Pnt3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
}
use semio_framework_value::retirement::{RetireOwned, arc_custody::ArcLease};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

pub struct PendingImportCount(AtomicUsize);

impl RetireOwned for PendingImportCount {
    type RetirementCursor = <usize as RetireOwned>::RetirementCursor;

    fn retirement_seed(self) -> Self::RetirementCursor {
        self.0.into_inner().retirement_seed()
    }

    fn controlled_retirement_supported() -> bool { true }
}

/// 🔒️ Original mutation count anchored to the owning native registry.
#[derive(Default)]
pub struct PendingMutations { counter: Option<ArcLease<PendingImportCount>> }
semio_framework_value::artifact_retire_struct!(PendingMutations { counter });

impl PendingMutations {
    /// 🔒️ Opens one original mutation and retains its count until token release.
    pub fn open(&mut self) -> PendingToken {
        let counter = self.counter.get_or_insert_with(|| ArcLease::new(Arc::new(PendingImportCount(AtomicUsize::new(0)))));
        let counter = counter.0.as_ref().expect("native import counter anchor");
        counter.0.fetch_add(1, Ordering::AcqRel);
        PendingToken(Arc::clone(counter))
    }

    /// 🔢️ Quotes the in-flight original body mutations of this registry.
    pub fn count(&self) -> usize {
        self.counter.as_ref().and_then(|counter| counter.0.as_deref())
            .map_or(0, |counter| counter.0.load(Ordering::Acquire))
    }
}

/// 🔓️ Returns one native mutation claim when the owning cursor retires.
pub struct PendingToken(Arc<PendingImportCount>);

impl Drop for PendingToken {
    fn drop(&mut self) {
        let previous = self.0.0.fetch_sub(1, Ordering::AcqRel);
        assert!(std::thread::panicking()||(previous != 0), "native import count must own this token");
    }
}

/// 📦 Bounded private triangle import and exact owned-entity retirement in the mesh-I/O owner.
pub struct MeshImportCursor {
    open: Option<PendingToken>,
    positions: Vec<f32>,
    positions64: Vec<Pnt3>,
    normals64: Vec<Vec3>,
    normals: Vec<f32>,
    indices: Vec<u32>,
    phase: u8,
    cursor: usize,
    volume: f64,
    faces: Vec<semio_framework_3d_brep_representation::arena::FaceId>,
    shell: Option<semio_framework_3d_brep_representation::arena::ShellId>,
    solid: Option<SolidId>,
    recorder: OpRecorder,
    cancelled: bool,
    units: usize,
    retired: bool,
    retirement: Option<ImportCloseOwner>,
    retirement_stage:u8,
    triangles: usize,
    vertex_map: HistoryFoldIndex<[u64;3],semio_framework_3d_brep_representation::arena::VertexId>,
    edge_map: HistoryFoldIndex<([u64;3],[u64;3]),(semio_framework_3d_brep_representation::arena::EdgeId,usize,bool)>,
    boundary_edges: usize,
    tolerance: f64,
    weld: weld::WeldPlan,
    original: original_import::OriginalMeshImport,
}
struct ImportScratch {
    positions:Vec<f32>,positions64:Vec<Pnt3>,normals64:Vec<Vec3>,normals:Vec<f32>,indices:Vec<u32>,faces:Vec<semio_framework_3d_brep_representation::arena::FaceId>,weld_points:Vec<Pnt3>,weld_words:Vec<u32>,
    vertices:HistoryFoldIndex<[u64;3],semio_framework_3d_brep_representation::arena::VertexId>,
    edges:HistoryFoldIndex<([u64;3],[u64;3]),(semio_framework_3d_brep_representation::arena::EdgeId,usize,bool)>,
}
#[derive(semio_framework_value::RetireOwned)]
struct ImportJournal { owned: Vec<EntityRef>, recorder: OpRecorder }
semio_framework_value::artifact_retire_struct!(ImportScratch {positions,positions64,normals64,normals,indices,faces,weld_points,weld_words,vertices,edges});
#[derive(semio_framework_value::RetireOwned)]
enum RemovedImportEntity {
    Vertex {value:semio_framework_3d_brep_representation::topology::Vertex},
    Edge {value:semio_framework_3d_brep_representation::topology::Edge},
    Coedge {value:semio_framework_3d_brep_representation::topology::Coedge},
    Loop {value:semio_framework_3d_brep_representation::topology::Loop},
    Face {value:semio_framework_3d_brep_representation::topology::Face},
    Shell {value:semio_framework_3d_brep_representation::topology::Shell},
    Solid {value:semio_framework_3d_brep_representation::topology::Solid},
    Curve3 {value:semio_framework_3d_brep_curve::Curve3},
    Curve2 {value:semio_framework_3d_brep_curve::Curve2},
    Surface {value:semio_framework_3d_brep_surface::Surface},
}
enum ImportCloseOwner { Scratch(ControlledRetirement<ImportScratch>),Entity(ControlledRetirement<RemovedImportEntity>),Recorder(ControlledRetirement<ImportJournal>) }
impl ImportCloseOwner {
    fn owner(&self)->&dyn semio_framework_value::ErasedSnapshotRetirement {match self {Self::Scratch(value)=>value,Self::Entity(value)=>value,Self::Recorder(value)=>value}}
    fn owner_mut(&mut self)->&mut dyn semio_framework_value::ErasedSnapshotRetirement {match self {Self::Scratch(value)=>value,Self::Entity(value)=>value,Self::Recorder(value)=>value}}
}
fn import_controller<T:semio_framework_value::retirement::RetireOwned>(value:T)->ControlledRetirement<T> {ControlledRetirement::new(value).unwrap_or_else(|_|panic!("original import payload requires typed ownership"))}
const NON_MANIFOLD: &str = "triangle import requires manifold coherent winding: no edge may bound more than two faces / der Dreiecksimport erfordert eine mannigfaltige, einheitlich orientierte Fläche: keine Kante darf mehr als zwei Flächen begrenzen";

/// 📍️ The finite position of an already admitted vertex index.
fn corner_position(positions: &[f32], positions64: &[Pnt3], index: u32) -> Pnt3 {
    let index = index as usize;
    if positions64.is_empty() { Pnt3::new(positions[index * 3] as f64, positions[index * 3 + 1] as f64, positions[index * 3 + 2] as f64) } else { positions64[index] }
}

fn import_progress()->RetainedCloneStep {RetainedCloneStep::Progress(RetainedCloneProgress {copied_items:1,..Default::default()})}
/// 📦 The current result of advancing the existing mesh import mutation.
pub enum MeshImportStep { Working, Cancelled, Done(EntityRef) }
impl MeshImportCursor {
    /// 🚦️ Checks constant-sized admission facts before a retained owner transfers its buffers.
    pub fn validate_admission_counts(position_scalars:usize,index_count:usize,tolerance:f64)->Result<(),KernelError> {
        if !tolerance.is_finite() || tolerance<0.0 || position_scalars%3!=0 || index_count%3!=0 || index_count<3 || position_scalars>1_800_000 || index_count>300_000 {return Err(KernelError::InvalidInput("invalid or oversized triangle import".into()));}
        Ok(())
    }
    /// 📦 Admits owned typed buffers before creating any body entities.
    pub fn new(positions: Vec<f32>, normals: Vec<f32>, indices: Vec<u32>, tolerance: f64) -> Result<Self,KernelError> {
        Self::validate_admission_counts(positions.len(),indices.len(),tolerance)?;
        let triangles=indices.len()/3;
        Ok(Self { open:None,positions,positions64:Vec::new(),normals64:Vec::new(),normals,indices,phase:0,cursor:0,volume:0.0,faces:Vec::new(),shell:None,solid:None,recorder:OpRecorder::new(),cancelled:false,units:0,retired:false,retirement:None,retirement_stage:0,triangles,vertex_map:Default::default(),edge_map:Default::default(),boundary_edges:0,tolerance,weld:Default::default(),original:Default::default() })
    }
    /// 📦 Admits the existing owned f64 triangle representation without narrowing coordinates.
    pub fn from_triangle_mesh(mesh:TriangleMesh,tolerance:f64)->Result<Self,KernelError> {
        if mesh.positions.len()>600_000 {return Err(KernelError::InvalidInput("oversized triangle import".into()));}
        let TriangleMesh {positions,normals,indices}=mesh;let mut cursor=Self::new(Vec::new(),Vec::new(),indices,tolerance)?;cursor.positions64=positions;cursor.normals64=normals;Ok(cursor)
    }
    /// 📈 Returns the exact retained mutation phase and completed bounded units.
    pub fn progress(&self)->(usize,usize,&'static str) {
        let phase=if self.cancelled { "mesh-to-brep-retire" } else {match self.phase {0=>"mesh-to-brep-admit",1=>"mesh-to-brep-triangles",2=>"mesh-to-brep-shell",3=>"mesh-to-brep-solid",_=>"mesh-to-brep-ready"}};
        (self.units,self.units.max(self.triangles*24+4),phase)
    }
    /// 🛑 Requests rollback without dropping or publishing this private mutation.
    pub fn cancel(&mut self) { self.cancelled=true; }
    /// 🧾️ What welding adjusted so far; final once the import is done.
    pub fn weld_report(&self) -> WeldReport { self.weld.report() }
    fn step_weld(&mut self) {
        let Self {weld,positions,positions64,indices,..}=self;
        weld.step(&|corner|corner_position(positions,positions64,indices[corner]));
        if weld.is_done() {self.tolerance=weld.tolerance();}
    }
    /// 🧹️ Reports cancellation only after every owned body entity has been retired.
    pub fn retirement_complete(&self)->bool {self.retired && self.cancelled}
    pub fn cleanup_complete(&self)->bool {self.retired}
    /// 🔒️ True while a session has registered this import as an open pending mutation.
    pub fn is_active(&self)->bool {self.open.is_some()}
    /// 🔒️ Registers this import as an open mutation of the session that owns `pending`.
    pub fn activate(&mut self,pending:&mut PendingMutations) {if self.open.is_none() {self.open=Some(pending.open());}}
    /// 🔓️ Releases the open mutation; dropping the cursor releases it too.
    pub fn release(&mut self) {self.open=None;}
    fn points(&self)->Result<[Pnt3;3],KernelError> {
        let mut points=[Pnt3::new(0.0,0.0,0.0);3];
        for (point,index) in points.iter_mut().zip(&self.indices[self.cursor..self.cursor+3]) {
            if self.positions64.is_empty() {
                let start=*index as usize*3;let value=self.positions.get(start..start+3).ok_or_else(||KernelError::InvalidInput("triangle index out of range".into()))?;
                *point=Pnt3::new(value[0]as f64,value[1]as f64,value[2]as f64);
            } else {*point=*self.positions64.get(*index as usize).ok_or_else(||KernelError::InvalidInput("triangle index out of range".into()))?;}
            if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {return Err(KernelError::InvalidInput("nonfinite triangle vertex".into()));}
        }
        Ok(points)
    }
    /// ⏱️ Advances production work; cleanup admits each original physical demand separately.
    pub fn step(&mut self,body:&mut Body,budget:usize)->Result<MeshImportStep,KernelError> {
        for _ in 0..budget {
            if self.cancelled || self.phase>=4 {
                let copy=self.next_close_copy_byte_demand(body).map_err(|error|KernelError::Operation(error.to_string()))?;
                let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:self.next_close_capacity_byte_demand(body,copy).map_err(|error|KernelError::Operation(error.to_string()))?,maximum_release_bytes:self.next_close_release_byte_demand(body).map_err(|error|KernelError::Operation(error.to_string()))?,maximum_depth:self.next_close_depth_demand(body).map_err(|error|KernelError::Operation(error.to_string()))?};
                let work = self.retirement.as_ref().filter(|owner| !owner.owner().terminal_is_empty())
                    .map_or(Ok(1), |owner| owner.owner().next_computational_work(copy))
                    .map_err(|error| KernelError::Operation(error.to_string()))?;
                let mut wallet = semio_framework_value::AuthoringWallet::new(grant, u128::from(work));
                let turn = wallet.run_invoked(grant, work, |effect| {
                    self.close_step(body, &mut effect.reborrow(grant, work)?)
                }).map_err(|error| KernelError::Operation(error.to_string()))?
                    .ok_or_else(|| KernelError::Operation("mesh import close quote refused".into()))?;
                turn.output.map_err(|error| KernelError::Operation(error.to_string()))?;
                if self.retired {if self.cancelled {return Ok(MeshImportStep::Cancelled);}let shell=self.shell.take();let solid=self.solid.take();return match (solid,shell) {(Some(solid),_)=>Ok(MeshImportStep::Done(EntityRef::Solid(solid))),(None,Some(shell))=>Ok(MeshImportStep::Done(EntityRef::Shell(shell))),(None,None)=>Err(KernelError::Operation("mesh import already published".into()))};}
            } else {if let Err(error)=self.advance(body) {self.cancelled=true;return Err(error);}}
            self.units=self.units.saturating_add(1);
        }
        Ok(MeshImportStep::Working)
    }
    /// 🎟️ Borrows the original rollback slot's two independent backing costs.
    fn removal_demand(&self,body:&Body)->(usize,usize) {
        if self.retirement_stage!=2 || !self.cancelled {return (0,0);}
        match self.last_import_entity() {
            Some(EntityRef::Vertex(id))=>body.vertices.remove_backing_demand(id),
            Some(EntityRef::Edge(id))=>body.edges.remove_backing_demand(id),
            Some(EntityRef::Coedge(id))=>body.coedges.remove_backing_demand(id),
            Some(EntityRef::Loop(id))=>body.loops.remove_backing_demand(id),
            Some(EntityRef::Face(id))=>body.faces.remove_backing_demand(id),
            Some(EntityRef::Shell(id))=>body.shells.remove_backing_demand(id),
            Some(EntityRef::Solid(id))=>body.solids.remove_backing_demand(id),
            Some(EntityRef::Curve3(id))=>body.curves3.remove_backing_demand(id),
            Some(EntityRef::Curve2(id))=>body.curves2.remove_backing_demand(id),
            Some(EntityRef::Surface(id))=>body.surfaces.remove_backing_demand(id),
            None=>(0,0),
        }
    }
    pub fn next_close_copy_byte_demand(&self,_body:&Body)->Result<usize,ValueError> {self.retirement.as_ref().filter(|owner|!owner.owner().terminal_is_empty()).map_or(Ok(0),|owner|owner.owner().next_demand(0).map(|demand|demand.copy_bytes))}
    pub fn next_close_capacity_byte_demand(&self,body:&Body,copy:usize)->Result<usize,ValueError> {self.retirement.as_ref().filter(|owner|!owner.owner().terminal_is_empty()).map_or(Ok(self.removal_demand(body).0),|owner|owner.owner().next_capacity_byte_demand(copy))}
    pub fn next_close_release_byte_demand(&self,body:&Body)->Result<usize,ValueError> {self.retirement.as_ref().filter(|owner|!owner.owner().terminal_is_empty()).map_or(Ok(self.removal_demand(body).1),|owner|owner.owner().next_release_byte_demand())}
    pub fn next_close_depth_demand(&self, body: &Body) -> Result<usize, ValueError> {
        if let Some(owner) = self.retirement.as_ref().filter(|owner| !owner.owner().terminal_is_empty()) {
            return owner.owner().next_depth_demand();
        }
        if self.retired { return Ok(0); }
        if self.retirement.is_some() { return Ok(1); }
        if self.retirement_stage != 2 || !self.cancelled { return Ok(1); }
        match self.last_import_entity() {
            Some(EntityRef::Vertex(id)) => body.vertices.next_remove_depth_demand(id),
            Some(EntityRef::Edge(id)) => body.edges.next_remove_depth_demand(id),
            Some(EntityRef::Coedge(id)) => body.coedges.next_remove_depth_demand(id),
            Some(EntityRef::Loop(id)) => body.loops.next_remove_depth_demand(id),
            Some(EntityRef::Face(id)) => body.faces.next_remove_depth_demand(id),
            Some(EntityRef::Shell(id)) => body.shells.next_remove_depth_demand(id),
            Some(EntityRef::Solid(id)) => body.solids.next_remove_depth_demand(id),
            Some(EntityRef::Curve3(id)) => body.curves3.next_remove_depth_demand(id),
            Some(EntityRef::Curve2(id)) => body.curves2.next_remove_depth_demand(id),
            Some(EntityRef::Surface(id)) => body.surfaces.next_remove_depth_demand(id),
            None => Ok(1),
        }
    }

    /// 🧹️ Spends the caller's work before removing an original body slot or transferring scratch.
    pub fn close_original_step(&mut self, body: &mut Body, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = self.close_import_step(body, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn close_import_step(&mut self, body: &mut Body, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        let pending = RetainedCloneStep::Progress(Default::default());
        if self.retired { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || (!self.cancelled && self.phase < 4) {
            return Ok(pending);
        }
        if let Some(owner) = self.retirement.as_mut().filter(|owner| !owner.owner().terminal_is_empty()) {
            return match owner.owner_mut().close_step(grant.maximum_copy_bytes, effect) {
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result
                    .map(|step| RetainedCloneStep::Progress(step.progress()))
                    .map_err(semio_framework_value::OriginalRetirementFailure::into_value_error),
                semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(pending),
            };
        }
        let (capacity, release) = if self.retirement.is_some() { (0, 0) } else { self.removal_demand(body) };
        if grant.maximum_depth < self.next_close_depth_demand(body)?
            || grant.maximum_capacity_bytes < capacity || grant.maximum_release_bytes < release
            || !effect.performed(1)? { return Ok(pending); }
        if self.retirement.take().is_some() { return Ok(import_progress()); }
        match self.retirement_stage {
            0 => {
                let scratch = ImportScratch {
                    positions: std::mem::take(&mut self.positions),
                    positions64: std::mem::take(&mut self.positions64),
                    normals64: std::mem::take(&mut self.normals64),
                    normals: std::mem::take(&mut self.normals),
                    indices: std::mem::take(&mut self.indices),
                    faces: std::mem::take(&mut self.faces),
                    weld_points: std::mem::take(&mut self.weld.points),
                    weld_words: std::mem::take(&mut self.weld.words),
                    vertices: std::mem::take(&mut self.vertex_map),
                    edges: std::mem::take(&mut self.edge_map),
                };
                self.retirement = Some(ImportCloseOwner::Scratch(import_controller(scratch)));
                self.retirement_stage = 2;
                Ok(import_progress())
            }
            2 => {
                if let Some(entity) = self.last_import_entity().filter(|_| self.cancelled) {
                    let (removed,progress)=match entity {
                        EntityRef::Vertex(id)=>{let (value,progress)=body.vertices.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Vertex{value}),progress)},
                        EntityRef::Edge(id)=>{let (value,progress)=body.edges.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Edge{value}),progress)},
                        EntityRef::Coedge(id)=>{let (value,progress)=body.coedges.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Coedge{value}),progress)},
                        EntityRef::Loop(id)=>{let (value,progress)=body.loops.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Loop{value}),progress)},
                        EntityRef::Face(id)=>{let (value,progress)=body.faces.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Face{value}),progress)},
                        EntityRef::Shell(id)=>{let (value,progress)=body.shells.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Shell{value}),progress)},
                        EntityRef::Solid(id)=>{let (value,progress)=body.solids.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Solid{value}),progress)},
                        EntityRef::Curve3(id)=>{let (value,progress)=body.curves3.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Curve3{value}),progress)},
                        EntityRef::Curve2(id)=>{let (value,progress)=body.curves2.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Curve2{value}),progress)},
                        EntityRef::Surface(id)=>{let (value,progress)=body.surfaces.remove_granted(id,grant)?;(value.map(|value|RemovedImportEntity::Surface{value}),progress)},
                    };
                    if progress == Default::default() { return Ok(RetainedCloneStep::Progress(progress)); }
                    if let Some(owned) = self.original.owned.pop() { assert_eq!(owned, entity); }
                    else { self.recorder.pop_retired_owned(entity); }
                    if let Some(value) = removed { self.retirement = Some(ImportCloseOwner::Entity(import_controller(value))); }
                    Ok(RetainedCloneStep::Progress(progress))
                } else {
                    self.retirement = Some(ImportCloseOwner::Recorder(import_controller(ImportJournal {
                        owned: std::mem::take(&mut self.original.owned), recorder: std::mem::take(&mut self.recorder),
                    })));
                    self.retirement_stage = 3;
                    Ok(import_progress())
                }
            }
            _ => {
                self.retired = true;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
            }
        }
    }

    pub fn close_step(&mut self,body:&mut Body,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.close_original_step(body,effect).result}
    fn advance(&mut self,body:&mut Body)->Result<Option<EntityRef>,KernelError> {
        use semio_framework_3d_brep_representation::topology::EntityRef;
        match self.phase {
            0=>{
                if self.cursor==self.indices.len() {
                    if !self.weld.is_reserved() {
                        if !self.weld.reserve(self.indices.len(),self.tolerance) {return Err(KernelError::Operation("triangle import allocation failed".into()));}
                    } else if !self.weld.is_done() {self.step_weld();
                    } else {self.cursor=0;self.phase=1;}
                    return Ok(None);
                }
                let [p0,p1,p2]=self.points()?;
                self.volume+=p0.to_vec().dot(p1.to_vec().cross(p2.to_vec()));
                self.cursor+=3;
            }
            1=>{
                if self.cursor==self.indices.len() {if self.faces.is_empty() {return Err(KernelError::Operation("no valid triangles in mesh".into()));}self.phase=2;return Ok(None);}
                let [p0,p1,p2]=self.points()?;
                let normal=(p1-p0).cross(p2-p0);
                let has_normals=if self.positions64.is_empty() {self.normals.len()>=self.positions.len()}else {self.normals64.len()>=self.positions64.len()};
                let reverse=if has_normals {let index=self.indices[self.cursor]as usize;let n=if self.positions64.is_empty() {let n=&self.normals[index*3..index*3+3];Vec3::new(n[0]as f64,n[1]as f64,n[2]as f64)}else {self.normals64[index]};if !n.x.is_finite() || !n.y.is_finite() || !n.z.is_finite() {return Err(KernelError::InvalidInput("nonfinite triangle normal".into()));}normal.dot(n)<0.0}else {self.volume<0.0};
                let triangle=self.cursor/3;
                if !self.weld.is_face(triangle) {self.weld.drop_triangle();} else {
                    let mut corners:[(u32,Pnt3);3]=std::array::from_fn(|i|self.weld.vertex(self.cursor+i));
                    if reverse {corners.swap(1,2);}
                    let points=corners.map(|corner|corner.1);let keys=corners.map(|corner|[u64::from(corner.0),0,0]);
                    let p0=points[0];let normal=(points[1]-p0).cross(points[2]-p0).normalized().ok_or_else(||KernelError::InvalidInput("points are collinear".into()))?;
                    for i in 0..3 {let a=keys[i];let b=keys[(i+1)%3];let key=(a.min(b),a.max(b));if let Some((_,uses,direction))=self.edge_map.get(&key) {let forward=a==key.0;if *uses>=2 || (*uses==1 && *direction==forward) {return Err(KernelError::InvalidInput(NON_MANIFOLD.into()));}}}
                    let mut local=OpRecorder::new();let mut vertices=Vec::with_capacity(3);let mut members=Vec::with_capacity(3);
                    for i in 0..3 {let id=if let Some(id)=self.vertex_map.get(&keys[i]) {*id}else {let id=semio_framework_3d_brep_construction::euler::make_vertex(body,points[i],Tol::new(self.tolerance),&mut local);self.vertex_map.insert(keys[i],id);id};vertices.push(id);}
                    for i in 0..3 {let j=(i+1)%3;let key=(keys[i].min(keys[j]),keys[i].max(keys[j]));let forward=keys[i]==key.0;let edge=if let Some((edge,uses,_))=self.edge_map.get_mut(&key) {*uses+=1;self.boundary_edges-=1;*edge}else {let (a,b)=if forward {(i,j)}else {(j,i)};let edge=semio_framework_3d_brep_construction::primitives::line_edge(body,points[a],points[b],vertices[a],vertices[b],Tol::new(self.tolerance),&mut local);self.edge_map.insert(key,(edge,1,forward));self.boundary_edges+=1;edge};members.push((edge,forward));}
                    let wire=semio_framework_3d_brep_representation::topology::Wire {members,vertices,closed:true};let face=match semio_framework_3d_brep_construction::primitives::make_planar_face_from_wire(body,&wire,p0,normal,&mut local) {Ok(face)=>face,Err(error)=>{self.recorder.append_disjoint(local);return Err(error);}};
                    local.own_triangle(body,face);self.recorder.append_disjoint(local);self.faces.push(face);
                }
                self.cursor+=3;
            }
            2=>{let mut local=OpRecorder::new();let shell=add_shell(body,std::mem::take(&mut self.faces),&mut local);local.own_entity(EntityRef::Shell(shell));self.recorder.append_disjoint(local);self.shell=Some(shell);self.phase=if self.boundary_edges==0 {3}else {4};}
            3=>{let mut local=OpRecorder::new();let solid=add_solid(body,self.shell.expect("retained shell"),Vec::new(),&mut local);local.own_entity(EntityRef::Solid(solid));self.recorder.append_disjoint(local);self.solid=Some(solid);self.phase=4;}
            _=>return Err(KernelError::InvalidInput("triangle import already published".into())),
        }
        Ok(None)
    }
}

// #endregion 🔖️Types

// #region 🔖️Convert

/// 📦 Converts a tessellation [`MeshTransfer`] into a [`TriangleMesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn triangle_mesh_from_transfer(transfer: &MeshTransfer) -> TriangleMesh {
    let mut positions = Vec::with_capacity(transfer.position.len() / 3);
    for chunk in transfer.position.as_chunks::<3>().0 {
        positions.push(Pnt3::new(chunk[0] as f64, chunk[1] as f64, chunk[2] as f64));
    }
    let mut normals = Vec::with_capacity(transfer.normal.len() / 3);
    for chunk in transfer.normal.as_chunks::<3>().0 {
        normals.push(Vec3::new(chunk[0] as f64, chunk[1] as f64, chunk[2] as f64));
    }
    TriangleMesh { positions, normals, indices: transfer.index.clone() }
}

/// 📦 Converts a [`TriangleMesh`] into framework-core [`MeshData`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mesh_to_mesh_data(mesh: &TriangleMesh) -> MeshData {
    let mut positions = Vec::with_capacity(mesh.positions.len() * 3);
    for p in &mesh.positions {
        positions.extend_from_slice(&[p.x as f32, p.y as f32, p.z as f32]);
    }
    let mut normals = Vec::with_capacity(mesh.normals.len() * 3);
    for n in &mesh.normals {
        normals.extend_from_slice(&[n.x as f32, n.y as f32, n.z as f32]);
    }
    MeshData { positions, normals, indices: mesh.indices.clone(), ..MeshData::default() }
}

/// 📦 Converts [`MeshData`] into a [`TriangleMesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mesh_from_mesh_data(data: &MeshData) -> TriangleMesh {
    let mut positions = Vec::with_capacity(data.vertex_count());
    for chunk in data.positions.as_chunks::<3>().0 {
        positions.push(Pnt3::new(chunk[0] as f64, chunk[1] as f64, chunk[2] as f64));
    }
    let mut normals = Vec::with_capacity(positions.len());
    if data.normals.len() == data.positions.len() {
        for chunk in data.normals.as_chunks::<3>().0 {
            normals.push(Vec3::new(chunk[0] as f64, chunk[1] as f64, chunk[2] as f64));
        }
    }
    TriangleMesh { positions, normals, indices: data.indices.clone() }
}


/// 📐️ Quotes the numeric buffers of a valid mesh transfer.
pub fn mesh_transfer_buffer_bytes(transfer: &MeshTransfer) -> usize {
    let point_coordinates = if transfer.vertex_groups.is_empty() { 0 } else { transfer.points.len() };
    let coordinates = transfer.position.len().saturating_add(point_coordinates);
    let face_ids = if transfer.face_groups.is_empty() { 0 } else { transfer.index.len() / 3 };
    let edge_ids = if transfer.edge_groups.is_empty() { 0 } else { transfer.edges.len() / 6 };
    let vertex_ids = if transfer.vertex_groups.is_empty() { 0 } else { coordinates / 3 };
    coordinates.saturating_mul(2)
        .saturating_add(transfer.index.len())
        .saturating_add(transfer.edges.len())
        .saturating_add(face_ids)
        .saturating_add(edge_ids)
        .saturating_add(vertex_ids)
        .saturating_mul(std::mem::size_of::<u32>())
}

/// 🧮️ Quotes all output backing, including the component directory and full labels.
pub fn mesh_transfer_output_bytes(transfer: &MeshTransfer) -> usize {
    fn labels(domain: &str, items: impl ExactSizeIterator<Item = usize>) -> usize {
        if items.len() == 0 { return 0; }
        let directory = std::mem::size_of::<(String, Vec<String>)>().saturating_add(domain.len());
        let backing = items.len().saturating_mul(std::mem::size_of::<String>());
        items.fold(directory.saturating_add(backing), usize::saturating_add)
    }
    mesh_transfer_buffer_bytes(transfer)
        .saturating_add(labels("face", transfer.face_groups.iter().map(|group| group.entity_id.len())))
        .saturating_add(labels("edge", transfer.edge_groups.iter().map(|group| group.entity_id.len())))
        .saturating_add(labels("vertex", transfer.vertex_groups.iter().map(|group| group.entity_id.len())))
}

/// 📦 Converts a tessellation [`MeshTransfer`] into `semio-framework-mesh-engine`'s `MeshData`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn mesh_data_from_mesh_transfer(transfer: &MeshTransfer) -> Result<semio_framework_mesh_engine::MeshData, BrepError> {
    if transfer.position.len()%3!=0 || transfer.normal.len()!=transfer.position.len() || transfer.index.len()%3!=0 || transfer.edges.len()%6!=0 || transfer.points.len()%3!=0 || transfer.position.iter().chain(&transfer.normal).chain(&transfer.edges).chain(&transfer.points).any(|value|!value.is_finite()) || transfer.index.iter().any(|index|*index as usize>=transfer.position.len()/3) {return Err(BrepError::InvalidInput("analytic preview buffers are invalid".into()));}
    fn picks<'a>(
        groups: impl ExactSizeIterator<Item = (u32, u32, &'a str)>,
        length: usize, stride: usize, prefix: usize,
    ) -> Result<(Vec<u32>, Vec<String>), BrepError> {
        if groups.len() == 0 { return Ok((Vec::new(), Vec::new())); }
        let mut next=0usize;
        let mut ids = Vec::with_capacity(prefix + length / stride);
        ids.resize(prefix, u32::MAX);
        let mut labels = Vec::with_capacity(groups.len());
        for (start, count, label) in groups {
            let (start, count) = (start as usize, count as usize);
            let end = start.checked_add(count).ok_or_else(||BrepError::InvalidInput("analytic component range overflow".into()))?;
            if start!=next || count==0 || start%stride!=0 || count%stride!=0 || end>length || label.is_empty() || label.chars().take(129).count()>128 { return Err(BrepError::InvalidInput("analytic component ranges must have complete aligned coverage and full labels".into())); }
            ids.extend(std::iter::repeat_n(labels.len() as u32, count / stride));
            labels.push(label.to_owned());
            next = end;
        }
        if next != length { return Err(BrepError::InvalidInput("analytic component ranges have incomplete coverage".into())); }
        Ok((ids,labels))
    }
    let (face_ids, faces) = picks(transfer.face_groups.iter().map(|group| (group.start, group.count, group.entity_id.as_str())), transfer.index.len(), 3, 0)?;
    let (edge_ids, edges) = picks(transfer.edge_groups.iter().map(|group| (group.start, group.count, group.entity_id.as_str())), transfer.edges.len() / 6, 1, 0)?;
    let (vertex_ids, vertices) = picks(transfer.vertex_groups.iter().map(|group| (group.start, group.count, group.entity_id.as_str())), transfer.points.len() / 3, 1, transfer.position.len() / 3)?;
    let points = if vertices.is_empty() { &[] } else { &transfer.points[..] };
    let coordinates = transfer.position.len() + points.len();
    let mut positions = Vec::with_capacity(coordinates);
    positions.extend_from_slice(&transfer.position);
    positions.extend_from_slice(points);
    let mut normals = Vec::with_capacity(coordinates);
    normals.extend_from_slice(&transfer.normal);
    normals.resize(coordinates, 0.0);
    let mut data = MeshData {
        positions, normals, indices: transfer.index.clone(), edge_positions: transfer.edges.clone(),
        face_ids, edge_ids, vertex_ids, ..Default::default()
    };
    let mut references = Vec::with_capacity(usize::from(!faces.is_empty()) + usize::from(!edges.is_empty()) + usize::from(!vertices.is_empty()));
    if !faces.is_empty() { references.push(("face".into(), faces)); }
    if !edges.is_empty() { references.push(("edge".into(), edges)); }
    if !vertices.is_empty() { references.push(("vertex".into(), vertices)); }
    data.component_references=semio_framework_mesh_component_references::ComponentReferenceTable::from_entries(references);
    data.validate_component_references().map_err(BrepError::InvalidInput)?;
    Ok(data)
}

// #endregion 🔖️Convert

// #region 🔖️Api

/// 📦 One triangle soup of every listed solid, in order.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn solids_mesh(body: &Body, solids: &[SolidId], deflection: f64) -> Result<TriangleMesh, KernelError> {
    if solids.is_empty() {
        return Err(KernelError::InvalidInput("nothing to export / nichts zu exportieren".into()));
    }
    let (transfer, _) = TessellationJob::new(deflection).run_to_completion(body, TessellationInput::Solids(solids))?;
    Ok(triangle_mesh_from_transfer(&transfer))
}

/// 📦 Tessellates `solids` and encodes binary STL. ASCII STL export lives in the `s.stdio.stl/ascii`
/// artifact dialect (`SemioMeshToStl` + `encode_stl_ascii`), not here.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_solid_stl(body: &Body, solids: &[SolidId], deflection: f64) -> Result<Vec<u8>, KernelError> {
    export_stl(&solids_mesh(body, solids, deflection)?)
}

/// 📦 Decodes STL bytes into `body` as a single solid.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_stl_to_body(body: &mut Body, data: &[u8], tolerance: f64) -> Result<EntityRef, KernelError> {
    import_triangle_mesh_to_body(body, &import_stl(data)?, tolerance)
}

/// 📦 Tessellates `solids` and encodes OBJ text.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_solid_obj(body: &Body, solids: &[SolidId], deflection: f64) -> Result<String, KernelError> {
    Ok(export_obj(&solids_mesh(body, solids, deflection)?))
}

/// 📦 Decodes OBJ text into `body` as a single solid.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_obj_to_body(body: &mut Body, text: &str, tolerance: f64) -> Result<EntityRef, KernelError> {
    import_triangle_mesh_to_body(body, &import_obj(text)?, tolerance)
}

/// 📦 Tessellates `solids` and encodes GLB bytes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_solid_glb(body: &Body, solids: &[SolidId], deflection: f64) -> Result<Vec<u8>, KernelError> {
    export_glb(&solids_mesh(body, solids, deflection)?)
}

/// 📦 Decodes GLB bytes into `body` as a single solid.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_glb_to_body(body: &mut Body, data: &[u8], tolerance: f64) -> Result<EntityRef, KernelError> {
    import_triangle_mesh_to_body(body, &import_glb(data)?, tolerance)
}

/// 📦 Tessellates `solids` and encodes mesh mesh bytes via `exporter` — the mesh codec itself
/// (`semio_s_artifact_stdio_dwg`) is a separate artifact this kernel-layer file must not import
/// directly; the caller (`⚙️engine/🦀️.rs`, the contract façade that legitimately bridges
/// artifacts) supplies it as a [`MeshExporter`], the same pattern `export_glb`/`import_glb` already
/// use for `GlbExporter`/`GlbImporter`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_solid_mesh(body: &Body, solids: &[SolidId], deflection: f64, exporter: &(impl MeshExporter + ?Sized)) -> Result<Vec<u8>, KernelError> {
    export_mesh(&solids_mesh(body, solids, deflection)?, exporter)
}

/// 📦 Decodes mesh mesh bytes into `body` as a single solid via `importer` — see [`export_solid_mesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_mesh_to_body(body: &mut Body, data: &[u8], tolerance: f64, importer: &(impl MeshImporter + ?Sized)) -> Result<EntityRef, KernelError> {
    import_triangle_mesh_to_body(body, &import_mesh(data, importer)?, tolerance)
}

/// 📦 Encodes a [`TriangleMesh`] as binary STL.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_stl(mesh: &TriangleMesh) -> Result<Vec<u8>, KernelError> {
    if mesh.indices.len() < 3 {
        return Err(KernelError::InvalidInput("mesh has no triangles".into()));
    }
    Ok(mesh_to_stl(&mesh_to_mesh_data(mesh)))
}

/// 📦 Decodes STL bytes (auto-detects binary vs ASCII).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_stl(data: &[u8]) -> Result<TriangleMesh, KernelError> {
    drain(TriangleRead::stl(data.to_vec())?)
}

/// 📦 Encodes OBJ text from a [`TriangleMesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_obj(mesh: &TriangleMesh) -> String {
    mesh_to_obj(&mesh_to_mesh_data(mesh), "mesh")
}

/// 📦 Parses OBJ text into a [`TriangleMesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_obj(text: &str) -> Result<TriangleMesh, KernelError> {
    drain(TriangleRead::obj(text.to_string()))
}

fn drain(mut read: TriangleRead) -> Result<TriangleMesh, KernelError> {
    loop {
        if let Some(mesh) = read.step(usize::MAX)? {
            return Ok(mesh);
        }
    }
}

/// 📦 Encodes GLB from a [`TriangleMesh`] using [`GlbExporter`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_glb(mesh: &TriangleMesh) -> Result<Vec<u8>, KernelError> {
    let data = mesh_to_mesh_data(mesh);
    GlbExporter.export(&data).map_err(KernelError::Operation)
}

/// 📦 Decodes GLB into a [`TriangleMesh`] using [`GlbImporter`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_glb(data: &[u8]) -> Result<TriangleMesh, KernelError> {
    GlbImporter.import(data).map(|data| mesh_from_mesh_data(&data)).map_err(KernelError::Operation)
}

/// ⚠️ Preserves the distinction between a kernel refusal and a GLB codec failure.
#[derive(Debug)]
pub enum GlbBridgeError {
    Kernel(BrepError),
    Codec(String),
}

impl std::fmt::Display for GlbBridgeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Kernel(error) => std::fmt::Display::fmt(error, formatter),
            Self::Codec(detail) => formatter.write_str(detail),
        }
    }
}

impl std::error::Error for GlbBridgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Kernel(error) => Some(error),
            Self::Codec(_) => None,
        }
    }
}

/// 🧊️ Tessellates the handles in order and exports their merged triangle mesh as GLB.
pub fn export_glb_via_tessellation(kernel: &impl BrepKernel, shapes: &[GeometryHandle], deflection: f64) -> Result<Vec<u8>, GlbBridgeError> {
    let mut merged = MeshData::default();
    for shape in shapes {
        let transfer = kernel.tessellate(shape, deflection).map_err(GlbBridgeError::Kernel)?;
        let mesh = mesh_data_from_mesh_transfer(&transfer).map_err(GlbBridgeError::Kernel)?;
        let offset = (merged.positions.len() / 3) as u32;
        merged.positions.extend(mesh.positions);
        merged.normals.extend(mesh.normals);
        merged.indices.extend(mesh.indices.into_iter().map(|index| index + offset));
    }
    GlbExporter.export(&merged).map_err(GlbBridgeError::Codec)
}

/// 📥️ Decodes the GLB mesh and ingests its OBJ representation into the kernel.
pub fn import_glb_via_obj(kernel: &mut impl BrepKernel, bytes: &[u8], tolerance: f64) -> Result<GeometryHandle, GlbBridgeError> {
    let mesh = GlbImporter.import(bytes).map_err(GlbBridgeError::Codec)?;
    kernel.import_obj(&mesh_to_obj(&mesh, "glb-import"), tolerance).map_err(GlbBridgeError::Kernel)
}

/// 📦 Encodes mesh mesh bytes from a [`TriangleMesh`] via `exporter` — see [`export_solid_mesh`] for
/// why the mesh codec itself is caller-supplied rather than imported here.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn export_mesh(mesh: &TriangleMesh, exporter: &(impl MeshExporter + ?Sized)) -> Result<Vec<u8>, KernelError> {
    let data = mesh_to_mesh_data(mesh);
    exporter.export(&data).map_err(KernelError::Operation)
}

/// 📦 Decodes mesh bytes into a [`TriangleMesh`] via `importer` — see [`export_solid_mesh`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_mesh(data: &[u8], importer: &(impl MeshImporter + ?Sized)) -> Result<TriangleMesh, KernelError> {
    importer.import(data).map(|data| mesh_from_mesh_data(&data)).map_err(KernelError::Operation)
}

/// 📦 Imports a triangle soup as a single solid shell (one planar face per triangle).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn import_triangle_mesh_to_body(body: &mut Body, mesh: &TriangleMesh, tolerance: f64) -> Result<EntityRef, KernelError> {
    import_triangle_mesh_welded(body, mesh, tolerance).map(|(entity, _)| entity)
}

/// 🧾️ [`import_triangle_mesh_to_body`] that also says what welding adjusted.
pub fn import_triangle_mesh_welded(body: &mut Body, mesh: &TriangleMesh, tolerance: f64) -> Result<(EntityRef, WeldReport), KernelError> {
    let mut cursor = MeshImportCursor::from_triangle_mesh(mesh.clone(), tolerance)?;
    let refusal = loop {
        match cursor.step(body, 4096) {
            Ok(MeshImportStep::Done(entity)) => return Ok((entity, cursor.weld_report())),
            Ok(MeshImportStep::Working) => {}
            Ok(MeshImportStep::Cancelled) => return Err(KernelError::Operation("triangle import cancelled".into())),
            Err(error) if cursor.cancelled => break error,
            Err(error) => return Err(error),
        }
    };
    while !cursor.retirement_complete() {
        cursor.step(body, 4096)?;
    }
    Err(refusal)
}

// #endregion 🔖️Api

// #region 🔖️StlAscii

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
#[derive(Clone, Copy, Default)]
enum StlPrefixState { #[default] Start, BomSecond, BomThird, Leading, Marker, Found, Rejected }

#[derive(Clone, Copy, Default)]
struct StlPrefix { state: StlPrefixState, matched: usize }

impl StlPrefix {
    fn push(&mut self, byte: u8) {
        use StlPrefixState::*;
        match self.state {
            Start if byte == 0xEF => self.state = BomSecond,
            Start | Leading => {
                self.state = Leading;
                if !byte.is_ascii_whitespace() {
                    self.state = if byte.eq_ignore_ascii_case(&b's') { self.matched = 1; Marker } else { Rejected };
                }
            }
            BomSecond => self.state = if byte == 0xBB { BomThird } else { Rejected },
            BomThird => self.state = if byte == 0xBF { Leading } else { Rejected },
            Marker => {
                if byte.eq_ignore_ascii_case(&b"solid"[self.matched]) {
                    self.matched += 1;
                    if self.matched == 5 { self.state = Found; }
                } else { self.state = Rejected; }
            }
            Found | Rejected => {}
        }
    }

    fn found(&self) -> bool { matches!(self.state, StlPrefixState::Found) }
    fn finished(&self) -> bool { matches!(self.state, StlPrefixState::Found | StlPrefixState::Rejected) }
}

fn is_ascii_stl(data: &[u8]) -> bool {
    if data.len() >= 84 {
        let count = u32::from_le_bytes([data[80], data[81], data[82], data[83]]);
        if 84u64 + u64::from(count) * 50 == data.len() as u64 { return false; }
    }
    let mut prefix = StlPrefix::default();
    for &byte in data { prefix.push(byte); if prefix.finished() { break; } }
    prefix.found()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_vec3_token(s: &str) -> Result<Vec3, KernelError> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(KernelError::Operation(format!("expected 3 floats, got '{s}'")));
    }
    Ok(Vec3::new(parse_f64_token(parts[0])?, parse_f64_token(parts[1])?, parse_f64_token(parts[2])?))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_point3_token(s: &str) -> Result<Pnt3, KernelError> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(KernelError::Operation(format!("expected 3 floats, got '{s}'")));
    }
    Ok(Pnt3::new(parse_f64_token(parts[0])?, parse_f64_token(parts[1])?, parse_f64_token(parts[2])?))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_f64_token(s: &str) -> Result<f64, KernelError> {
    s.parse::<f64>().map_err(|e| KernelError::Operation(format!("invalid float '{s}': {e}")))
}

// #endregion 🔖️StlAscii

// #region 🔖️Tests

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🖼️preview/🦀️.rs"]
mod preview_tests;

impl TriangleMesh {
    #[cfg(test)]
    fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

// #endregion 🔖️Tests

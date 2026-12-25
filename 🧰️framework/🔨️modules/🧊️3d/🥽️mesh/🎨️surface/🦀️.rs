//! 🎨️ Retained surface work: shading flags, vertex normals, UV seams and UV unwrapping as budgeted jobs over an owned mesh.
//!
//! A job owns the mesh it edits and advances in bounded units of at most [`CHUNK`] elements, so a host can run it inside an interactive step
//! ceiling, report monotone progress and cancel it. Every ordering is by element id, so a job is a pure function of its inputs.
//!
//! 🔗️ [Least squares conformal maps](https://doi.org/10.1145/566654.566590)

use super::*;

#[path = "🗺️unwrap/🦀️.rs"]
mod unwrap;
#[path = "🧰️uv-tools/🦀️.rs"]
mod uv_tools;

use unwrap::{Mode, Unwrap};
pub use unwrap::UvPackOptions;
pub use uv_tools::{UvAlign, UvAxis, UvProjection, UvTransform, UvView};

use semio_framework_3d_mesh_charts::CHUNK;

/// 🧵️ A budgeted surface job; completed geometry is transferred exactly once.
pub struct MeshSurfaceJob {
    work: Work,
    progress: MeshModelingProgress,
    cancelled: bool,
    retired: bool,
}

#[derive(semio_framework_value::RetireOwned)]
enum Work {
    Basic(Box<Basic>),
    Unwrap(Box<Unwrap>),
}

impl MeshSurfaceJob {
    /// 🪙 Quotes the original retirement cursor for the in-flight surface state.
    pub fn retirement_birth_bytes(&self) -> usize {
        semio_framework_value::retirement::owned_retirement_birth_bytes::<Work>()
    }

    /// ♻️ Transfers unfinished surface state into the original bounded retirement path.
    pub fn into_original_retirement(self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> semio_framework_value::RetainedWorkOutcome<(Box<dyn semio_framework_value::ErasedSnapshotRetirement>, semio_framework_value::RetainedCloneProgress), (semio_framework_value::ValueError, Option<Self>)>
    {
        use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind, retirement::admit_owned_retirement};
        let Self { work, progress, cancelled, retired } = self;
        let mut slot = Some(work);
        let turn = admit_owned_retirement(&mut slot, effect);
        let restore = |slot: Option<Work>| slot.map(|work| Self { work, progress, cancelled, retired });
        let result = match turn.result {
            Ok(Some(admitted)) => Ok(admitted),
            Ok(None) => Err((ValueError::literal(ValueRefusalKind::WorkLimit, "mesh surface retirement quote was not admitted"), restore(slot))),
            Err(error) => Err((error, restore(slot))),
        };
        RetainedWorkOutcome { result, work: turn.work }
    }

    /// 📊 Completed units and a conservative remaining-work estimate.
    pub fn progress(&self) -> MeshModelingProgress {
        self.progress
    }

    /// 🛑 Retires the job at its next unit boundary.
    pub fn cancel(&mut self) {
        if !self.retired {
            self.cancelled = true;
        }
    }

    /// 🏁️ Drives the job to completion in bounded steps, failing when it is cancelled.
    pub fn finish_with_progress(mut self) -> MeshResult<HalfedgeMesh> {
        loop {
            match self.step(1024)? {
                MeshModelingStep::Working(_) => {}
                MeshModelingStep::Done(mesh) => return Ok(mesh),
                MeshModelingStep::Cancelled(_) => return Err(MeshKernelError::InvalidInput("operation cancelled".into())),
            }
        }
    }

    /// ⏱️ Advances at most `budget` units.
    pub fn step(&mut self, budget: usize) -> MeshResult<MeshModelingStep> {
        if self.retired {
            return Err(MeshKernelError::InvalidInput("surface job already retired".into()));
        }
        if self.cancelled {
            self.retired = true;
            return Ok(MeshModelingStep::Cancelled(self.progress));
        }
        for _ in 0..budget {
            let (output, phase, remaining) = match &mut self.work {
                Work::Basic(work) => match work.advance() {
                    Ok(output) => (output, work.phase(), work.remaining()),
                    Err(error) => {
                        self.retired = true;
                        return Err(error);
                    }
                },
                Work::Unwrap(work) => match work.advance() {
                    Ok(output) => (output, work.phase(), work.remaining()),
                    Err(error) => {
                        self.retired = true;
                        return Err(error);
                    }
                },
            };
            self.progress.units_done = self.progress.units_done.saturating_add(1);
            self.progress.phase = phase;
            if let Some(mesh) = output {
                self.progress.units_total = self.progress.units_done;
                self.progress.phase = "done";
                self.retired = true;
                return Ok(MeshModelingStep::Done(mesh));
            }
            self.progress.units_total = self.progress.units_done.saturating_add(remaining.max(1));
        }
        Ok(MeshModelingStep::Working(self.progress))
    }
}

//#region 🔖️Basic
#[derive(Clone, Copy, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
enum Plan {
    Shading,
    Normals,
    Seams,
}

#[derive(semio_framework_value::RetireOwned)]
struct Basic {
    mesh: HalfedgeMesh,
    plan: Plan,
    faces: Vec<FaceId>,
    edges: Vec<EdgeId>,
    flag: bool,
    phase: u8,
    cursor: usize,
    flat: Vec<Option<Vec3>>,
    sums: Vec<Vec3>,
}

impl Basic {
    fn phase(&self) -> &'static str {
        match self.phase {
            0 => "surface-validate",
            1 => "surface-apply",
            2 => "normals-faces",
            _ => "normals-vertices",
        }
    }

    fn remaining(&self) -> usize {
        let chunks = |total: usize| total.saturating_sub(self.cursor).div_ceil(CHUNK);
        match self.phase {
            0 | 1 => chunks(self.faces.len().max(self.edges.len())) + 1,
            2 => chunks(self.mesh.face_count()) + self.mesh.vertex_count().div_ceil(CHUNK),
            _ => chunks(self.mesh.vertex_count()),
        }
    }

    fn advance(&mut self) -> MeshResult<Option<HalfedgeMesh>> {
        match (self.plan, self.phase) {
            (Plan::Shading, 0) => {
                let end = (self.cursor + CHUNK).min(self.faces.len());
                for face in &self.faces[self.cursor..end] {
                    self.mesh.face_vertex_ids(*face)?;
                }
                self.cursor = end;
                if self.cursor == self.faces.len() {
                    self.phase = 1;
                    self.cursor = 0;
                }
            }
            (Plan::Shading, 1) => {
                let end = (self.cursor + CHUNK).min(self.faces.len());
                for face in &self.faces[self.cursor..end] {
                    self.mesh.faces[face.0 as usize].smooth = self.flag;
                }
                self.cursor = end;
                if self.cursor == self.faces.len() {
                    self.phase = 2;
                    self.cursor = 0;
                }
            }
            (Plan::Seams, 0) => {
                let end = (self.cursor + CHUNK).min(self.edges.len());
                if self.edges[self.cursor..end].iter().any(|edge| edge.0 as usize >= self.mesh.halfedges.len()) {
                    return Err(MeshKernelError::InvalidHandle);
                }
                self.cursor = end;
                if self.cursor == self.edges.len() {
                    self.phase = 1;
                    self.cursor = 0;
                }
            }
            (Plan::Seams, 1) => {
                let end = (self.cursor + CHUNK).min(self.edges.len());
                for edge in self.edges[self.cursor..end].to_vec() {
                    self.mesh.set_seam_pair(edge, self.flag);
                }
                self.cursor = end;
                if self.cursor == self.edges.len() {
                    return Ok(Some(std::mem::replace(&mut self.mesh, HalfedgeMesh::empty())));
                }
            }
            (_, 2) => {
                if self.cursor == 0 {
                    self.flat = vec![None; self.mesh.vertex_count()];
                    self.sums = vec![Vec3::ZERO; self.mesh.vertex_count()];
                }
                let end = (self.cursor + CHUNK).min(self.mesh.face_count());
                self.mesh.accumulate_vertex_normals(self.cursor..end, &mut self.flat, &mut self.sums)?;
                self.cursor = end;
                if self.cursor >= self.mesh.face_count() {
                    self.phase = 3;
                    self.cursor = 0;
                }
            }
            _ => {
                let end = (self.cursor + CHUNK).min(self.mesh.vertex_count());
                self.mesh.apply_vertex_normals(self.cursor..end, &self.flat, &self.sums);
                self.cursor = end;
                if self.cursor >= self.mesh.vertex_count() {
                    return Ok(Some(std::mem::replace(&mut self.mesh, HalfedgeMesh::empty())));
                }
            }
        }
        Ok(None)
    }
}
//#endregion 🔖️Basic

//#region 🔖️Normals
impl HalfedgeMesh {
    pub(super) fn accumulate_vertex_normals(&self, faces: std::ops::Range<usize>, flat: &mut [Option<Vec3>], sums: &mut [Vec3]) -> MeshResult<()> {
        for face in faces {
            let normal = self.face_normal(FaceId(face as u32))?;
            for vertex in self.face_vertex_ids(FaceId(face as u32))? {
                if flat[vertex.0 as usize].is_none() {
                    flat[vertex.0 as usize] = Some(normal);
                }
                if self.faces[face].smooth {
                    sums[vertex.0 as usize] = sums[vertex.0 as usize].add(normal);
                }
            }
        }
        Ok(())
    }

    pub(super) fn apply_vertex_normals(&mut self, vertices: std::ops::Range<usize>, flat: &[Option<Vec3>], sums: &[Vec3]) {
        for id in vertices {
            self.vertices[id].normal = if sums[id].length() > 0.0 { Some(sums[id].normalize().0) } else { flat[id].map(|normal| normal.0) };
        }
    }

    /// 🔗️ Marks or clears the seam on an edge and its twin as one pair, so either half-edge names the seam.
    pub(super) fn set_seam_pair(&mut self, edge: EdgeId, seam: bool) {
        let twin = self.halfedges[edge.0 as usize].twin;
        let canonical = twin.map_or(edge.0, |twin| twin.min(edge.0));
        if seam {
            self.uv_seams.insert(canonical);
        } else {
            self.uv_seams.remove(&edge.0);
            if let Some(twin) = twin {
                self.uv_seams.remove(&twin);
            }
        }
    }

    pub(super) fn is_seam_pair(&self, halfedge: u32) -> bool {
        self.uv_seams.contains(&halfedge) || self.halfedges[halfedge as usize].twin.is_some_and(|twin| self.uv_seams.contains(&twin))
    }

    fn surface_job(self, plan: Plan, faces: Vec<FaceId>, edges: Vec<EdgeId>, flag: bool) -> MeshSurfaceJob {
        let phase = if plan == Plan::Normals { 2 } else { 0 };
        let total = faces.len().max(edges.len()).div_ceil(CHUNK) * 2 + self.face_count().div_ceil(CHUNK) + self.vertex_count().div_ceil(CHUNK) + 1;
        MeshSurfaceJob {
            work: Work::Basic(Box::new(Basic { mesh: self, plan, faces, edges, flag, phase, cursor: 0, flat: Vec::new(), sums: Vec::new() })),
            progress: MeshModelingProgress { units_done: 0, units_total: total, phase: "surface-validate" },
            cancelled: false,
            retired: false,
        }
    }

    /// 🌗️ Marks the faces smooth or flat and rebuilds every vertex normal, as a retained job over a copy of this mesh.
    pub fn set_shading_job(&self, faces: &[FaceId], smooth: bool) -> MeshResult<MeshSurfaceJob> {
        self.clone().set_shading_job_owned(faces, smooth)
    }

    /// 🌗️ [`Self::set_shading_job`] over this mesh itself.
    pub fn set_shading_job_owned(self, faces: &[FaceId], smooth: bool) -> MeshResult<MeshSurfaceJob> {
        if faces.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        Ok(self.surface_job(Plan::Shading, faces.to_vec(), Vec::new(), smooth))
    }

    /// 🧭️ Rebuilds every vertex normal from the faces and their smooth or flat marks, as a retained job over a copy of this mesh.
    pub fn recompute_normals_job(&self) -> MeshResult<MeshSurfaceJob> {
        self.clone().recompute_normals_job_owned()
    }

    /// 🧭️ [`Self::recompute_normals_job`] over this mesh itself.
    pub fn recompute_normals_job_owned(self) -> MeshResult<MeshSurfaceJob> {
        Ok(self.surface_job(Plan::Normals, Vec::new(), Vec::new(), false))
    }

    /// 🪡️ Marks or clears the edges as UV seams (an edge and its twin are one seam), as a retained job over a copy of this mesh.
    pub fn set_uv_seams_job(&self, edges: &[EdgeId], seam: bool) -> MeshResult<MeshSurfaceJob> {
        self.clone().set_uv_seams_job_owned(edges, seam)
    }

    /// 🪡️ [`Self::set_uv_seams_job`] over this mesh itself.
    pub fn set_uv_seams_job_owned(self, edges: &[EdgeId], seam: bool) -> MeshResult<MeshSurfaceJob> {
        if edges.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        Ok(self.surface_job(Plan::Seams, Vec::new(), edges.to_vec(), seam))
    }

    /// 🗺️ Cuts the surface along its seams into islands, flattens each island with a least squares conformal map and packs the islands into the unit square, as a retained job over a copy of this mesh.
    pub fn unwrap_uv_job(&self) -> MeshResult<MeshSurfaceJob> {
        self.clone().unwrap_uv_job_owned()
    }

    /// 🗺️ Unwraps an owned mesh and updates its active named UV channel when present.
    pub fn unwrap_uv_job_owned(self) -> MeshResult<MeshSurfaceJob> {
        self.chart_job(Mode::Unwrap, UvPackOptions::default())
    }

    /// 🗺️ [`Self::unwrap_uv_job_owned`] with a chosen margin and rotation.
    pub fn unwrap_uv_job_with(self, options: UvPackOptions) -> MeshResult<MeshSurfaceJob> {
        self.chart_job(Mode::Unwrap, options)
    }

    /// 📦️ Places the existing islands into the unit square again, keeping their shapes and relative sizes, as a retained job.
    pub fn pack_uv_job(self, options: UvPackOptions) -> MeshResult<MeshSurfaceJob> {
        self.chart_job(Mode::Pack, options)
    }

    /// ⚖️ Gives every existing island the same texel density around its own centre, as a retained job.
    pub fn average_uv_scale_job(self) -> MeshResult<MeshSurfaceJob> {
        self.chart_job(Mode::AverageScale, UvPackOptions::default())
    }

    fn chart_job(self, mode: Mode, options: UvPackOptions) -> MeshResult<MeshSurfaceJob> {
        if self.faces.is_empty() {
            return Err(MeshKernelError::EmptySelection);
        }
        if !(0.0..0.5).contains(&options.margin) {
            return Err(MeshKernelError::InvalidInput("unwrap-margin-too-large".into()));
        }
        let total = self.face_count().div_ceil(CHUNK) * 3 + 8;
        Ok(MeshSurfaceJob { work: Work::Unwrap(Box::new(Unwrap::new(self, mode, options))), progress: MeshModelingProgress { units_done: 0, units_total: total, phase: "unwrap-islands" }, cancelled: false, retired: false })
    }
}
//#endregion 🔖️Normals

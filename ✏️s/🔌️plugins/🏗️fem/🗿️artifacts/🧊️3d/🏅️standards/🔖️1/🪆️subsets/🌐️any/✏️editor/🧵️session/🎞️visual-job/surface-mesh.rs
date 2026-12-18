//! 🧱️ Bounded conversion of one retained FEM solid surface to native mesh custody.
use super::*;
use semio_ui_scene::math::{mesh3d_begin_capacity_byte_demand, Mesh3dFault, Mesh3dResourceIdentity, Mesh3dResourceOwner};
use semio_ui_scene::{World3dPagedMeshWriter, World3dSnapshotSpan};

/// 🪜️ One bounded producer advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fem3dSurfaceMeshAdvance {
    Pending,
    Progress,
    Complete,
    Cancelled,
}

/// 🧱️ Counts and replays one numerical surface into the shared paged native writer.
pub struct Fem3dSurfaceMeshBuild {
    solid: usize,
    identity: Mesh3dResourceIdentity,
    source: Option<(usize, usize)>,
    cursor: Fem3dSurfaceCursor,
    phase: u8,
    triangles: u32,
    index: u32,
    vertex: u8,
    triangle: Option<Fem3dSurfaceTriangle>,
    writing: bool,
    writer: Option<World3dPagedMeshWriter>,
    owner: Option<Mesh3dResourceOwner>,
    closing: bool,
}

fn surface_mesh_failure() -> semio_framework_job::OriginalTurnFailure {
    ValueError::invariant("fem3d surface mesh production failed").into()
}
fn source_failure(detail: &'static str) -> semio_framework_job::OriginalTurnFailure {
    ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, detail).into()
}
fn ready(grant: RetainedCloneGrant, copy: usize, capacity: usize, release: usize, depth: usize) -> bool {
    grant.maximum_items != 0 && grant.maximum_copy_bytes >= copy && grant.maximum_capacity_bytes >= capacity && grant.maximum_release_bytes >= release && grant.maximum_depth >= depth
}
fn receipt(cx: &mut StepContext<'_>, progress: RetainedCloneProgress) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    if progress != RetainedCloneProgress::default() {
        cx.consume_fuel(1);
        cx.consume_retained(progress)?;
    }
    Ok(())
}
impl Fem3dSurfaceMeshBuild {
    pub fn new(solid: usize, identity: Mesh3dResourceIdentity) -> Self {
        Self { solid, identity, source: None, cursor: Fem3dSurfaceCursor::new(solid), phase: 0, triangles: 0, index: 0, vertex: 0, triangle: None, writing: false, writer: None, owner: None, closing: false }
    }
    /// 📍️ Reports the current bounded producer stage.
    pub fn stage(&self) -> &'static str {
        match self.phase {
            0 => "fem3d.surface.count",
            1 => "fem3d.surface.begin",
            2 => "fem3d.surface.allocate",
            3 => "fem3d.surface.vertices",
            4 => "fem3d.surface.faces",
            5 => "fem3d.surface.seal",
            6 => "fem3d.surface.claim",
            7 => "fem3d.surface.transfer",
            8 => "fem3d.surface.complete",
            _ => "fem3d.surface.invalid",
        }
    }
    /// 📌️ Borrows the completed resource while its original builder retains custody.
    pub fn ready_resource(&self) -> Option<&Mesh3dResourceOwner> {
        if self.closing || self.phase != 8 { return None; }
        self.owner.as_ref()
    }
    /// 🎟️ Quotes the next native or retained source step before it runs.
    pub fn advance_demands(&self) -> Result<RetirementDemand, Mesh3dFault> {
        if self.closing {
            return Err(Mesh3dFault::Closing);
        }
        if self.source.is_none() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<(usize, usize)>>(), depth: 1, ..Default::default() });
        }
        let copy = match self.phase {
            0 => size_of::<u32>(),
            1 => return Ok(RetirementDemand { capacity_bytes: mesh3d_begin_capacity_byte_demand(), depth: 1, ..Default::default() }),
            2 => return self.writer.as_ref().ok_or(Mesh3dFault::Order)?.allocation_demands(),
            3 | 4 if self.triangle.is_none() => size_of::<Option<Fem3dSurfaceTriangle>>(),
            3 | 4 if self.writing => self.writer.as_ref().ok_or(Mesh3dFault::Order)?.pending_write_bytes(),
            3 | 4 => World3dPagedMeshWriter::record_copy_bytes(),
            5 | 6 => 0,
            7 => size_of::<Option<World3dPagedMeshWriter>>(),
            8 => return Ok(Default::default()),
            _ => return Err(Mesh3dFault::Order),
        };
        Ok(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() })
    }
    /// ⏭️ Advances one cursor, one allocation page, one record or one mesh field write.
    pub fn advance(&mut self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, cx: &mut StepContext<'_>) -> Result<Fem3dSurfaceMeshAdvance, semio_framework_job::OriginalTurnFailure> {
        cx.set_stage(self.stage());
        if self.closing {
            return Err(surface_mesh_failure());
        }
        if cx.is_cancelled() {
            return Ok(Fem3dSurfaceMeshAdvance::Cancelled);
        }
        if cx.should_yield() {
            return Ok(Fem3dSurfaceMeshAdvance::Pending);
        }
        if self.identity.operation != cx.operation().0 || self.identity.generation != cx.generation().0 || self.identity.cache_epoch == 0 {
            return Err(surface_mesh_failure());
        }
        let grant = cx.retained_grant();
        let source = (child as *const Fem3dNumericalChild as usize, doc as *const Fem3dSnapshot as usize);
        if self.source.is_some_and(|original| original != source) {
            return Err(ValueError::invariant("fem3d surface source changed during production").into());
        }
        if self.source.is_none() {
            let bytes = size_of::<Option<(usize, usize)>>();
            if !ready(grant, bytes, 0, 0, 1) {
                return Ok(Fem3dSurfaceMeshAdvance::Pending);
            }
            self.source = Some(source);
            receipt(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            return Ok(Fem3dSurfaceMeshAdvance::Progress);
        }
        match self.phase {
            0 | 3 | 4 if self.triangle.is_none() => {
                let copy = if self.phase == 0 { size_of::<u32>() } else { size_of::<Option<Fem3dSurfaceTriangle>>() };
                if !ready(grant, copy, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                match self.cursor.advance(child, doc, cx).map_err(source_failure)? {
                    Fem3dSurfaceAdvance::Pending => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Fem3dSurfaceAdvance::Cancelled => return Ok(Fem3dSurfaceMeshAdvance::Cancelled),
                    Fem3dSurfaceAdvance::Progress => return Ok(Fem3dSurfaceMeshAdvance::Progress),
                    Fem3dSurfaceAdvance::Triangle(triangle) => {
                        if self.phase == 0 {
                            self.triangles = self.triangles.checked_add(1).ok_or_else(surface_mesh_failure)?;
                            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u32>(), ..Default::default() })?;
                        } else {
                            self.triangle = Some(triangle);
                            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Fem3dSurfaceTriangle>>(), ..Default::default() })?;
                        }
                    }
                    Fem3dSurfaceAdvance::Done => {
                        if self.phase == 0 {
                            if self.triangles == 0 || self.triangles.checked_mul(3).is_none() {
                                return Err(surface_mesh_failure());
                            }
                            self.phase = 1;
                        } else if self.phase == 3 {
                            if self.index != self.triangles {
                                return Err(surface_mesh_failure());
                            }
                            self.phase = 4;
                            self.index = 0;
                            self.cursor = Fem3dSurfaceCursor::new(self.solid);
                        } else {
                            if self.index != self.triangles {
                                return Err(surface_mesh_failure());
                            }
                            self.phase = 5;
                        }
                    }
                }
            }
            1 => {
                if !ready(grant, 0, mesh3d_begin_capacity_byte_demand(), 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                let header = World3dSnapshotItem::mesh_header(self.solid.try_into().map_err(|_| surface_mesh_failure())?, World3dSnapshotSpan { start: 0, len: 1 }, self.triangles * 3, self.triangles).map_err(|_| surface_mesh_failure())?;
                match World3dPagedMeshWriter::begin(&header, self.identity.generation, self.identity.revision, grant) {
                    Ok((writer, progress)) => {
                        self.writer = Some(writer);
                        self.phase = 2;
                        receipt(cx, progress)?;
                    }
                    Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                }
            }
            2 => {
                let writer = self.writer.as_mut().ok_or_else(surface_mesh_failure)?;
                let demand = match writer.allocation_demands() {
                    Ok(value) => value,
                    Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                };
                if !ready(grant, demand.copy_bytes, demand.capacity_bytes, demand.release_bytes, demand.depth) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                let step = match writer.allocate_step(grant) {
                    Ok(value) => value,
                    Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                };
                if step.complete {
                    self.phase = 3;
                    self.cursor = Fem3dSurfaceCursor::new(self.solid);
                }
                receipt(cx, step.progress)?;
            }
            3 | 4 if self.writing => {
                let writer = self.writer.as_mut().ok_or_else(surface_mesh_failure)?;
                let bytes = writer.pending_write_bytes();
                if bytes == 0 {
                    return Err(surface_mesh_failure());
                }
                if !ready(grant, bytes, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                let complete = match writer.write_step() {
                    Ok(value) => value,
                    Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                };
                receipt(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                if complete {
                    self.writing = false;
                    if self.phase == 3 && self.vertex < 2 {
                        self.vertex += 1;
                    } else {
                        self.vertex = 0;
                        self.index += 1;
                        self.triangle = None;
                    }
                }
            }
            3 | 4 => {
                let triangle = self.triangle.ok_or_else(surface_mesh_failure)?;
                let copy = World3dPagedMeshWriter::record_copy_bytes();
                if !ready(grant, copy, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                let mesh: u32 = self.solid.try_into().map_err(|_| surface_mesh_failure())?;
                let base = self.index.checked_mul(3).ok_or_else(surface_mesh_failure)?;
                let (kind, item) = if self.phase == 3 {
                    (
                        World3dSnapshotPageKind::MeshVertex,
                        World3dSnapshotItem::mesh_vertex(mesh, base + u32::from(self.vertex), triangle.positions[usize::from(self.vertex)].map(f64::from), triangle.normal.map(f64::from)).map_err(|_| surface_mesh_failure())?,
                    )
                } else {
                    (World3dSnapshotPageKind::MeshTriangle, World3dSnapshotItem::mesh_triangle(mesh, self.index, [base, base + 1, base + 2], triangle.face_id))
                };
                self.writer.as_mut().ok_or_else(surface_mesh_failure)?.accept(kind, &item).map_err(|_| surface_mesh_failure())?;
                self.writing = true;
                receipt(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            }
            5 => {
                if !ready(grant, 0, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                match self.writer.as_mut().ok_or_else(surface_mesh_failure)?.seal() {
                    Ok(_) => self.phase = 6,
                    Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                }
                receipt(cx, RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            }
            6 => {
                if !ready(grant, 0, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                match self.writer.as_mut().ok_or_else(surface_mesh_failure)?.claim_resource(self.identity, grant) {
                    Ok(Some((owner, progress))) => {
                        self.owner = Some(owner);
                        self.phase = 7;
                        receipt(cx, progress)?;
                    }
                    Ok(None) | Err(Mesh3dFault::Busy) => return Ok(Fem3dSurfaceMeshAdvance::Pending),
                    Err(_) => return Err(surface_mesh_failure()),
                }
            }
            7 => {
                let bytes = size_of::<Option<World3dPagedMeshWriter>>();
                if !ready(grant, bytes, 0, 0, 1) {
                    return Ok(Fem3dSurfaceMeshAdvance::Pending);
                }
                self.writer.take();
                self.phase = 8;
                receipt(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            }
            8 => return Ok(Fem3dSurfaceMeshAdvance::Complete),
            _ => return Err(surface_mesh_failure()),
        }
        Ok(Fem3dSurfaceMeshAdvance::Progress)
    }
    /// 📤️ Donates the sealed owner only after its recipient pays the transfer.
    pub fn take_ready(&mut self, grant: RetainedCloneGrant) -> Option<(Mesh3dResourceOwner, RetainedCloneProgress)> {
        if self.closing || self.phase != 8 || !ready(grant, size_of::<Mesh3dResourceOwner>(), 0, 0, 1) {
            return None;
        }
        self.owner.take().map(|owner| (owner, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Mesh3dResourceOwner>(), ..Default::default() }))
    }
    /// 🎟️ Quotes one cancellation or retirement step.
    pub fn close_demands(&self, work: usize) -> Result<RetirementDemand, Mesh3dFault> {
        if let Some(owner) = self.owner.as_ref() {
            if owner.terminal_is_empty() {
                return Ok(RetirementDemand { copy_bytes: size_of::<Option<Mesh3dResourceOwner>>(), depth: 1, ..Default::default() });
            }
            return owner.close_demands(work);
        }
        if let Some(writer) = self.writer.as_ref() {
            if writer.terminal_is_empty() {
                return Ok(RetirementDemand { copy_bytes: size_of::<Option<World3dPagedMeshWriter>>(), depth: 1, ..Default::default() });
            }
            return writer.close_demands(work);
        }
        Ok(Default::default())
    }
    /// ♻️ Returns one owned page or resource under the supplied original grant.
    fn close_with_grant(&mut self, grant: RetainedCloneGrant) -> Result<semio_ui_scene::math::Mesh3dOwnershipStep, Mesh3dFault> {
        use semio_ui_scene::math::Mesh3dOwnershipStep;
        if self.terminal_is_empty() { return Ok(Mesh3dOwnershipStep { complete: true, progress: Default::default() }); }
        let demand=self.close_demands(grant.maximum_copy_bytes)?;
        if !ready(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth) { return Ok(Mesh3dOwnershipStep { complete:false, progress:Default::default() }); }
        if self.owner.as_ref().is_some_and(Mesh3dResourceOwner::terminal_is_empty) {
            self.owner.take(); return Ok(Mesh3dOwnershipStep { complete:false,progress:RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<Mesh3dResourceOwner>>(),..Default::default()} });
        }
        if let Some(owner)=self.owner.as_mut() { let step=owner.close_step(grant)?; if step.progress!=RetainedCloneProgress::default(){self.closing=true} return Ok(step); }
        if self.writer.as_ref().is_some_and(World3dPagedMeshWriter::terminal_is_empty) {
            self.writer.take(); return Ok(Mesh3dOwnershipStep { complete:false,progress:RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<World3dPagedMeshWriter>>(),..Default::default()} });
        }
        if let Some(writer)=self.writer.as_mut() { let step=writer.close_step(grant)?; if step.progress!=RetainedCloneProgress::default(){self.closing=true} return Ok(step); }
        Ok(Mesh3dOwnershipStep { complete:true,progress:Default::default() })
    }
    /// ♻️ Returns one owned page or resource on cancellation.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        cx.set_stage("fem3d.surface.retiring");
        if self.terminal_is_empty(){return Ok(true)}
        cx.with_original_retirement(|cx|{
            if cx.retirement_should_yield(){return Ok(false)}
            match self.close_with_grant(cx.retained_grant()) {
                Ok(step)=>{receipt(cx,step.progress)?;Ok(step.complete&&self.terminal_is_empty())},
                Err(Mesh3dFault::Busy)=>Ok(false),
                Err(_)=>Err(surface_mesh_failure()),
            }
        })
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.writer.is_none() && self.owner.is_none()
    }
}
impl Drop for Fem3dSurfaceMeshBuild {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "surface mesh build dropped before funded close or donation");
    }
}

impl semio_framework_value::retirement::RetireOwned for Fem3dSurfaceMeshBuild {
    type RetirementCursor=Self;
    fn retirement_seed(mut self)->Self{self.closing=true;self}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
    fn controlled_retirement_supported()->bool{true}
    fn retirement_element_copy_bytes()->usize{size_of::<Self>()}
}
impl semio_framework_value::retirement::RetirementCursor for Fem3dSurfaceMeshBuild {
    fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demands(body).map_err(|_|ValueError::invariant("surface mesh cannot quote retirement"))}
    fn close_into<'r>(&mut self,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{
        use semio_framework_value::retirement::RetirementStep;
        if self.terminal_is_empty(){return Ok(reply.complete(Ok(RetirementStep::Complete(0))))}
        let grant=effect.grant();let demand=self.close_demands(grant.maximum_copy_bytes).map_err(|_|ValueError::invariant("surface mesh cannot quote retirement"))?;
        if !ready(grant,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,demand.depth)||effect.maximum_work_units()==0{return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted)))}
        let step=match effect.performed(1){
            Ok(true)=>match self.close_with_grant(grant){
                Ok(step) if step.progress!=RetainedCloneProgress::default()=>RetirementStep::Progress(step.progress,1),
                Ok(_) if self.terminal_is_empty()=>RetirementStep::Complete(1),
                Ok(_)|Err(Mesh3dFault::Busy)=>RetirementStep::Pending(1),
                Err(_)=>RetirementStep::Failure(ValueError::invariant("surface mesh retirement failed").into(),1),
            },
            Ok(false)=>RetirementStep::Failure(ValueError::invariant("surface mesh retirement exceeded its work grant").into(),1),
            Err(error)=>RetirementStep::Failure(error.into(),1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self,_body:usize,_:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:semio_framework_value::retained_clone::OriginalEffectReply<'r,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,semio_framework_value::retirement::RetirementStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{Err(ValueError::invariant("surface mesh close has no unrecorded callback"))}
    fn terminal_is_empty(&self)->bool{Fem3dSurfaceMeshBuild::terminal_is_empty(self)}
    fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
}

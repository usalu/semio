//! 🖼️ Bounded, authority-checked reads of one certified bore preview.
use super::{ownership_busy, settled_step, Session};
use semio_framework_3d_brep_engine::PrimitivePreviewJob;
use semio_framework_3d_brep_representation::contract::{BoreFaceRole,BorePreviewSource};
use semio_framework_mesh_engine::MeshData;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::sync::Arc;

const CHUNK:usize=1024;

/// 🧮️ Float streams of a certified bore preview.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ExactPreviewFloatBuffer { Positions, Normals, Edges }
/// 🔢️ Index streams of a certified bore preview.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ExactPreviewIndexBuffer { Triangles, Faces, Edges, Vertices }
/// ⏱️ One paid preview turn.
pub enum ExactPreviewStep { Working(RetainedCloneProgress), Ready(RetainedCloneProgress) }

/// 🖼️ Holds one funded preview and its original mesh until explicit retirement.
#[must_use = "exact preview requires explicit retirement"]
pub struct ExactPreview {
    owner:usize, source:usize, key:[u8;64], revision:u64, bore:BorePreviewSource,
    job:Option<PrimitivePreviewJob>, mesh:Option<MeshData>,
    closing_job:Option<ControlledRetirement<PrimitivePreviewJob>>, closing_mesh:Option<ControlledRetirement<MeshData>>, closing:bool,
}

impl ExactPreview {
    fn claim_depth(session:&Session,handle:&str)->Result<usize,ValueError>{
        let claims=session.state.claims.try_lock().map_err(|_|ownership_busy())?;
        let own=claims.get(&session.state.authority).ok_or_else(ownership_busy)?;
        if session.is_closed() || !own.contains(handle) {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact preview requires a handle claimed by this authority"))}
        claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(handle)?).ok_or_else(||ValueError::invariant("exact preview claim depth overflow"))
    }
    fn check(&self,session:&Session,handle:&str)->Result<usize,ValueError>{
        if self.closing || self.owner!=Arc::as_ptr(&session.state) as usize || self.source!=handle.as_ptr() as usize || handle.as_bytes()!=self.key.as_slice() {return Err(ValueError::invariant("exact preview source or session changed"))}
        let depth=Self::claim_depth(session,handle)?;
        let claims=session.state.claims.try_lock().map_err(|_|ownership_busy())?;
        if session.is_closed() || !claims.get(&session.state.authority).is_some_and(|own|own.contains(handle)) {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact preview claim expired"))}
        let kernel=session.kernel().try_lock().map_err(|_|ownership_busy())?;
        let source=kernel.live_bore_preview(handle).map(|(id,_)|id);
        if kernel.preview_validation_revision()!=self.revision || self.job.as_ref().is_none_or(|job|Some(job.source())!=source) {return Err(ValueError::invariant("exact preview source changed"))}
        Ok(depth)
    }
    /// 📏️ Quotes the fixed preview owner and its source claim.
    pub fn admission_demand(session:&Session,handle:&str)->Result<RetirementDemand,ValueError>{
        let depth=Self::claim_depth(session,handle)?.max(session.certified_solid_depth(handle)?);
        let kernel=session.kernel().try_lock().map_err(|_|ownership_busy())?;
        if kernel.live_bore_preview(handle).is_none() {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact preview requires a certified bore"))}
        Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Self>()+std::mem::size_of::<PrimitivePreviewJob>(),depth:depth.max(1),..Default::default()})
    }
    /// 🎟️ Admits a live certified bore without copying its source handle.
    pub fn admit(session:&Session,handle:&str,tolerance:f64,slot:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        if slot.is_some(){return Err(ValueError::invariant("exact preview admission requires an empty slot"))}
        let demand=Self::admission_demand(session,handle)?;
        if !retained_clone_grant_admits(effect.grant(),demand){return Ok(Default::default())}
        let claims=session.state.claims.try_lock().map_err(|_|ownership_busy())?;
        let own=claims.get(&session.state.authority).ok_or_else(ownership_busy)?;
        if session.is_closed() || !own.contains(handle) {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact preview claim expired"))}
        let claim_depth=claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(handle)?).ok_or_else(||ValueError::invariant("exact preview claim depth overflow"))?;
        let kernel=session.kernel().try_lock().map_err(|_|ownership_busy())?;
        if effect.grant().maximum_depth<claim_depth.max(kernel.certified_solid_depth(handle)?) {return Ok(Default::default())}
        let key:[u8;64]=handle.as_bytes().try_into().map_err(|_|ValueError::invariant("exact preview handle has invalid length"))?;
        let (_,bore)=kernel.live_bore_preview(handle).ok_or_else(||ValueError::invariant("exact preview source changed"))?;
        let job=kernel.admit_primitive_preview(handle,tolerance)?.ok_or_else(||ValueError::invariant("exact preview provenance disappeared"))?;
        if !effect.performed(1)? {return Ok(Default::default())}
        *slot=Some(Self{owner:Arc::as_ptr(&session.state) as usize,source:handle.as_ptr() as usize,key,revision:kernel.preview_validation_revision(),bore,job:Some(job),mesh:None,closing_job:None,closing_mesh:None,closing:false});
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
    }
    /// 📏️ Quotes one funded sampling turn.
    pub fn demand(&self,session:&Session,handle:&str)->Result<RetirementDemand,ValueError>{
        if self.closing||self.mesh.is_some(){return Err(ValueError::invariant("exact preview is not sampling"))}
        let depth=self.check(session,handle)?;
        let kernel=session.kernel().try_lock().map_err(|_|ownership_busy())?;
        let mut demand=kernel.primitive_preview_demand(handle,self.job.as_ref().ok_or_else(||ValueError::invariant("exact preview job missing"))?)?;
        demand.depth=demand.depth.max(depth);
        demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<MeshData>>()).ok_or_else(||ValueError::invariant("exact preview output demand overflow"))?;Ok(demand)
    }
    /// ⏭️ Advances one admitted triangle, edge or allocation event.
    pub fn step(&mut self,session:&Session,handle:&str,effect:&mut RetainedAllocationEffect<'_>)->Result<ExactPreviewStep,ValueError>{
        let demand=self.demand(session,handle)?;
        if !retained_clone_grant_admits(effect.grant(),demand){return Ok(ExactPreviewStep::Working(Default::default()))}
        let claims=session.state.claims.try_lock().map_err(|_|ownership_busy())?;
        let own=claims.get(&session.state.authority).ok_or_else(ownership_busy)?;
        if session.is_closed() || !own.contains(handle) {return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"exact preview claim expired"))}
        let claim_depth=claims.next_contains_depth_demand(&session.state.authority)?.checked_add(own.handles.next_contains_depth_demand(handle)?).ok_or_else(||ValueError::invariant("exact preview claim depth overflow"))?;
        let kernel=session.kernel().try_lock().map_err(|_|ownership_busy())?;
        if kernel.preview_validation_revision()!=self.revision {return Err(ValueError::invariant("exact preview source changed"))}
        let mut current=kernel.primitive_preview_demand(handle,self.job.as_ref().unwrap())?;current.depth=current.depth.max(claim_depth);
        current.copy_bytes=current.copy_bytes.checked_add(std::mem::size_of::<Option<MeshData>>()).ok_or_else(||ValueError::invariant("exact preview output demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(),current){return Ok(ExactPreviewStep::Working(Default::default()))}
        let (mesh,mut progress)=kernel.step_primitive_preview(handle,self.job.as_mut().unwrap(),effect)?;
        if let Some(mesh)=mesh {self.mesh=Some(mesh);progress.copied_bytes+=std::mem::size_of::<Option<MeshData>>();Ok(ExactPreviewStep::Ready(progress))} else {Ok(ExactPreviewStep::Working(progress))}
    }
    /// 📈️ Gives the retained sample progress.
    pub fn progress(&self)->Option<(usize,usize,&'static str)>{self.job.as_ref().map(PrimitivePreviewJob::progress)}
    /// 🎨️ Identifies the source material of a result face ordinal.
    pub fn face_role(&self,session:&Session,handle:&str,face:usize)->Result<Option<BoreFaceRole>,ValueError>{self.check(session,handle)?;Ok(self.bore.face_role(face))}
    fn output(&self,session:&Session,handle:&str)->Result<&MeshData,ValueError>{
        self.check(session,handle)?;if self.closing{return Err(ValueError::invariant("exact preview is closing"))}
        self.mesh.as_ref().ok_or_else(||ValueError::invariant("exact preview is not ready"))
    }
    fn chunk<T>(slice:&[T],offset:usize,count:usize)->Result<&[T],ValueError>{
        if count>CHUNK || offset>slice.len(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"exact preview chunk exceeds its bound"))}
        Ok(&slice[offset..offset.saturating_add(count).min(slice.len())])
    }
    /// 🔢️ Borrows at most 1024 float scalars; the caller owns any copied wire output.
    pub fn floats<'a>(&'a self,session:&Session,handle:&str,buffer:ExactPreviewFloatBuffer,offset:usize,count:usize)->Result<&'a [f32],ValueError>{
        let mesh=self.output(session,handle)?;Self::chunk(match buffer{ExactPreviewFloatBuffer::Positions=>&mesh.positions,ExactPreviewFloatBuffer::Normals=>&mesh.normals,ExactPreviewFloatBuffer::Edges=>&mesh.edge_positions},offset,count)
    }
    /// 🔢️ Borrows at most 1024 index scalars. Face IDs are per triangle and edge IDs per segment.
    pub fn indices<'a>(&'a self,session:&Session,handle:&str,buffer:ExactPreviewIndexBuffer,offset:usize,count:usize)->Result<&'a [u32],ValueError>{
        let mesh=self.output(session,handle)?;Self::chunk(match buffer{ExactPreviewIndexBuffer::Triangles=>&mesh.indices,ExactPreviewIndexBuffer::Faces=>&mesh.face_ids,ExactPreviewIndexBuffer::Edges=>&mesh.edge_ids,ExactPreviewIndexBuffer::Vertices=>&mesh.vertex_ids},offset,count)
    }
    /// 🧵️ Identifies the periodic seam in the sampled exact edge ordinals.
    pub fn edge_is_seam(&self,session:&Session,handle:&str,edge:usize)->Result<Option<bool>,ValueError>{
        let mesh=self.output(session,handle)?;let Some(labels)=mesh.component_references.get("edge") else{return Ok(None)};
        if edge>=labels.len(){return Ok(None)}
        Ok(Some(edge==BorePreviewSource::CYLINDER_SEAM_EDGE))
    }
    /// 🏷️ Borrows the exact persistent label for a preview face or sampled edge ordinal.
    pub fn component_label<'a>(&'a self,session:&Session,handle:&str,edge:bool,index:usize)->Result<Option<&'a str>,ValueError>{
        let mesh=self.output(session,handle)?;Ok(mesh.component_references.get(if edge{"edge"}else{"face"}).and_then(|labels|labels.get(index)).map(String::as_str))
    }
    /// 🛑️ Begins deterministic retirement, including cancellation before completion.
    pub fn begin_close(&mut self){self.closing=true;}
    /// 📏️ Quotes the next retirement event.
    pub fn close_demand(&self,session:&Session,copy:usize)->Result<RetirementDemand,ValueError>{
        if self.owner!=Arc::as_ptr(&session.state) as usize{return Err(ValueError::invariant("exact preview requires its original session"))}
        if let Some(job)=&self.closing_job{return job.selected_demand(copy)}
        if let Some(mesh)=&self.closing_mesh{return mesh.selected_demand(copy)}
        if self.job.is_some(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<PrimitivePreviewJob>(),depth:1,..Default::default()})}
        if self.mesh.is_some(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<MeshData>(),depth:1,..Default::default()})}
        Ok(Default::default())
    }
    /// 🧹️ Retires one original preview or output event.
    pub fn close_step(&mut self,session:&Session,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        self.closing=true;let demand=self.close_demand(session,effect.grant().maximum_copy_bytes)?;
        if !retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
        if let Some(job)=&mut self.closing_job {let step=settled_step(job.step(effect.grant().maximum_copy_bytes,effect))?;if job.terminal_is_empty(){self.closing_job=None;}return Ok(RetainedCloneStep::Progress(step.progress()))}
        if let Some(mesh)=&mut self.closing_mesh {let step=settled_step(mesh.step(effect.grant().maximum_copy_bytes,effect))?;if mesh.terminal_is_empty(){self.closing_mesh=None;}return Ok(RetainedCloneStep::Progress(step.progress()))}
        if self.job.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let job=self.job.take().unwrap();match ControlledRetirement::new(job){Ok(v)=>self.closing_job=Some(v),Err((e,v))=>{self.job=Some(v);return Err(e)}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
        if self.mesh.is_some(){if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mesh=self.mesh.take().unwrap();match ControlledRetirement::new(mesh){Ok(v)=>self.closing_mesh=Some(v),Err((e,v))=>{self.mesh=Some(v);return Err(e)}}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    /// ✅ Reports that no preview allocations remain.
    pub fn terminal_is_empty(&self)->bool{self.job.is_none()&&self.mesh.is_none()&&self.closing_job.is_none()&&self.closing_mesh.is_none()}
}
impl Drop for ExactPreview{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"exact preview requires original retirement")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

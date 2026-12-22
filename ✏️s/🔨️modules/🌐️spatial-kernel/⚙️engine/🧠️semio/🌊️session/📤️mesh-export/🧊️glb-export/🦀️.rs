//! 🧊️ Funded certified tessellation, BRep payload and streaming GLB output.
use super::{CertifiedBrepPayload, NativeMeshExport};
use semio_framework_3d_brep_engine::{Brep, MeshTextFormat};
use semio_framework_mesh_engine::MeshData;
use semio_framework_mesh_engine::io::binary::stream::{GlbAttachment, GlbCursor, GlbSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

const PAYLOAD_LIMIT: usize=262_144;
#[derive(Clone,Copy)]
enum Phase { ReservePayload, Payload, Preview, ReserveNormals, FillNormals, Cursor, Stream, Done }
semio_framework_value::artifact_retire_leaf!(Phase);

struct Source<'a> { mesh: &'a MeshData, payload: &'a [u8] }
impl GlbSource for Source<'_> {
    fn read_work(&self)->u64 { self.mesh.read_work() }
    fn valid_layout(&self)->bool { self.mesh.valid_layout() }
    fn vertices(&self)->usize { self.mesh.vertices() }
    fn indices(&self)->usize { self.mesh.indices() }
    fn has_normals(&self)->bool { self.mesh.has_normals() }
    fn has_uvs(&self)->bool { self.mesh.has_uvs() }
    fn position(&self,i:usize)->(Option<[f32;3]>,u64) { self.mesh.position(i) }
    fn normal(&self,i:usize)->(Option<[f32;3]>,u64) { self.mesh.normal(i) }
    fn uv(&self,i:usize)->(Option<[f32;2]>,u64) { self.mesh.uv(i) }
    fn index(&self,i:usize)->(Option<u32>,u64) { self.mesh.index(i) }
    fn attachment(&self)->Option<GlbAttachment<'_>> { Some(GlbAttachment { name:"SEMIO_brep",bytes:self.payload }) }
}

/// 🧾️ Owns a certified source through topology, tessellation, and incremental GLB writing.
#[derive(semio_framework_value::RetireOwned)]
pub struct NativeGlbExport {
    preview: NativeMeshExport, payload_job: CertifiedBrepPayload, payload: Vec<u8>, normals: Vec<[f32;3]>, cursor: Option<GlbCursor>, phase: Phase,
}

fn invalid(reason: &'static str)->ValueError { ValueError::literal(ValueRefusalKind::InvalidValue,reason) }

impl NativeGlbExport {
    /// 🎟️ Pins one certified source and admits its existing original tessellation.
    pub fn plan(kernel:&Brep,handle:&str,tolerance:f64)->Result<Self,ValueError> {
        let preview=NativeMeshExport::plan(kernel,handle,tolerance,MeshTextFormat::Obj)?;
        let payload_job=CertifiedBrepPayload::plan(kernel,handle)?;
        Ok(Self {preview,payload_job,payload:Vec::new(),normals:Vec::new(),cursor:None,phase:Phase::ReservePayload})
    }
    pub fn ready(&self)->bool { matches!(self.phase,Phase::Done) }
    pub fn phase(&self)->&'static str { match self.phase { Phase::ReservePayload|Phase::Payload=>"brep-topology",Phase::Preview=>"mesh-tessellation",Phase::ReserveNormals|Phase::FillNormals|Phase::Cursor=>"glb-prepare",Phase::Stream=>"glb-writing",Phase::Done=>"complete" } }
    /// 📏️ Quotes the next owned allocation, source event, or byte of GLB output.
    pub fn demand(&self,kernel:&Brep,handle:&str,copy:usize)->Result<RetirementDemand,ValueError> {
        self.preview.check(kernel,handle)?;
        let depth=kernel.certified_solid_depth(handle)?.max(1);
        match self.phase {
            Phase::ReservePayload=>Ok(RetirementDemand {copy_bytes:32,capacity_bytes:PAYLOAD_LIMIT,depth,..Default::default()}),
            Phase::Payload=>{ let mut q=self.payload_job.demand(kernel,handle,copy)?; q.copy_bytes=q.copy_bytes.saturating_add(1+std::mem::size_of::<usize>()+1); Ok(q) },
            Phase::Preview if self.preview.mesh.is_some()=>Ok(RetirementDemand {copy_bytes:1,depth,..Default::default()}),
            Phase::Preview=>self.preview.demand(kernel,handle),
            Phase::ReserveNormals=>{ let mesh=self.preview.mesh.as_ref().ok_or_else(||invalid("GLB mesh is missing"))?; let bytes=if mesh.has_normals(){0}else{mesh.vertices().checked_mul(std::mem::size_of::<[f32;3]>()).ok_or_else(||invalid("GLB normals exceed bounds"))?}; Ok(RetirementDemand {copy_bytes:32,capacity_bytes:bytes,depth,..Default::default()}) },
            Phase::FillNormals=>Ok(RetirementDemand {copy_bytes:32,depth,..Default::default()}),
            Phase::Cursor=>Ok(RetirementDemand {copy_bytes:std::mem::size_of::<GlbCursor>()+64,depth,..Default::default()}),
            Phase::Stream=>Ok(RetirementDemand {copy_bytes:self.cursor.as_ref().ok_or_else(||invalid("GLB cursor is missing"))?.next_copy_demand()+1,depth,..Default::default()}),
            Phase::Done=>Ok(RetirementDemand {depth,..Default::default()}),
        }
    }
    /// 🪜️ Advances one original event and returns at most one GLB byte to the caller.
    pub fn step(&mut self,kernel:&Brep,handle:&str,output:&mut [u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError> {
        let grant=effect.grant(); let quote=self.demand(kernel,handle,grant.maximum_copy_bytes)?;
        if self.ready() || grant.maximum_items==0 || !retained_clone_grant_admits(grant,quote) {return Ok((false,Default::default()));}
        match self.phase {
            Phase::Payload=>{
                let mut byte=[0]; let (written,mut receipt)=self.payload_job.step(kernel,handle,&mut byte,effect)?;
                if written { if self.payload.len()>=PAYLOAD_LIMIT {return Err(invalid("BRep payload exceeds GLB attachment limit"));} self.payload.push(byte[0]); receipt.copied_bytes=receipt.copied_bytes.saturating_add(1+std::mem::size_of::<usize>()); }
                if self.payload_job.ready() {self.phase=Phase::Preview; receipt.copied_bytes=receipt.copied_bytes.saturating_add(1);}
                Ok((false,receipt))
            }
            Phase::Preview=>{
                if self.preview.mesh.is_some() { if !effect.performed(1)? {return Ok((false,Default::default()));} self.phase=Phase::ReserveNormals; return Ok((false,RetainedCloneProgress {copied_items:1,copied_bytes:1,..Default::default()})); }
                self.preview.step(kernel,handle,effect).map(|p|(false,p))
            }
            Phase::Stream=>{
                if output.is_empty() {return Ok((false,Default::default()));}
                let source=Source {mesh:self.preview.mesh.as_ref().ok_or_else(||invalid("GLB mesh is missing"))?,payload:&self.payload};
                let cursor=self.cursor.as_mut().ok_or_else(||invalid("GLB cursor is missing"))?;
                let work=cursor.next_work_demand(&source);
                if effect.remaining_work_units()? < work {return Ok((false,Default::default()));}
                let turn=match cursor.advance(&source,&mut self.normals,output,1,grant.maximum_copy_bytes,grant.maximum_depth,work) {
                    Ok(turn)=>turn,
                    Err(error)=>{ if !effect.performed(error.work)? {return Err(ValueError::invariant("GLB failure work quote was not admitted"));} return Err(invalid(error.reason)); }
                };
                if !effect.performed(turn.work)? {return Err(ValueError::invariant("GLB work quote was not admitted"));}
                if turn.complete {self.phase=Phase::Done;}
                Ok((turn.written!=0,RetainedCloneProgress {copied_items:1,copied_bytes:turn.copied_bytes+usize::from(turn.complete),..Default::default()}))
            }
            _=>{
                if !effect.performed(1)? {return Ok((false,Default::default()));}
                let mut receipt=RetainedCloneProgress {copied_items:1,copied_bytes:1,..Default::default()};
                match self.phase {
                    Phase::ReservePayload=>{ self.payload.try_reserve_exact(PAYLOAD_LIMIT).map_err(|_|invalid("GLB payload allocation failed"))?; receipt.retained_capacity_bytes=self.payload.capacity(); self.phase=Phase::Payload; }
                    Phase::ReserveNormals=>{ let mesh=self.preview.mesh.as_ref().ok_or_else(||invalid("GLB mesh is missing"))?; if mesh.has_normals() {self.phase=Phase::Cursor;} else {self.normals.try_reserve_exact(mesh.vertices()).map_err(|_|invalid("GLB normals allocation failed"))?; receipt.retained_capacity_bytes=self.normals.capacity()*std::mem::size_of::<[f32;3]>(); self.phase=Phase::FillNormals;} }
                    Phase::FillNormals=>{ let mesh=self.preview.mesh.as_ref().ok_or_else(||invalid("GLB mesh is missing"))?; if self.normals.len()==mesh.vertices() {self.phase=Phase::Cursor;} else {self.normals.push([0.0;3]); receipt.copied_bytes=std::mem::size_of::<[f32;3]>()+std::mem::size_of::<usize>();} }
                    Phase::Cursor=>{ let source=Source {mesh:self.preview.mesh.as_ref().ok_or_else(||invalid("GLB mesh is missing"))?,payload:&self.payload}; self.cursor=Some(GlbCursor::new(&source).map_err(invalid)?); receipt.copied_bytes=std::mem::size_of::<GlbCursor>()+1; self.phase=Phase::Stream; }
                    _=>unreachable!(),
                }
                if !receipt.fits(grant) {return Err(invalid("GLB allocation exceeded its grant").with_retained_progress(receipt));}
                Ok((false,receipt))
            }
        }
    }
}

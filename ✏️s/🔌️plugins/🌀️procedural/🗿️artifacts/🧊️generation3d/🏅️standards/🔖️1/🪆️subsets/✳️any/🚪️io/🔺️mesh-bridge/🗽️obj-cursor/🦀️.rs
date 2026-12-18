//! 🗽️ Funded original corner reads for a plain indexed OBJ source mesh.
use super::stl_cursor::MeshSource;
use semio_framework_value::{retained_clone::retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::MeshData;
use std::mem::size_of;

/// 🔺️ The exact original corner values, without averaging normals or UVs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjCorner { pub position:[f64;3], pub normal:Option<[f64;3]>, pub uv:Option<[f64;2]> }
semio_framework_value::artifact_retire_leaf!(ObjCorner);

/// 🔎️ Revalidates one indexed source and reads one original corner per paid turn.
pub struct BasicObjMeshCursor {
    source:MeshSource, address:usize, phase:u8, position:usize, corner:usize,
    position_count:usize, index_count:usize, normal_count:usize, uv_count:usize,
}
semio_framework_value::artifact_retire_struct!(BasicObjMeshCursor { source,address,phase,position,corner,position_count,index_count,normal_count,uv_count });
fn invalid(message:&'static str)->ValueError { ValueError::literal(ValueRefusalKind::InvalidValue,message) }
impl BasicObjMeshCursor {
    /// 🌱️ Selects only the ungrouped indexed case; other geometry retains its existing exporter.
    pub fn new(mesh:&MeshData,source:MeshSource)->Result<Option<Self>,ValueError>{
        if !mesh.attributes.is_empty() || !mesh.materials.is_empty() || !mesh.textures.is_empty() || !mesh.colors.is_empty(){return Ok(None)}
        if mesh.positions.is_empty() || mesh.positions.len()%3!=0 || mesh.positions.len()>300_000 || mesh.indices.is_empty() || mesh.indices.len()%3!=0 || mesh.indices.len()>300_000 {return Err(invalid("OBJ preview mesh has invalid triangle buffers"))}
        if !mesh.normals.is_empty() && mesh.normals.len()!=mesh.positions.len(){return Err(invalid("OBJ preview normal buffer does not match vertices"))}
        if !mesh.uvs.is_empty() && mesh.uvs.len()!=mesh.positions.len()/3*2{return Err(invalid("OBJ preview UV buffer does not match vertices"))}
        Ok(Some(Self{source,address:mesh as *const MeshData as usize,phase:0,position:0,corner:0,position_count:mesh.positions.len(),index_count:mesh.indices.len(),normal_count:mesh.normals.len(),uv_count:mesh.uvs.len()}))
    }
    /// 🔢️ The fixed number of original triangle corners.
    pub fn corner_count(&self)->usize{self.index_count}
    /// 🧵️ Reports whether each referenced corner carries an original UV.
    pub fn has_uvs(&self)->bool{self.uv_count!=0}
    /// 📐️ Reports whether each referenced corner carries an original normal.
    pub fn has_normals(&self)->bool{self.normal_count!=0}
    /// 🏁️ Every original corner has been visited.
    pub fn complete(&self)->bool{self.phase==3}
    /// 📏️ Quotes one validation or fixed corner turn.
    pub fn demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Self>()+2*size_of::<ObjCorner>()+size_of::<u32>(),depth:1,..Default::default()}}
    fn validate(&self,mesh:&MeshData,source:MeshSource)->Result<(),ValueError>{
        if self.source!=source || self.address!=mesh as *const MeshData as usize || mesh.positions.len()!=self.position_count || mesh.indices.len()!=self.index_count || mesh.normals.len()!=self.normal_count || mesh.uvs.len()!=self.uv_count{return Err(ValueError::invariant("original OBJ preview source changed"))} Ok(())
    }
    /// 🔁️ Rewinds the same completed source for another paid output pass.
    pub fn rewind(&mut self,mesh:&MeshData,source:MeshSource,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        self.validate(mesh,source)?; if !self.complete(){return Err(ValueError::invariant("OBJ preview cursor is not complete"))}
        let d=self.demand();let g=effect.grant();if g.maximum_items==0 || !retained_clone_grant_admits(g,d) || !effect.performed(1)?{return Ok(Default::default())}
        self.phase=0;self.position=0;self.corner=0;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
    }
    /// ▶️ Checks the source before validating or transferring one unaveraged corner.
    pub fn step(&mut self,mesh:&MeshData,source:MeshSource,output:&mut Option<ObjCorner>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        self.validate(mesh,source)?;if output.is_some(){return Err(ValueError::invariant("OBJ corner output has not been consumed"))}
        let d=self.demand();let g=effect.grant();if self.complete() || g.maximum_items==0 || !retained_clone_grant_admits(g,d) || !effect.performed(1)?{return Ok(Default::default())}
        match self.phase {
            0=>{if !mesh.positions[self.position].is_finite(){return Err(invalid("OBJ preview position is not finite"))}self.position+=1;if self.position==self.position_count{self.phase=1;self.position=0;}},
            1=>{if mesh.indices[self.position] as usize>=self.position_count/3{return Err(invalid("OBJ preview triangle index is out of range"))}self.position+=1;if self.position==self.index_count{self.phase=2;self.position=0;}},
            2=>{let index=mesh.indices[self.corner] as usize;if index>=self.position_count/3{return Err(invalid("OBJ preview triangle index is out of range"))}
                let triple=|values:&[f32]| {let at=index*3;[values[at] as f64,values[at+1] as f64,values[at+2] as f64]};
                let normal=if mesh.normals.is_empty(){None}else{let n=triple(&mesh.normals);if n.iter().any(|v|!v.is_finite()) || n.iter().map(|v|v*v).sum::<f64>()<=1e-24{return Err(invalid("OBJ preview normal is invalid"))}Some(n)};
                let uv=if mesh.uvs.is_empty(){None}else{let at=index*2;let uv=[mesh.uvs[at] as f64,mesh.uvs[at+1] as f64];if uv.iter().any(|v|!v.is_finite()){return Err(invalid("OBJ preview UV is invalid"))}Some(uv)};
                *output=Some(ObjCorner{position:triple(&mesh.positions),normal,uv});self.corner+=1;if self.corner==self.index_count{self.phase=3;}},
            _=>return Err(ValueError::invariant("OBJ preview cursor phase is invalid")),
        }
        Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

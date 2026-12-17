//! 🔺️ Bounded export of the retained numerical footprint as authored solid faces.
use super::*;

/// 🔺️ One outward triangle with its exact authored face ordinal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fem3dSurfaceTriangle { pub positions: [[f32; 3]; 3], pub normal: [f32; 3], pub face_id: u32 }

/// 🪜️ One bounded geometry advance; `Pending` preserves the cursor when the turn cannot pay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fem3dSurfaceAdvance { Pending, Cancelled, Progress, Triangle(Fem3dSurfaceTriangle), Done }

/// 🧭️ Walks retained footprint triangles and authenticated boundary subedges without allocation or synchronous meshing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fem3dSurfaceCursor { solid: usize, phase: u8, triangle: usize, ring: usize, face_base: usize, matched_face: Option<u32>, layer: usize, half: u8 }

impl Fem3dNumericalChild {
    /// 📦️ The number of retained meshed solids available for bounded surface export.
    pub(super) fn release_mesh_boundary_source(&mut self, cx:&mut StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        let Some(source)=self.mesh_boundary_source.as_ref() else {
            if self.mesh_boundary_source_quote.is_some() {return Err(semio_framework_value::ValueError::invariant("surface boundary source is missing").into())}
            return Ok(true)
        };
        let quote=semio_s_fem_mesh::MeshBoundaryStorageQuote::from_edges(source).ok_or_else(||semio_framework_value::ValueError::invariant("surface boundary source capacity overflow"))?;
        if self.mesh_boundary_source_quote!=Some(quote) {return Err(semio_framework_value::ValueError::invariant("surface boundary source quote changed").into())}
        let bytes=quote.capacity_bytes;
        let copied=std::mem::size_of::<Option<Vec<semio_s_fem_mesh::MeshBoundaryEdge>>>()+std::mem::size_of::<Option<semio_s_fem_mesh::MeshBoundaryStorageQuote>>();let grant=cx.retained_grant();
        if cx.retirement_should_yield() || grant.maximum_items==0 || grant.maximum_copy_bytes<copied || grant.maximum_release_bytes<bytes || grant.maximum_depth==0 {return Ok(false)}
        cx.with_original_retirement(|cx|{drop(self.mesh_boundary_source.take());self.mesh_boundary_source_quote=None;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,released_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())})?;
        Ok(true)
    }

    pub fn surface_solid_count(&self) -> usize { self.meshed_solids.len() }
    /// 🪪️ The authored solid index paired with one retained meshed solid.
    pub fn surface_solid_source_index(&self, index: usize) -> Option<usize> { self.meshed_solids.get(index).map(|mesh| mesh.solid_index) }
}

impl Fem3dSurfaceCursor {
    pub fn new(solid: usize) -> Self { Self { solid, ..Default::default() } }

    /// ⛽️ Examines at most one candidate edge or emits one triangle per funded advance.
    pub fn advance(&mut self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, cx: &mut StepContext<'_>) -> Result<Fem3dSurfaceAdvance, &'static str> {
        if cx.is_cancelled() { return Ok(Fem3dSurfaceAdvance::Cancelled); }
        if cx.should_yield() { return Ok(Fem3dSurfaceAdvance::Pending); }
        cx.consume_fuel(1);
        let mesh = child.meshed_solids.get(self.solid).ok_or("fem3d.surface.solid-missing")?;
        let solid = doc.solids.get(mesh.solid_index).ok_or("fem3d.surface.source-missing")?;
        if mesh.levels.len() < 2 { return Err("fem3d.surface.levels"); }
        if self.phase >= 3 { return Ok(Fem3dSurfaceAdvance::Done); }
        if self.phase < 2 {
            let Some(tri)=mesh.tris.get(self.triangle).copied() else {self.triangle=0;self.phase+=1;return Ok(Fem3dSurfaceAdvance::Progress)};
            let point=|index:u32|mesh.points.get(index as usize).copied().ok_or("fem3d.surface.point");
            let points=[point(tri[0])?,point(tri[1])?,point(tri[2])?];
            let level=if self.phase==0 {mesh.levels[0]} else {*mesh.levels.last().ok_or("fem3d.surface.levels")?};
            let positions=points.map(|p|solid.axis.to_world(p[0],p[1],level));
            let axis0=solid.axis.to_world(0.0,0.0,0.0);let axis1=solid.axis.to_world(0.0,0.0,if self.phase==0 {-1.0}else{1.0});
            let result=surface_triangle(positions,sub(axis1,axis0),self.phase as u32)?;self.triangle+=1;
            return Ok(Fem3dSurfaceAdvance::Triangle(result));
        }
        if mesh.boundary_edges.len()==0 {return Err("fem3d.surface.boundary-missing")}
        let Some(edge)=mesh.boundary_edges.get(self.triangle).copied() else {self.phase=3;return Ok(Fem3dSurfaceAdvance::Done)};
        let point=|index:u32|mesh.points.get(index as usize).copied().ok_or("fem3d.surface.point");
        let a=point(edge.vertices[0])?;let b=point(edge.vertices[1])?;
        let (a,b)=if a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).is_le(){(a,b)}else{(b,a)};
        if self.matched_face.is_none() {
            let ring=if self.ring==0 {Some(&solid.outline)} else {solid.holes.get(self.ring-1)};
            let Some(ring)=ring else {return Err("fem3d.surface.face-missing")};
            let end=self.face_base.checked_add(ring.len()).ok_or("fem3d.surface.face-overflow")?;
            if (edge.ordinal as usize)<end {
                self.matched_face=Some(edge.ordinal.checked_add(2).ok_or("fem3d.surface.face-overflow")?);
                self.ring=0;self.face_base=0;
            } else {self.face_base=end;self.ring+=1;}
            return Ok(Fem3dSurfaceAdvance::Progress);
        }
        if self.layer+1>=mesh.levels.len() {
            self.layer=0;self.half=0;self.matched_face=None;self.triangle+=1;
            return Ok(Fem3dSurfaceAdvance::Progress);
        }
        if edge.vertices.contains(&edge.interior_vertex) { return Err("fem3d.surface.interior-missing"); }
        let inside=point(edge.interior_vertex)?;
        let lo=mesh.levels[self.layer];let hi=mesh.levels[self.layer+1];
        let a0=solid.axis.to_world(a[0],a[1],lo);let b0=solid.axis.to_world(b[0],b[1],lo);
        let a1=solid.axis.to_world(a[0],a[1],hi);let b1=solid.axis.to_world(b[0],b[1],hi);
        let positions=if self.half==0 {[a0,b0,b1]}else{[a0,b1,a1]};
        let interior=solid.axis.to_world(inside[0],inside[1],lo);
        let result=surface_triangle(positions,sub(a0,interior),self.matched_face.ok_or("fem3d.surface.face-missing")?)?;
        if self.half==0 {self.half=1}else{self.half=0;self.layer+=1}
        Ok(Fem3dSurfaceAdvance::Triangle(result))
    }
}

fn sub(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn normal_of(p:[[f64;3];3])->[f64;3]{let a=sub(p[1],p[0]);let b=sub(p[2],p[0]);[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn surface_triangle(mut p:[[f64;3];3],outward:[f64;3],face_id:u32)->Result<Fem3dSurfaceTriangle,&'static str>{
    let mut n=normal_of(p);if dot(n,outward)<0.0{p.swap(1,2);n=normal_of(p)}let length=dot(n,n).sqrt();if !length.is_finite()||length==0.0{return Err("fem3d.surface.degenerate")}
    let positions=p.map(|v|v.map(|x|x as f32));let normal=n.map(|x|(x/length) as f32);
    if positions.iter().flatten().any(|x|!x.is_finite())||normal.iter().any(|x|!x.is_finite()){return Err("fem3d.surface.nonfinite")}
    let rounded=positions.map(|v|v.map(f64::from));
    let rounded_normal=normal_of(rounded);
    if dot(rounded_normal,n)<=0.0{return Err("fem3d.surface.degenerate")}
    Ok(Fem3dSurfaceTriangle{positions,normal,face_id})
}

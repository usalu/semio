use super::*;

impl GeometryPreparationCursor {
    pub(super) fn advance_revolve_output(&mut self, turn: &mut PreparationTurn<'_, '_>) -> Result<bool, &'static str> {
        if self.primitive != 4 || self.depth != 0 { return Ok(false); }
        turn.cx.original_source_parent().map_err(|_|"preparation-requires-original-source-authority")?;
        if *turn.identity!=self.request.identity || turn.cx.operation().0!=self.request.identity.operation || turn.cx.generation().0!=self.request.identity.generation {return Err("preparation-original-caller-changed");}
        if turn.cx.is_cancelled(){self.phase=PreparationPhase::Cancelling;return Ok(true);}
        if self.work >= self.request.limits.work { return Err("preparation-work-limit"); }
        let frame_bytes=std::mem::size_of::<Frame>();
        let frame=self.read_frame(self.request.limits.depth);
        let n=usize::try_from(frame.tail[3]).map_err(|_|"preparation-revolve-count")?;
        if n==0 || !frame.dims.iter().chain(frame.vector.iter()).all(|v|v.is_finite()) { return Err("preparation-revolve-invalid-plan"); }
        let vertex_count=n.checked_add(1).and_then(|v|v.checked_mul(4)).ok_or("preparation-revolve-count")?;
        let triangle_count=n.checked_mul(8).and_then(|v|v.checked_add(4)).ok_or("preparation-revolve-count")?;
        if vertex_count>self.request.limits.vertices.saturating_sub(self.vertex_start) || triangle_count>self.request.limits.triangles.saturating_sub(self.triangle_start) || triangle_count>4096 { return Err("preparation-result-limit"); }
        let total=vertex_count.checked_add(triangle_count).ok_or("preparation-revolve-count")?;
        if self.points.is_none(){
            if self.admit(turn,std::mem::size_of::<mesh::RetainedMeshPages<f64>>(),0,0,1)? { self.points=Some(mesh::RetainedMeshPages::new(self.request.limits.vertices,self.request.limits.result_bytes)?); }
            return Ok(true);
        }
        if self.emitted>=vertex_count && self.triangles.is_none(){
            if self.admit(turn,std::mem::size_of::<mesh::RetainedMeshPages<u32>>(),0,0,1)? { self.triangles=Some(mesh::RetainedMeshPages::new(self.request.limits.triangles,self.request.limits.result_bytes)?); }
            return Ok(true);
        }
        if self.emitted>=total {
            if self.admit(turn,128,0,0,1)? { self.phase=if matches!(self.request.scope,PreparationScope::Model){PreparationPhase::Publishing}else{PreparationPhase::Ready}; }
            return Ok(true);
        }
        if !self.emission_pending {
            if !self.admit(turn,frame_bytes*2,0,0,1)? { return Ok(true); }
            let mut next=frame;
            let value=revolve_rectangle_output(&frame,self.emitted,n,vertex_count)?;
            for axis in 0..3 { next.tail[axis]=value[axis].to_bits(); }
            self.write_frame(self.request.limits.depth,next);self.emission_pending=true;
            return Ok(true);
        }
        let value=[f64::from_bits(frame.tail[0]),f64::from_bits(frame.tail[1]),f64::from_bits(frame.tail[2])];
        let done=if self.emitted<vertex_count {
            let pages=self.points.as_mut().ok_or("preparation-points-absent")?;let (work,bytes)=(pages.work(),pages.allocated_bytes());
            let result=pages.append_funded(value,turn,48,self.request.limits.result_bytes-self.result_bytes);
            self.work+=pages.work()-work;self.result_bytes+=pages.allocated_bytes()-bytes;result?
        } else {
            let pages=self.triangles.as_mut().ok_or("preparation-triangles-absent")?;let (work,bytes)=(pages.work(),pages.allocated_bytes());
            let result=pages.append_funded(value.map(|v|v as u32),turn,48,self.request.limits.result_bytes-self.result_bytes);
            self.work+=pages.work()-work;self.result_bytes+=pages.allocated_bytes()-bytes;result?
        };
        if done { self.emitted+=1;self.emission_pending=false; }
        Ok(true)
    }
}

fn revolve_rectangle_output(frame: &Frame,index:usize,n:usize,vertex_count:usize)->Result<[f64;3],&'static str>{
    let angle=frame.dims[0];let axis=[frame.dims[1],frame.dims[2],0.];let origin=frame.vector;
    let det=determinant(&Mat4(frame.matrix));
    if angle<=0. || angle>=std::f64::consts::TAU || origin[2]!=0. || (axis[0].hypot(axis[1])-1.).abs()>1e-12 || !det.is_finite() || det==0. {return Err("preparation-revolve-invalid-plan");}
    let mut side=0.;
    for p in frame.base {
        if !p.iter().all(|v|v.is_finite()) || p[2]!=0. {return Err("preparation-revolve-nonplanar");}
        let radial=cross(axis,subtract(p,origin))[2];let scale=p[0].abs().max(p[1].abs()).max(origin[0].abs()).max(origin[1].abs()).max(1.);
        if !radial.is_finite() || radial.abs()<=128.*f64::EPSILON*scale || side!=0. && radial.signum()!=side {return Err("preparation-revolve-axis-crossing");}side=radial.signum();
    }
    for i in 0..4 {
        let a=frame.base[i];let b=frame.base[(i+1)%4];let c=frame.base[(i+2)%4];let u=subtract(b,a);let v=subtract(c,b);
        let scale=u[0].abs().max(u[1].abs()).max(v[0].abs()).max(v[1].abs());let area=cross(u,v)[2];
        if !area.is_finite() || !scale.is_finite() || scale==0. || area<=128.*f64::EPSILON*scale*scale{return Err("preparation-revolve-invalid-rectangle");}
    }
    if index<vertex_count {
        let ring=index/4;let p=frame.base[index%4];let v=subtract(p,origin);let theta=angle*ring as f64/n as f64;let (sin,cos)=theta.sin_cos();let w=cross(axis,v);let along=dot(axis,v)*(1.-cos);
        let point=std::array::from_fn(|i|origin[i]+v[i]*cos+w[i]*sin+axis[i]*along);let output=Mat4(frame.matrix).transform_point(point);
        if output.iter().any(|v|!v.is_finite()){return Err("preparation-nonfinite-result");}return Ok(output);
    }
    let j=index-vertex_count;let mut tri=if j<4 {
        let cap=[[0u32,1,2],[0,2,3]][j/2];let end=j%2==1;let mut result=cap;
        if end{for v in &mut result{*v+=u32::try_from(n*4).map_err(|_|"preparation-revolve-count")?;}}
        if (side>0.)^end{result.swap(1,2);}result
    }else{
        let j=j-4;let k=j/8;let edge=(j/2)%4;let a=u32::try_from(k*4+edge).map_err(|_|"preparation-revolve-count")?;let b=u32::try_from(k*4+(edge+1)%4).map_err(|_|"preparation-revolve-count")?;
        let mut result=if j%2==0{[a,b,b+4]}else{[a,b+4,a+4]};if side<0.{result.swap(1,2);}result
    };
    if det<0.{tri.swap(1,2);}Ok(tri.map(f64::from))
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

//! 📦️ Exact recognition of a deliberately narrow integer-grid box subset.
use super::*;

fn integer(v:f64)->bool {v.is_finite() && v.fract()==0.0 && v.abs()<=1024.0}
fn point(v:Pnt3)->[f64;3] {[v.x,v.y,v.z]}
fn vector(v:Vec3)->[f64;3] {[v.x,v.y,v.z]}
fn sub(a:[f64;3],b:[f64;3])->[f64;3] {[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f64;3],b:[f64;3])->[f64;3] {[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f64;3],b:[f64;3])->f64 {a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn axis(a:[f64;3])->bool {a.iter().all(|v|*v==0.0 || v.abs()==1.0) && a.iter().filter(|v|**v!=0.0).count()==1}

impl UncertifiedExchangeBody {
    /// 📦️ Proves an origin-anchored, positive integer-grid box, returning its exact constructor sizes.
    /// Only line segments with unit ranges, axis frames and four-edge planar faces are admitted.
    pub fn recognized_axis_box(&self)->Option<[f64;3]> {
        let b=&self.body;
        if b.vertices.iter().count()!=8 || b.edges.iter().count()!=12 || b.faces.iter().count()!=6 || b.shells.iter().count()!=1 || b.solids.iter().count()!=1 {return None}
        if b.vertices.iter().any(|(_,v)|v.tol.0>1e-9) || b.edges.iter().any(|(_,e)|e.tol.0>1e-9) || b.faces.iter().any(|(_,f)|f.tol.0>1e-9) {return None}
        let vertices:Vec<_>=b.vertices.iter().map(|(_,v)|point(v.position)).collect();
        if vertices.iter().flatten().any(|v|!integer(*v)) {return None}
        let mut size=[0.0_f64;3]; for p in &vertices {for i in 0..3 {if p[i]<0.0 {return None} size[i]=size[i].max(p[i]);}}
        if size.iter().any(|v|*v<1.0) {return None}
        let mut corners=std::collections::HashSet::new();
        for p in &vertices {let mut mask=0; for i in 0..3 {if p[i]==size[i] {mask|=1<<i} else if p[i]!=0.0 {return None}} if !corners.insert(mask) {return None}}
        for (_,e) in b.edges.iter() {
            if e.range!=(0.0,1.0) {return None}
            let a=point(b.vertices.get(e.v0)?.position); let z=point(b.vertices.get(e.v1)?.position); let d=sub(z,a);
            if d.iter().filter(|v|**v!=0.0).count()!=1 {return None}
            match b.curves3.get(e.curve)? {Curve3::Line{origin,dir} if point(*origin)==a && vector(*dir)==d=>(),_=>return None}
        }
        let mut sides=std::collections::HashSet::new();
        for (_,f) in b.faces.iter() {
            if f.flipped || !f.inners.is_empty() {return None}
            let frame=match b.surfaces.get(f.surface)? {Surface::Plane{frame}=>frame,_=>return None};
            let (x,y,z)=(vector(frame.x),vector(frame.y),vector(frame.z));
            if !axis(x) || !axis(y) || !axis(z) || cross(x,y)!=z || point(frame.origin).iter().any(|v|!integer(*v)) {return None}
            let n=z.iter().position(|v|*v!=0.0)?; let side=if z[n]<0.0 {0.0} else {size[n]};
            if !sides.insert((n,z[n]>0.0)) {return None}
            let ring=b.loop_coedges(f.outer?); if ring.len()!=4 {return None}
            let mut poly=Vec::with_capacity(4);
            for id in ring {
                let c=b.coedges.get(id)?; let e=b.edges.get(c.edge)?;
                if c.prange!=(0.0,1.0) {return None}
                let pcurve=match b.curves2.get(c.pcurve?)? {Curve2::Line{origin,dir} if [origin.x,origin.y,dir.x,dir.y].iter().all(|v|integer(*v))=>b.curves2.get(c.pcurve?)?,_=>return None};
                for (t,vertex) in [(0.0,e.v0),(1.0,e.v1)] {let uv=pcurve.eval(t); if point(Surface::Plane{frame:*frame}.eval(uv.x,uv.y))!=point(b.vertices.get(vertex)?.position) {return None}}
                let v=if c.forward {e.v0} else {e.v1}; let q=point(b.vertices.get(v)?.position); if q[n]!=side || poly.contains(&q) {return None} poly.push(q);
            }
            for i in 0..4 {if dot(cross(sub(poly[(i+1)%4],poly[i]),sub(poly[(i+2)%4],poly[(i+1)%4])),z)<=0.0 {return None}}
        }
        (sides.len()==6).then_some(size)
    }
}

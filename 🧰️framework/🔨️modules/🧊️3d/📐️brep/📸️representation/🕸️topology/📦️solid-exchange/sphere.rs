//! 🌐️ Exact recognition of a complete origin-centred canonical sphere.
use super::*;

fn p(v:Pnt3)->[f64;3] {[v.x,v.y,v.z]}
fn v(v:Vec3)->[f64;3] {[v.x,v.y,v.z]}

impl UncertifiedExchangeBody {
    /// 🌐️ Recognizes a complete canonical sphere and returns its constructor radius.
    pub fn recognized_origin_sphere(&self)->Option<f64> {
        let b=&self.body;
        if b.vertices.iter().count()!=2 || b.edges.iter().count()!=3 || b.faces.iter().count()!=1 || b.shells.iter().count()!=1 || b.solids.iter().count()!=1 {return None}
        if b.vertices.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) || b.edges.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) || b.faces.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) {return None}
        let f=b.faces.iter().next()?.1;
        if f.flipped || !f.inners.is_empty() {return None}
        let Surface::Sphere{frame,radius} = b.surfaces.get(f.surface)? else {return None};
        let r=*radius;
        if !r.is_finite() || r<=Tol::DEFAULT.value() || !(4.0*std::f64::consts::PI*r.powi(2)).is_finite() || !(4.0/3.0*std::f64::consts::PI*r.powi(3)).is_finite() || p(frame.origin)!=[0.0,0.0,0.0] || v(frame.x)!=[1.0,0.0,0.0] || v(frame.y)!=[0.0,1.0,0.0] || v(frame.z)!=[0.0,0.0,1.0] {return None}
        let ring=b.loop_coedges(f.outer?); if ring.len()!=4 {return None}
        let co:Vec<_>=ring.iter().map(|id|b.coedges.get(*id)).collect::<Option<_>>()?;
        let start=co.iter().position(|c|c.forward && b.edges.get(c.edge).is_some_and(|e|e.v0==e.v1))?;
        let c:Vec<_>=(0..4).map(|i|co[(start+i)%4]).collect();
        if !c[0].forward || !c[1].forward || c[2].forward || c[3].forward || c[1].edge!=c[3].edge {return None}
        let south=b.edges.get(c[0].edge)?; let seam=b.edges.get(c[1].edge)?; let north=b.edges.get(c[2].edge)?;
        if south.v0!=south.v1 || north.v0!=north.v1 || south.v0==north.v0 || seam.v0!=south.v0 || seam.v1!=north.v0 {return None}
        let h=std::f64::consts::FRAC_PI_2; let turn=std::f64::consts::TAU;
        if south.range!=(0.0,turn) || north.range!=(0.0,turn) || seam.range!=(-h,h) {return None}
        for (edge,z) in [(south,-r),(north,r)] {
            if p(b.vertices.get(edge.v0)?.position)!=[0.0,0.0,z] {return None}
            match b.curves3.get(edge.curve)? {Curve3::Line{origin,dir} if p(*origin)==[0.0,0.0,z] && v(*dir)==[0.0,0.0,0.0]=>(),_=>return None}
        }
        match b.curves3.get(seam.curve)? {Curve3::Circle{frame:f,radius} if *radius==r && p(f.origin)==[0.0,0.0,0.0] && v(f.x)==[1.0,0.0,0.0] && v(f.y)==[0.0,0.0,1.0] && v(f.z)==[0.0,-1.0,0.0]=>(),_=>return None}
        let expected=[([0.0,-h],[1.0,0.0],(0.0,turn)),([turn,0.0],[0.0,1.0],(-h,h)),([0.0,h],[1.0,0.0],(0.0,turn)),([0.0,0.0],[0.0,1.0],(-h,h))];
        for (co,(o,d,range)) in c.iter().zip(expected) {
            if co.prange!=range {return None}
            match b.curves2.get(co.pcurve?)? {Curve2::Line{origin,dir} if [origin.x,origin.y]==o && [dir.x,dir.y]==d=>(),_=>return None}
        }
        Some(r)
    }
}

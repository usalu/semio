//! 🥫️ Exact recognition of a complete origin-anchored canonical cylinder.
use super::*;

fn p(v:Pnt3)->[f64;3] {[v.x,v.y,v.z]}
fn v(v:Vec3)->[f64;3] {[v.x,v.y,v.z]}
fn frame(f:&Frame3,z:f64,down:bool)->bool {
    p(f.origin)==[0.0,0.0,z] && v(f.x)==[1.0,0.0,0.0] && v(f.y)==[0.0,if down {-1.0} else {1.0},0.0] && v(f.z)==[0.0,0.0,if down {-1.0} else {1.0}]
}

impl UncertifiedExchangeBody {
    /// 🥫️ Recognizes a complete canonical cylinder and returns its radius and height.
    pub fn recognized_origin_cylinder(&self)->Option<(f64,f64)> {
        let b=&self.body;
        if b.vertices.iter().count()!=2 || b.edges.iter().count()!=3 || b.faces.iter().count()!=3 || b.shells.iter().count()!=1 || b.solids.iter().count()!=1 {return None}
        if b.vertices.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) || b.edges.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) || b.faces.iter().any(|(_,x)|x.tol.0>Tol::DEFAULT.value()) {return None}
        let lateral=b.faces.iter().find(|(_,f)|matches!(b.surfaces.get(f.surface),Some(Surface::Cylinder{..})))?.1;
        if lateral.flipped || !lateral.inners.is_empty() {return None}
        let Surface::Cylinder{frame:f,radius:r}=b.surfaces.get(lateral.surface)? else {return None};
        let r=*r; if r<=2.0*Tol::DEFAULT.value() || !frame(f,0.0,false) {return None}
        let ring=b.loop_coedges(lateral.outer?); if ring.len()!=4 {return None}
        let co:Vec<_>=ring.iter().map(|id|b.coedges.get(*id)).collect::<Option<_>>()?;
        let start=co.iter().position(|c|c.forward && b.edges.get(c.edge).is_some_and(|e|e.v0==e.v1))?;
        let c:Vec<_>=(0..4).map(|i|co[(start+i)%4]).collect();
        if !c[0].forward || !c[1].forward || c[2].forward || c[3].forward || c[1].edge!=c[3].edge {return None}
        let lower=b.edges.get(c[0].edge)?; let seam=b.edges.get(c[1].edge)?; let upper=b.edges.get(c[2].edge)?;
        if lower.v0!=lower.v1 || upper.v0!=upper.v1 || lower.v0==upper.v0 || seam.v0!=lower.v0 || seam.v1!=upper.v0 {return None}
        let h=b.vertices.get(upper.v0)?.position.z; let turn=std::f64::consts::TAU;
        if h<=2.0*Tol::DEFAULT.value() || !(std::f64::consts::PI*r.powi(2)*h).is_finite() || !(2.0*std::f64::consts::PI*r*(r+h)).is_finite() || p(b.vertices.get(lower.v0)?.position)!=[r,0.0,0.0] || p(b.vertices.get(upper.v0)?.position)!=[r,0.0,h] || lower.range!=(0.0,turn) || upper.range!=(0.0,turn) {return None}
        let seam_parameter=if seam.range==(0.0,h) {1.0} else if seam.range==(0.0,1.0) {h} else {return None};
        let seam_range=seam.range;
        for (edge,z) in [(lower,0.0),(upper,h)] {
            match b.curves3.get(edge.curve)? {Curve3::Circle{frame:f,radius} if *radius==r && frame(f,z,false)=>(),_=>return None}
        }
        match b.curves3.get(seam.curve)? {Curve3::Line{origin,dir} if p(*origin)==[r,0.0,0.0] && v(*dir)==[0.0,0.0,seam_parameter]=>(),_=>return None}
        for (co,origin,dir,range) in [(c[0],(0.0,0.0),(1.0,0.0),(0.0,turn)),(c[1],(turn,0.0),(0.0,seam_parameter),seam_range),(c[2],(0.0,h),(1.0,0.0),(0.0,turn)),(c[3],(0.0,0.0),(0.0,seam_parameter),seam_range)] {
            if co.prange!=range {return None}
            match b.curves2.get(co.pcurve?)? {Curve2::Line{origin:o,dir:d} if (o.x,o.y)==origin && (d.x,d.y)==dir=>(),_=>return None}
        }
        for (edge,z,down) in [(c[0].edge,0.0,true),(c[2].edge,h,false)] {
            let face=b.faces.iter().find(|(_,f)|matches!(b.surfaces.get(f.surface),Some(Surface::Plane{frame:f}) if frame(f,z,down)))?.1;
            if face.flipped || !face.inners.is_empty() {return None}
            let ring=b.loop_coedges(face.outer?); if ring.len()!=1 {return None}
            let cap=b.coedges.get(ring[0])?;
            if cap.edge!=edge || cap.forward==down || cap.prange!=(0.0,if down {-turn} else {turn}) {return None}
            match b.curves2.get(cap.pcurve?)? {Curve2::Circle{center,radius} if (center.x,center.y)==(0.0,0.0) && *radius==r=>(),_=>return None}
        }
        Some((r,h))
    }
}

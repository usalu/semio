//! 🪚️ Exact stopped circular-saw groove in one certified rectangular stock.

use semio_framework_3d_brep_construction::primitives::{planar_pcurve, PrimitiveEdge, PrimitiveTrim, SolidPrimitive};
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3, matrix::Frame3};
use std::f64::consts::FRAC_PI_2;

/// 🪚️ Closed box boundary with an interior stopped groove and two exact circular ends.
#[derive(Clone, Copy)]
pub struct StoppedGroove {
    stock: SolidPrimitive,
    start: Pnt3,
    end: Pnt3,
    u: Vec3,
    v: Vec3,
    radius: f64,
    kerf: f64,
    depth: f64,
    chord: f64,
    alpha: f64,
    pub volume: f64,
}

impl StoppedGroove {
    /// 🎟️ Requires a finite top-entry groove with strictly interior opening and an intact web.
    pub fn new(stock: SolidPrimitive, start: [f64;2], end: [f64;2], radius: f64, kerf: f64, depth: f64) -> Option<Self> {
        let SolidPrimitive::Box { origin, width, depth: stock_depth, height } = stock else { return None };
        stock.validate().ok()?;
        let tol=Tol::DEFAULT.value();
        if !start.into_iter().chain(end).chain([radius,kerf,depth]).all(f64::is_finite)
            || radius<=tol || kerf<=tol || depth<=tol || depth>=radius || height-depth<=tol {return None;}
        let dx=end[0]-start[0]; let dy=end[1]-start[1]; let length=dx.hypot(dy);
        if !length.is_finite() || length<=tol {return None;}
        let u=Vec3::new(dx/length,dy/length,0.0);
        let v=Vec3::new(-u.y,u.x,0.0);
        let top=origin.z+height;
        let start=Pnt3::new(start[0],start[1],top);
        let end=Pnt3::new(end[0],end[1],top);
        let chord=(depth*(2.0*radius-depth)).sqrt();
        let alpha=((radius-depth)/radius).acos();
        if !chord.is_finite() || chord<=tol || !alpha.is_finite() || alpha<=0.0 {return None;}
        let opening=[
            start-u*chord-v*(kerf/2.0),end+u*chord-v*(kerf/2.0),
            end+u*chord+v*(kerf/2.0),start-u*chord+v*(kerf/2.0),
        ];
        if opening.into_iter().any(|p| !p.to_array().into_iter().all(f64::is_finite)
            || p.x-origin.x<=tol || origin.x+width-p.x<=tol
            || p.y-origin.y<=tol || origin.y+stock_depth-p.y<=tol) {return None;}
        let segment=radius*radius*alpha-(radius-depth)*chord;
        let removed=(length*depth+segment)*kerf;
        let volume=stock.volume()-removed;
        if !removed.is_finite() || removed<=0.0 || !volume.is_finite() || volume<=0.0 {return None;}
        Some(Self {stock,start,end,u,v,radius,kerf,depth,chord,alpha,volume})
    }

    pub fn vertex(self,index:usize)->Pnt3 {
        if index<8 {return self.stock.vertex(index);}
        let near=-self.v*(self.kerf/2.0); let far=self.v*(self.kerf/2.0);
        match index {
            8=>self.start-self.u*self.chord+near,
            9=>self.end+self.u*self.chord+near,
            10=>self.end+self.u*self.chord+far,
            11=>self.start-self.u*self.chord+far,
            12=>self.start+near-Vec3::Z*self.depth,
            13=>self.end+near-Vec3::Z*self.depth,
            14=>self.end+far-Vec3::Z*self.depth,
            15=>self.start+far-Vec3::Z*self.depth,
            _=>unreachable!("stopped groove vertex"),
        }
    }

    fn circle_frame(self,end:bool,far:bool)->Frame3 {
        let base=if end {self.end} else {self.start};
        let side=if far {self.kerf/2.0} else {-self.kerf/2.0};
        Frame3 {origin:base+self.v*side+Vec3::Z*(self.radius-self.depth),x:self.u,y:Vec3::Z,z:-self.v}
    }

    pub fn edge(self,index:usize)->PrimitiveEdge {
        if index<12 {return self.stock.edge(index);}
        let local=index-12;
        let pair=match local {
            0=>[8,9],1=>[9,10],2=>[10,11],3=>[11,8],
            4=>[12,13],5=>[13,14],6=>[14,15],7=>[15,12],
            8=>[8,12],9=>[13,9],10=>[14,10],11=>[11,15],
            _=>unreachable!("stopped groove edge"),
        };
        if local<8 {
            let origin=self.vertex(pair[0]);
            return PrimitiveEdge {vertices:pair,curve:Curve3::Line {origin,dir:self.vertex(pair[1])-origin},range:(0.0,1.0)};
        }
        let end=local==9||local==10; let far=local==10||local==11;
        let range=if end {(-FRAC_PI_2,-FRAC_PI_2+self.alpha)} else {(-FRAC_PI_2-self.alpha,-FRAC_PI_2)};
        PrimitiveEdge {vertices:pair,curve:Curve3::Circle {frame:self.circle_frame(end,far),radius:self.radius},range}
    }

    pub fn surface(self,face:usize)->Surface {
        if face<6 {return self.stock.surface(face);}
        match face {
            6=>Surface::Plane {frame:Frame3 {origin:self.start-self.v*(self.kerf/2.0),x:self.u,y:-Vec3::Z,z:self.v}},
            7=>Surface::Plane {frame:Frame3 {origin:self.start+self.v*(self.kerf/2.0),x:self.u,y:Vec3::Z,z:-self.v}},
            8=>Surface::Plane {frame:Frame3 {origin:self.start-Vec3::Z*self.depth,x:self.u,y:self.v,z:Vec3::Z}},
            9=>Surface::Cylinder {frame:self.circle_frame(false,true),radius:self.radius},
            10=>Surface::Cylinder {frame:self.circle_frame(true,true),radius:self.radius},
            _=>unreachable!("stopped groove face"),
        }
    }

    pub fn trim(self,ring:usize,member:usize)->PrimitiveTrim {
        if ring<6 {return self.stock.trim(ring,member);}
        const RINGS: [[(usize,bool);4];6] = [
            [(0,true),(9,false),(4,false),(8,false)],
            [(2,true),(11,true),(6,false),(10,true)],
            [(4,true),(5,true),(6,true),(7,true)],
            [(3,true),(8,true),(7,false),(11,false)],
            [(1,true),(10,false),(5,false),(9,true)],
            [(3,false),(2,false),(1,false),(0,false)],
        ];
        let (local,forward)=RINGS[ring-6][member];
        let edge=12+local;
        let spec=self.edge(edge);
        let face=if ring==11 {1} else {ring};
        let curve=match self.surface(face) {
            Surface::Plane {frame}=>planar_pcurve(&spec.curve,frame),
            Surface::Cylinder {..}=>{
                let (origin,dir)=match local {
                    3=>(( -FRAC_PI_2-self.alpha,0.0),(0.0,self.kerf)),
                    8=>((0.0,self.kerf),(1.0,0.0)),
                    7=>((-FRAC_PI_2,0.0),(0.0,self.kerf)),
                    11=>((0.0,0.0),(1.0,0.0)),
                    1=>((-FRAC_PI_2+self.alpha,self.kerf),(0.0,-self.kerf)),
                    10=>((0.0,0.0),(1.0,0.0)),
                    5=>((-FRAC_PI_2,self.kerf),(0.0,-self.kerf)),
                    9=>((0.0,self.kerf),(1.0,0.0)),
                    _=>unreachable!("stopped groove cylinder trim"),
                };
                Curve2::Line {origin:Pnt2::new(origin.0,origin.1),dir:Vec2::new(dir.0,dir.1)}
            }
            _=>unreachable!("stopped groove surface"),
        };
        PrimitiveTrim {edge,forward,curve,range:spec.range}
    }
}

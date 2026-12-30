type Point = [f64; 3];

fn dot(a: Point, b: Point) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn cross(a: Point, b: Point) -> Point { [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
fn sub(a: Point, b: Point) -> Point { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }

#[derive(Debug, PartialEq)]
enum Turn { Pending, Vertex(Point), Triangle([u32;3]), Done, Cancelled, Refused(&'static str) }

#[derive(Clone, Copy)]
struct Sweep {
    ring_len: usize, cap_len: usize, origin: Point, axis: Point, angle: f64,
    segments: usize, stage: u8, at: usize, side: i8, cancelled: bool,
}

impl Sweep {
    fn new(ring: &[Point], caps: &[[u32;3]], origin: Point, axis: Point, angle: f64, segments: usize) -> Result<Self, &'static str> {
        if ring.len()<3 || caps.len()!=ring.len()-2 || !angle.is_finite() || angle<=0. || angle>=std::f64::consts::TAU || segments==0 { return Err("invalid-sweep"); }
        if !origin.iter().chain(axis.iter()).all(|v|v.is_finite()) || origin[2]!=0. || axis[2]!=0. { return Err("axis-must-be-planar"); }
        let length=axis[0].hypot(axis[1]);
        if !length.is_finite() || length==0. { return Err("invalid-axis"); }
        let vertices=segments.checked_add(1).and_then(|v|v.checked_mul(ring.len())).ok_or("vertex-overflow")?;
        let triangles=segments.checked_mul(ring.len()).and_then(|v|v.checked_mul(2)).and_then(|v|v.checked_add(caps.len().checked_mul(2)?)).ok_or("triangle-overflow")?;
        if vertices>u32::MAX as usize || triangles>16384 { return Err("sweep-limit"); }
        Ok(Self{ring_len:ring.len(),cap_len:caps.len(),origin,axis:[axis[0]/length,axis[1]/length,0.],angle,segments,stage:0,at:0,side:0,cancelled:false})
    }

    fn position(&self) -> (u8,usize,i8) { (self.stage,self.at,self.side) }

    fn preview(&self, ring: &[Point], caps: &[[u32;3]], cancelled: bool) -> (Turn, Self) {
        let mut next=*self;
        let outcome=next.turn(ring,caps,true,cancelled);
        (outcome,next)
    }

    fn turn(&mut self, ring: &[Point], caps: &[[u32;3]], admitted: bool, cancelled: bool) -> Turn {
        if self.cancelled || cancelled { self.cancelled=true; return Turn::Cancelled; }
        if !admitted { return Turn::Pending; }
        if ring.len()!=self.ring_len || caps.len()!=self.cap_len {self.stage=255;return Turn::Refused("source-size-changed");}
        let m=self.ring_len;
        match self.stage {
            0 => {
                let p=ring[self.at];
                if !p.iter().all(|v|v.is_finite()) || p[2]!=0. { self.stage=255; return Turn::Refused("nonplanar-profile"); }
                let radial=cross(self.axis,sub(p,self.origin))[2];
                let magnitude=p[0].abs().max(p[1].abs()).max(self.origin[0].abs()).max(self.origin[1].abs()).max(1.);
                if !radial.is_finite() || radial.abs() <= 128.*f64::EPSILON*magnitude { self.stage=255; return Turn::Refused("axis-touch"); }
                let sign=if radial>0. {1} else {-1};
                if self.side!=0 && self.side!=sign { self.stage=255; return Turn::Refused("axis-crossing"); }
                self.side=sign;self.at+=1;
                if self.at==m { self.stage=1;self.at=0; }
                Turn::Pending
            },
            1 => {
                let tri=caps[self.at];
                if tri.iter().any(|&v|v as usize>=m) || tri[0]==tri[1] || tri[1]==tri[2] || tri[2]==tri[0] { self.stage=255;return Turn::Refused("invalid-cap"); }
                self.at+=1;if self.at==self.cap_len{self.stage=2;self.at=0;}Turn::Pending
            },
            2 => {
                let ordinal=self.at/m;let p=ring[self.at%m];let v=sub(p,self.origin);let theta=self.angle*(ordinal as f64)/(self.segments as f64);let (s,c)=theta.sin_cos();let w=cross(self.axis,v);let along=dot(self.axis,v)*(1.-c);
                let point=std::array::from_fn(|i|self.origin[i]+v[i]*c+w[i]*s+self.axis[i]*along);
                if !point.iter().all(|v|v.is_finite()){self.stage=255;return Turn::Refused("nonfinite-vertex");}
                self.at+=1;if self.at==(self.segments+1)*m{self.stage=3;self.at=0;}Turn::Vertex(point)
            },
            3 => {
                let i=self.at/2;let end=self.at%2==1;let mut tri=caps[i];
                if end { for v in &mut tri{*v+=(self.segments*m) as u32;} }
                if (self.side>0)^end {tri.swap(1,2);}self.at+=1;
                if self.at==2*self.cap_len{self.stage=4;self.at=0;}Turn::Triangle(tri)
            },
            4 => {
                let edge=(self.at/2)%m;let ring=self.at/(2*m);let a=(ring*m+edge) as u32;let b=(ring*m+(edge+1)%m) as u32;let upper=a+m as u32;let upper_b=b+m as u32;
                let mut tri=if self.at%2==0{[a,b,upper_b]}else{[a,upper_b,upper]};if self.side<0{tri.swap(1,2);}self.at+=1;
                if self.at==self.segments*m*2{self.stage=5;self.at=0;}Turn::Triangle(tri)
            },
            5 => Turn::Done,
            _ => Turn::Refused("sweep-refused"),
        }
    }
}

#[cfg(test)]
include!("native-revolve-laws.rs");

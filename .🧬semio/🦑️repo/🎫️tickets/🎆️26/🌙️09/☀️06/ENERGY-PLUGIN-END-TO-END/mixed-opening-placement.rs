//! 🧩 Mixed opening placement on a rectangular host, to be mounted with the shared precompute geometry.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpeningFamily { Window, Door }

#[derive(Clone, Copy)]
pub struct Opening<'a> {
    pub id: u32,
    pub family: OpeningFamily,
    pub area_m2: f64,
    pub height_m: f64,
    pub sill_m: f64,
    pub vertices_m: &'a [[f64; 3]],
}

#[derive(Debug, PartialEq)]
pub struct PlacedOpening {
    pub id: u32,
    pub family: OpeningFamily,
    pub polygon: Vec<[f64; 3]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlacementError { Host, Dimensions(u32), Geometry(u32), Outside(u32), Overlap(u32, u32), Duplicate(OpeningFamily, u32), Capacity }

const EPS: f64 = 1e-8;
const AREA_EPS: f64 = 1e-6;
const MAX_OPENINGS: usize = 128;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn length(a: [f64; 3]) -> f64 { dot(a,a).sqrt() }
fn scale(a: [f64; 3], n: f64) -> [f64; 3] { [a[0]*n,a[1]*n,a[2]*n] }

fn bounds(host: &[[f64; 3]], ring: &[[f64; 3]]) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    if host.len()!=4 || ring.len()!=4 || !host.iter().chain(ring).flatten().all(|v| v.is_finite()) { return None; }
    let origin=host[0]; let a=sub(host[1],origin); let b=sub(host[3],origin);
    let width=length(a); let height=length(b);
    if !width.is_finite() || !height.is_finite() || width<=EPS || height<=EPS { return None; }
    let u=scale(a,1.0/width); let v=scale(b,1.0/height);
    if dot(u,v).abs()>EPS || length(sub(sub(host[2],host[1]),b))>EPS { return None; }
    let mut points=[[0.0;2];4];
    let mut lo=[f64::INFINITY;2]; let mut hi=[f64::NEG_INFINITY;2];
    for (i,p) in ring.iter().enumerate() {
        let d=sub(*p,origin); let x=dot(d,u); let y=dot(d,v);
        let residual=sub(sub(d,scale(u,x)),scale(v,y));
        if length(residual)>EPS { return None; }
        points[i]=[x,y];
        for k in 0..2 { lo[k]=lo[k].min(points[i][k]); hi[k]=hi[k].max(points[i][k]); }
    }
    if hi[0]-lo[0]<=EPS || hi[1]-lo[1]<=EPS { return None; }
    let mut corners=0u8;
    for i in 0..4 {
        let mut code=0usize;
        for k in 0..2 {
            if (points[i][k]-lo[k]).abs()<=EPS {}
            else if (points[i][k]-hi[k]).abs()<=EPS { code|=1<<k; }
            else { return None; }
        }
        if corners & (1<<code) != 0 { return None; }
        corners |= 1<<code;
        let next=points[(i+1)%4];
        let same_x=(points[i][0]-next[0]).abs()<=EPS;
        let same_y=(points[i][1]-next[1]).abs()<=EPS;
        if same_x==same_y { return None; }
    }
    Some((lo,hi,[width,height]))
}

/// 🪟 Places windows then doors using the existing aperture routine and refuses unsafe mixed geometry.
pub fn place_mixed(host: &[[f64; 3]], windows: &[Opening<'_>], doors: &[Opening<'_>]) -> Result<Vec<PlacedOpening>, PlacementError> {
    if doors.is_empty() {
        let mut out=Vec::new();
        out.try_reserve_exact(windows.len()).map_err(|_| PlacementError::Capacity)?;
        for (index,row) in windows.iter().enumerate() {
            let polygon=crate::precompute::place_aperture(host,row.vertices_m,row.area_m2,row.height_m,row.sill_m,index,windows.len());
            out.push(PlacedOpening { id:row.id, family:row.family, polygon });
        }
        return Ok(out);
    }
    let count=windows.len().checked_add(doors.len()).ok_or(PlacementError::Capacity)?;
    if count>MAX_OPENINGS { return Err(PlacementError::Capacity); }
    if bounds(host,host).is_none() { return Err(PlacementError::Host); }
    let mut out: Vec<PlacedOpening>=Vec::new(); let mut boxes: Vec<(u32,[f64;2],[f64;2])>=Vec::new();
    out.try_reserve_exact(count).map_err(|_| PlacementError::Capacity)?;
    boxes.try_reserve_exact(count).map_err(|_| PlacementError::Capacity)?;
    for (index,row) in windows.iter().chain(doors).enumerate() {
        if row.family != if index < windows.len() { OpeningFamily::Window } else { OpeningFamily::Door } { return Err(PlacementError::Geometry(row.id)); }
        if !row.area_m2.is_finite() || row.area_m2<=0.0 || !row.height_m.is_finite() || row.height_m<1e-3 || !row.sill_m.is_finite() || row.sill_m<0.0 { return Err(PlacementError::Dimensions(row.id)); }
        if out.iter().any(|other| other.family==row.family && other.id==row.id) { return Err(PlacementError::Duplicate(row.family,row.id)); }
        let polygon=crate::precompute::place_aperture(host,row.vertices_m,row.area_m2,row.height_m,row.sill_m,index,count);
        let (lo,hi,extent)=bounds(host,&polygon).ok_or(PlacementError::Geometry(row.id))?;
        if (hi[0]-lo[0])*(hi[1]-lo[1])-row.area_m2 > AREA_EPS || (row.area_m2-(hi[0]-lo[0])*(hi[1]-lo[1])) > AREA_EPS { return Err(PlacementError::Geometry(row.id)); }
        if (0..2).any(|axis| lo[axis]<0.0 || hi[axis]>extent[axis]) { return Err(PlacementError::Outside(row.id)); }
        for (prior,prior_lo,prior_hi) in &boxes {
            if (0..2).all(|axis| lo[axis]<=prior_hi[axis]+EPS && prior_lo[axis]<=hi[axis]+EPS) { return Err(PlacementError::Overlap(*prior,row.id)); }
        }
        boxes.push((row.id,lo,hi)); out.push(PlacedOpening { id:row.id, family:row.family, polygon });
    }
    Ok(out)
}

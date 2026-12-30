//! 🪡️ Bounded indexed planar predicates for original and candidate opening geometry.

/// 📌️ One projected planar coordinate.
pub type Point = [f64; 2];

/// 🧭️ A retained source supplies stable ring points without allocating projected vectors.
pub trait Rings {
    type Error;
    fn len(&self, ring: usize) -> Result<usize, Self::Error>;
    fn point(&self, ring: usize, index: usize) -> Result<Point, Self::Error>;
}

/// ⚖️ The shared geometry owner supplies the exact finite segment predicates and tolerances.
pub trait Geometry {
    const COINCIDENCE: f64;
    const PLANARITY: f64;
    const MIN_AREA: f64;
    const OPENING_AREA_TOLERANCE: f64;
    fn triangle_area(origin: [f64; 3], first: [f64; 3], second: [f64; 3]) -> f64;
    fn distance(a: Point, b: Point) -> f64;
    fn nearest(p: Point, a: Point, b: Point) -> Point;
    fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool;
}

fn next(index: usize, len: usize) -> usize { if index + 1 == len { 0 } else { index + 1 } }

/// 🌐️ A stable three-dimensional host polygon observed one point at a time.
pub trait SpatialRing {
    type Error;
    fn len(&self) -> Result<usize, Self::Error>;
    fn point(&self, index: usize) -> Result<[f64; 3], Self::Error>;
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale3(a: [f64; 3], b: f64) -> [f64; 3] { [a[0] * b, a[1] * b, a[2] * b] }
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit3(a: [f64; 3]) -> Option<[f64; 3]> { let size = dot3(a, a).sqrt(); (size > 1e-12).then(|| scale3(a, 1.0 / size)) }

/// 🖼️ A host frame and the independent basis used by shared parametric placement.
#[derive(Clone, Copy)]
pub struct Frame {
    origin: [f64; 3], u: [f64; 3], v: [f64; 3], placement_u: [f64; 3], placement_v: [f64; 3], u_min: f64, u_max: f64, v_min: f64, host_area: f64,
}
impl Frame {
    /// 📌️ Projects one world point without allocating a ring.
    pub fn flat(&self, point: [f64; 3]) -> Point { let offset = sub3(point, self.origin); [dot3(offset, self.u), dot3(offset, self.v)] }
    /// 📏️ Returns the engine's fan-triangulated host area.
    pub fn host_area(&self) -> f64 { self.host_area }
    /// 🚪️ Computes one point of the shared parametric aperture ring in its windows-then-doors bay.
    pub fn derived(&self, index: usize, count: usize, area: f64, height: f64, sill: f64, vertex: usize) -> [f64; 3] {
        let h = height.max(1e-3); let width = area / h; let bay = (self.u_max - self.u_min) / count.max(1) as f64;
        let center = self.u_min + (index as f64 + 0.5) * bay;
        let x = if vertex == 0 || vertex == 3 { center - 0.5 * width } else { center + 0.5 * width };
        let y = if vertex < 2 { self.v_min + sill } else { self.v_min + sill + h };
        [self.origin[0] + self.placement_u[0] * x + self.placement_v[0] * y, self.origin[1] + self.placement_u[1] * x + self.placement_v[1] * y, self.origin[2] + self.placement_u[2] * x + self.placement_v[2] * y]
    }
}

/// 🧮️ Builds the shared polygon frame and placement extent with one host edge per turn.
pub struct FrameScan {
    phase: u8, index: usize, sum: [f64; 3], frame: Option<Frame>, result: Option<bool>,
}
impl FrameScan {
    /// 🌱️ Starts an empty bounded host scan.
    pub fn new() -> Self { Self { phase: 0, index: 0, sum: [0.0; 3], frame: None, result: None } }
    /// 🪡️ Inspects at most one host edge or vertex.
    pub fn advance<R: SpatialRing, G: Geometry>(&mut self, host: &R) -> Result<Option<bool>, R::Error> {
        if self.result.is_some() { return Ok(self.result); }
        let count = host.len()?;
        if count < 3 { self.result = Some(false); return Ok(self.result); }
        match self.phase {
            0 => {
                if self.index == count {
                    let Some(n) = unit3(scale3(self.sum, 0.5)) else { self.result = Some(false); return Ok(self.result) };
                    let u = unit3(cross3([0.0, 0.0, 1.0], n)).unwrap_or([1.0, 0.0, 0.0]); let v = cross3(n, u);
                    let placement_u = if n[2].abs() > 0.99 { [1.0, 0.0, 0.0] } else { let h = [-n[1], n[0], 0.0]; let length = (h[0] * h[0] + h[1] * h[1]).sqrt(); [h[0] / length, h[1] / length, 0.0] };
                    self.frame = Some(Frame { origin: host.point(0)?, u, v, placement_u, placement_v: cross3(n, placement_u), u_min: f64::INFINITY, u_max: f64::NEG_INFINITY, v_min: f64::INFINITY, host_area: 0.0 });
                    self.phase = 1; self.index = 0;
                } else {
                    let a = host.point(self.index)?; let b = host.point(next(self.index, count))?;
                    if !a.iter().chain(b.iter()).all(|value| value.is_finite()) { self.result = Some(false); }
                    else { self.sum = add3(self.sum, cross3(a, b)); self.index += 1; }
                }
            }
            1 => {
                if self.index == count { self.phase = 2; self.index = 1; }
                else {
                    let frame = self.frame.as_mut().expect("frame was built"); let offset = sub3(host.point(self.index)?, frame.origin);
                    let u = dot3(offset, frame.placement_u); let v = dot3(offset, frame.placement_v);
                    frame.u_min = frame.u_min.min(u); frame.u_max = frame.u_max.max(u); frame.v_min = frame.v_min.min(v); self.index += 1;
                }
            }
            _ => {
                if self.index + 1 == count { self.result = Some(true); }
                else {
                    let origin = host.point(0)?; let first = host.point(self.index)?; let second = host.point(self.index + 1)?;
                    self.frame.as_mut().expect("frame was built").host_area += G::triangle_area(origin, first, second); self.index += 1;
                }
            }
        }
        Ok(self.result)
    }
    /// ✅️ Borrows the frame only after every host vertex was inspected.
    pub fn frame(&self) -> Option<Frame> { if self.result == Some(true) { self.frame } else { None } }
}

/// 🔲️ One point-in-ring result, with an explicit boundary policy.
pub struct Inside {
    ring: usize,
    point: Point,
    index: usize,
    phase: u8,
    within: bool,
    boundary: bool,
    result: Option<bool>,
}
impl Inside {
    /// 🌱️ Starts an indexed boundary and ray scan.
    pub fn new(ring: usize, point: Point, boundary: bool) -> Self { Self { ring, point, index: 0, phase: 0, within: false, boundary, result: None } }
    /// 🪡️ Observes at most one ring edge.
    pub fn advance<R: Rings, G: Geometry>(&mut self, rings: &R) -> Result<Option<bool>, R::Error> {
        if self.result.is_some() { return Ok(self.result); }
        let count = rings.len(self.ring)?;
        if count == 0 { self.result = Some(false); return Ok(self.result); }
        if self.index == count {
            if self.phase == 0 { self.phase = 1; self.index = 0; }
            else { self.result = Some(self.within); }
            return Ok(self.result);
        }
        let a = rings.point(self.ring, self.index)?;
        let b = rings.point(self.ring, next(self.index, count))?;
        if self.phase == 0 {
            if G::distance(self.point, G::nearest(self.point, a, b)) <= G::PLANARITY { self.result = Some(self.boundary); }
        } else if (a[1] > self.point[1]) != (b[1] > self.point[1]) && self.point[0] < a[0] + (self.point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) { self.within = !self.within; }
        self.index += 1;
        Ok(self.result)
    }
}

/// 🔺️ A simple-ring proof checks area, every corner pair and every nonadjacent edge.
pub struct Simple {
    ring: usize,
    first: usize,
    second: usize,
    area2: f64,
    phase: u8,
    result: Option<bool>,
}
impl Simple {
    /// 🌱️ Starts a simple-ring proof.
    pub fn new(ring: usize) -> Self { Self { ring, first: 0, second: 0, area2: 0.0, phase: 0, result: None } }
    /// 🪡️ Observes one edge or one bounded point/edge pair.
    pub fn advance<R: Rings, G: Geometry>(&mut self, rings: &R) -> Result<Option<bool>, R::Error> {
        if self.result.is_some() { return Ok(self.result); }
        let n = rings.len(self.ring)?;
        if n < 3 { self.result = Some(false); return Ok(self.result); }
        match self.phase {
            0 => {
                if self.first == n {
                    if !self.area2.is_finite() || self.area2.abs() / 2.0 < G::MIN_AREA { self.result = Some(false); }
                    else { self.phase = 1; self.first = 0; self.second = 1; }
                } else {
                    let a = rings.point(self.ring, self.first)?; let b = rings.point(self.ring, next(self.first, n))?;
                    if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() { self.result = Some(false); }
                    else { self.area2 += a[0] * b[1] - b[0] * a[1]; self.first += 1; }
                }
            }
            1 => {
                if self.first == n { self.phase = 2; self.first = 0; self.second = 0; }
                else if self.second == n { self.first += 1; self.second = self.first + 1; }
                else {
                    let a = rings.point(self.ring, self.first)?; let b = rings.point(self.ring, next(self.first, n))?;
                    let c = rings.point(self.ring, self.second)?; let d = rings.point(self.ring, next(self.second, n))?;
                    if G::distance(a, c) < G::COINCIDENCE || G::crosses(a, b, c, d) { self.result = Some(false); }
                    self.second += 1;
                }
            }
            _ => {
                if self.first == n { self.result = Some(true); }
                else if self.second == n { self.first += 1; self.second = 0; }
                else {
                    if self.second != self.first && next(self.second, n) != self.first {
                        let p = rings.point(self.ring, self.first)?; let a = rings.point(self.ring, self.second)?; let b = rings.point(self.ring, next(self.second, n))?;
                        if G::distance(p, G::nearest(p, a, b)) <= G::PLANARITY { self.result = Some(false); }
                    }
                    self.second += 1;
                }
            }
        }
        Ok(self.result)
    }
}

/// 📦️ A containment proof checks vertices, midpoints and all boundary edge pairs.
pub struct Contains {
    outer: usize,
    inner: usize,
    first: usize,
    second: usize,
    midpoint: bool,
    probe: Option<Inside>,
    phase: u8,
    result: Option<bool>,
}
impl Contains {
    /// 🌱️ Starts a boundary-inclusive containment proof.
    pub fn new(outer: usize, inner: usize) -> Self { Self { outer, inner, first: 0, second: 0, midpoint: false, probe: None, phase: 0, result: None } }
    /// 🪡️ Advances one inside edge or one crossing pair.
    pub fn advance<R: Rings, G: Geometry>(&mut self, rings: &R) -> Result<Option<bool>, R::Error> {
        if self.result.is_some() { return Ok(self.result); }
        let n = rings.len(self.inner)?; let m = rings.len(self.outer)?;
        if n == 0 || m == 0 { self.result = Some(false); return Ok(self.result); }
        if self.phase == 0 {
            if self.first == n { self.phase = 1; self.first = 0; self.second = 0; }
            else if let Some(probe) = self.probe.as_mut() {
                if let Some(inside) = probe.advance::<R, G>(rings)? {
                    self.probe = None;
                    if !inside { self.result = Some(false); }
                    else if self.midpoint { self.midpoint = false; self.first += 1; }
                    else { self.midpoint = true; }
                }
            } else {
                let a = rings.point(self.inner, self.first)?; let b = rings.point(self.inner, next(self.first, n))?;
                let p = if self.midpoint { [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] } else { a };
                self.probe = Some(Inside::new(self.outer, p, true));
            }
        } else if self.first == n { self.result = Some(true); }
        else if self.second == m { self.first += 1; self.second = 0; }
        else {
            let a = rings.point(self.inner, self.first)?; let b = rings.point(self.inner, next(self.first, n))?;
            let c = rings.point(self.outer, self.second)?; let d = rings.point(self.outer, next(self.second, m))?;
            if G::crosses(a, b, c, d) { self.result = Some(false); }
            self.second += 1;
        }
        Ok(self.result)
    }
}

/// 🧩️ Overlap checks crossings, strict contained vertices and first interior probes.
pub struct Overlap {
    a: usize,
    b: usize,
    first: usize,
    second: usize,
    phase: u8,
    probe: Option<Inside>,
    point: Point,
    interior_found: bool,
    result: Option<bool>,
}
impl Overlap {
    /// 🌱️ Starts a strict interior-overlap proof.
    pub fn new(a: usize, b: usize) -> Self { Self { a, b, first: 0, second: 0, phase: 0, probe: None, point: [0.0; 2], interior_found: false, result: None } }
    /// 🪡️ Advances one crossing, inside or interior-candidate step.
    pub fn advance<R: Rings, G: Geometry>(&mut self, rings: &R) -> Result<Option<bool>, R::Error> {
        if self.result.is_some() { return Ok(self.result); }
        let na = rings.len(self.a)?; let nb = rings.len(self.b)?;
        if na == 0 || nb == 0 { self.result = Some(false); return Ok(self.result); }
        match self.phase {
            0 => {
                if self.first == na { self.phase = 1; self.first = 0; self.second = 0; }
                else if self.second == nb { self.first += 1; self.second = 0; }
                else {
                    let a = rings.point(self.a, self.first)?; let b = rings.point(self.a, next(self.first, na))?;
                    let c = rings.point(self.b, self.second)?; let d = rings.point(self.b, next(self.second, nb))?;
                    if G::crosses(a, b, c, d) { self.result = Some(true); }
                    self.second += 1;
                }
            }
            1 | 2 => {
                let (source, target, n) = if self.phase == 1 { (self.a, self.b, na) } else { (self.b, self.a, nb) };
                if self.first == n { self.phase += 1; self.first = 0; }
                else if let Some(probe) = self.probe.as_mut() {
                    if let Some(inside) = probe.advance::<R, G>(rings)? { self.probe = None; if inside { self.result = Some(true); } else { self.first += 1; } }
                } else { self.probe = Some(Inside::new(target, rings.point(source, self.first)?, false)); }
            }
            3 | 4 => {
                let (source, target, n) = if self.phase == 3 { (self.a, self.b, na) } else { (self.b, self.a, nb) };
                if self.first == n { self.phase += 1; self.first = 0; self.interior_found = false; }
                else if let Some(probe) = self.probe.as_mut() {
                    if let Some(inside) = probe.advance::<R, G>(rings)? {
                        self.probe = None;
                        if self.interior_found { if inside { self.result = Some(true); } else { self.phase += 1; self.first = 0; self.interior_found = false; } }
                        else if inside { self.interior_found = true; self.probe = Some(Inside::new(target, self.point, false)); }
                        else { self.first += 1; }
                    }
                } else {
                    let a = rings.point(source, self.first)?; let b = rings.point(source, next(self.first, n))?; let c = rings.point(source, next(next(self.first, n), n))?;
                    self.point = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
                    self.probe = Some(Inside::new(source, self.point, false));
                }
            }
            _ => { self.result = Some(false); }
        }
        Ok(self.result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scene { rings: Vec<Vec<Point>>, observations: std::cell::Cell<usize> }
    impl Rings for Scene {
        type Error = std::convert::Infallible;
        fn len(&self, ring: usize) -> Result<usize, Self::Error> { self.observations.set(self.observations.get() + 1); Ok(self.rings[ring].len()) }
        fn point(&self, ring: usize, index: usize) -> Result<Point, Self::Error> { self.observations.set(self.observations.get() + 1); Ok(self.rings[ring][index]) }
    }
    struct Shared;
    impl Geometry for Shared {
        const COINCIDENCE: f64 = 0.01;
        const PLANARITY: f64 = 0.001;
        const MIN_AREA: f64 = 0.01;
        const OPENING_AREA_TOLERANCE: f64 = 1e-6;
        fn triangle_area(origin: [f64; 3], first: [f64; 3], second: [f64; 3]) -> f64 {
            let o = origin.map(|x| x as f32); let a = first.map(|x| x as f32); let b = second.map(|x| x as f32);
            let a = [a[0]-o[0], a[1]-o[1], a[2]-o[2]]; let b = [b[0]-o[0], b[1]-o[1], b[2]-o[2]];
            let c = [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
            (c[0]*c[0]+c[1]*c[1]+c[2]*c[2]).sqrt() as f64 * 0.5
        }
        fn distance(a: Point, b: Point) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
        fn nearest(p: Point, a: Point, b: Point) -> Point {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let size = dx * dx + dy * dy;
            let t = if size > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / size).clamp(0.0, 1.0) } else { 0.0 };
            [a[0] + dx * t, a[1] + dy * t]
        }
        fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
            let side = |p: Point, q: Point, r: Point| { let value = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]); let limit = Self::PLANARITY * Self::distance(p, q); if value > limit { 1 } else if value < -limit { -1 } else { 0 } };
            side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0
        }
    }
    fn ring(value: &serde_json::Value) -> Vec<Point> {
        value.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect()
    }
    fn finish(scene: &Scene, mut f: impl FnMut() -> Option<bool>) -> bool {
        for _ in 0..100_000 {
            scene.observations.set(0);
            let result = f();
            assert!(scene.observations.get() <= 6, "one turn exceeded its fixed observation bound");
            if let Some(value) = result { return value; }
        }
        panic!("bounded planar proof did not finish")
    }
    #[test]
    fn shared_neutral_planar_cases() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let scene = Scene { rings: vec![ring(&case["a"]), ring(&case["b"])], observations: Default::default() };
            for i in 0..2 { let mut proof = Simple::new(i); assert!(finish(&scene, || proof.advance::<Scene, Shared>(&scene).unwrap()), "{} simple {i}", case["name"]); }
            let mut contain = Contains::new(0, 1);
            assert_eq!(finish(&scene, || contain.advance::<Scene, Shared>(&scene).unwrap()), case["contains"].as_bool().unwrap(), "{} contains", case["name"]);
            let mut overlap = Overlap::new(0, 1);
            assert_eq!(finish(&scene, || overlap.advance::<Scene, Shared>(&scene).unwrap()), case["overlap"].as_bool().unwrap(), "{} overlap", case["name"]);
        }
    }
    struct Host { points: Vec<[f64; 3]>, observations: std::cell::Cell<usize> }
    impl SpatialRing for Host {
        type Error = std::convert::Infallible;
        fn len(&self) -> Result<usize, Self::Error> { self.observations.set(self.observations.get() + 1); Ok(self.points.len()) }
        fn point(&self, index: usize) -> Result<[f64; 3], Self::Error> { self.observations.set(self.observations.get() + 1); Ok(self.points[index]) }
    }
    #[test]
    fn shared_neutral_derived_bays() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in corpus["frames"].as_array().unwrap() {
            let host = Host { points: case["host"].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect(), observations: Default::default() };
            let mut scan = FrameScan::new();
            assert!(finish_frame(&host, &mut scan));
            let frame = scan.frame().unwrap();
            for i in 0..4 {
                let expected = &case["expected"][i];
                assert_eq!(frame.derived(case["index"].as_u64().unwrap() as usize, case["count"].as_u64().unwrap() as usize, case["area"].as_f64().unwrap(), case["height"].as_f64().unwrap(), case["sill"].as_f64().unwrap(), i), [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap(), expected[2].as_f64().unwrap()], "{} vertex {i}", case["name"]);
            }
        }
    }
    fn finish_frame(host: &Host, scan: &mut FrameScan) -> bool {
        for _ in 0..100_000 {
            host.observations.set(0);
            let result = scan.advance::<Host, Shared>(host).unwrap();
            assert!(host.observations.get() <= 4, "one frame turn exceeded its fixed observation bound");
            if let Some(value) = result { return value; }
        }
        panic!("bounded frame proof did not finish")
    }

}

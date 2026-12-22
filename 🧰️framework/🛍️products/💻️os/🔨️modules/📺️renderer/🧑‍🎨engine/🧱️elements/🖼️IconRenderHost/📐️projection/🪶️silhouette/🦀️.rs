//! 🪶 View-dependent smooth edges omitted by the one-degree crease extractor.

use std::collections::BTreeMap;

type Point = [f32; 3];
type Key = [u32; 3];

struct Incident {
    points: [Point; 2],
    normal: [f64; 3],
    facing: f64,
    forward: bool,
}

#[derive(Default)]
struct Edge {
    incidents: Vec<Incident>,
    emitted: bool,
}

struct FaceCursor {
    points: [Point; 3],
    normal: [f64; 3],
    facing: f64,
    side: usize,
    incident: usize,
    result: Vec<[Point; 2]>,
}

#[derive(Default)]
pub struct SmoothSilhouettes {
    edges: BTreeMap<(Key, Key), Edge>,
    count: usize,
    pending: Option<FaceCursor>,
}

impl SmoothSilhouettes {
    /// 🪡️ Adds an oriented face and returns its newly detected smooth silhouette edges.
    pub fn add(&mut self, points: [Point; 3], facing: f64) -> Vec<[Point; 2]> {
        if !self.begin(points, facing) { return Vec::new(); }
        loop { if let Some(result) = self.step() { return result; } }
    }

    /// 🪜 Starts a bounded face scan, returning false for degenerate input.
    pub fn begin(&mut self, points: [Point; 3], facing: f64) -> bool {
        assert!(self.pending.is_none(), "finish the active silhouette face first");
        let u = [0, 1, 2].map(|i| f64::from(points[1][i]) - f64::from(points[0][i]));
        let v = [0, 1, 2].map(|i| f64::from(points[2][i]) - f64::from(points[0][i]));
        let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let length = normal.iter().map(|value| value * value).sum::<f64>().sqrt();
        if !length.is_finite() || length == 0.0 || !facing.is_finite() { return false; }
        self.pending = Some(FaceCursor { points, normal: normal.map(|value| value / length), facing, side: 0, incident: 0, result: Vec::new() });
        true
    }

    /// ⏳ Advances the active face by at most 32 incident comparisons or edge transitions.
    pub fn step(&mut self) -> Option<Vec<[Point; 2]>> {
        for _ in 0..32 {
            let mut cursor = self.pending.take()?;
            if cursor.side == 3 { return Some(cursor.result); }
            let points = [cursor.points[cursor.side], cursor.points[(cursor.side + 1) % 3]];
            let key = |point: Point| point.map(|value| if value == 0.0 { 0 } else { value.to_bits() });
            let [a, b] = points.map(key);
            if a == b {
                cursor.side += 1;
                cursor.incident = 0;
                self.pending = Some(cursor);
                continue;
            }
            let forward = a < b;
            let entry = self.edges.entry(if forward { (a, b) } else { (b, a) }).or_default();
            if entry.emitted {
                cursor.side += 1;
                cursor.incident = 0;
            } else if let Some(prior) = entry.incidents.get(cursor.incident) {
                let orientation = if forward == prior.forward { -1.0 } else { 1.0 };
                let dot: f64 = cursor.normal.iter().zip(prior.normal).map(|(a, b)| a * b).sum::<f64>() * orientation;
                if cursor.facing * prior.facing * orientation <= 0.0 && (cursor.facing != 0.0 || prior.facing != 0.0) && dot > 1.0_f64.to_radians().cos() {
                    cursor.result.push(prior.points);
                    entry.emitted = true;
                    cursor.side += 1;
                    cursor.incident = 0;
                } else {
                    cursor.incident += 1;
                }
            } else {
                entry.incidents.push(Incident { points, normal: cursor.normal, facing: cursor.facing, forward });
                self.count += 1;
                cursor.side += 1;
                cursor.incident = 0;
            }
            self.pending = Some(cursor);
        }
        None
    }

    /// 🕰️ Reports whether a face scan still needs work.
    pub fn has_pending(&self) -> bool { self.pending.is_some() }

    /// 📏 Reports the number of retained face incidents.
    pub fn len(&self) -> usize { self.count }

    /// 🫧 Reports whether all retained boundary edges have been released.
    pub fn is_empty(&self) -> bool { self.pending.is_none() && self.edges.is_empty() }

    /// 🧹 Removes retained incidents in bounded steps.
    pub fn close_step(&mut self) -> bool {
        self.pending = None;
        for _ in 0..32 {
            let Some(mut entry) = self.edges.first_entry() else { return true };
            if entry.get_mut().incidents.pop().is_some() { self.count -= 1; }
            if entry.get().incidents.is_empty() { entry.remove(); }
        }
        self.edges.is_empty()
    }
}

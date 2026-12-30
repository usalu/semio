//! 🧊️ Explicitly trimmed source curves for BRep projection.

#[path = "🧮️hull/🦀️.rs"]
pub mod hull;
#[path = "✂️half-space/🦀️.rs"]
mod half_space;

#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    Line { origin: [f64; 3], direction: [f64; 3] },
    Ellipse { center: [f64; 3], major_axis: [f64; 3], minor_axis: [f64; 3] },
    Nurbs { control_points: Vec<[f64; 3]>, weights: Vec<f64>, degree: usize, knots: Vec<f64> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrimmedCurve {
    pub curve: Curve,
    pub range: [f64; 2],
}

impl TrimmedCurve {
    pub fn evaluate(&self, t: f64) -> Option<[f64; 3]> {
        let [a, b] = self.range;
        if !a.is_finite() || !b.is_finite() || a == b || !t.is_finite() || t < a.min(b) || t > a.max(b) { return None; }
        let point = match &self.curve {
            Curve::Line { origin, direction } => std::array::from_fn(|i| origin[i] + direction[i] * t),
            Curve::Ellipse { center, major_axis, minor_axis } => std::array::from_fn(|i| center[i] + major_axis[i] * t.cos() + minor_axis[i] * t.sin()),
            Curve::Nurbs { control_points, weights, degree, knots } => {
                let n = control_points.len();
                if *degree == 0 || n <= *degree || weights.len() != n || knots.len() != n + degree + 1 || weights.iter().any(|w| !w.is_finite() || *w <= 0.0) || knots.iter().any(|x| !x.is_finite()) || knots.windows(2).any(|w| w[0] > w[1]) || t < knots[*degree] || t > knots[n] { return None; }
                let span = if t == knots[n] { n - 1 } else { (*degree..n).find(|&i| knots[i] <= t && t < knots[i + 1])? };
                let mut points: Vec<[f64; 4]> = (span - degree..=span).map(|i| [control_points[i][0] * weights[i], control_points[i][1] * weights[i], control_points[i][2] * weights[i], weights[i]]).collect();
                for r in 1..=*degree {
                    for j in (r..=*degree).rev() {
                        let i = span - degree + j;
                        let denominator = knots[i + degree - r + 1] - knots[i];
                        let alpha = if denominator == 0.0 { 0.0 } else { (t - knots[i]) / denominator };
                        points[j] = std::array::from_fn(|k| (1.0 - alpha) * points[j - 1][k] + alpha * points[j][k]);
                    }
                }
                let p = points[*degree];
                if p[3] <= 0.0 || !p[3].is_finite() { return None; }
                [p[0] / p[3], p[1] / p[3], p[2] / p[3]]
            }
        };
        point.iter().all(|v| v.is_finite()).then_some(point)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SampleStep {
    Pending,
    Segment([[f64; 3]; 2]),
    Done,
    Fault(&'static str),
}

pub struct Sampler {
    curve: TrimmedCurve, tolerance: f64, budget: usize, visits: usize,
    stack: Vec<Vec<[f64; 4]>>, initialized: bool, preparation: Option<hull::Decomposer>, fault: Option<&'static str>,
}

impl Sampler {
    pub fn new(curve: TrimmedCurve, tolerance: f64, budget: usize) -> Self {
        let fault = (!(tolerance.is_finite() && tolerance > 0.0) || budget == 0).then_some("invalid sampling budget or tolerance");
        Self { curve, tolerance, budget, visits: 0, stack: Vec::new(), initialized: false, preparation: None, fault }
    }

    pub fn step(&mut self, project: impl Fn([f64; 4]) -> [f64; 4], viewport: [f64; 2]) -> SampleStep {
        self.step_with_half_space(project, viewport, None)
    }

    /// ✂️ Clips homogeneous curve controls before chord approximation; the half-space must stay fixed throughout sampling.
    pub fn step_with_half_space(&mut self, project: impl Fn([f64; 4]) -> [f64; 4], viewport: [f64; 2], half_space: Option<(&dyn Fn([f64; 4]) -> f64, f64)>) -> SampleStep {
        if let Some(fault) = self.fault { return SampleStep::Fault(fault); }
        if viewport.iter().any(|v| !v.is_finite() || *v <= 0.0) { return self.fail("invalid viewport"); }
        if !self.initialized {
            self.initialized = true;
            if matches!(self.curve.curve, Curve::Line { .. }) {
                let (Some(a), Some(b)) = (self.curve.evaluate(self.curve.range[0]), self.curve.evaluate(self.curve.range[1])) else { return self.fail("invalid curve or trim") };
                if let Some((distance, tolerance)) = half_space {
                    let control = vec![[a[0], a[1], a[2], 1.0], [b[0], b[1], b[2], 1.0]];
                    return match half_space::trim(control, distance, tolerance) {
                        half_space::Trim::Keep(control) => SampleStep::Segment([control[0], control[1]].map(|point| [point[0] / point[3], point[1] / point[3], point[2] / point[3]])),
                        half_space::Trim::Drop => SampleStep::Pending,
                        _ => self.fail("invalid curve half-space"),
                    };
                }
                return SampleStep::Segment([a,b]);
            }
            match hull::Decomposer::new(self.curve.clone()) { Ok(preparation) => self.preparation = Some(preparation), Err(fault) => return self.fail(fault) }
        }
        if let Some(preparation) = self.preparation.as_mut() {
            match preparation.step() {
                hull::DecomposeStep::Pending => {},
                hull::DecomposeStep::Span(mut span) => {
                    if matches!(self.curve.curve, Curve::Nurbs { .. }) && self.curve.range[0] > self.curve.range[1] { span.reverse(); }
                    self.stack.push(span);
                },
                hull::DecomposeStep::Done => {
                    self.preparation = None;
                    if !matches!(self.curve.curve, Curve::Nurbs { .. }) || self.curve.range[0] < self.curve.range[1] { self.stack.reverse(); }
                },
                hull::DecomposeStep::Fault(fault) => return self.fail(fault),
            }
            return SampleStep::Pending;
        }
        let Some(mut control) = self.stack.pop() else { return SampleStep::Done };
        self.visits += 1;
        if self.visits > self.budget { return self.fail("sampling budget exceeded"); }
        if let Some((distance, tolerance)) = half_space {
            match half_space::trim(control, distance, tolerance) {
                half_space::Trim::Keep(kept) => control = kept,
                half_space::Trim::Drop => return SampleStep::Pending,
                half_space::Trim::Fault => return self.fail("invalid curve half-space"),
                half_space::Trim::Split(untrimmed) => {
                    let Some((left, right)) = hull::split(&untrimmed, 0.5) else { return self.fail("invalid curve") };
                    if left == untrimmed || right == untrimmed { return self.fail("sampling precision exhausted"); }
                    self.stack.push(right); self.stack.push(left); return SampleStep::Pending;
                }
            }
        }
        let clip: Vec<_> = control.iter().copied().map(project).collect();
        if clip.iter().flatten().any(|x| !x.is_finite()) { return self.fail("invalid projection"); }
        let distance = |p: &[f64;4], plane: usize| if plane % 2 == 0 { p[3]+p[plane/2] } else { p[3]-p[plane/2] };
        if (0..6).any(|plane| clip.iter().all(|p| distance(p,plane)<0.0)) { return SampleStep::Pending; }
        let crosses_eye = clip.iter().any(|point| point[3] <= 0.0);
        let projected: Vec<_> = clip.iter().map(|[x, y, z, w]| [x / w * viewport[0] / 2.0, y / w * viewport[1] / 2.0, z / w]).collect();
        let first = projected[0];
        let last = *projected.last().expect("Bézier controls");
        let [dx, dy, dz] = std::array::from_fn(|axis| last[axis] - first[axis]);
        let length2 = dx * dx + dy * dy;
        let outside_tolerance = projected.iter().any(|point| {
            let px = point[0] - first[0];
            let py = point[1] - first[1];
            let parameter = if length2 > 0.0 { (px * dx + py * dy) / length2 } else { 0.0 };
            let clamped = parameter.clamp(0.0, 1.0);
            let distance = (px - clamped * dx).hypot(py - clamped * dy);
            let depth_error = (point[2] - first[2] - parameter * dz).abs();
            !(distance <= self.tolerance && depth_error <= 2e-8)
        });
        if !crosses_eye && projected.iter().all(|point| point[..2] == first[..2]) {
            return SampleStep::Pending;
        }
        if crosses_eye || outside_tolerance {
            let Some((left,right)) = hull::split(&control,0.5) else { return self.fail("invalid curve") };
            if left == control || right == control { return self.fail("sampling precision exhausted"); }
            self.stack.push(right); self.stack.push(left); return SampleStep::Pending;
        }
        let point = |p: [f64;4]| [p[0]/p[3],p[1]/p[3],p[2]/p[3]];
        SampleStep::Segment([point(control[0]),point(*control.last().expect("Bezier control points"))])
    }

    /// 🧹️ Retires one pending Bézier hull per call after sampling is cancelled.
    pub fn close_step(&mut self) -> bool {
        self.fault = Some("curve sampling cancelled");
        if self.stack.pop().is_some() {
            return false;
        }
        self.preparation = None;
        true
    }

    fn fail(&mut self, fault: &'static str) -> SampleStep { self.fault = Some(fault); SampleStep::Fault(fault) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge { pub id: String, pub curve: TrimmedCurve, pub layer: String }

#[derive(Clone, Debug, PartialEq)]
pub struct Payload { pub edges: Vec<Edge> }

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WirePayload { version: u8, edges: Vec<WireEdge> }

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WireEdge { id: String, curve: WireCurve, #[serde(default, deserialize_with = "present")] layer: Option<String> }

fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    serde::Deserialize::deserialize(deserializer).map(Some)
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
enum WireCurve {
    Line { origin: [f64; 3], direction: [f64; 3], range: [f64; 2] },
    Ellipse { center: [f64; 3], major_axis: [f64; 3], minor_axis: [f64; 3], range: [f64; 2] },
    Nurbs { control_points: Vec<[f64; 3]>, weights: Vec<f64>, degree: usize, knots: Vec<f64>, range: [f64; 2] },
}

/// 🧾️ Decodes bounded authored edges, rejecting invalid, ambiguous, or duplicate topology.
pub fn decode_payload(bytes: &[u8]) -> Result<Payload, String> {
    if bytes.len() > 262_144 { return Err("BRep payload exceeds byte limit".into()); }
    let input: WirePayload = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if input.version != 1 || input.edges.len() > 4096 { return Err("invalid BRep payload".into()); }
    let mut ids = std::collections::BTreeSet::new();
    let mut edges = Vec::with_capacity(input.edges.len());
    for edge in input.edges {
        if edge.id.is_empty() || edge.id.chars().count() > 256 || !ids.insert(edge.id.clone()) { return Err("invalid BRep edge id".into()); }
        let curve = match edge.curve {
            WireCurve::Line { origin, direction, range } => TrimmedCurve { curve: Curve::Line { origin, direction }, range },
            WireCurve::Ellipse { center, major_axis, minor_axis, range } => TrimmedCurve { curve: Curve::Ellipse { center, major_axis, minor_axis }, range },
            WireCurve::Nurbs { control_points, weights, degree, knots, range } => TrimmedCurve { curve: Curve::Nurbs { control_points, weights, degree, knots }, range },
        };
        if !valid_curve(&curve) { return Err("invalid BRep curve".into()); }
        if edge.layer.as_ref().is_some_and(|layer| layer.is_empty() || layer.chars().count() > 256) { return Err("invalid BRep edge layer".into()); }
        edges.push(Edge { id: edge.id, curve, layer: edge.layer.unwrap_or_default() });
    }
    Ok(Payload { edges })
}

fn valid_curve(curve: &TrimmedCurve) -> bool {
    let [a, b] = curve.range;
    if !a.is_finite() || !b.is_finite() || a == b { return false; }
    let finite = |p: &[f64; 3]| p.iter().all(|x| x.is_finite());
    match &curve.curve {
        Curve::Line { origin, direction } => finite(origin) && finite(direction) && direction.iter().any(|x| *x != 0.0),
        Curve::Ellipse { center, major_axis: x, minor_axis: y } => {
            let cross = [x[1]*y[2]-x[2]*y[1], x[2]*y[0]-x[0]*y[2], x[0]*y[1]-x[1]*y[0]];
            finite(center) && finite(x) && finite(y) && cross.iter().any(|v| v.is_finite() && *v != 0.0)
        }
        Curve::Nurbs { control_points, weights, degree, knots } => {
            let n = control_points.len();
            n >= 2 && n <= 1024 && (1..=16).contains(degree) && *degree < n && control_points.iter().all(finite) && weights.len() == n && weights.iter().all(|w| w.is_finite() && *w > 0.0) && knots.len() == n + degree + 1 && knots.iter().all(|k| k.is_finite()) && knots.windows(2).all(|w| w[0] <= w[1]) && knots[*degree] < knots[n] && a.min(b) >= knots[*degree] && a.max(b) <= knots[n]
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

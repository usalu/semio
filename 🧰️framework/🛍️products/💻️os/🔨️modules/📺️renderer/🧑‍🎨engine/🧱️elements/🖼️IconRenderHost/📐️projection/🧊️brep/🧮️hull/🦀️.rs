//! 🧮️ Rational Bézier decomposition for projected bounds.
use super::{Curve, TrimmedCurve};

pub type HomogeneousPoint = [f64; 4];

fn mix(a: HomogeneousPoint, b: HomogeneousPoint, t: f64) -> HomogeneousPoint {
    std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t)
}

pub fn split(control: &[HomogeneousPoint], t: f64) -> Option<(Vec<HomogeneousPoint>, Vec<HomogeneousPoint>)> {
    if control.is_empty() || !(0.0..=1.0).contains(&t) { return None; }
    let mut row = control.to_vec();
    let mut left = vec![row[0]];
    let mut right = vec![*row.last()?];
    while row.len() > 1 {
        row = row.windows(2).map(|p| mix(p[0], p[1], t)).collect();
        left.push(row[0]);
        right.push(*row.last()?);
    }
    right.reverse();
    Some((left, right))
}

pub enum DecomposeStep { Pending, Span(Vec<HomogeneousPoint>), Done, Fault(&'static str) }

pub struct Decomposer {
    curve: TrimmedCurve, points: Vec<HomogeneousPoint>, knots: Vec<f64>, boundaries: Vec<f64>, boundary: usize, span: usize, ellipse: usize, ellipse_count: usize,
}

impl Decomposer {
    pub fn new(curve: TrimmedCurve) -> Result<Self, &'static str> {
        if !super::valid_curve(&curve) { return Err("invalid curve"); }
        let mut points = Vec::new(); let mut knots = Vec::new(); let mut boundaries = Vec::new(); let mut span = 0; let mut ellipse_count = 0;
        match &curve.curve {
            Curve::Nurbs { control_points, weights, degree, knots: k } => {
                knots = k.clone(); span = *degree;
                points = control_points.iter().zip(weights).map(|(p,w)| [p[0]*w,p[1]*w,p[2]*w,*w]).collect();
                let lo = curve.range[0].min(curve.range[1]); let hi = curve.range[0].max(curve.range[1]);
                boundaries.push(lo);
                for k in knots.iter().copied().filter(|k| lo < *k && *k < hi) { if boundaries.last().copied() != Some(k) { boundaries.push(k); } }
                boundaries.push(hi);
            }
            Curve::Ellipse { .. } => {
                let count = ((curve.range[1]-curve.range[0]).abs()/std::f64::consts::FRAC_PI_2).ceil();
                if !count.is_finite() || count > 4096.0 { return Err("ellipse span budget exceeded"); }
                ellipse_count = count as usize;
            }
            Curve::Line { .. } => {}
        }
        Ok(Self { curve, points, knots, boundaries, boundary: 0, span, ellipse: 0, ellipse_count })
    }

    pub fn step(&mut self) -> DecomposeStep {
        match &self.curve.curve {
            Curve::Line { .. } => DecomposeStep::Done,
            Curve::Ellipse { center, major_axis, minor_axis } => {
                if self.ellipse == self.ellipse_count { return DecomposeStep::Done; }
                let [start,end] = self.curve.range; let i = self.ellipse; self.ellipse += 1; let count = self.ellipse_count;
                let a = start+(end-start)*i as f64/count as f64; let b = start+(end-start)*(i+1) as f64/count as f64; let w = ((b-a)/2.0).cos();
                let radial = |t: f64,j: usize| major_axis[j]*t.cos()+minor_axis[j]*t.sin();
                let mut first=[0.0;4]; let mut middle=[0.0;4]; let mut last=[0.0;4];
                for j in 0..3 { first[j]=center[j]+radial(a,j); middle[j]=center[j]*w+(radial(a,j)+radial(b,j))/(2.0*w); last[j]=center[j]+radial(b,j); }
                first[3]=1.0;middle[3]=w;last[3]=1.0;DecomposeStep::Span(vec![first,middle,last])
            }
            Curve::Nurbs { degree, .. } => {
                if self.boundary < self.boundaries.len() {
                    let u=self.boundaries[self.boundary]; let multiplicity=self.knots.iter().filter(|k| **k==u).count();
                    if multiplicity >= *degree { self.boundary+=1; return DecomposeStep::Pending; }
                    let n=self.points.len()-1;
                    let Some(span)=(0..=n).find(|i| self.knots[*i]<=u && u<self.knots[*i+1]) else { return DecomposeStep::Fault("invalid NURBS trim") };
                    if span < *degree { return DecomposeStep::Fault("invalid NURBS trim"); }
                    let mut next=vec![[0.0;4];self.points.len()+1];
                    next[..=span-degree].copy_from_slice(&self.points[..=span-degree]);
                    next[span-multiplicity+1..n+2].copy_from_slice(&self.points[span-multiplicity..n+1]);
                    for i in span-degree+1..=span-multiplicity { next[i]=mix(self.points[i-1],self.points[i],(u-self.knots[i])/(self.knots[i+degree]-self.knots[i])); }
                    self.knots.insert(span+1,u); self.points=next; return DecomposeStep::Pending;
                }
                if self.span >= self.points.len() { return DecomposeStep::Done; }
                let i=self.span; self.span+=1; let lo=self.curve.range[0].min(self.curve.range[1]); let hi=self.curve.range[0].max(self.curve.range[1]);
                if lo <= self.knots[i] && self.knots[i] < self.knots[i+1] && self.knots[i+1] <= hi { DecomposeStep::Span(self.points[i-degree..=i].to_vec()) } else { DecomposeStep::Pending }
            }
        }
    }
}

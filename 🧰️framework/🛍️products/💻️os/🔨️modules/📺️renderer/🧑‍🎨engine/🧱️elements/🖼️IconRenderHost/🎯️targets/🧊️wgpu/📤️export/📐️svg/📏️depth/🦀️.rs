//! 📏️ Bounded point-depth traversal over funded projected face pages.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::IconSvgProjectedFaces;

const DEPTH_TOLERANCE: f64 = 1.0 / 268_435_456.0;

/// 🎭️ Which two-sided faces can participate in the geometric depth query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconSvgDepthPolicy {
    /// 🧱️ Every projected face, independent of material opacity.
    Geometry,
    /// 🫧️ Faces whose authored material and source opacity resolve to fully opaque.
    AuthoredOpaque,
}

/// 🎯️ The nearest qualifying face strictly in front of the sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgDepthHit {
    pub depth: f64,
    pub source: usize,
    pub material_source: usize,
    pub source_face: usize,
    pub model_face: usize,
    pub primitive: u32,
}

/// 👣️ One bounded depth turn, a completed answer, or cancellation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgDepthStep { Working, Complete(Option<IconSvgDepthHit>), Cancelled }

fn cross(a: [f64; 3], b: [f64; 3], p: [f64; 3]) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

fn nearer(points: [[f64; 3]; 3], sample: [f64; 3]) -> Option<f64> {
    let area = cross(points[0], points[1], points[2]);
    if !area.is_finite() || area == 0.0 { return None }
    let weights: [f64; 3] = std::array::from_fn(|i| cross(points[(i + 1) % 3], points[(i + 2) % 3], sample) / area);
    if weights.iter().any(|weight| !weight.is_finite() || *weight < 0.0) { return None }
    let depths: [f64; 3] = std::array::from_fn(|i| weights[i] * points[i][2]);
    let depth = depths.iter().sum::<f64>();
    let low = [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min));
    let high = [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max));
    let extent = (high[0] - low[0]).max(high[1] - low[1]);
    let magnitude = low.into_iter().chain(high).map(f64::abs).fold(extent, f64::max);
    let near = points.iter().map(|point| point[2]).fold(f64::INFINITY, f64::min);
    let far = points.iter().map(|point| point[2]).fold(f64::NEG_INFINITY, f64::max);
    let conditioning = (far - near) * extent * magnitude / area.abs();
    let comparison = (sample[2].abs() + depths.iter().map(|value| value.abs()).sum::<f64>()).max(1.0);
    if depth.is_finite() && conditioning.is_finite() && sample[2] - depth > DEPTH_TOLERANCE * (comparison + conditioning) { Some(depth) } else { None }
}

/// 📏️ A cancellable, allocation-free depth walk borrowing projected pages and their source model.
pub struct IconSvgFundedDepth<'faces, 'model> {
    faces: &'faces IconSvgProjectedFaces<'model>,
    sample: [f64; 3],
    policy: IconSvgDepthPolicy,
    excluded_face: Option<usize>,
    face: usize,
    corner: usize,
    nearest: Option<IconSvgDepthHit>,
    receipt: RetainedCloneProgress,
    cancelled: bool,
    delivered: bool,
}

impl<'faces, 'model> IconSvgFundedDepth<'faces, 'model> {
    /// 🎫️ Binds a finite centred-pixel/depth sample and an explicit two-sided opacity policy.
    pub fn new(faces: &'faces IconSvgProjectedFaces<'model>, sample: [f64; 3], policy: IconSvgDepthPolicy, excluded_face: Option<usize>) -> Result<Self, String> {
        if !faces.is_open() { return Err("icon SVG projected faces are closing".into()) }
        if sample.iter().any(|value| !value.is_finite()) { return Err("icon SVG depth sample was not finite".into()) }
        Ok(Self { faces, sample, policy, excluded_face, face: 0, corner: 1, nearest: None, receipt: Default::default(), cancelled: false, delivered: false })
    }

    /// 📊️ Reports fully visited faces and the fixed total.
    pub fn progress(&self) -> (usize, usize) { (self.face, self.faces.len()) }

    /// 📏️ Quotes one fan-triangle comparison or final scalar result.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG depth receipt must be collected".into()) }
        if self.cancelled || self.delivered { return Ok(Default::default()) }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<IconSvgDepthHit>>(), depth: 1, ..Default::default() })
    }

    /// 🧾️ Transfers the last bounded traversal receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Cancels without mutating or releasing the borrowed face pages.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 👣️ Tests at most one projected fan triangle under the caller's effect.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<IconSvgDepthStep, String> {
        let demand = self.demand()?;
        if self.cancelled { return Ok(IconSvgDepthStep::Cancelled) }
        if self.delivered { return Err("icon SVG depth answer was already delivered".into()) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(IconSvgDepthStep::Working) }
        self.receipt.copied_items = 1;
        if self.face == self.faces.len() {
            self.delivered = true;
            self.receipt.copied_bytes = size_of::<Option<IconSvgDepthHit>>();
            return Ok(IconSvgDepthStep::Complete(self.nearest));
        }
        let face = self.faces.get(self.face).ok_or("icon SVG projected face was unavailable")?;
        let primitive = self.faces.model().primitives.get(face.primitive as usize).ok_or("icon SVG depth primitive was missing")?;
        let opaque = primitive.surface.opacity(face.tint) * primitive.opacity >= 1.0;
        if self.excluded_face == Some(face.model_face) || self.policy == IconSvgDepthPolicy::AuthoredOpaque && !opaque {
            self.face += 1;
            self.corner = 1;
            return Ok(IconSvgDepthStep::Working);
        }
        let points = face.points();
        if self.corner + 1 >= points.len() { return Err("icon SVG projected face had an invalid fan".into()) }
        if let Some(depth) = nearer([points[0], points[self.corner], points[self.corner + 1]], self.sample) {
            if self.nearest.is_none_or(|hit| depth < hit.depth) {
                self.nearest = Some(IconSvgDepthHit { depth, source: face.source, material_source: face.material_source, source_face: face.source_face, model_face: face.model_face, primitive: face.primitive });
                self.receipt.copied_bytes = size_of::<IconSvgDepthHit>();
            }
        }
        self.corner += 1;
        if self.corner + 1 >= points.len() { self.face += 1; self.corner = 1; }
        Ok(IconSvgDepthStep::Working)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_samples_match_the_shared_three_js_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/📏️depth/🔣️.json")).unwrap();
        let triangle: [[f64; 3]; 3] = serde_json::from_value(fixture["triangle"].clone()).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let sample: [f64; 3] = serde_json::from_value(case["sample"].clone()).unwrap();
            let actual = nearer(triangle, sample);
            assert_eq!(actual.is_some(), case["hidden"].as_bool().unwrap());
            let mut reversed = triangle;
            reversed.swap(1, 2);
            let opposite = nearer(reversed, sample);
            assert_eq!(opposite.is_some(), actual.is_some());
            if let Some(depth) = actual {
                assert!((depth - case["depth"].as_f64().unwrap()).abs() < 1e-12);
                assert!((opposite.unwrap() - depth).abs() < 1e-12);
            }
        }
        assert!(nearer([[0.0; 3]; 3], [0.0, 0.0, 1.0]).is_none());
    }
}

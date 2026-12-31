//! 🪡️ Exact bounded anchor and adjacent cubic-control transitions.

use crate::schema::snapshot::{Nest2dContour, Nest2dPoint, Nest2dSegment};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📍️ One observed and replacement point.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContourPointChange { pub expected: Nest2dPoint, pub replacement: Nest2dPoint }

impl ContourPointChange {
    fn inverse(self) -> Self { Self { expected: self.replacement, replacement: self.expected } }
    fn valid(self) -> bool { self.expected.into_iter().chain(self.replacement).all(f64::is_finite) }
}

/// 🪡️ One contour anchor and its adjacent cubic controls, with exact undo values.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContourAnchorEdit {
    pub anchor: u32,
    pub point: ContourPointChange,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub incoming: Option<ContourPointChange>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub outgoing: Option<ContourPointChange>,
}

fn indices(contour: &Nest2dContour, anchor: u32) -> Option<(Option<usize>, Option<usize>, bool)> {
    let n = contour.segments.len();
    let index = usize::try_from(anchor).ok()?;
    if n == 0 || index > n { return None; }
    let explicit = contour.segments.last()?.to() == contour.start;
    if explicit && index == n { return None; }
    let incoming = if index == 0 { explicit.then_some(n - 1) } else { Some(index - 1) };
    let outgoing = (index < n).then_some(index);
    Some((incoming, outgoing, explicit))
}

fn control(contour: &Nest2dContour, index: Option<usize>, incoming: bool) -> Option<Nest2dPoint> {
    match contour.segments.get(index?)? { Nest2dSegment::Cubic(c) => Some(if incoming { c.control2 } else { c.control1 }), _ => None }
}

/// 🧵️ A locally validated edit projected over the same immutable contour.
#[derive(Clone, Debug)]
pub struct ContourAnchorProjection {
    edit: ContourAnchorEdit,
    incoming: Option<usize>,
    outgoing: Option<usize>,
    explicit: bool,
}

impl ContourAnchorProjection {
    /// 📍️ The projected start; `contour` must remain the validated source.
    pub fn start(&self, contour: &Nest2dContour) -> Nest2dPoint {
        if self.edit.anchor == 0 { self.edit.point.replacement } else { contour.start }
    }

    /// ➡️ One projected segment without materializing the contour.
    pub fn segment(&self, contour: &Nest2dContour, index: usize) -> Option<Nest2dSegment> {
        let mut segment = contour.segments.get(index)?.clone();
        let end = if self.edit.anchor == 0 { self.explicit && index + 1 == contour.segments.len() } else { index + 1 == self.edit.anchor as usize };
        if end {
            match &mut segment { Nest2dSegment::Line(s) => s.to = self.edit.point.replacement, Nest2dSegment::Arc(s) => s.to = self.edit.point.replacement, Nest2dSegment::Cubic(s) => s.to = self.edit.point.replacement }
        }
        if let Nest2dSegment::Cubic(cubic) = &mut segment {
            if self.incoming == Some(index) { if let Some(edit) = self.edit.incoming { cubic.control2 = edit.replacement; } }
            if self.outgoing == Some(index) { if let Some(edit) = self.edit.outgoing { cubic.control1 = edit.replacement; } }
        }
        Some(segment)
    }
}

impl ContourAnchorEdit {
    /// 🧭️ Captures a translation of an anchor and its adjacent cubic controls.
    pub fn from_drag(contour: &Nest2dContour, anchor: u32, replacement: Nest2dPoint) -> Option<Self> {
        let (incoming, outgoing, _) = indices(contour, anchor)?;
        let expected = if anchor == 0 { contour.start } else { contour.segments.get(anchor as usize - 1)?.to() };
        let delta = [replacement[0] - expected[0], replacement[1] - expected[1]];
        let shift = |point: Nest2dPoint| ContourPointChange { expected: point, replacement: [point[0] + delta[0], point[1] + delta[1]] };
        let edit = Self { anchor, point: ContourPointChange { expected, replacement }, incoming: control(contour, incoming, true).map(shift), outgoing: control(contour, outgoing, false).map(shift) };
        if !edit.point.valid() || edit.incoming.is_some_and(|p| !p.valid()) || edit.outgoing.is_some_and(|p| !p.valid()) { return None; }
        Some(edit)
    }

    /// ↩️ Restores exact captured coordinates, even after floating-point rounding.
    pub fn inverse(&self) -> Self { Self { anchor: self.anchor, point: self.point.inverse(), incoming: self.incoming.map(ContourPointChange::inverse), outgoing: self.outgoing.map(ContourPointChange::inverse) } }

    /// 🕳️ Whether all recorded coordinates remain unchanged.
    pub fn is_empty(&self) -> bool { self.point.expected == self.point.replacement && self.incoming.is_none_or(|p| p.expected == p.replacement) && self.outgoing.is_none_or(|p| p.expected == p.replacement) }

    /// 🧷️ Validates the local guard for projection over an immutable contour.
    pub fn projection(&self, contour: &Nest2dContour) -> Option<ContourAnchorProjection> {
        let (incoming, outgoing, explicit) = indices(contour, self.anchor)?;
        let point = if self.anchor == 0 { contour.start } else { contour.segments[self.anchor as usize - 1].to() };
        if !self.point.valid() || point != self.point.expected { return None; }
        if !explicit && ((self.anchor == 0 && self.point.replacement == contour.segments.last()?.to()) || (self.anchor as usize == contour.segments.len() && self.point.replacement == contour.start)) { return None; }
        let matches_control = |actual: Option<Nest2dPoint>, edit: Option<ContourPointChange>| match (actual, edit) { (None, None) => true, (Some(actual), Some(edit)) => edit.valid() && actual == edit.expected, _ => false };
        if !matches_control(control(contour, incoming, true), self.incoming) || !matches_control(control(contour, outgoing, false), self.outgoing) { return None; }
        let delta = [self.point.replacement[0] - self.point.expected[0], self.point.replacement[1] - self.point.expected[1]];
        let follows = |change: ContourPointChange| (0..2).all(|axis| change.replacement[axis] == change.expected[axis] + delta[axis] || change.expected[axis] == change.replacement[axis] - delta[axis]);
        if self.incoming.is_some_and(|change| !follows(change)) || self.outgoing.is_some_and(|change| !follows(change)) { return None; }
        Some(ContourAnchorProjection { edit: self.clone(), incoming, outgoing, explicit })
    }

    /// ✍️ Applies a matching anchor edit without changing segment kinds or bulges.
    pub fn apply(&self, contour: &mut Nest2dContour) -> bool {
        let Some(projection) = self.projection(contour) else { return false };
        let start = projection.start(contour);
        let indices = [projection.incoming, projection.outgoing];
        for index in indices.into_iter().flatten() {
            contour.segments[index] = projection.segment(contour, index).expect("validated segment");
        }
        contour.start = start;
        true
    }
}

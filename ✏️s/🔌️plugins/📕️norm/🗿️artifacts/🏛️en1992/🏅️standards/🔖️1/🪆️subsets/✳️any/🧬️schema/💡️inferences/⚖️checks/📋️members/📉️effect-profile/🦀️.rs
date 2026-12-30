//! 📉️ Effect profile: the relative moment, shear and elastic deflection of a member along its length, from the span, the support and the line and point loads of its actions; the stations of the ultimate and serviceability checks follow it. See [`super`].

use super::*;

/// 📉️ The factored uniform line load and point load (mid-span, at the tip of a cantilever) of one combination on one member.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Profile {
    support: SupportCondition,
    span: f64,
    line: f64,
    point: f64,
}

impl Profile {
    /// 🧭️ Profile of a flexural member whose effects are derived (not external or FEM) under the loads of `effect`; an external accidental action only counts in the accidental combinations. `None` for upright members and unloaded spans.
    pub(super) fn of(member: &RcMember, effect: &DesignEffects) -> Option<Self> {
        let flexural = matches!(member.kind, MemberKind::Beam | MemberKind::Slab | MemberKind::FlatSlab | MemberKind::RibbedSlab | MemberKind::Bridge | MemberKind::LiquidRetaining);
        let derived = !member.use_fem && member.actions.iter().all(|a| a.source != semio_s_artifact_norm_en1992_model::ActionSource::External || (a.kind == semio_s_artifact_norm_en1992_model::ActionKind::Accidental && !effect.is_accidental()));
        (flexural && derived && member.span > 0.0 && (effect.line != 0.0 || effect.point != 0.0)).then_some(Self { support: member.support, span: member.span, line: effect.line, point: effect.point })
    }

    /// 📉️ Moment `M(s)` (N m, sagging positive) at `s = x / L`.
    fn moment(&self, s: f64) -> f64 {
        let (l, q, p, half) = (self.span, self.line, self.point, s.min(1.0 - s));
        match self.support {
            SupportCondition::SimplySupported => q * l * l * s * (1.0 - s) / 2.0 + p * l * half / 2.0,
            SupportCondition::Cantilever => -q * l * l * (1.0 - s).powi(2) / 2.0 - p * l * (1.0 - s),
            SupportCondition::Continuous => end_span_moment(l, q, p, s),
            SupportCondition::Fixed => q * l * l * (6.0 * s * (1.0 - s) - 1.0) / 12.0 + p * l * (4.0 * half - 1.0) / 8.0,
        }
    }

    /// 📉️ `M(s) / M(place)`, 1 where the loads leave the section `place` without a moment.
    pub(super) fn relative_moment(&self, s: f64, place: f64) -> f64 {
        let reference = self.moment(place);
        if reference.abs() > 1e-9 { self.moment(s) / reference } else { 1.0 }
    }

    /// ✂️ `|V(s)| / |V|` of the support at `s = x / L`.
    pub(super) fn shear(&self, s: f64) -> f64 {
        let v = |s: f64| match self.support {
            SupportCondition::Cantilever => self.line * self.span * (1.0 - s) + self.point,
            SupportCondition::Continuous => self.line * self.span * (3.0 / 8.0 - s) + self.point * (5.0 / 16.0 - if s > 0.5 { 1.0 } else { 0.0 }),
            SupportCondition::SimplySupported | SupportCondition::Fixed => self.line * self.span * (1.0 - 2.0 * s).abs() / 2.0 + self.point / 2.0,
        };
        let support = v(if self.support == SupportCondition::Continuous { 1.0 } else { 0.0 });
        if support.abs() > 1e-9 { (v(s) / support).abs() } else { 1.0 }
    }

    /// 🌊️ Elastic deflection times the bending stiffness `w(s) EI` (N m³) of the line load and the point load.
    pub(super) fn deflection_ei(&self, s: f64) -> f64 {
        let (l, q, p) = (self.span, self.line, self.point);
        let x = s * l;
        let (u, pt) = match self.support {
            SupportCondition::SimplySupported => (q * x * (l.powi(3) - 2.0 * l * x * x + x.powi(3)) / 24.0, p * x.min(l - x) * (3.0 * l * l - 4.0 * x.min(l - x).powi(2)) / 48.0),
            SupportCondition::Cantilever => (q * x * x * (6.0 * l * l - 4.0 * l * x + x * x) / 24.0, p * x * x * (3.0 * l - x) / 6.0),
            SupportCondition::Continuous => (q * x * (l.powi(3) - 3.0 * l * x * x + 2.0 * x.powi(3)) / 48.0, if s <= 0.5 { p * x * (3.0 * l * l - 5.0 * x * x) } else { p * (l - x).powi(2) * (11.0 * x - 2.0 * l) } / 96.0),
            SupportCondition::Fixed => (q * (x * (l - x)).powi(2) / 24.0, p * x.min(l - x).powi(2) * (3.0 * l - 4.0 * x.min(l - x)) / 48.0),
        };
        u + pt
    }

    /// 🌊️ Deflection (m) at `s = x / L` for the bending stiffness `ei` (N m²) with the uniform curvature `kappa_cs` (1/m) of shrinkage, which bends in the direction of the loads and moves a span clamped at both ends not at all.
    pub(super) fn deflection(&self, s: f64, ei: f64, kappa_cs: f64) -> f64 {
        let shape = match self.support {
            SupportCondition::SimplySupported => s * (1.0 - s) / 2.0,
            SupportCondition::Cantilever => s * s / 2.0,
            SupportCondition::Continuous => s * (1.0 - s).powi(2) / 4.0,
            SupportCondition::Fixed => 0.0,
        };
        (self.deflection_ei(s) / ei).abs() + kappa_cs * self.span.powi(2) * shape
    }
}

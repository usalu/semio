//! 🚫️ The typed refusals of the blends: requests that have no exact blended solid. See [`super`].

use super::*;

/// 🔧️ What a blend changed so that the request still has a result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlendAdjustment {
    AmountClamped { requested: [f64; 2], used: [f64; 2], edges: usize },
    TangentChain { selected: usize, added: usize },
    CornerRadiusUnified { used: f64, edges: usize },
    RadiusRamp { tolerance: f64, edges: usize },
    SharedCornerRadius { requested: [f64; 2], used: f64, edges: usize, corners: usize },
    ZeroAmount,
    CavitiesCarried { cavities: usize },
    CavityEdgesSkipped { edges: usize },
}

impl BlendAdjustment {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::AmountClamped { .. } => "blend.amount-clamped",
            Self::TangentChain { .. } => "blend.tangent-chain",
            Self::CornerRadiusUnified { .. } => "blend.corner-radius-unified",
            Self::RadiusRamp { .. } => "blend.corner-radius-ramp",
            Self::SharedCornerRadius { .. } => "blend.variable-shared-corner",
            Self::ZeroAmount => "blend.amount-zero",
            Self::CavitiesCarried { .. } => "blend.cavities-carried",
            Self::CavityEdgesSkipped { .. } => "blend.cavity-edges-skipped",
        }
    }

    /// 0️⃣ The English and German sentence of [`Self::ZeroAmount`].
    pub const ZERO_AMOUNT_TEXT: (&'static str, &'static str) = ("The radius or distance is zero: nothing was changed", "Der Radius oder Abstand ist null: Nichts wurde geändert");

    /// 🌍️ What was adjusted, in English and German.
    pub fn text(self) -> (String, String) {
        match self {
            Self::AmountClamped { requested, used, edges } => (
                format!("The radius or distance {} does not fit: {}, the largest that fits, was used (edges: {edges})", amounts(requested, "and"), amounts(used, "and")),
                format!("Der Radius oder Abstand {} passt nicht: {}, der größtmögliche Wert, wurde verwendet (Kanten: {edges})", amounts(requested, "und"), amounts(used, "und")),
            ),
            Self::TangentChain { selected, added } => (
                format!("The selection was extended along tangent edges (added: {added}, edges: {selected})"),
                format!("Die Auswahl wurde entlang tangentialer Kanten erweitert (hinzugefügt: {added}, Kanten: {selected})"),
            ),
            Self::CornerRadiusUnified { used, edges } => (
                format!("The different radii do not fit here: all edges took the smallest radius {} (edges: {edges})", amount(used)),
                format!("Die verschiedenen Radien passen hier nicht: Alle Kanten erhielten den kleinsten Radius {} (Kanten: {edges})", amount(used)),
            ),
            Self::RadiusRamp { tolerance, edges } => (
                format!("The radius passes smoothly between two values on a spline surface within {tolerance:.1e} (faces: {edges})"),
                format!("Der Radius geht auf einer Spline-Fläche mit Abweichung bis {tolerance:.1e} stetig zwischen zwei Werten über (Flächen: {edges})"),
            ),
            Self::SharedCornerRadius { requested: [first, second], used, edges, corners } => (
                format!("Edges meeting at a corner were blended with the smaller radius {} instead of {} to {} (edges: {edges}, corners: {corners})", amount(used), amount(first), amount(second)),
                format!("Kanten mit gemeinsamer Ecke wurden mit dem kleineren Radius {} statt {} bis {} verrundet (Kanten: {edges}, Ecken: {corners})", amount(used), amount(first), amount(second)),
            ),
            Self::ZeroAmount => (Self::ZERO_AMOUNT_TEXT.0.into(), Self::ZERO_AMOUNT_TEXT.1.into()),
            Self::CavitiesCarried { cavities } => (format!("Internal cavities were carried over unchanged: {cavities}"), format!("Innere Hohlräume wurden unverändert übernommen: {cavities}")),
            Self::CavityEdgesSkipped { edges } => (format!("Edges of internal cavities were not blended: {edges}"), format!("Kanten innerer Hohlräume wurden nicht verrundet oder gefast: {edges}")),
        }
    }
}

impl std::fmt::Display for BlendAdjustment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

/// 🔢️ A length as a report shows it, free of rounding noise.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn amount(value: f64) -> String {
    format!("{}", (value * 1e9).round() / 1e9)
}

/// 🔢️ One amount, or both when they differ.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn amounts([first, second]: [f64; 2], and: &str) -> String {
    if first == second { amount(first) } else { format!("{} {and} {}", amount(first), amount(second)) }
}

/// 🚫️ Why a fillet or chamfer was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendRefusal {
    AmountInvalid,
    VariableZeroEnd,
    BlendsOverlap,
    HoleRim,
    HoleInBlendRegion,
    HoleSurface,
}

impl BlendRefusal {
    /// 📋️ Every refusal, in declaration order.
    pub const ALL: [Self; 6] = [Self::AmountInvalid, Self::VariableZeroEnd, Self::BlendsOverlap, Self::HoleRim, Self::HoleInBlendRegion, Self::HoleSurface];

    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::AmountInvalid => "blend.amount-invalid",
            Self::VariableZeroEnd => "blend.variable-zero-end",
            Self::BlendsOverlap => "blend.blends-overlap",
            Self::HoleRim => "blend.hole-rim-unsupported",
            Self::HoleInBlendRegion => "blend.hole-in-blend-region",
            Self::HoleSurface => "blend.hole-surface-unsupported",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::AmountInvalid => ("Radii and chamfer distances must be finite and not negative", "Radien und Fasenabstände müssen endlich und dürfen nicht negativ sein"),
            Self::VariableZeroEnd => ("A variable radius that is zero at one end is not supported", "Ein variabler Radius, der an einem Ende null ist, wird nicht unterstützt"),
            Self::BlendsOverlap => ("The blends overlap or run past the end of an edge; reduce the radius or distance", "Die Übergänge überschneiden sich oder reichen über das Ende einer Kante hinaus; Radius oder Abstand verkleinern"),
            Self::HoleRim => ("Edges on the rim of a hole or pocket cannot be blended", "Kanten am Rand einer Bohrung oder Tasche können nicht verrundet oder gefast werden"),
            Self::HoleInBlendRegion => ("A hole or pocket reaches into the blended region; reduce the radius or distance", "Eine Bohrung oder Tasche ragt in den Übergangsbereich; Radius oder Abstand verkleinern"),
            Self::HoleSurface => ("Holes and pockets are supported only with planar, cylindrical or conical faces", "Bohrungen und Taschen werden nur mit ebenen, zylindrischen oder kegeligen Flächen unterstützt"),
        }
    }
}

impl From<BlendRefusal> for KernelError {
    fn from(refusal: BlendRefusal) -> Self {
        let (english, german) = refusal.text();
        KernelError::Operation(format!("{}: {english} / {german}", refusal.code()))
    }
}

impl BlendAdjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(self) -> semio_framework_diagnostic::notice::Notice {
        let (english, german) = self.text();
        let params: Vec<(&str, String)> = match self {
            Self::AmountClamped { used: [first, second], edges, .. } => vec![("first", first.to_string()), ("second", second.to_string()), ("edges", edges.to_string())],
            Self::CornerRadiusUnified { used, edges } => vec![("used", used.to_string()), ("edges", edges.to_string())],
            Self::RadiusRamp { tolerance, edges } => vec![("tolerance", format!("{tolerance:.1e}")), ("edges", edges.to_string())],
            Self::TangentChain { selected, added } => vec![("added", added.to_string()), ("edges", selected.to_string())],
            Self::SharedCornerRadius { used, edges, corners, .. } => vec![("used", used.to_string()), ("edges", edges.to_string()), ("corners", corners.to_string())],
            Self::CavitiesCarried { cavities } => vec![("cavities", cavities.to_string())],
            Self::CavityEdgesSkipped { edges } => vec![("edges", edges.to_string())],
            Self::ZeroAmount => Vec::new(),
        };
        semio_framework_diagnostic::notice::Notice::new(self.code(), &params, english, german)
    }
}

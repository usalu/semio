//! 🚫️ Typed refusals of the offset, shell and draft operations, each with an English and a German
//! reason. A refusal replaces a shape these operations cannot build correctly; an
//! adjustment names what was changed to build one.

use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_diagnostic::notice::Notice;

/// 🚫️ Why an offset, shell or draft was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetRefusal {
    RadiusCollapses,
    TorusSelfIntersects,
    NurbsNormalUndefined,
    EdgeCollapses,
    CornerSplits,
    SolidVanishes,
    OpenBoundary,
    NoFaceKept,
    DraftFaceParallelToNeutral,
    DraftPullDoesNotTaper,
    DraftAngleRange,
}

impl OffsetRefusal {
    /// 📋️ Every refusal, in declaration order.
    pub const ALL: [Self; 11] = [
        Self::RadiusCollapses,
        Self::TorusSelfIntersects,
        Self::NurbsNormalUndefined,
        Self::EdgeCollapses,
        Self::CornerSplits,
        Self::SolidVanishes,
        Self::OpenBoundary,
        Self::NoFaceKept,
        Self::DraftFaceParallelToNeutral,
        Self::DraftPullDoesNotTaper,
        Self::DraftAngleRange,
    ];

    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::RadiusCollapses => "offset.radius-collapses",
            Self::TorusSelfIntersects => "offset.torus-self-intersects",
            Self::NurbsNormalUndefined => "offset.nurbs-normal-undefined",
            Self::EdgeCollapses => "offset.edge-collapses",
            Self::CornerSplits => "offset.corner-splits",
            Self::SolidVanishes => "offset.solid-vanishes",
            Self::OpenBoundary => "shell.open-boundary",
            Self::NoFaceKept => "shell.no-face-kept",
            Self::DraftFaceParallelToNeutral => "draft.face-parallel-to-neutral",
            Self::DraftPullDoesNotTaper => "draft.pull-does-not-taper",
            Self::DraftAngleRange => "draft.angle-range",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::RadiusCollapses => ("The distance reduces a radius or height to zero", "Der Abstand reduziert einen Radius oder eine Höhe auf null"),
            Self::TorusSelfIntersects => ("The offset torus would intersect itself", "Der versetzte Torus würde sich selbst durchdringen"),
            Self::NurbsNormalUndefined => ("The freeform surface has a point without a normal", "Die Freiformfläche hat einen Punkt ohne Normale"),
            Self::EdgeCollapses => ("The distance or angle removes or reverses an edge", "Der Abstand oder Winkel entfernt eine Kante oder kehrt sie um"),
            Self::CornerSplits => ("The faces at a corner no longer meet in one point", "Die Flächen an einer Ecke treffen sich nicht mehr in einem Punkt"),
            Self::SolidVanishes => ("The distance consumes the whole solid", "Der Abstand zehrt den gesamten Körper auf"),
            Self::OpenBoundary => ("An open face has an edge without a neighbouring face", "Eine offene Fläche hat eine Kante ohne Nachbarfläche"),
            Self::NoFaceKept => ("Shelling must keep at least one face", "Beim Aushöhlen muss mindestens eine Fläche erhalten bleiben"),
            Self::DraftFaceParallelToNeutral => ("A face parallel to the neutral plane cannot be drafted", "Eine zur neutralen Ebene parallele Fläche kann nicht abgeschrägt werden"),
            Self::DraftPullDoesNotTaper => ("The pull direction does not taper this face", "Die Entformungsrichtung ergibt für diese Fläche keine Schräge"),
            Self::DraftAngleRange => ("The draft angle must be below 90 degrees", "Der Schrägungswinkel muss kleiner als 90 Grad sein"),
        }
    }
}

/// 🔧️ What an offset, shell or draft changed so that the request still has a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetAdjustment {
    CylindersDraftedToCones { count: usize },
    TangentFacesDrafted { count: usize },
    FacesLeftUndrafted { count: usize },
    EdgesAdded { count: usize },
    EdgesRemoved { count: usize },
    FacesRemoved { count: usize },
    NoCavityLeft,
    CornerKeptSharp,
    SelfIntersectionTrimmed,
    AmountZero,
}

impl OffsetAdjustment {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::CylindersDraftedToCones { .. } => "draft.cylinders-to-cones",
            Self::TangentFacesDrafted { .. } => "draft.tangent-faces-drafted",
            Self::FacesLeftUndrafted { .. } => "draft.faces-left-undrafted",
            Self::EdgesAdded { .. } => "offset.edges-added",
            Self::EdgesRemoved { .. } => "offset.edges-removed",
            Self::FacesRemoved { .. } => "offset.faces-removed",
            Self::NoCavityLeft => "shell.no-cavity-left",
            Self::CornerKeptSharp => "offset.corner-kept-sharp",
            Self::SelfIntersectionTrimmed => "offset.self-intersection-trimmed",
            Self::AmountZero => "offset.amount-zero",
        }
    }

    /// 0️⃣ The English and German sentence of [`Self::AmountZero`].
    pub const AMOUNT_ZERO_TEXT: (&'static str, &'static str) = ("The amount is zero: nothing was changed", "Der Betrag ist null: Nichts wurde geändert");

    /// 🌍️ What was adjusted, in English and German.
    pub fn text(self) -> (String, String) {
        match self {
            Self::CylindersDraftedToCones { count } => (format!("Cylindrical faces turned into cones about their axes: {count}"), format!("Zylinderflächen in Kegel um ihre Achsen umgewandelt: {count}")),
            Self::TangentFacesDrafted { count } => (format!("Faces continuing the selection without a crease drafted too: {count}"), format!("Knickfrei an die Auswahl anschließende Flächen mit abgeschrägt: {count}")),
            Self::FacesLeftUndrafted { count } => (format!("Selected faces that cannot follow the draft left as they were: {count}"), format!("Ausgewählte Flächen, die der Formschräge nicht folgen können, unverändert gelassen: {count}")),
            Self::EdgesAdded { count } => (format!("Faces that no longer meet in one point are joined by new edges: {count}"), format!("Flächen, die sich nicht mehr in einem Punkt treffen, durch neue Kanten verbunden: {count}")),
            Self::EdgesRemoved { count } => (format!("Edges that ran out at this distance removed: {count}"), format!("Bei diesem Abstand verschwundene Kanten entfernt: {count}")),
            Self::FacesRemoved { count } => (format!("Faces that ran out at this distance removed: {count}"), format!("Bei diesem Abstand verschwundene Flächen entfernt: {count}")),
            Self::NoCavityLeft => ("No cavity is left at this thickness: the solid stays full".into(), "Bei dieser Wandstärke bleibt kein Hohlraum: Der Körper bleibt voll".into()),
            Self::CornerKeptSharp => ("These corners cannot be rounded: they were kept sharp".into(), "Diese Ecken lassen sich nicht runden: Sie bleiben scharf".into()),
            Self::SelfIntersectionTrimmed => ("The offset surface crosses itself: the part inside the solid was trimmed away".into(), "Die versetzte Fläche durchdringt sich selbst: Der Teil im Körperinneren wurde abgeschnitten".into()),
            Self::AmountZero => (Self::AMOUNT_ZERO_TEXT.0.into(), Self::AMOUNT_ZERO_TEXT.1.into()),
        }
    }
}

impl OffsetAdjustment {
    /// 📣️ This adjustment on the shared result-notice contract.
    pub fn notice(self) -> Notice {
        let count = match self {
            Self::CylindersDraftedToCones { count } | Self::TangentFacesDrafted { count } | Self::FacesLeftUndrafted { count } | Self::EdgesAdded { count } | Self::EdgesRemoved { count } | Self::FacesRemoved { count } => Some(count),
            Self::NoCavityLeft | Self::CornerKeptSharp | Self::SelfIntersectionTrimmed | Self::AmountZero => None,
        };
        let params: Vec<(&str, String)> = count.map(|count| ("count", count.to_string())).into_iter().collect();
        let (english, german) = self.text();
        Notice::new(self.code(), &params, english, german)
    }
}

impl std::fmt::Display for OffsetAdjustment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl From<OffsetRefusal> for KernelError {
    fn from(refusal: OffsetRefusal) -> Self {
        let (english, german) = refusal.text();
        KernelError::Operation(format!("{}: {english} / {german}", refusal.code()))
    }
}

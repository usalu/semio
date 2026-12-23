//! 🚫️ The typed refusals of the booleans and patterns and the adjustments of the plane cuts, each with an English and a German reason. See [`super`].

use semio_framework_3d_brep_representation::error::KernelError;

/// 🚫️ Why a boolean or a pattern was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanRefusal {
    SurfaceIntersection,
    PatternCount,
    SheetOperand,
}

impl BooleanRefusal {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::SurfaceIntersection => "boolean.surface-intersection",
            Self::PatternCount => "pattern.count",
            Self::SheetOperand => "boolean.sheet-operand",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::SurfaceIntersection => ("Two faces of the operands could not be intersected", "Zwei Flächen der Operanden konnten nicht geschnitten werden"),
            Self::PatternCount => ("A pattern count must be a whole number from 1 to 4096", "Eine Musteranzahl muss eine ganze Zahl von 1 bis 4096 sein"),
            Self::SheetOperand => (
                "A sheet has no volume: it can be cut or intersected by a solid and split by a plane, but not united, used as a cutting tool or combined with another sheet",
                "Eine Fläche hat kein Volumen: Sie kann mit einem Körper beschnitten oder geschnitten und an einer Ebene geteilt, aber nicht vereinigt, als Werkzeug benutzt oder mit einer anderen Fläche verrechnet werden",
            ),
        }
    }
}

impl std::fmt::Display for BooleanRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl From<BooleanRefusal> for KernelError {
    fn from(refusal: BooleanRefusal) -> Self {
        KernelError::InvalidInput(refusal.to_string())
    }
}

/// 🔧️ What a plane cut adjusted so that a plane beside the solid still has a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanAdjustment {
    PlaneBesideSolid,
    SheetTrimmedAway,
    EmptyResult,
}

impl BooleanAdjustment {
    /// ✂️ The notice of a split whose plane left one of the two sides empty.
    pub fn of_sides<T>(positive: &Option<T>, negative: &Option<T>) -> Option<Self> {
        (positive.is_none() || negative.is_none()).then_some(Self::PlaneBesideSolid)
    }

    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::PlaneBesideSolid => "split.plane-beside-solid",
            Self::SheetTrimmedAway => "boolean.sheet-trimmed-away",
            Self::EmptyResult => "boolean.empty-result",
        }
    }

    /// 🌍️ What was adjusted, in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::PlaneBesideSolid => ("The plane misses or only touches the solid", "Die Ebene verfehlt oder berührt den Körper nur"),
            Self::SheetTrimmedAway => ("Nothing of the sheet remains", "Von der Fläche bleibt nichts übrig"),
            Self::EmptyResult => ("The operation leaves no solid", "Die Operation lässt keinen Körper übrig"),
        }
    }
}

impl std::fmt::Display for BooleanAdjustment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl BooleanAdjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(self) -> semio_framework_diagnostic::notice::Notice {
        let (english, german) = self.text();
        let params: Vec<(&str, String)> = match self {
            Self::PlaneBesideSolid | Self::SheetTrimmedAway | Self::EmptyResult => Vec::new(),
        };
        semio_framework_diagnostic::notice::Notice::new(self.code(), &params, english, german)
    }
}

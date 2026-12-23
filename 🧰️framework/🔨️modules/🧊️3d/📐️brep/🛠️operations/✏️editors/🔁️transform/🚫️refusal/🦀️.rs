//! 🚫️ The typed refusals of the exact affine transforms, each with an English and a German reason. See [`super`].

use semio_framework_3d_brep_representation::error::KernelError;

/// 🚫️ Why a transform was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformRefusal {
    UnrepresentableScale,
}

impl TransformRefusal {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnrepresentableScale => "transform.unrepresentable-scale",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::UnrepresentableScale => ("This non-uniform scale cannot represent the curved geometry exactly", "Diese ungleichmäßige Skalierung kann die gekrümmte Geometrie nicht exakt darstellen"),
        }
    }
}

impl std::fmt::Display for TransformRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (english, german) = self.text();
        write!(formatter, "{}: {english} / {german}", self.code())
    }
}

impl From<TransformRefusal> for KernelError {
    fn from(refusal: TransformRefusal) -> Self {
        KernelError::InvalidInput(refusal.to_string())
    }
}

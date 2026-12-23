//! 🚫️ Typed, bilingual refusals of requests no tessellation can answer correctly. See [`super`].

use super::*;

/// 🚫️ Why a tessellation was refused instead of returning a mesh that misses the request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TessellationRefusal {
    InvalidDeflection(f64),
}

impl TessellationRefusal {
    /// 🇬️ The English text of this refusal.
    pub fn english(&self) -> String {
        match self {
            Self::InvalidDeflection(value) => format!("deflection must be finite and positive, got {value}"),
        }
    }

    /// 🇩️ Der deutsche Text dieser Ablehnung.
    pub fn german(&self) -> String {
        match self {
            Self::InvalidDeflection(value) => format!("die Abweichung muss endlich und positiv sein, erhalten: {value}"),
        }
    }
}

impl std::fmt::Display for TessellationRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} / {}", self.english(), self.german())
    }
}

impl From<TessellationRefusal> for KernelError {
    fn from(refusal: TessellationRefusal) -> Self {
        KernelError::InvalidInput(refusal.to_string())
    }
}

/// 🔧️ What tessellation changed or could not reach, so that the caller still gets a mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TessellationAdjustment {
    DefaultDeflection { used: f64 },
    DeflectionNotReached { requested: f64, achieved: f64, faces: u32, edges: u32 },
    HolesSkipped { count: u32 },
}

impl TessellationAdjustment {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DefaultDeflection { .. } => "tessellation.default-deflection",
            Self::DeflectionNotReached { .. } => "tessellation.deflection-not-reached",
            Self::HolesSkipped { .. } => "tessellation.holes-skipped",
        }
    }

    /// 🌍️ What was adjusted, in English and German.
    pub fn text(self) -> (String, String) {
        match self {
            Self::DefaultDeflection { used } => (format!("The deflection was not positive: {used} was used"), format!("Die Abweichung war nicht positiv: {used} wurde verwendet")),
            Self::DeflectionNotReached { requested, achieved, faces, edges } => (format!("The deflection {requested} was not reached on {faces} faces and {edges} edges: the mesh deviates by up to {achieved}"), format!("Die Abweichung {requested} wurde auf {faces} Flächen und {edges} Kanten nicht erreicht: Das Netz weicht um bis zu {achieved} ab")),
            Self::HolesSkipped { count } => (format!("Holes without area were left out: {count}"), format!("Löcher ohne Fläche wurden ausgelassen: {count}")),
        }
    }
}

impl TessellationReport {
    /// 🧾️ Every adjustment this tessellation made, in a stable order.
    pub fn adjustments(&self) -> Vec<TessellationAdjustment> {
        let mut found = Vec::new();
        if self.requested_deflection <= 0.0 && self.deflection > 0.0 {
            found.push(TessellationAdjustment::DefaultDeflection { used: self.deflection });
        }
        if self.unconverged_faces > 0 || self.capped_edges > 0 {
            found.push(TessellationAdjustment::DeflectionNotReached { requested: self.deflection, achieved: self.max_chordal, faces: self.unconverged_faces, edges: self.capped_edges });
        }
        if self.skipped_holes > 0 {
            found.push(TessellationAdjustment::HolesSkipped { count: self.skipped_holes });
        }
        found
    }
}

impl TessellationAdjustment {
    /// 📣️ This adjustment as a result notice.
    pub fn notice(self) -> semio_framework_diagnostic::notice::Notice {
        let (english, german) = self.text();
        let params: Vec<(&str, String)> = match self {
            Self::DefaultDeflection { used } => vec![("used", used.to_string())],
            Self::DeflectionNotReached { requested, achieved, faces, edges } => vec![("requested", requested.to_string()), ("achieved", achieved.to_string()), ("faces", faces.to_string()), ("edges", edges.to_string())],
            Self::HolesSkipped { count } => vec![("count", count.to_string())],
        };
        semio_framework_diagnostic::notice::Notice::new(self.code(), &params, english, german)
    }
}

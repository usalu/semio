//! 🇩🇪️ German words of the entered choices, for the sentences of the report and of the drawing; the properties window shows the same words.

use semio_s_artifact_norm_en1994_model::{ActionStage, ColumnKind, ConstructionMethod, FatigueDetail, SheetingProfile, SupportCondition};

/// 🪝️ The support condition of the designed span.
pub fn support(condition: SupportCondition) -> &'static str {
    match condition {
        SupportCondition::SimplySupported => "Einfeldträger",
        SupportCondition::Continuous2Span => "Durchlaufträger (2 gleiche Felder)",
        SupportCondition::EndSpan => "Endfeld eines Durchlaufträgers",
        SupportCondition::InteriorSpan => "Innenfeld eines Durchlaufträgers",
        SupportCondition::Cantilever => "Kragarm",
    }
}

/// 👣️ The stage in which an action acts.
pub fn stage(stage: ActionStage) -> &'static str {
    match stage {
        ActionStage::Construction => "Herstellungszustand",
        ActionStage::Composite => "Verbundzustand",
        ActionStage::Any => "Jeder Zustand",
    }
}

/// 🪜️ The construction method of a beam.
pub fn construction(method: ConstructionMethod) -> &'static str {
    match method {
        ConstructionMethod::Propped => "mit Hilfsstützen",
        ConstructionMethod::Unpropped => "ohne Hilfsstützen",
    }
}

/// 🏛️ The cross-section type of a column.
pub fn column(kind: ColumnKind) -> &'static str {
    match kind {
        ColumnKind::Encased => "Vollständig einbetoniert",
        ColumnKind::ConcreteFilled => "Betongefüllt",
        ColumnKind::PartiallyEncased => "Teilweise einbetoniert",
    }
}

/// 🧱️ The profile of the sheeting.
pub fn sheeting(profile: SheetingProfile) -> &'static str {
    match profile {
        SheetingProfile::Trapezoidal => "Trapezprofil",
        SheetingProfile::ReEntrant => "Schwalbenschwanzprofil",
    }
}

/// 🔁️ The fatigue detail of the steel section.
pub fn fatigue_detail(detail: FatigueDetail) -> &'static str {
    match detail {
        FatigueDetail::StudWelded => "Geschweißter Kopfbolzen",
        FatigueDetail::ShearConnector => "Schubdübel",
        FatigueDetail::Reinforcement => "Bewehrungsdetail",
        FatigueDetail::FlangeButtWeld => "Flansch-Stumpfnaht",
    }
}

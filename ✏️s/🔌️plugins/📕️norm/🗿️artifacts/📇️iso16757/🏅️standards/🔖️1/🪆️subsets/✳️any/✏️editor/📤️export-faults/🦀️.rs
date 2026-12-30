//! 🚫️ The refusals of the IFC and STEP downloads and of the drafts: each carries its own code, and the code carries the English and German notice.

use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary};
use semio_framework_value::ValueRefusalKind;
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;

pub(crate) use semio_s_artifact_norm_iso16757_draft_editor::drafts;

/// 🚫️ One reason a download cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExportFault {
    GeometryId,
    GeometryMissing,
    ParameterBindings,
    BoxRequired,
    PrimitiveRequired,
    Dimensions,
    DocumentChanged,
    Memory,
    Size,
    StepJob,
    StepFailed,
    CatalogueJob,
}

impl ExportFault {
    pub(crate) const ALL: [Self; 12] = [
        Self::GeometryId, Self::GeometryMissing, Self::ParameterBindings, Self::BoxRequired, Self::PrimitiveRequired,
        Self::Dimensions, Self::DocumentChanged, Self::Memory, Self::Size, Self::StepJob, Self::StepFailed, Self::CatalogueJob,
    ];

    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::GeometryId => "norm.iso16757.geometry-id",
            Self::GeometryMissing => "norm.iso16757.export-geometry-missing",
            Self::ParameterBindings => "norm.iso16757.export-parameter-bindings",
            Self::BoxRequired => "norm.iso16757.export-box-required",
            Self::PrimitiveRequired => "norm.iso16757.export-primitive-required",
            Self::Dimensions => "norm.iso16757.export-dimensions",
            Self::DocumentChanged => "norm.iso16757.export-document-changed",
            Self::Memory => "norm.iso16757.export-memory",
            Self::Size => "norm.iso16757.export-size",
            Self::StepJob => "norm.iso16757.step-original-required",
            Self::StepFailed => "norm.iso16757.step-failed",
            Self::CatalogueJob => "norm.iso16757.catalogue-original-required",
        }
    }

    const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::GeometryId => ("Name one geometry object to download.", "Ein Geometrieobjekt zum Herunterladen angeben."),
            Self::GeometryMissing => ("The geometry object no longer exists, so it was not downloaded.", "Das Geometrieobjekt existiert nicht mehr und wurde daher nicht heruntergeladen."),
            Self::ParameterBindings => ("This body takes dimensions from parameters. Only bodies with fixed dimensions can be downloaded.", "Dieser Körper bezieht Maße aus Parametern. Nur Körper mit festen Maßen können heruntergeladen werden."),
            Self::BoxRequired => ("A STEP download needs a detailed body that is one box.", "Ein STEP-Download erfordert einen Detailkörper aus einem Quader."),
            Self::PrimitiveRequired => ("An IFC geometry download needs a detailed body that is one box, cylinder or sphere.", "Ein IFC-Geometrie-Download erfordert einen Detailkörper aus einem Quader, einem Zylinder oder einer Kugel."),
            Self::Dimensions => ("The body needs exactly its own dimensions, each greater than zero.", "Der Körper braucht genau seine eigenen Maße, jedes größer als null."),
            Self::DocumentChanged => ("The catalogue changed during the download. Start the download again.", "Der Katalog wurde während des Downloads geändert. Den Download erneut starten."),
            Self::Memory => ("There is not enough memory for this download.", "Für diesen Download ist nicht genug Speicher vorhanden."),
            Self::Size => ("The file would be larger than a download may be.", "Die Datei wäre größer, als ein Download sein darf."),
            Self::StepJob => ("The STEP download could not be started. Try again from the geometry window.", "Der STEP-Download konnte nicht gestartet werden. Im Geometriefenster erneut versuchen."),
            Self::StepFailed => ("The STEP file could not be written, so nothing was downloaded. Start the download again.", "Die STEP-Datei konnte nicht geschrieben werden, daher wurde nichts heruntergeladen. Den Download erneut starten."),
            Self::CatalogueJob => ("The catalogue download could not be started. Try again from the classes window.", "Der Katalog-Download konnte nicht gestartet werden. Im Klassenfenster erneut versuchen."),
        }
    }

    pub(crate) fn notice(self) -> (&'static str, LocalizedLabel) {
        let (en, de) = self.text();
        (self.code(), LocalizedLabel::native(en, de))
    }

    pub(crate) fn fault(self) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(self.code()), self.code())
    }
}

impl From<ExportFault> for Fault {
    fn from(fault: ExportFault) -> Self { fault.fault() }
}

impl From<ExportFault> for semio_framework_job::OriginalTurnFailure {
    fn from(fault: ExportFault) -> Self { fault.fault().into() }
}

/// 🧯️ Gives a failure without a code of its own the notice of the STEP download; the cause stays in the message, and a cancellation stays a cancellation.
pub(crate) fn step_refusal(mut failure: OriginalTurnFailure) -> OriginalTurnFailure {
    let reason = match failure.primary_value().map(|error| error.kind) {
        None | Some(ValueRefusalKind::Canceled) => return failure,
        Some(ValueRefusalKind::AllocationFailed) => ExportFault::Memory,
        Some(_) => ExportFault::StepFailed,
    };
    let cause = failure.diagnostic();
    failure.primary = OriginalTurnPrimary::Fault(Fault::new(FaultOrigin::App, FaultCode::new(reason.code()), cause));
    failure
}

/// 📢️ The notices of the norm editors, of the downloads, of the drafts and of the catalogue values IFC cannot carry.
pub(crate) fn notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        semio_s_plugin_norm_app_surface::norm_fault_notices().iter().cloned()
            .chain(ExportFault::ALL.map(ExportFault::notice))
            .chain(crate::catalogue_download::notices())
            .chain(drafts::notices())
            .collect()
    });
    NOTICES.as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "✍️drafts/🧪️tests/🦀️.rs"]
mod draft_integration;

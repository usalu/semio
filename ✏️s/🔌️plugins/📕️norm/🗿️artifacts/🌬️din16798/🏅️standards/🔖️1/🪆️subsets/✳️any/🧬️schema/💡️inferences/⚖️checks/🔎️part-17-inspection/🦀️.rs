//! 📚️ Documented pre-inspection and minimum inspection under EN 16798-17:2017 §§3.2 and 5.3.1.

use semio_s_artifact_norm_din16798_model::{OriginalDocumentsState as Originals, SubsequentAlterationsState as Alterations};

#[path = "central-pressure.rs"]
mod part_17_central_pressure;
#[path = "site-sampling.rs"]
mod part_17_site_sampling;
#[path = "🧾️report/🦀️.rs"]
mod report;

pub use report::extend;

/// 🗃️ Collection and assessment of the two documentary sets and the references entered by the inspector.
struct InspectionDocumentation<'a> {
    pub originals: Originals,
    pub original_basis: &'a str,
    pub alterations: Alterations,
    pub alteration_basis: &'a str,
    pub design: &'a str,
    pub characteristics: &'a str,
    pub maintenance: &'a str,
    pub visual_survey: &'a str,
    pub report: &'a str,
    pub recommendations: &'a str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InspectionEvidenceCoverage {
    pub pre_inspection: bool,
    pub minimum_inspection: bool,
}

/// 🧐️ Check that the selected documentary dispositions have a basis and each applicable record is identified.
fn inspection_evidence_coverage(record: InspectionDocumentation<'_>) -> InspectionEvidenceCoverage {
    let recorded = |text: &str| !text.trim().is_empty();
    let originals = matches!(record.originals, Originals::Reviewed | Originals::NoneAvailable) && recorded(record.original_basis);
    let alterations = matches!(record.alterations, Alterations::Reviewed | Alterations::NoneAvailable | Alterations::NoneKnown) && recorded(record.alteration_basis);
    let collected = originals && alterations;
    let visual = recorded(record.visual_survey);
    InspectionEvidenceCoverage {
        pre_inspection: collected && visual && [record.design, record.characteristics, record.maintenance].into_iter().all(recorded),
        minimum_inspection: collected && visual && [record.report, record.recommendations].into_iter().all(recorded),
    }
}

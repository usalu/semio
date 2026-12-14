//! 🔥️ Report integration for the bounded restrained-bar calculation.

use super::{En1993Cases, design_case};
use design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus, QuantityKind};

#[test]
fn restrained_bar_report_is_informative_and_requires_a_documented_basis() {
    let entry = En1993Cases::entries().into_iter().find(|row| row.id == "C93-35").unwrap();
    let empty = En1993Cases::new_document_case(&entry, "fire-axial");
    assert_eq!(En1993Cases::evaluate(&entry, AnnexChoice::En, &empty)[0].status, CheckStatus::UnverifiedBasis);
    let mut case = design_case::seed::<En1993Cases>(&entry, "fire-axial");
    let rows = En1993Cases::evaluate(&entry, AnnexChoice::En, &case);
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row.status == CheckStatus::Info && row.remedies.is_empty()));
    assert_eq!(rows[0].computed.kind, QuantityKind::Force);
    assert!((rows[0].computed.value - 2_449_284.488588543).abs() < 1e-5);
    assert!(rows[0].explanation.en.contains("Fire resistance and stability"));
    case.values.numbers.insert("restrained_rate".into(), 51.0);
    assert_eq!(En1993Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis);
}

#[test]
fn transient_restrained_bar_reports_sampled_response_with_exposure_evidence() {
    let entry = En1993Cases::entries().into_iter().find(|row| row.id == "C93-36").unwrap();
    let empty = En1993Cases::new_document_case(&entry, "fire-transient");
    assert_eq!(En1993Cases::evaluate(&entry, AnnexChoice::En, &empty)[0].status, CheckStatus::UnverifiedBasis);
    let mut case = design_case::seed::<En1993Cases>(&entry, "fire-transient");
    let rows = En1993Cases::evaluate(&entry, AnnexChoice::En, &case);
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|row| row.status == CheckStatus::Info && row.remedies.is_empty()));
    assert_eq!(rows[0].computed.kind, QuantityKind::Temperature);
    assert!((rows[0].computed.value - 718.5950142055027).abs() < 1e-8);
    assert_eq!(rows[1].computed.kind, QuantityKind::Force);
    assert!(rows[1].computed.value > 0.0);
    assert_eq!(rows[2].computed.kind, QuantityKind::Time);
    assert!((0.0..=1800.0).contains(&rows[2].computed.value));
    case.values.numbers.insert("flux_bar_section".into(), 9.0);
    assert_eq!(En1993Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis);
}

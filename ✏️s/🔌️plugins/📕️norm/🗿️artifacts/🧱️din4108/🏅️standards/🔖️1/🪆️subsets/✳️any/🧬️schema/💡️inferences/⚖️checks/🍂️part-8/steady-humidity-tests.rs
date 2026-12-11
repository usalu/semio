//! 🧪️ Surface humidity vectors through the public DIN 4108 case registry.

use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn steady_humidity_matches_public_vectors() {
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINM-04").unwrap();
    for row in include_str!("steady-humidity.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "room");
        case.values.texts.insert("mould_steady_source".into(), c[0].into());
        for (index, key) in ["mould_steady_indoor_c", "mould_steady_surface_c", "mould_steady_indoor_rh"].into_iter().enumerate() {
            if let Ok(value) = c[index + 1].parse() { case.values.numbers.insert(key.into(), value); }
        }
        let status = match c[4] { "warning" => CheckStatus::Warning, "info" => CheckStatus::Info, _ => CheckStatus::UnverifiedBasis };
        let report = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].status, status, "{row}");
    }
}

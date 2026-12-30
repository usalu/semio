//! 🧪️ Airtight-sheet penetration evidence through the public DIN 4108 catalogue.

use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus, design_case::CaseCatalogue};

#[test]
fn plans_and_installed_seals_are_independent() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINL-05").unwrap();
    let status = |value: &str| match value { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
    for row in include_str!("🧪️cases.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "penetration");
        for (index, key) in [(0, "detail"), (1, "plan"), (2, "product"), (5, "inspection"), (6, "seal")] {
            case.values.texts.insert(format!("penetration_{key}"), c[index].into());
        }
        for (index, key) in [(3, "available"), (4, "required")] {
            if let Ok(value) = c[index].parse() { case.values.numbers.insert(format!("penetration_{key}"), value); }
        }
        let report = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(report.len(), 2);
        assert_eq!(report[0].status, status(c[7]), "{row}");
        assert_eq!(report[1].status, status(c[8]), "{row}");
    }
}

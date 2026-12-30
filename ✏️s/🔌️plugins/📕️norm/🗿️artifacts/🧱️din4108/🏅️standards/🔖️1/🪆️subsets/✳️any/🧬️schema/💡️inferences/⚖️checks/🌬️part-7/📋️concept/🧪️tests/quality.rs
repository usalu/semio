//! 🧪️ Airtightness evidence through the aggregate catalogue.
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn shared_construction_stage_evidence() {
    use crate::design_cases::Din4108Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINL-02").unwrap();
    assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
    for row in include_str!("📋️quality-evidence.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, fields[0]);
        case.values.texts.extend(entry.inputs.iter().zip(&fields[1..5]).map(|(key, value)| ((*key).into(), (*value).into())));
        let checks = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(checks.len(), 2);
        for (check, expected) in checks.iter().zip(&fields[5..]) {
            assert_eq!(check.status, if *expected == "Info" { CheckStatus::Info } else { CheckStatus::UnverifiedBasis }, "{}", fields[0]);
        }
    }
}

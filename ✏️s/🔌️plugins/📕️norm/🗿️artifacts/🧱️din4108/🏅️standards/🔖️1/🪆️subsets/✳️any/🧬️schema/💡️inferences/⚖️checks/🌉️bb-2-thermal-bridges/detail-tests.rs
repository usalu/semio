//! 🧪️ Corrected DIN 4108 Beiblatt 2 catalogue cases through the public design-case registry.

use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn corrected_figures_and_signed_boundaries() {
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINT-01").unwrap();
    for line in include_str!("detail-corrigendum.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "detail");
        for (k,v) in [("detail_figure",c[0]),("detail_model",c[1]),("detail_basis","confirmed"),("detail_identity","identified"),("detail_calculation","documented")] { case.values.texts.insert(k.into(),v.into()); }
        case.values.numbers.insert("detail_psi".into(),c[2].parse().unwrap());
        let expected = match c[3] { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status,expected,"{line}");
        case.values.texts.remove("detail_identity");
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status,CheckStatus::UnverifiedBasis);
    }
}

#[test]
fn corrected_table_notes_depend_on_the_documented_detail() {
    let entries = Din4108Cases::entries();
    for line in include_str!("detail-notes.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let entry = entries.iter().find(|entry| entry.id == c[0]).unwrap();
        let mut case = Din4108Cases::new_document_case(entry, "detail");
        case.values.texts.insert("detail_note_evidence".into(), c[1].into());
        case.values.texts.insert("detail_note_material".into(), c[2].into());
        case.values.texts.insert("detail_note_wall_minimum".into(), c[3].into());
        case.values.texts.insert("detail_note_exterior_insulation".into(), c[5].into());
        let expected = |status: &str| match status {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            _ => CheckStatus::UnverifiedBasis,
        };
        let report = Din4108Cases::evaluate(entry, AnnexChoice::De, &case);
        assert_eq!(report[0].status, expected(c[4]), "{line}");
        if c[6] == "-" {
            assert_eq!(report.len(), 1, "{line}");
        } else {
            assert_eq!(report.len(), 2, "{line}");
            assert!(report[1].id.ends_with(".exterior-insulation"), "{line}");
            assert_eq!(report[1].status, expected(c[6]), "{line}");
        }
    }
}

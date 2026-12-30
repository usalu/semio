//! 🧪️ Public catalogue material-coupon evidence and boundary laws.
use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, evaluate_case};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn measured_coupon_requires_evidence_and_checks_boundary() {
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINL-03").unwrap();
    let mut case = Din4108Cases::new_document_case(&entry, "coupon");
    assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De)[0].status, CheckStatus::UnverifiedBasis);
    case.values.texts.insert("material_sample".into(), "sample A, report 42".into());
    case.values.numbers.insert("material_pressure".into(), 50.0);
    case.values.numbers.insert("material_area".into(), 2.0);
    case.values.numbers.insert("material_flow".into(), 0.2);
    assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De).last().unwrap().status, CheckStatus::Info);
    for (flow, status) in [(0.2, CheckStatus::Info), (0.2002, CheckStatus::Warning), (0.0, CheckStatus::Info), (f64::NAN, CheckStatus::Fail), (-1.0, CheckStatus::Fail)] {
        case.values.numbers.insert("material_flow".into(), flow);
        assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De).last().unwrap().status, status);
    }
    case.values.numbers.insert("material_flow".into(), 0.1);
    case.values.numbers.insert("material_pressure".into(), 49.0);
    assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De)[0].status, CheckStatus::UnverifiedBasis);
    case.values.numbers.insert("material_pressure".into(), 50.0);
    case.values.numbers.insert("material_area".into(), 0.0);
    assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De)[0].status, CheckStatus::UnverifiedBasis);
    for line in include_str!("../🧪️cases.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        for (key, value) in ["material_flow", "material_area", "material_pressure"].into_iter().zip(&fields) {
            case.values.numbers.insert(key.into(), value.parse().unwrap());
        }
        let expected = match fields[3] { "pass" => CheckStatus::Info, "fail" => CheckStatus::Warning, "refused" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(evaluate_case::<Din4108Cases>(&case, AnnexChoice::De).last().unwrap().status, expected, "{line}");
    }
}

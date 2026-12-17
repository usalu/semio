use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{design_case::CaseCatalogue, AnnexChoice, CheckStatus};

#[test]
fn documented_uv_protection_matches_neutral_cases() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINL-06").unwrap();
    assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
    for (index, line) in include_str!("cases.tsv").lines().enumerate().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, &format!("uv-{index}"));
        for (key, value) in ["uv_detail", "uv_observation", "uv_product_basis", "uv_condition"].into_iter().zip(&c[..4]) {
            case.values.texts.insert(key.into(), (*value).into());
        }
        for (key, value) in ["uv_exposure_days", "uv_limit_days"].into_iter().zip(&c[4..6]) {
            if let Ok(value) = value.parse::<f64>() { case.values.numbers.insert(key.into(), value); }
        }
        let expected = match c[6] { "Protected" | "Within" => CheckStatus::Pass, "Exceeded" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        let checks = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(checks[0].status, expected, "{line}");
    }
}

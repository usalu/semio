use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{design_case::CaseCatalogue, AnnexChoice, CheckStatus};

#[test]
fn overlap_catalogue_matches_neutral_cases() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINL-07").unwrap();
    assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
    for (index, line) in include_str!("cases.tsv").lines().enumerate().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, &format!("overlap-{index}"));
        for (key, value) in ["overlap_detail", "overlap_inspection", "overlap_method", "overlap_method_detail", "overlap_finding"].into_iter().zip(&c[..5]) {
            case.values.texts.insert(key.into(), (*value).into());
        }
        let expected = match c[5] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, expected, "{line}");
    }
}

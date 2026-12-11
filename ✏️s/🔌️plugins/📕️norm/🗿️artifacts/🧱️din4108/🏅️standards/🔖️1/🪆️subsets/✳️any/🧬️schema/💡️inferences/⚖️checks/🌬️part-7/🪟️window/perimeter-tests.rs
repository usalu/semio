use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{design_case::CaseCatalogue, AnnexChoice, CheckStatus};

#[test]
fn documented_window_perimeter() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINL-04").unwrap();
    for row in include_str!("perimeter.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, fields[0]);
        for (key, value) in ["window_reveal_detail", "window_perimeter_evidence", "window_perimeter_seal"].into_iter().zip(&fields[1..4]) {
            case.values.texts.insert(key.into(), (*value).into());
        }
        let expected = match fields[4] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)[1].status, expected, "{}", fields[0]);
    }
}

#[test]
fn shared_window_sequence() {
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINL-04").unwrap();
    assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
    for row in include_str!("sequence.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, fields[0]);
        case.values.texts.extend(entry.inputs.iter().zip(&fields[1..4]).map(|(key, value)| ((*key).into(), (*value).into())));
        let checks = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        let expected = match fields[4] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(checks[0].status, expected, "{}", fields[0]);
    }
}

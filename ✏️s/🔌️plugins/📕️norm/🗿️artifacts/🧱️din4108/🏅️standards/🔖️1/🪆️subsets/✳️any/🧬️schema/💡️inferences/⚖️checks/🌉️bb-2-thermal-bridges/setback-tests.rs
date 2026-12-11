use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{design_case::CaseCatalogue, AnnexChoice, CheckStatus};

#[test]
fn category_b_reference_routes_through_the_design_case_catalogue() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINT-06").unwrap();
    for row in include_str!("category-reference-tests.tsv").lines().skip(1) {
        let [name, figure, evidence, absence, outcome, expected]: [&str; 6] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let mut case = Din4108Cases::new_document_case(&entry, name);
        case.values.texts.insert("detail_category_a_figure".into(), figure.into());
        case.values.texts.insert("detail_category_a_evidence".into(), evidence.into());
        case.values.texts.insert("detail_category_b_absence".into(), absence.into());
        let results = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(results.len(), 1, "{name}");
        let check = &results[0];
        if outcome == "unverified" {
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{name}");
        } else {
            assert_eq!(check.status, CheckStatus::Info, "{name}");
            assert!(check.explanation.en.contains(expected), "{name}");
            let german = if outcome == "fallback" { expected.replace('.', ",") } else { expected.into() };
            assert!(check.explanation.de.contains(&german), "{name}");
        }
        assert!(check.remedies.is_empty(), "{name}");
    }
}

#[test]
fn pictorial_setback() {
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINT-05").unwrap();
    for row in include_str!("setback.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, fields[0]);
        case.values.texts.insert("detail_setback_figure".into(), fields[1].into());
        case.values.texts.insert("detail_setback_evidence".into(), fields[2].into());
        if let Ok(value) = fields[3].parse() { case.values.numbers.insert("detail_setback_mm".into(), value); }
        let expected = match fields[4] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, expected, "{}", fields[0]);
    }
}

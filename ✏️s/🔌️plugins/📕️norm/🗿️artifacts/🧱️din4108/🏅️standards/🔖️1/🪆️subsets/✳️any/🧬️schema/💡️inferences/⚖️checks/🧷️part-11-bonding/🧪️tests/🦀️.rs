//! 🧪️ Bond scope and evidence routing laws.
use super::*;

#[test]
fn scope_refuses_permanent_exposure_and_unknown_basis(){
    assert_eq!(bond_scope("tape","yes","no","no"),BondScope::InScope);
    assert_eq!(bond_scope("paste","yes","yes","no"),BondScope::OutOfScope);
    assert_eq!(bond_scope("tape","yes","no","yes"),BondScope::OutOfScope);
    assert_eq!(bond_scope("other","yes","no","no"),BondScope::OutOfScope);
    assert_eq!(bond_scope("tape","unknown","no","no"),BondScope::Unconfirmed);
    assert_eq!(bond_scope("tape","yes","unknown","no"),BondScope::Unconfirmed);
}

#[test]
fn documented_and_undocumented_cases_never_claim_durability_passed(){
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let entry=Din4108BondCases::entries().remove(0);
    let mut case=Din4108BondCases::new_document_case(&entry,"bond");
    for (key,value) in [("bond_adhesive_kind","tape"),("bond_airtight_layer","yes"),("bond_uv_exposure","no"),("bond_weather_exposure","no")] {case.values.texts.insert(key.into(),value.into());}
    assert_eq!(Din4108BondCases::evaluate(&entry,AnnexChoice::De,&case)[0].status,CheckStatus::UnverifiedBasis);
    for key in ["bond_assembly","bond_product","bond_substrate","bond_laboratory","bond_report","bond_methods","bond_results"] {case.values.texts.insert(key.into(),"documented".into());}
    assert_eq!(Din4108BondCases::evaluate(&entry,AnnexChoice::De,&case)[0].status,CheckStatus::UnverifiedBasis);
    case.values.texts.insert("bond_uv_exposure".into(),"yes".into());
    assert_eq!(Din4108BondCases::evaluate(&entry,AnnexChoice::De,&case)[0].status,CheckStatus::NotApplicable);
}

#[test]
fn shared_laboratory_fixture_remains_unverified(){
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let rows:serde_json::Value=serde_json::from_str(include_str!("../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧷️bond-cases.json")).unwrap();
    let entry=Din4108BondCases::entries().remove(0);let mut case=Din4108BondCases::new_document_case(&entry,"bond-1");
    for row in rows[0]["texts"].as_array().unwrap(){case.values.texts.insert(row["id"].as_str().unwrap().into(),row["value"].as_str().unwrap().into());}
    assert_eq!(Din4108BondCases::evaluate(&entry,AnnexChoice::De,&case)[0].status,CheckStatus::UnverifiedBasis);
}

#[test]
fn shared_routing_cases_make_unknown_and_missing_unverified(){
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let rows:serde_json::Value=serde_json::from_str(include_str!("../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧷️bond-routing.json")).unwrap();
    let entry=Din4108BondCases::entries().remove(0);
    for row in rows.as_array().unwrap(){
        let mut case=Din4108BondCases::new_document_case(&entry,"bond");
        for (key,field) in [("bond_adhesive_kind","kind"),("bond_airtight_layer","layer"),("bond_uv_exposure","uv"),("bond_weather_exposure","weather")] {case.values.texts.insert(key.into(),row[field].as_str().unwrap().into());}
        if row["evidence"]=="complete" {for key in ["bond_assembly","bond_product","bond_substrate","bond_laboratory","bond_report","bond_methods","bond_results"] {case.values.texts.insert(key.into(),"documented".into());}}
        let expected=if row["expected"]=="NotApplicable" {CheckStatus::NotApplicable} else {CheckStatus::UnverifiedBasis};
        assert_eq!(Din4108BondCases::evaluate(&entry,AnnexChoice::De,&case)[0].status,expected,"{}",row["id"]);
    }
}

#[test]
fn laboratory_ageing_matches_shared_cases() {
    use crate::design_cases::Din4108Cases;

    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINB-02").unwrap();
    for row in include_str!("../ageing.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        let mut case = Din4108Cases::new_document_case(&entry, "bond");
        for (i, key) in ["source", "application", "conditioning"].into_iter().enumerate() {
            case.values.texts.insert(format!("bond_ageing_{key}"), c[i].into());
        }
        if let Ok(days) = c[3].parse() { case.values.numbers.insert("bond_ageing_days".into(), days); }
        let expected = match c[4] {
            "info" => CheckStatus::Info, "fail" => CheckStatus::Fail,
            "not-applicable" => CheckStatus::NotApplicable, _ => CheckStatus::UnverifiedBasis,
        };
        let report = Din4108Cases::evaluate(&entry, AnnexChoice::De, &case);
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].status, expected, "{row}");
    }
}

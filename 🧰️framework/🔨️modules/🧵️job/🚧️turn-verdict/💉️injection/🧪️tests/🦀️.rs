use super::*;

#[test]
fn every_listed_failure_is_injected_once_at_its_own_operation(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("injection fixture");
    let mut injections=FaultInjections::parse(law["list"].as_str().expect("list"));
    for row in law["takes"].as_array().expect("takes"){
        let site=[InjectionSite::ToolRun,InjectionSite::Command,InjectionSite::Surface,InjectionSite::Media].into_iter().find(|site|row["site"]==site.name()).expect("site");
        let fault=injections.take(site,row["owner"].as_str().expect("owner"));
        assert_eq!(fault.map(|fault|fault.code.0),row["injected"].as_bool().expect("injected").then(||TURN_DEMAND_EXCEEDS_CODE.to_owned()),"{row}");
    }
}

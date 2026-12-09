//! 🧪️ The event daemon probe and its thresholds against stated process tables: the vectors are checked by the independent Python model (`🐍️.py`), nothing here touches a real daemon.
//! @see ./🐍️.py

use super::*;
use semio_framework_repo_doctor::analysis;

fn findings(facts: &Json) -> Vec<Vec<String>> {
    let document = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(0)).with("platform", Json::str("darwin")).with("probes", Json::arr([])).with("eventDaemons", facts.clone());
    analysis::analyze(&document).findings.iter().filter(|row| row.id.starts_with("host.event-daemon")).map(|row| vec![row.id.clone(), row.severity.to_owned(), row.json.g("subject").s().to_owned()]).collect()
}

#[test]
fn every_vector_yields_the_stated_facts_and_findings() {
    let vectors = Json::parse(include_str!("🔣️.json")).expect("authored vectors");
    assert!(vectors.g("cases").as_array().len() >= 10);
    for case in vectors.g("cases").as_array() {
        let name = case.g("name").s();
        let table: Vec<Json> = case.g("processes").as_array().to_vec();
        let facts = observe(case.g("platform").s(), &table);
        let expected = case.g("expect").g("facts");
        match &facts {
            None => assert!(expected.is_null(), "{name}"),
            Some(facts) => {
                assert_eq!(facts.pretty(), expected.pretty(), "facts of {name}");
                let stated: Vec<Vec<String>> = case.g("expect").g("findings").as_array().iter().map(|row| row.as_array().iter().map(|word| word.s().to_owned()).collect()).collect();
                assert_eq!(findings(facts), stated, "findings of {name}");
            }
        }
    }
}

#[test]
fn the_finding_names_the_restart_in_both_languages_and_the_doctor_never_runs_it() {
    let facts = Json::arr([Json::obj().with("program", Json::str("fseventsd")).with("pid", Json::Int(31607)).with("rssMegabytes", Json::Float(9000.0)).with("cpuPercent", Json::Float(3.0))]);
    let document = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(0)).with("platform", Json::str("darwin")).with("probes", Json::arr([])).with("eventDaemons", facts);
    let row = analysis::analyze(&document).findings.remove(0).json;
    for language in ["en", "de"] { assert!(row.g("title").g(language).s().contains("fseventsd") && row.g("fix").g("note").g(language).s().contains("sudo killall fseventsd"), "{language}"); }
    assert_eq!(row.g("fix").g("kind").s(), "ask");
    assert_eq!(row.g("severity").s(), "error");
}

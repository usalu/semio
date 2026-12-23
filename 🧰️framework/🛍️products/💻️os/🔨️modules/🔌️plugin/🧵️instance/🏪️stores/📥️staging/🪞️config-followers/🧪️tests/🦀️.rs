//! 🧪️ The shared follow scenarios: two people, each with their own session config and followers, on one document history.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

type Config = BTreeMap<String, String>;
type Row = (String, String);

struct Person {
    config: Config,
    followers: ConfigFollowers<Row, String>,
}

fn rows(value: &serde_json::Value) -> Vec<Row> {
    value.as_object().expect("settings").iter().map(|(field, value)| (field.clone(), value.as_str().expect("a value").to_owned())).collect()
}

fn set(config: &mut Config, rows: Vec<Row>) {
    config.extend(rows);
}

#[test]
fn config_follows_the_shared_scenarios() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for scenario in fixture["scenarios"].as_array().expect("scenarios") {
        let name = scenario["name"].as_str().expect("a name");
        let mut people: BTreeMap<&str, Person> = fixture["people"].as_array().expect("people").iter().map(|who| (who.as_str().expect("a person"), Person { config: rows(&fixture["initial"]).into_iter().collect(), followers: ConfigFollowers::default() })).collect();
        let (mut applied, mut undone) = (BTreeSet::new(), BTreeSet::new());
        for (operation, step) in scenario["steps"].as_array().expect("steps").iter().enumerate() {
            let person = people.get_mut(step["who"].as_str().expect("who")).expect("a known person");
            if let Some(chosen) = step.get("choose") {
                person.followers.record(u64::MAX, &rows(chosen), |(field, _)| field.clone(), |_| Ok::<_, ()>(Vec::new())).expect("chosen");
                set(&mut person.config, rows(chosen));
            }
            if let Some(edit) = step["edit"].as_str() {
                applied.insert(edit.to_owned());
                person.followers.document_published(operation as u64, edit.to_owned());
                let config = &person.config;
                person.followers.record(operation as u64, &rows(&step["sets"]), |(field, _)| field.clone(), |(field, _)| Ok::<_, ()>(vec![(field.clone(), config[field].clone())])).expect("recorded");
                set(&mut person.config, rows(&step["sets"]));
            }
            if let Some(edit) = step["undo"].as_str() {
                assert!(applied.remove(edit), "{name}");
                undone.insert(edit.to_owned());
            }
            if let Some(edit) = step["redo"].as_str() {
                assert!(undone.remove(edit), "{name}");
                applied.insert(edit.to_owned());
            }
            loop {
                let config = &person.config;
                let status = |edit: &str| if applied.contains(edit) { Some(true) } else { undone.contains(edit).then_some(false) };
                let next = person.followers.next(status, |rows| Ok::<_, ()>(rows.iter().all(|(field, value)| &config[field] == value))).expect("followed");
                let Some(next) = next else { break };
                set(&mut person.config, next);
            }
            if let Some(expected) = step.get("expect") {
                for (field, value) in rows(expected) {
                    assert_eq!(person.config[&field], value, "{name}, step {operation}: {field}");
                }
            }
        }
    }
}

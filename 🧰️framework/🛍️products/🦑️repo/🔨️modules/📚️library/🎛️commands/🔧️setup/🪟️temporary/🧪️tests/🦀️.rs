use super::*;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

const CORPUS: &str = include_str!("../../../../../🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🔣️.json");

struct Fake { events: Rc<RefCell<Vec<String>>>, junction: bool }

impl Port for Fake {
    fn realpath(&self, path: &str) -> Result<String, String> { Ok(path.to_owned()) }
    fn same_directory(&self, first: &str, second: &str) -> bool { first == "Z:/" || first == "C:/ascii/t" || first == second }
    fn junction(&self, _: &str, _: &str) -> Option<Lease> { self.events.borrow_mut().push("junction".into()); self.junction.then(|| Lease::direct("C:/ascii/t".into())) }
    fn drive(&self, _: &str) -> Option<Lease> {
        self.events.borrow_mut().push("drive opened".into());
        let events = self.events.clone();
        Some(Lease::owned("Z:/".into(), move || { events.borrow_mut().push("drive closed".into()); Ok(()) }))
    }
}

#[test]
fn plans_follow_the_neutral_corpus() {
    let corpus: Value = serde_json::from_str(CORPUS).unwrap();
    for row in corpus["temporary"].as_array().unwrap() {
        let candidates: Vec<String> = row["candidates"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let actual = plan(row["target"].as_str().unwrap(), &candidates);
        match row["expected"]["kind"].as_str() {
            None => assert!(actual.is_err(), "{row}"),
            Some("direct") => assert_eq!(actual.unwrap(), Plan::Direct(row["expected"]["root"].as_str().unwrap().to_owned()), "{row}"),
            Some("junction") => assert_eq!(actual.unwrap(), Plan::Junction(row["expected"]["roots"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect()), "{row}"),
            Some(_) => assert_eq!(actual.unwrap(), Plan::Drive, "{row}"),
        }
    }
}

#[test]
fn an_unavailable_junction_falls_back_to_an_owned_drive_that_closes_after_failure() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let port = Fake { events: events.clone(), junction: false };
    let result = with("D:/🎫/generated", &["C:/ascii".to_owned()], None, &port, |path| { assert_eq!(path, "Z:/"); "installer failed" });
    assert_eq!(result.unwrap(), "installer failed");
    assert_eq!(*events.borrow(), ["junction", "drive opened", "drive closed"]);
}

#[test]
fn a_target_outside_the_ticket_generated_directory_is_refused() {
    let port = Fake { events: Rc::default(), junction: false };
    let error = with("D:/outside", &[], Some("D:/ticket"), &port, |_| ()).unwrap_err();
    assert!(error.contains("ticket"), "{error}");
}

#[test]
fn the_generated_directory_itself_is_admitted_through_a_junction() {
    let port = Fake { events: Rc::default(), junction: true };
    assert_eq!(with("D:/ticket/🗑️generated", &["C:/ascii".to_owned()], Some("D:/ticket"), &port, |path| path.to_owned()).unwrap(), "C:/ascii/t");
}

#[test]
fn a_physical_target_longer_than_the_bound_is_refused() {
    let port = Fake { events: Rc::default(), junction: true };
    let long = format!("C:/{}", "a".repeat(130));
    assert!(with(&long, &[], None, &port, |_| ()).is_err());
}

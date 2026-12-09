use super::*;
use std::cell::RefCell;

fn allocation(phase: &str, kind: &str) -> Allocation { Allocation { funding: None, child: None, id: "a".repeat(32), owner: "disposable".to_owned(), kind: kind.to_owned(), bytes: 10, phase: phase.to_owned() } }

fn line(event: &Event) -> String { serde_json::to_string(event).unwrap() + "\n" }

fn journal(phase: &str) -> Vec<u8> {
    let row = allocation("reserved", "compiler-workspace");
    let mut text = line(&Event::Reserved { allocation: row.clone() });
    if phase != "reserved" { text += &line(&Event::Committed { id: row.id.clone() }); }
    if phase == "retiring" { text += &line(&Event::Retiring { id: row.id }); }
    text.into_bytes()
}

#[test]
fn an_empty_image_keeps_its_bytes_and_a_bound_allocation_is_retired_exactly() {
    assert_eq!(disposable_journal(b"", 100, None).unwrap(), b"");
    let bound = allocation("committed", "compiler-workspace");
    let derived = String::from_utf8(disposable_journal(&journal("committed"), 100, Some(&bound)).unwrap()).unwrap();
    let id = "a".repeat(32);
    assert!(derived.ends_with(&format!("{{\"type\":\"retiring\",\"id\":\"{id}\"}}\n{{\"type\":\"retired\",\"id\":\"{id}\"}}\n")), "{derived}");
    let retiring = String::from_utf8(disposable_journal(&journal("retiring"), 100, Some(&bound)).unwrap()).unwrap();
    assert_eq!(retiring.matches("retiring").count(), 1);
    assert!(retiring.ends_with(&format!("{{\"type\":\"retired\",\"id\":\"{id}\"}}\n")));
}

#[test]
fn a_foreign_missing_persistent_or_incomplete_journal_is_refused() {
    let bound = allocation("committed", "compiler-workspace");
    assert!(disposable_journal(&journal("committed"), 100, None).unwrap_err().contains("census"));
    assert!(disposable_journal(b"", 100, Some(&bound)).unwrap_err().contains("census"));
    assert!(disposable_journal(&journal("committed"), 100, Some(&Allocation { bytes: 11, ..bound.clone() })).unwrap_err().contains("identity"));
    assert!(disposable_journal(&journal("committed"), 100, Some(&Allocation { owner: "other".to_owned(), ..bound.clone() })).unwrap_err().contains("identity"));
    assert!(disposable_journal(b"{\"type\":\"reserved\"", 100, None).unwrap_err().contains("Complete"));
    let persistent = Allocation { kind: "persistent-state".to_owned(), ..bound };
    let held = line(&Event::Reserved { allocation: Allocation { phase: "reserved".to_owned(), ..persistent.clone() } });
    assert!(disposable_journal(held.as_bytes(), 100, Some(&persistent)).unwrap_err().contains("identity"));
}

#[test]
fn a_successful_child_leaves_no_nested_child_custody() {
    assert!(successful_child_journal(&journal("committed"), 100).is_ok());
    let child = Allocation { child: Some(semio_framework_native_storage_journal::Child { version: 1, allocation: "a".repeat(32), parent_identity: "p".to_owned(), directory: "/d".to_owned(), filesystem_bytes: 1, maximum_physical_bytes: 1, policy_sha256: "s".repeat(64) }), ..allocation("reserved", "compiler-state") };
    assert!(successful_child_journal(line(&Event::Reserved { allocation: child }).as_bytes(), 100).unwrap_err().contains("Nested"));
    assert!(successful_child_journal(b"", 0).is_err());
    assert!(successful_child_journal(b"{}", 100).is_err());
    assert_eq!(disposable_reserve_milliseconds(), 10_000);
}

struct Script { log: RefCell<Vec<String>>, fail: Vec<&'static str> }

impl DisposablePort for Script {
    type Image = u8;
    fn open(&self) -> Result<u8, String> { self.step("open").map(|()| 1) }
    fn close(&self, _: &u8) -> Result<(), String> { self.step("close") }
    fn begin_cleanup(&self) -> Result<(), String> { self.step("begin") }
    fn retire(&self, _: Option<&Allocation>) -> Result<(), String> { self.step("retire") }
    fn unresolved(&self, failure: &str) -> Result<(), String> { self.log.borrow_mut().push(format!("unresolved {failure}")); self.step("unresolved") }
}

impl Script {
    fn step(&self, name: &'static str) -> Result<(), String> { self.log.borrow_mut().push(name.to_owned()); if self.fail.contains(&name) { Err(format!("{name} failed")) } else { Ok(()) } }
}

#[test]
fn a_disposable_run_settles_in_order_and_reports_the_first_failure_with_every_other_retained() {
    let clean = Script { log: RefCell::new(Vec::new()), fail: vec![] };
    let (result, failures) = run_disposable(&clean, |image| Ok((*image + 1, None)));
    assert_eq!((result, failures.len()), (Ok(2), 0));
    assert_eq!(*clean.log.borrow(), ["open", "close", "begin", "retire"]);
    let broken = Script { log: RefCell::new(Vec::new()), fail: vec!["close", "retire", "unresolved"] };
    let (result, failures) = run_disposable(&broken, |_| Err::<(u8, Option<Allocation>), _>("body failed".to_owned()));
    assert_eq!(result.unwrap_err(), "body failed");
    assert_eq!(failures, ["body failed", "close failed", "retire failed", "unresolved failed"]);
    assert_eq!(broken.log.borrow().last().map(String::as_str), Some("unresolved"));
    let unopened = Script { log: RefCell::new(Vec::new()), fail: vec!["open"] };
    let (result, _) = run_disposable(&unopened, |_| Ok((0u8, None)));
    assert_eq!(result.unwrap_err(), "open failed");
    assert_eq!(*unopened.log.borrow(), ["open", "begin", "retire"]);
}

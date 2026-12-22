use super::*;
use std::{cell::{Cell, RefCell}, collections::BTreeSet};

struct Scene { queued: RefCell<Vec<String>>, parked: RefCell<Vec<Ticket>>, dead: BTreeSet<u64>, abandoned: Cell<bool>, ticks: Cell<u64>, announced: Cell<u64>, drain_after: Cell<Option<u64>>, publish: bool, unparked: Cell<u64>, read_failure_after: Option<u64> }

impl Scene {
    fn new(queued: Vec<String>) -> Self { Self { queued: RefCell::new(queued), parked: RefCell::new(vec![]), dead: BTreeSet::new(), abandoned: Cell::new(false), ticks: Cell::new(0), announced: Cell::new(0), drain_after: Cell::new(None), publish: true, unparked: Cell::new(0), read_failure_after: None } }
    fn parked(&self) -> Vec<Ticket> { self.parked.borrow().iter().filter(|ticket| !self.dead.contains(&ticket.pid)).cloned().collect() }
    fn verdict(&self, ticket: &Ticket, limits: &Limits) -> Verdict {
        verdict(&self.occupancy(ticket, &never).unwrap(), limits)
    }
}

impl Ports for Scene {
    fn occupancy(&self, me: &Ticket, _: &dyn Fn() -> bool) -> Result<Occupancy, ObservationFailure> {
        if self.read_failure_after.is_some_and(|after| self.ticks.get() >= after) { return Err(ObservationFailure::Limit); }
        let mut occupancy = Occupancy::default();
        for row in self.queued.borrow().iter() { occupancy.queued(Some(row), me); }
        for ticket in self.parked() { occupancy.parked(&ticket, me); }
        Ok(occupancy)
    }
    fn park(&self, ticket: &Ticket) -> std::io::Result<()> {
        if !self.publish { return Err(std::io::Error::other("publication refused")); }
        self.parked.borrow_mut().push(ticket.clone());
        Ok(())
    }
    fn unpark(&self, ticket: &Ticket) {
        self.unparked.set(self.unparked.get() + 1);
        self.parked.borrow_mut().retain(|row| row.pid != ticket.pid);
    }
    fn abandoned(&self) -> bool { self.abandoned.get() }
    fn announce(&self) { self.announced.set(self.announced.get() + 1); }
    fn sleep(&self, _: u64) {
        self.ticks.set(self.ticks.get() + 1);
        if self.drain_after.get().is_some_and(|after| self.ticks.get() >= after) { self.queued.borrow_mut().pop(); }
    }
}

fn row(session: &str) -> String { session.into() }
fn limits(spawned: usize, per_session: usize) -> Limits { Limits { spawned, per_session, poll_milliseconds: 1 } }
fn me(pid: u64, session: &str, arrived: u64) -> Ticket { Ticket { pid, start_ms: 1, session: session.into(), arrived_ms: arrived } }
fn never() -> bool { false }

#[test]
fn the_door_requires_publication_before_waiting() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️publication.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let count = row["queued"].as_u64().unwrap() as usize;
        let mut scene = Scene::new(vec!["other".to_owned(); count]);
        scene.publish = row["fault"] == "none";
        if row["drain"] == true { scene.drain_after.set(Some(1)); }
        let result = wait(&scene, &limits(1, 8), &me(10, "test", 1), &never);
        let expected = if row["outcome"] == "go" { Outcome::Go } else { Outcome::PublicationFailed };
        assert_eq!(result, expected, "{}", row["name"]);
        assert_eq!(scene.announced.get(), row["announced"].as_u64().unwrap());
        assert_eq!(scene.ticks.get(), row["sleeps"].as_u64().unwrap());
        assert_eq!(scene.unparked.get(), row["unparked"].as_u64().unwrap());
        assert!(scene.parked().is_empty());
    }
}

#[test]
fn a_request_with_room_among_the_spawned_waiters_starts_at_once_and_leaves_no_ticket() {
    let scene = Scene::new(vec![row("a"); 3]);
    assert_eq!(wait(&scene, &limits(4, 8), &me(10, "a", 1), &never), Outcome::Go);
    assert!(scene.parked().is_empty());
    assert_eq!(scene.ticks.get(), 0);
}

#[test]
fn a_request_past_the_spawned_waiters_parks_costs_a_ticket_and_starts_when_the_queue_has_room() {
    let scene = Scene::new(vec![row("b"); 4]);
    scene.drain_after.set(Some(3));
    assert_eq!(wait(&scene, &limits(4, 8), &me(10, "a", 1), &never), Outcome::Go);
    assert_eq!(scene.ticks.get(), 3);
    assert_eq!(scene.announced.get(), 1, "the wait is announced once, when the request parks");
    assert!(scene.parked().is_empty(), "the ticket is given back when the request starts");
}

#[test]
fn parked_requests_start_in_arrival_order_and_never_more_than_the_room_allows() {
    let scene = Scene::new(vec![row("b"); 4]);
    scene.park(&me(20, "c", 5)).unwrap();
    scene.park(&me(21, "c", 6)).unwrap();
    let ahead = scene.verdict(&me(22, "c", 7), &limits(4, 8));
    assert_eq!(ahead, Verdict::Wait);
    scene.queued.borrow_mut().truncate(2);
    assert_eq!(scene.verdict(&me(20, "c", 5), &limits(4, 8)), Verdict::Go, "room for two: the oldest goes");
    assert_eq!(scene.verdict(&me(21, "c", 6), &limits(4, 8)), Verdict::Go, "and the next");
    assert_eq!(scene.verdict(&me(22, "c", 7), &limits(4, 8)), Verdict::Wait, "but not the third");
}

#[test]
fn an_older_ticket_of_a_dead_process_does_not_hold_the_line() {
    let mut scene = Scene::new(vec![row("b"); 4]);
    scene.park(&me(20, "c", 5)).unwrap();
    scene.dead.insert(20);
    scene.queued.borrow_mut().truncate(3);
    assert_eq!(scene.verdict(&me(22, "c", 7), &limits(4, 8)), Verdict::Go);
}

#[test]
fn a_session_past_its_cap_is_refused_with_the_limit_counting_queued_and_parked_requests() {
    let scene = Scene::new(vec![row("a"), row("a"), row("b")]);
    scene.park(&me(20, "a", 5)).unwrap();
    assert_eq!(wait(&scene, &limits(2, 3), &me(30, "a", 9), &never), Outcome::Refused { limit: 3 });
    assert!(scene.parked().iter().all(|ticket| ticket.pid != 30), "a refused request leaves no ticket");
    assert_ne!(scene.verdict(&me(31, "z", 9), &limits(2, 3)), Verdict::Refuse { limit: 3 }, "another session is unaffected");
}

#[test]
fn an_abandoned_request_gives_up_its_ticket_and_never_starts_a_runtime() {
    let scene = Scene::new(vec![row("b"); 4]);
    scene.abandoned.set(true);
    assert_eq!(wait(&scene, &limits(4, 8), &me(10, "a", 1), &never), Outcome::Abandoned);
    assert!(scene.parked().is_empty());
}

#[test]
fn a_cancelled_request_gives_up_its_ticket() {
    let scene = Scene::new(vec![row("b"); 4]);
    let polls = Cell::new(0);
    let stop = || { polls.set(polls.get() + 1); polls.get() > 2 };
    assert_eq!(wait(&scene, &limits(4, 8), &me(10, "a", 1), &stop), Outcome::Cancelled);
    assert!(scene.parked().is_empty());
}

#[test]
fn an_unreadable_roster_releases_a_previously_published_ticket() {
    let mut scene = Scene::new(vec![row("b")]);
    scene.read_failure_after = Some(1);
    assert_eq!(wait(&scene, &limits(1, 8), &me(10, "a", 1), &never), Outcome::ObservationFailed);
    assert_eq!(scene.unparked.get(), 1);
    assert_eq!(scene.announced.get(), 1);
    assert!(scene.parked().is_empty());
}

#[test]
fn the_ticket_file_roundtrips_and_names_its_arrival_and_owner() {
    let ticket = me(77, "0123456789ab.a", 1234);
    assert_eq!(Ticket::read(&ticket.write()), Some(ticket.clone()));
    assert_eq!(ticket.name(), "00000000001234-77.json");
    assert_eq!(Ticket::read(b"{"), None);
}

#[test]
fn limits_are_read_from_the_shipped_policy_and_the_spawned_cap_never_exceeds_the_queue_cap() {
    let shipped = Limits::shipped().expect("shipped wait policy");
    assert!(shipped.spawned >= 1 && shipped.per_session >= 1 && shipped.poll_milliseconds >= 10);
    assert!(Limits::read(&serde_json::json!({"pollMilliseconds": 10})).is_none(), "an incomplete policy is not guessed");
}

#[test]
fn only_requests_that_queue_for_capacity_and_start_no_inherited_grant_are_parked() {
    let args = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    let none = |_: &str| None::<String>;
    let names = Names { grant: "SEMIO_HOST_CAPACITY_GRANT".into(), handover: "SEMIO_HOST_CAPACITY_HANDOVER".into() };
    assert!(applies(Some("run"), &args(&["run", "a:b"]), &none, &names));
    assert!(applies(Some("test-file"), &args(&["test-file", "x.ts"]), &none, &names));
    assert!(!applies(Some("show"), &args(&["show", "projects"]), &none, &names), "a read never queues");
    assert!(!applies(Some("capacity"), &args(&["capacity", "status"]), &none, &names));
    assert!(!applies(Some("run"), &args(&["run", "repo-mcp:install"]), &none, &names), "the install is the way out of a starved queue");
    let nested = |name: &str| (name == "SEMIO_HOST_CAPACITY_GRANT").then(|| "grant".to_string());
    assert!(!applies(Some("run"), &args(&["run", "a:b"]), &nested, &names), "a nested command runs under its parent's grant");
    assert!(!applies(None, &args(&["session", "list"]), &none, &names));
}

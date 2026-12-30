//! 🧪 Logical ownership model; not a framework issuer or physical effect test.
use std::sync::Arc;

struct Host { actor: Option<Arc<str>>, source: u64, cancelled: bool, worker: Option<Worker> }
struct Worker { actor: Arc<str>, source: u64 }

impl Host {
    fn lend(&mut self, source: u64, candidate: &Arc<str>, funded: bool) -> &'static str {
        let Some(actor) = self.actor.as_ref() else { return "refuse"; };
        if self.cancelled || self.source != source || !Arc::ptr_eq(actor, candidate) || self.worker.is_some() { return "refuse"; }
        if !funded { return "wait"; }
        self.worker = Some(Worker { actor: Arc::clone(actor), source });
        "ok"
    }
    fn publish(&self, source: u64, publication_actor: &Arc<str>) -> &'static str {
        let (Some(actor), Some(worker)) = (self.actor.as_ref(), self.worker.as_ref()) else { return "refuse"; };
        if self.cancelled || self.source != source || worker.source != source || !Arc::ptr_eq(actor, &worker.actor) || !Arc::ptr_eq(actor, publication_actor) { return "refuse"; }
        "ok"
    }
}

fn run(case: &str) -> &'static str {
    let original: Arc<str> = Arc::from("actor-original");
    let other: Arc<str> = Arc::from("actor-original");
    let mut host = Host { actor: Some(Arc::clone(&original)), source: 7, cancelled: false, worker: None };
    if case == "cancel-before-alias" { host.cancelled = true; }
    let source = if case == "foreign-source" { 8 } else { 7 };
    let candidate = if case == "equal-text-foreign-owner" { &other } else { &original };
    let count = Arc::strong_count(&original);
    let result = host.lend(source, candidate, case != "denied-alias");
    if result != "ok" {
        assert!(host.worker.is_none());
        assert_eq!(Arc::strong_count(&original), count);
        return result;
    }
    assert!(Arc::ptr_eq(&host.worker.as_ref().unwrap().actor, &original));
    match case {
        "conflicting-publication" => host.publish(7, &other),
        "preview-no-publication" => { host.worker.take(); assert!(host.actor.is_some()); "ok" },
        "worker-closes-first" => { host.worker.take(); assert_eq!(Arc::strong_count(&original), count); assert!(host.actor.is_some()); "ok" },
        "host-closes-first" => { host.actor.take(); assert_eq!(host.worker.as_ref().unwrap().actor.as_ref(), "actor-original"); host.worker.take(); assert_eq!(Arc::strong_count(&original), 1); "ok" },
        _ => host.publish(7, &original),
    }
}

fn main() { let case = std::env::args().nth(1).expect("case"); println!("{}", run(&case)); }

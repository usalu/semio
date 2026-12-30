//! 🧪️ Runs neutral deferred-dispatch cases against the ticket-only Rust gate.
#[path = "sparse-thumbnail-dispatch.rs"] mod dispatch;
use dispatch::{Outcome, SparseDispatch};
use std::collections::BTreeMap;

fn main() {
    let mut gate = SparseDispatch::<u8>::default(); let mut tickets = BTreeMap::new(); let mut saved = BTreeMap::new(); let mut events = Vec::new();
    for step in std::env::args().skip(1) {
        let parts: Vec<_> = step.split(':').collect(); let scope = parts[1].as_bytes()[0];
        let ticket = tickets.get(&scope).copied().unwrap_or(0);
        let value = match parts[0] {
            "visit" => { gate.visit(scope); "placeholder".to_owned() },
            "effect" => match gate.effect(scope) { Some(issued) => { tickets.insert(scope, issued); format!("effect:{issued}") }, None => "none".into() },
            "admit" => label(gate.admit(ticket, scope)).into(),
            "save" => { saved.insert(scope, ticket); "saved".into() },
            "admit-saved" => label(gate.admit(saved.get(&scope).copied().unwrap_or(0), scope)).into(),
            "complete" => label(gate.complete(ticket, scope)).into(),
            "cancel" => label(gate.cancel(ticket)).into(),
            "retire" => label(gate.retired(ticket, scope, parts[2] == "yes")).into(),
            _ => panic!("unknown fixture step"),
        };
        events.push(value);
    }
    print!("["); for (index, event) in events.iter().enumerate() { if index != 0 { print!(",") } print!("\"{event}\"") } println!("]");
}
fn label(outcome: Outcome) -> &'static str { match outcome { Outcome::Refused => "refuse", Outcome::Started => "started", Outcome::Closing => "closing", Outcome::Waiting => "waiting", Outcome::Refresh => "refresh", Outcome::None => "none" } }

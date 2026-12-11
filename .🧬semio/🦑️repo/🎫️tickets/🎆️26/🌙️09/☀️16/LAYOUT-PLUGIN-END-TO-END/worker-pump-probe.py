"""Exercise the actual conditional pump method and timer wheel without Cargo."""

import json
from pathlib import Path

ticket = Path(__file__).resolve().parent
async_root = ticket.parents[6] / "🧰️framework/🔨️modules/⏳️async"
pool = (async_root / "🕸️wasm-pool/🦀️.rs").read_text()
start = pool.index("    pub fn pump_if_pending(")
end = pool.index("\n    }", start) + len("\n    }")
method = pool[start:end]
timer_path = json.dumps(str(async_root / "⏰️timer-wheel/🦀️.rs"), ensure_ascii=False)
fixture = json.loads((async_root / "🧪️tests/🧫️fixtures/⏱️conditional-worker-pump.json").read_text())


def maybe(value):
    return f"Some({value})" if value is not None else "None"


turns = ",\n".join(
    f'({maybe(turn["now"])}, {str("job" in turn).lower()}, {maybe(turn.get("timer"))}, {turn["reads"]}, &{json.dumps(turn["delivered"])})'
    for turn in fixture["pumps"]
)
probe = r"""
#![allow(dead_code)]
use std::{cell::RefCell, collections::VecDeque, sync::{Arc, Mutex}};
#[path = TIMER_PATH]
mod timer;

struct Pool {
    timers: timer::TimerWheel,
    jobs: RefCell<VecDeque<Box<dyn FnOnce()>>>,
}

impl Pool {
    fn timer(&self) -> &timer::TimerWheel { &self.timers }
    fn has_pending_work(&self) -> bool { !self.jobs.borrow().is_empty() }
    fn pump(&self, now: u64) -> bool {
        self.timers.fire_due_batch(now, timer::TIMER_ACTIONS_PER_POOL_TURN);
        if let Some(job) = self.jobs.borrow_mut().pop_front() { job(); }
        self.has_pending_work()
    }

    PUMP_METHOD
}

fn main() {
    let turns: &[(Option<u64>, bool, Option<u64>, usize, &[&str])] = &[TURNS];
    let pool = Pool { timers: timer::TimerWheel::new(), jobs: RefCell::new(VecDeque::new()) };
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut reads = 0;
    for &(now, job, timer, expected_reads, expected_events) in turns {
        if job {
            let seen = seen.clone();
            pool.jobs.borrow_mut().push_back(Box::new(move || seen.lock().unwrap().push("queued")));
        }
        if let Some(deadline) = timer {
            let seen = seen.clone();
            pool.timers.schedule_callback(deadline, Box::new(move || seen.lock().unwrap().push("timer")));
        }
        let before = reads;
        let result = pool.pump_if_pending(|| { reads += 1; now });
        assert_eq!(result.is_some(), reads != before && now.is_some());
        assert_eq!(reads, expected_reads);
        assert_eq!(&*seen.lock().unwrap(), expected_events);
    }
    println!("Passed seven conditional pump turns with the production timer wheel");
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
(generated / "worker-pump-probe.rs").write_text(
    probe.replace("TIMER_PATH", timer_path).replace("PUMP_METHOD", method).replace("TURNS", turns)
)

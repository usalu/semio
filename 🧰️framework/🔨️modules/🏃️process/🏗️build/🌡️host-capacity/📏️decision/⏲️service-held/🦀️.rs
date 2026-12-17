//! ⏲️ What a waiting request can count on while long-lived services keep their memory, and how long it may wait for more.
//! @see ../../🧪️tests/⏲️service-held/🟦️.ts
//! @see ../../⛓️hold-and-wait/🟦️.ts
use super::{fraction, observation, reserved, Field, Number};
use serde_json::Value;

/// 🛎️ One long-lived grant that keeps its memory until someone stops it.
#[derive(Clone, Debug, PartialEq)]
pub struct Holder { pub label: String, pub jobs: u64, pub megabytes: Number }

/// 🧮️ The most the host could give one request with every short run ended and the long-lived grants still running (`soon`), the memory those grants book (`held`) and who holds it, largest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Hold { pub soon: Number, pub held: Number, pub holders: Vec<Holder> }

/// 🔗️ Whether the grant lives until someone stops it (an operation of `wait.longLivedOperations`).
pub fn long_lived(policy: &Value, grant: &Value) -> bool {
    policy["wait"]["longLivedOperations"].as_array().is_some_and(|names| names.iter().any(|name| name.as_str() == grant.named("operation")))
}

/// 🧮️ The ceiling of `ledger` on `host` above `floor` when only the long-lived grants stay.
pub fn hold(policy: &Value, host: &Value, ledger: &[Value], floor: Number) -> Hold {
    let total = host.number("totalMegabytes");
    let (long, short): (Vec<&Value>, Vec<&Value>) = ledger.iter().filter(|grant| !grant.has("lentSinceMs") && !grant.has("nestedIn")).partition(|grant| long_lived(policy, grant));
    let drained = (host.number("availableMegabytes") + observation::total(short.iter().copied(), |_| 0.)).min(total) - floor;
    let share = fraction((total - floor).max(0.), policy["memory"].number("budgetBasisPoints")).floor();
    let held = long.iter().map(|grant| reserved(grant)).sum::<Number>();
    let mut holders: Vec<Holder> = long.iter().map(|grant| Holder {
        label: grant.named("label").map_or_else(|| format!("{} {}", grant.text("operation"), &grant.text("id")[..grant.text("id").len().min(6)]), str::to_owned),
        jobs: grant.number("jobs") as u64, megabytes: reserved(grant),
    }).collect();
    holders.sort_by(|a, b| b.megabytes.total_cmp(&a.megabytes).then_with(|| a.label.cmp(&b.label)));
    Hold { soon: drained.min(share - held).floor().max(0.), held, holders }
}

/// 🚧️ Whether a request of least need `least` waits on services: some long-lived grant runs and the need exceeds what could free up without it.
pub fn blocked(hold: &Hold, least: Number) -> bool { !hold.holders.is_empty() && least > hold.soon }

/// ⏱️ The time a request waited while blocked by services, summed over its whole wait: an interval counts once its end shows the request blocked, at most `cap` per step (a suspended machine does not count), and memory that comes back for a moment never restarts the sum.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clock { milliseconds: u64, at: Option<u64> }

impl Clock {
    pub fn advance(&mut self, blocked: bool, now: u64, cap: u64) -> u64 {
        if let (true, Some(at)) = (blocked, self.at) { self.milliseconds += now.saturating_sub(at).min(cap); }
        self.at = Some(now);
        self.milliseconds
    }
}

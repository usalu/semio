//! ⏲️ Bounds the wait of a request for memory: it ends in an actionable refusal once admission is no longer plausibly reachable, either because even an empty ledger could not give the least it needs (the old rule, restarted by memory that comes back for a moment) or because long-lived services keep it from it for longer than the policy allows (summed over the whole wait, never restarted).
//! @see ../../../🧪️tests/⏲️service-held/🟦️.ts
use super::{notice::{self, Capacity, Services}, Error, Value, Wait};
use semio_framework_capacity_decision::service_held::Clock;

/// ⏱️ The two clocks of one waiting request.
#[derive(Default)]
pub(super) struct Bound { unreachable_since: Option<u64>, services: Clock }

impl Bound {
    /// 🌅️ The request waits for another reason or was admitted: nothing stands in its way at `now`, the unreachable count restarts and the time already spent on services stays.
    pub(super) fn clear(&mut self, policy: &Value, now: u64) {
        self.unreachable_since = None;
        self.services.advance(false, now, heartbeat(policy));
    }

    /// 🧑‍⚖️ Judges one wait of a request that cannot be served at `now`: refuses it when the unreachable time or the service limit is spent, else keeps it waiting with the services named in its progress lines.
    pub(super) fn judge(&mut self, policy: &Value, operation: &str, mut capacity: Capacity, unreachable: Option<notice::Unreachable>, services: Option<Services>, now: u64) -> Result<Wait, Error> {
        let wait = &policy["wait"];
        match &unreachable {
            Some(facts) => {
                let since = *self.unreachable_since.get_or_insert(now);
                if wait["unreachableMilliseconds"].as_u64().is_some_and(|limit| now.saturating_sub(since) >= limit) {
                    return Err(Error::Refused(notice::unreachable_refusal(operation, facts, now.saturating_sub(since))));
                }
            }
            None => self.unreachable_since = None,
        }
        let spent = self.services.advance(services.is_some(), now, heartbeat(policy));
        if let (Some(services), Some(limit)) = (services, wait["serviceHeldMilliseconds"].as_u64()) {
            let services = services.spent(spent, limit);
            if spent >= limit { return Err(Error::Refused(services.refusal(operation))); }
            capacity.behind_services(services);
        }
        Ok(Wait::Capacity(capacity))
    }
}

fn heartbeat(policy: &Value) -> u64 { policy["wait"]["heartbeatMilliseconds"].as_u64().unwrap_or_default() }

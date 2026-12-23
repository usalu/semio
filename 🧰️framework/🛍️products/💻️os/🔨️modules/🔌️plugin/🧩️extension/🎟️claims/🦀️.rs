//! 🎟️ Session claims: what each requester session still holds of an extension's objects, and what that keeps alive.

use std::collections::{BTreeMap, BTreeSet};

use semio_framework::{Fault, FaultCode, FaultOrigin};

/// 📨️ One session's statement of every handle it still holds; no handles means the session ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionClaim {
    pub session: String,
    pub handles: Vec<String>,
}

impl ExtensionClaim {
    /// 📥️ Reads the reserved capability's `{session, handles}` payload.
    pub fn parse(request: &[u8]) -> Result<Self, Fault> {
        let refuse = || Fault::new(FaultOrigin::Plugin, FaultCode::new("extension.claims.bad-request"), "claims require a session and a list of handles");
        let value = semio_framework_pack_json::parse_bytes(request, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| refuse())?;
        let session = value.get("session").and_then(|session| session.as_str()).filter(|session| !session.is_empty()).ok_or_else(refuse)?;
        let handles = value.get("handles").and_then(|handles| handles.as_array()).ok_or_else(refuse)?;
        let handles = handles.iter().map(|handle| handle.as_str().map(str::to_string).ok_or_else(refuse)).collect::<Result<_, _>>()?;
        Ok(Self { session: session.to_string(), handles })
    }
}

/// 📒️ Claims for objects that carry no creation order: a running evaluation keeps everything made since it began.
#[derive(Default)]
pub struct ExtensionClaimLedger {
    held: BTreeMap<String, BTreeSet<String>>,
    pending: BTreeMap<String, BTreeSet<String>>,
}

impl ExtensionClaimLedger {
    /// 🚦️ Remembers what existed when `session` started evaluating; later calls before its claim change nothing.
    pub fn begin(&mut self, session: &str, existing: impl FnOnce() -> BTreeSet<String>) {
        if !self.pending.contains_key(session) {
            self.pending.insert(session.to_string(), existing());
        }
    }

    /// 🧽️ Replaces what the claiming session holds and returns the objects to keep out of `existing`.
    pub fn claim(&mut self, claim: &ExtensionClaim, existing: &BTreeSet<String>) -> Vec<String> {
        self.pending.remove(&claim.session);
        if claim.handles.is_empty() {
            self.held.remove(&claim.session);
        } else {
            self.held.insert(claim.session.clone(), claim.handles.iter().cloned().collect());
        }
        existing.iter().filter(|handle| self.held.values().any(|held| held.contains(*handle)) || self.pending.values().any(|before| !before.contains(*handle))).cloned().collect()
    }
}

/// 🔢️ Numbers sessions for stores that track claimants by integer.
#[derive(Default)]
pub struct ExtensionSessionTickets {
    tickets: BTreeMap<String, u64>,
    issued: u64,
}

impl ExtensionSessionTickets {
    pub fn ticket(&mut self, session: &str) -> u64 {
        if let Some(ticket) = self.tickets.get(session) {
            return *ticket;
        }
        self.issued += 1;
        self.tickets.insert(session.to_string(), self.issued);
        self.issued
    }

    pub fn forget(&mut self, session: &str) {
        self.tickets.remove(session);
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

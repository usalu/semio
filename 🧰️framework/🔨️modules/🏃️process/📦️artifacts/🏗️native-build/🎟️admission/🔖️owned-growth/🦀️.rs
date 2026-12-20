//! 🔖 The wrapper's optional closed protocol for an authenticated native Cargo attempt.

pub(super) fn input_digest_is_exact(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// 🪪 The exact capability delivered by the owned attempt launcher.
pub(crate) struct Capability {
    attempt: u64,
    source_digest: String,
    input_digest: String,
}

impl Capability {
    /// 🔒 Checks the material carried by a verified owned launch.
    pub(super) fn verified(attempt: u64, source_digest: String, input_digest: String) -> Option<Self> {
        ((1..=9_007_199_254_740_991).contains(&attempt) && input_digest_is_exact(&source_digest) && input_digest_is_exact(&input_digest)).then_some(Self { attempt, source_digest, input_digest })
    }

    pub(super) fn input_digest(&self) -> &str {
        &self.input_digest
    }

    pub(super) fn frame(&self, op: &str) -> String {
        format!(r#"{{"v":1,"op":"{op}","attempt":{},"sourceDigest":"{}","localInputKey":"{}"}}"#, self.attempt, self.source_digest, self.input_digest)
    }

    pub(super) fn proof(&self) -> String {
        format!("owned-growth {} {} {}", self.attempt, self.source_digest, self.input_digest)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Attaching,
    Waiting,
    Growth,
    Detaching,
    Closed,
}

/// 🛤️ Tracks one authenticated broker connection without retrying its owned submission.
pub(super) struct Client<'a> {
    capability: &'a Capability,
    state: State,
}

impl<'a> Client<'a> {
    pub(super) fn new(capability: &'a Capability) -> Self {
        Self { capability, state: State::Attaching }
    }

    pub(super) fn attached(&mut self, frame: &str) -> bool {
        if self.state != State::Attaching || frame != self.capability.frame("growth-attached") {
            return false;
        }
        self.state = State::Waiting;
        true
    }

    pub(super) fn growth_pending(&mut self, frame: &str) -> bool {
        if !matches!(self.state, State::Waiting | State::Growth) || frame != self.capability.frame("growth-pending") {
            return false;
        }
        self.state = State::Growth;
        true
    }

    pub(super) fn ordinary_queue(&mut self) {
        if self.state == State::Growth {
            self.state = State::Waiting;
        }
    }

    pub(super) fn detach_at_capacity_timeout(&mut self, deadline_reached: bool, cancelled: bool) -> Option<String> {
        if self.state != State::Growth || !deadline_reached || cancelled {
            return None;
        }
        self.state = State::Detaching;
        Some(self.capability.frame("growth-detach"))
    }

    pub(super) fn detached(&mut self, frame: &str) -> bool {
        if self.state != State::Detaching {
            return false;
        }
        self.state = State::Closed;
        frame == self.capability.frame("growth-detached")
    }
}

/// 🚫 Reads a closed refusal from the broker's owned extension.
pub(super) fn refusal(line: &str) -> Option<std::io::Error> {
    let message = match line {
        r#"{"v":1,"op":"growth-refused","reason":"unit-authority"}"# =>
            "compiler unit lacks current owned broker authority / Compiler-Einheit hat keine aktuelle eigene Broker-Berechtigung",
        r#"{"v":1,"op":"growth-refused","reason":"unqualified-growth"}"# =>
            "owned compiler exceeds its parent booking and authenticated growth is unavailable / Eigener Compiler überschreitet seine übergeordnete Zuteilung und authentifiziertes Wachstum ist nicht verfügbar",
        _ => return None,
    };
    Some(std::io::Error::new(std::io::ErrorKind::PermissionDenied, message))
}

/// 🚫 Reads the reserved private CLI argument from the authored protocol.
pub(super) fn reserved_argument() -> Option<&'static str> {
    let schema = include_str!("🔌️delivery/🧬️schema/🔣️.json");
    let (_, after) = schema.split_once("\"argument\":")?;
    if after.contains("\"argument\":") { return None; }
    let value = after.trim_start().strip_prefix('"')?.split_once('"')?.0;
    (value.starts_with("--") && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')).then_some(value)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

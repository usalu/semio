//! 🔐️ Unpublished native bridge handoff state. A protected issuer and transport must own entry.

use super::AgentBridgeConfig;
use serde::Deserialize;

const MAX_HANDOFF_BYTES: usize = 4096;
const HANDOFF_SCHEMA: &str = "semio.native.bridge-handoff/v1";

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum NativeBridgeFrame {
    #[serde(rename = "offer")]
    Offer { schema: String, generation: u32, url: String, proof: String },
    #[serde(rename = "withdraw")]
    Withdraw { schema: String, generation: u32 },
}

pub(crate) enum NativeBridgeChange<'a> {
    Offer { url: &'a str, proof: &'a str },
    Withdraw,
}

#[derive(Default)]
pub(crate) struct NativeBridgeHandoff {
    generation: u32,
}

impl NativeBridgeHandoff {
    pub(crate) fn decode_and_apply(&mut self, frame: &[u8]) -> Result<Option<AgentBridgeConfig>, &'static str> {
        if frame.len() > MAX_HANDOFF_BYTES { return Err("bridge handoff too large"); }
        match serde_json::from_slice::<NativeBridgeFrame>(frame).map_err(|_| "invalid bridge handoff")? {
            NativeBridgeFrame::Offer { schema, generation, url, proof } if schema == HANDOFF_SCHEMA => self.apply(generation, NativeBridgeChange::Offer { url: &url, proof: &proof }),
            NativeBridgeFrame::Withdraw { schema, generation } if schema == HANDOFF_SCHEMA => self.apply(generation, NativeBridgeChange::Withdraw),
            _ => Err("invalid bridge handoff schema"),
        }
    }

    pub(crate) fn apply(&mut self, generation: u32, change: NativeBridgeChange<'_>) -> Result<Option<AgentBridgeConfig>, &'static str> {
        if generation == 0 || generation <= self.generation { return Err("stale bridge handoff"); }
        let next = match change {
            NativeBridgeChange::Withdraw => None,
            NativeBridgeChange::Offer { url, proof } => {
                let port = url.strip_prefix("ws://127.0.0.1:").and_then(|s| s.strip_suffix("/bridge")).ok_or("bridge must be loopback")?;
                if port.is_empty() || port.starts_with('0') || !port.bytes().all(|b| b.is_ascii_digit()) || port.parse::<u16>().ok().filter(|p| *p != 0).is_none() { return Err("invalid bridge port"); }
                if proof.is_empty() || proof.len() > super::AGENT_BRIDGE_FIELD_MAX_BYTES || !proof.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')) { return Err("invalid bridge proof"); }
                Some(AgentBridgeConfig::admit(url, proof).map_err(|_| "invalid bridge config")?)
            }
        };
        self.generation = generation;
        Ok(next)
    }
}

pub(crate) enum NativeBridgeInputStep {
    Pending { consumed: usize },
    Applied { consumed: usize, config: Option<AgentBridgeConfig> },
}

pub(crate) struct NativeBridgeInput {
    handoff: NativeBridgeHandoff,
    header: [u8; 4],
    header_len: usize,
    payload: [u8; MAX_HANDOFF_BYTES],
    payload_len: usize,
    expected: usize,
    closed: bool,
}

impl Default for NativeBridgeInput {
    fn default() -> Self {
        Self { handoff: NativeBridgeHandoff::default(), header: [0; 4], header_len: 0, payload: [0; MAX_HANDOFF_BYTES], payload_len: 0, expected: 0, closed: false }
    }
}

impl NativeBridgeInput {
    pub(crate) fn feed(&mut self, input: &[u8]) -> Result<NativeBridgeInputStep, &'static str> {
        if self.closed { return Err("bridge input closed"); }
        let mut used = 0;
        while self.header_len < self.header.len() && used < input.len() {
            self.header[self.header_len] = input[used];
            self.header_len += 1;
            used += 1;
        }
        if self.header_len < self.header.len() { return Ok(NativeBridgeInputStep::Pending { consumed: used }); }
        if self.expected == 0 {
            self.expected = u32::from_be_bytes(self.header) as usize;
            if self.expected == 0 || self.expected > MAX_HANDOFF_BYTES { self.close(); return Err("invalid bridge frame length"); }
        }
        let count = (self.expected - self.payload_len).min(input.len() - used);
        self.payload[self.payload_len..self.payload_len + count].copy_from_slice(&input[used..used + count]);
        self.payload_len += count;
        used += count;
        if self.payload_len < self.expected { return Ok(NativeBridgeInputStep::Pending { consumed: used }); }
        let result = self.handoff.decode_and_apply(&self.payload[..self.expected]);
        self.payload[..self.expected].fill(0);
        self.header.fill(0);
        self.header_len = 0;
        self.payload_len = 0;
        self.expected = 0;
        match result {
            Ok(config) => Ok(NativeBridgeInputStep::Applied { consumed: used, config }),
            Err(error) => { self.close(); Err(error) }
        }
    }

    pub(crate) fn close(&mut self) {
        self.closed = true;
        self.header.fill(0);
        self.payload.fill(0);
        self.header_len = 0;
        self.payload_len = 0;
        self.expected = 0;
    }
}

impl Drop for NativeBridgeInput {
    fn drop(&mut self) { self.close(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_handoff_cases_and_stale_generation() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let message = &row["message"];
            let result = NativeBridgeHandoff::default().decode_and_apply(&serde_json::to_vec(message).unwrap()).is_ok();
            assert_eq!(result, row["valid"].as_bool().unwrap(), "{}", row["name"]);
        }
        let mut state = NativeBridgeHandoff::default();
        assert!(state.apply(2, NativeBridgeChange::Withdraw).is_ok());
        assert!(state.apply(2, NativeBridgeChange::Withdraw).is_err());
        assert!(state.apply(1, NativeBridgeChange::Withdraw).is_err());
        assert!(state.apply(3, NativeBridgeChange::Withdraw).is_ok());
        let duplicate = br#"{"schema":"semio.native.bridge-handoff/v1","generation":4,"generation":5,"kind":"withdraw"}"#;
        assert!(state.decode_and_apply(duplicate).is_err());
        assert!(state.decode_and_apply(&vec![b' '; MAX_HANDOFF_BYTES + 1]).is_err());
        assert!(state.apply(4, NativeBridgeChange::Withdraw).is_ok());
    }

    #[test]
    fn decoded_rotation_and_withdrawal_drive_the_real_dialer() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️rotation.json")).unwrap();
        let mut handoff = NativeBridgeHandoff::default();
        let mut dialer = super::super::AgentBridgeDialer::default();
        let mut state = super::super::AgentBridgeState::default();
        for row in rows.as_array().unwrap() {
            let result = handoff.decode_and_apply(&serde_json::to_vec(&row["message"]).unwrap());
            assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap());
            let changed = result.map(|config| dialer.set_config(config, &mut state)).unwrap_or(false);
            assert_eq!(changed, row["changed"].as_bool().unwrap());
            assert_eq!(dialer.is_armed(), row["armed"].as_bool().unwrap());
        }
        assert_eq!(dialer.turn(&mut state, super::super::AgentBridgeSocketState::Absent, 0.0), super::super::AgentBridgeDialTurn::Idle);
    }

    #[test]
    fn framed_input_handles_every_split_and_fails_closed() {
        let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema.json")).unwrap();
        assert_eq!(schema["x-framing"]["lengthPrefix"], "u32-big-endian");
        assert_eq!(schema["x-framing"]["maximumBytes"], MAX_HANDOFF_BYTES);
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️rotation.json")).unwrap();
        let message = serde_json::to_vec(&rows[0]["message"]).unwrap();
        let mut packet = (message.len() as u32).to_be_bytes().to_vec();
        packet.extend_from_slice(&message);
        for split in 0..packet.len() {
            let mut input = NativeBridgeInput::default();
            assert!(matches!(input.feed(&packet[..split]), Ok(NativeBridgeInputStep::Pending { consumed }) if consumed == split));
            assert!(matches!(input.feed(&packet[split..]), Ok(NativeBridgeInputStep::Applied { consumed, config: Some(_) }) if consumed == packet.len() - split));
        }
        let mut joined = packet.clone();
        joined.extend_from_slice(&packet);
        let mut input = NativeBridgeInput::default();
        assert!(matches!(input.feed(&joined), Ok(NativeBridgeInputStep::Applied { consumed, .. }) if consumed == packet.len()));
        assert!(input.feed(&joined[packet.len()..]).is_err());
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️framing.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let mut input = NativeBridgeInput::default();
            let header = (row["length"].as_u64().unwrap() as u32).to_be_bytes();
            assert_eq!(input.feed(&header).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        }
        let mut input = NativeBridgeInput::default();
        assert!(input.feed(&((MAX_HANDOFF_BYTES as u32 + 1).to_be_bytes())).is_err());
        assert!(input.feed(&packet).is_err());
        let mut input = NativeBridgeInput::default();
        assert!(matches!(input.feed(&packet[..3]), Ok(NativeBridgeInputStep::Pending { .. })));
        input.close();
        assert!(input.feed(&packet[3..]).is_err());
    }
}

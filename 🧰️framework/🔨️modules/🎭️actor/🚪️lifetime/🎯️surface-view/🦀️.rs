use super::{read_unsigned, ActorInstanceLifetime};

pub const SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES: usize = 512;
pub const SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES: usize = 1 + 10 + 5 + 10 + 10 + 10 + 1 + 2 + SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorSurfaceViewReceipt {
    pub lifetime: ActorInstanceLifetime,
    surface: [u8; SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES],
    surface_len: u16,
    pub view_sequence: u64,
    pub revision: u64,
    pub changed: bool,
}

impl ActorSurfaceViewReceipt {
    pub fn new(lifetime: ActorInstanceLifetime, surface: &str, view_sequence: u64, revision: u64, changed: bool) -> Result<Self, &'static str> {
        let bytes = surface.as_bytes();
        if !lifetime.is_valid() || bytes.is_empty() || bytes.len() > SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES || bytes.iter().any(|byte| *byte < 32 || *byte == 127) {
            return Err("surface-view.invalid-authority");
        }
        let mut stored = [0; SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES];
        stored[..bytes.len()].copy_from_slice(bytes);
        Ok(Self { lifetime, surface: stored, surface_len: bytes.len() as u16, view_sequence, revision, changed })
    }

    pub fn surface(&self) -> &str {
        std::str::from_utf8(&self.surface[..usize::from(self.surface_len)]).expect("surface receipt admits utf8")
    }

    pub fn encode(&self, out: &mut [u8; SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES]) -> Result<usize, &'static str> {
        if !self.lifetime.is_valid() { return Err("surface-view.invalid-authority") }
        let mut at = 0;
        out[at] = 1; at += 1;
        for mut value in [self.lifetime.activation_generation, u64::from(self.lifetime.instance_id), self.lifetime.guest_lifetime, self.view_sequence, self.revision] {
            loop { let byte = (value & 127) as u8; value >>= 7; out[at] = byte | if value == 0 { 0 } else { 128 }; at += 1; if value == 0 { break } }
        }
        out[at] = u8::from(self.changed); at += 1;
        let mut length = u64::from(self.surface_len);
        loop { let byte = (length & 127) as u8; length >>= 7; out[at] = byte | if length == 0 { 0 } else { 128 }; at += 1; if length == 0 { break } }
        let count = usize::from(self.surface_len); out[at..at + count].copy_from_slice(&self.surface[..count]); Ok(at + count)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.is_empty() || bytes.len() > SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES || bytes[0] != 1 { return Err("surface-view.envelope") }
        let mut at = 1;
        let activation_generation = read_unsigned(bytes, &mut at, u64::MAX, true)?;
        let instance_id = read_unsigned(bytes, &mut at, u64::from(u32::MAX), false)? as u32;
        let guest_lifetime = read_unsigned(bytes, &mut at, u64::MAX, true)?;
        let view_sequence = read_unsigned(bytes, &mut at, u64::MAX, false)?;
        let revision = read_unsigned(bytes, &mut at, u64::MAX, false)?;
        let changed = match bytes.get(at) { Some(0) => false, Some(1) => true, _ => return Err("surface-view.disposition") }; at += 1;
        let length = read_unsigned(bytes, &mut at, SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES as u64, true)? as usize;
        let end = at.checked_add(length).ok_or("surface-view.overflow")?;
        if end != bytes.len() { return Err("surface-view.extent") }
        let surface = std::str::from_utf8(&bytes[at..end]).map_err(|_| "surface-view.utf8")?;
        Self::new(ActorInstanceLifetime { activation_generation, instance_id, guest_lifetime }, surface, view_sequence, revision, changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[semio_framework_async_macros::async_test]
    async fn actor_turn_preserves_bounded_surface_view_receipt() {
        let lifetime = ActorInstanceLifetime { activation_generation: 1, instance_id: 7, guest_lifetime: 2 };
        let receipt = ActorSurfaceViewReceipt::new(lifetime, "7:results", u64::MAX, 4, false).unwrap();
        let mut fixed = [0; SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES];
        let length = receipt.encode(&mut fixed).unwrap();
        let turn = crate::TurnResult {
            retained_receipt: serde_json::from_str(include_str!("../../🎟️retained-turn/🧪️tests/🧫️fixtures/🔣️.json")).unwrap(),
            ui_patches: vec![], effects: vec![], command_ingress: vec![], cold_pair_ingress: Default::default(),
            lifecycle_receipt: None, ui_patch_receipt: None, surface_view_receipt: Some(fixed[..length].to_vec()),
            next_wake: None, status: crate::TurnStatus::Idle, usage: Default::default(),
        };
        let mut bytes = Vec::new(); turn.pack_encode(&mut bytes).await.unwrap();
        assert_eq!(crate::TurnResult::pack_decode(&bytes, &mut 0).await.unwrap(), turn);
        let mut forged = turn.clone(); forged.surface_view_receipt = Some(vec![1, 2]);
        let mut untouched = vec![9]; assert!(forged.pack_encode(&mut untouched).await.is_err()); assert_eq!(untouched, [9]);
    }

    #[test]
    fn surface_view_receipt_matches_neutral_bytes_and_rejects_malformed_authority() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let row = &fixture["receipt"];
        let lifetime = ActorInstanceLifetime {
            activation_generation: row["lifetime"]["activationGeneration"].as_str().unwrap().parse().unwrap(),
            instance_id: row["lifetime"]["instanceId"].as_u64().unwrap() as u32,
            guest_lifetime: row["lifetime"]["guestLifetime"].as_str().unwrap().parse().unwrap(),
        };
        let receipt = ActorSurfaceViewReceipt::new(lifetime, row["surface"].as_str().unwrap(), 3, 4, false).unwrap();
        let mut bytes = [0; SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES];
        let length = receipt.encode(&mut bytes).unwrap();
        assert_eq!(&bytes[..length], serde_json::from_value::<Vec<u8>>(fixture["bytes"].clone()).unwrap());
        assert_eq!(ActorSurfaceViewReceipt::decode(&bytes[..length]).unwrap(), receipt);
        assert!(ActorSurfaceViewReceipt::decode(&bytes[..length - 1]).is_err());
        let mut invalid = bytes; invalid[6] = 2;
        assert!(ActorSurfaceViewReceipt::decode(&invalid[..length]).is_err());
        assert!(ActorSurfaceViewReceipt::new(lifetime, "7:\0bad", 3, 4, false).is_err());
        let mut forged = receipt.clone(); forged.lifetime.activation_generation = 0; let before = bytes;
        assert!(forged.encode(&mut bytes).is_err()); assert_eq!(bytes, before);
        let maximum = ActorSurfaceViewReceipt::new(ActorInstanceLifetime { activation_generation: u64::MAX, instance_id: u32::MAX, guest_lifetime: u64::MAX }, "界", u64::MAX, u64::MAX, true).unwrap();
        let max_length = maximum.encode(&mut bytes).unwrap();
        assert_eq!(ActorSurfaceViewReceipt::decode(&bytes[..max_length]).unwrap(), maximum);
    }
}

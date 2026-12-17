//! 🎟️ Host-issued receipts for one live guest session.

/// 🪪️ A random session nonce and a checked monotonic receipt counter.
pub(super) struct ProjectionReceiptIssuer { nonce: [u8; 16], counter: u128 }

impl ProjectionReceiptIssuer {
    /// 🎲️ Creates a session only when the operating system supplies its nonce.
    pub fn new() -> Result<Self, semio_os_identity::EntropyError> {
        let mut nonce = [0; 16];
        semio_os_identity::fill_entropy(&mut nonce)?;
        Ok(Self { nonce, counter: 0 })
    }

    /// 📨️ Issues one non-reused receipt within this session and fails on counter exhaustion.
    pub fn issue(&mut self) -> Option<[u8; 32]> {
        self.counter = self.counter.checked_add(1)?;
        let mut receipt = [0; 32];
        receipt[..16].copy_from_slice(&self.nonce);
        receipt[16..].copy_from_slice(&self.counter.to_le_bytes());
        Some(receipt)
    }

    /// 🪪️ The session nonce encoded as a stable wire string.
    pub fn session(&self) -> String {
        self.nonce.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts_follow_the_shared_exact_counter_corpus() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧩️artifact-app-frames/🧪️tests/projection-issuer.json")).unwrap();
        let nonce: [u8; 16] = serde_json::from_value(fixture["nonce"].clone()).unwrap();
        let mut issuer = ProjectionReceiptIssuer { nonce, counter: 0 };
        for row in fixture["rows"].as_array().unwrap() {
            let expected: [u8; 32] = serde_json::from_value(row["receipt"].clone()).unwrap();
            assert_eq!(issuer.issue(), Some(expected));
        }
        let mut replacement = ProjectionReceiptIssuer { nonce: [255; 16], counter: 0 };
        assert_ne!(replacement.issue(), Some(serde_json::from_value(fixture["rows"][0]["receipt"].clone()).unwrap()));
        assert_ne!(replacement.session(), issuer.session());
        issuer.counter = u128::MAX;
        assert_eq!(issuer.issue(), None);
        assert_eq!(issuer.counter, u128::MAX);
    }
}

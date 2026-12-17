//! 📍️ Exact, session-bound projection receipts at the MCP boundary.

use super::*;

/// 🪪️ A host session and one opaque owner-issued retained-witness receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ArtifactProjectionIdentityWire {
    pub owner_session: String,
    pub receipt: [u8; 32],
}

impl ArtifactProjectionIdentityWire {
    /// ✅️ Requires the host to name its actual session.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.owner_session.is_empty() { return Err("projection owner session is empty"); }
        Ok(())
    }
}

/// 📸️ A capture bound to the exact host session and owner witness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ArtifactProjectionCaptureWire {
    pub owner_session: String,
    pub receipt: [u8; 32],
    pub snapshot_pack: Vec<u8>,
}

/// 🪪️ Borrowed session and receipt without copying the snapshot.
#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactProjectionIdentityRef<'a> {
    pub owner_session: &'a str,
    pub receipt: &'a [u8; 32],
}

impl ArtifactProjectionCaptureWire {
    /// 🪪️ Borrows the identity that must match before execution and publication.
    pub fn identity(&self) -> ArtifactProjectionIdentityRef<'_> {
        ArtifactProjectionIdentityRef { owner_session: &self.owner_session, receipt: &self.receipt }
    }
    /// ✅️ Requires a nonempty host session.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.owner_session.is_empty() { return Err("projection owner session is empty"); }
        Ok(())
    }
    /// 🛂️ Compares identities; the retained owner must also validate the witness.
    pub fn matches_identity(&self, expected: &ArtifactProjectionIdentityWire) -> bool {
        self.validate().is_ok() && expected.validate().is_ok() && self.owner_session == expected.owner_session && self.receipt == expected.receipt
    }
}

/// 📥️ Parses an exact untrusted JSON assertion.
pub fn parse_projection_identity(value: &serde_json::Value) -> Result<ArtifactProjectionIdentityWire, String> {
    let identity: ArtifactProjectionIdentityWire = serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
    identity.validate().map_err(str::to_string)?;
    Ok(identity)
}

/// 📥️ Parses a capture with a 32-byte receipt.
pub fn parse_projection_capture(value: &serde_json::Value) -> Result<ArtifactProjectionCaptureWire, String> {
    let capture: ArtifactProjectionCaptureWire = serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
    capture.validate().map_err(str::to_string)?;
    Ok(capture)
}

#[cfg(test)]
#[path = "🧪️projection-tests.rs"]
mod tests;

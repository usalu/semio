//! ⚓️ Keeps the boot anchor beside the grants in agreement with the physical boot that every grant carries.
//! @see ../📏️decision/🟦️.ts `hostBootAnchorV1`, the TypeScript reader of the same `boot.json`.
use super::*;
use serde_json::json;

/// ⚓️ The boot instant of the machine and the uptime at which the first process of that boot anchored it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BootAnchor { pub boot_at_ms: u64, pub uptime_ms: u64 }

impl BootAnchor {
    /// 🔎️ Reads the stored text; anything but a closed pair of integers is no anchor.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let row: Value = serde_json::from_slice(bytes).ok()?;
        Some(Self { boot_at_ms: row["bootAtMs"].as_u64()?, uptime_ms: row["uptimeMs"].as_u64()? })
    }

    /// 📝️ The stored text, byte compatible with the TypeScript writer.
    pub fn wire(self) -> Vec<u8> { serde_json::to_vec(&json!({"bootAtMs": self.boot_at_ms, "uptimeMs": self.uptime_ms})).expect("boot anchor") }

    /// ⚖️ The anchor to publish when the stored one cannot belong to the physical boot, `None` when it stays.
    /// A stored anchor stays while the uptime has not run backwards and the physical boot is not later than the anchor and its own uptime plus the tolerance can explain.
    pub fn reconciled(stored: Option<Self>, boot_at_ms: u64, uptime_ms: u64, tolerance_ms: u64) -> Option<Self> {
        let fresh = Self { boot_at_ms: (boot_at_ms + 500) / 1000 * 1000, uptime_ms };
        let Some(kept) = stored else { return Some(fresh); };
        let backwards = uptime_ms < kept.uptime_ms;
        let later = boot_at_ms > kept.boot_at_ms.saturating_add(kept.uptime_ms).saturating_add(tolerance_ms);
        (backwards || later).then_some(fresh)
    }
}

impl LedgerTransaction {
    /// ⚓️ Repairs the boot anchor under the writer lock, so a reader that judges grants by it never reclaims a live grant of this boot.
    pub fn reconcile_boot(&mut self, boot_at_ms: u64) -> io::Result<bool> {
        let Some(uptime_ms) = semio_framework_process_identity::uptime() else { return Ok(false); };
        let name = HOST_SCHEMA["definitions"]["Protocol"]["const"]["bootFile"].as_str().expect("boot anchor file");
        let tolerance = HOST_SCHEMA["definitions"]["Protocol"]["const"]["bootToleranceMilliseconds"].as_u64().expect("boot tolerance");
        let path = self.root.join(name);
        bounded(&path)?;
        let stored = match fs::read(&path) {
            Ok(bytes) if bytes.len() <= LAYOUT.limit => BootAnchor::parse(&bytes),
            Ok(_) => None,
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        let Some(next) = BootAnchor::reconciled(stored, boot_at_ms, uptime_ms, tolerance) else { return Ok(false); };
        self.replace(&self.root, name, &next.wire())?;
        Ok(true)
    }
}

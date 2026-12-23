//! ⚓️ Keeps the boot anchor beside the grants in agreement with the physical boot that every grant carries.
//! @see ../📏️decision/🟦️.ts `hostBootAnchorV1`, the TypeScript reader of the same `boot.json`.
use super::*;
use serde_json::json;

/// ⚓️ The boot instant of the machine, the uptime at which the first process of that boot anchored it and the identity of that boot session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootAnchor { pub boot_at_ms: u64, pub uptime_ms: u64, pub boot_session: Option<String> }

impl BootAnchor {
    /// 🔎️ Reads the stored text; anything without both integers is no anchor.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let row: Value = serde_json::from_slice(bytes).ok()?;
        Some(Self { boot_at_ms: row["bootAtMs"].as_u64()?, uptime_ms: row["uptimeMs"].as_u64()?, boot_session: row["bootSession"].as_str().map(str::to_owned) })
    }

    /// 📝️ The stored text, byte compatible with the TypeScript writer.
    pub fn wire(&self) -> Vec<u8> {
        let mut row = json!({"bootAtMs": self.boot_at_ms, "uptimeMs": self.uptime_ms});
        if let Some(session) = &self.boot_session { row["bootSession"] = session.as_str().into(); }
        serde_json::to_vec(&row).expect("boot anchor")
    }

    /// ⚖️ The anchor to publish when the stored one cannot belong to the running boot, `None` when it stays.
    /// With a readable boot session identity the stored anchor stays exactly when it names it; without one it stays while the uptime has not run backwards and the physical boot is not later than the anchor and its own uptime plus the tolerance can explain.
    /// @see ../../🧪️tests/⚓️boot-anchor/reconcile.json
    pub fn reconciled(stored: Option<Self>, boot_at_ms: u64, uptime_ms: u64, tolerance_ms: u64, session: Option<&str>) -> Option<Self> {
        let fresh = Self { boot_at_ms: (boot_at_ms + 500) / 1000 * 1000, uptime_ms, boot_session: session.map(str::to_owned) };
        let Some(kept) = stored else { return Some(fresh); };
        let another = match session {
            Some(session) => kept.boot_session.as_deref() != Some(session),
            None => uptime_ms < kept.uptime_ms || boot_at_ms > kept.boot_at_ms.saturating_add(kept.uptime_ms).saturating_add(tolerance_ms),
        };
        another.then_some(fresh)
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
        let Some(next) = BootAnchor::reconciled(stored, boot_at_ms, uptime_ms, tolerance, semio_framework_process_identity::boot_session().as_deref()) else { return Ok(false); };
        self.replace(&self.root, name, &next.wire())?;
        Ok(true)
    }
}

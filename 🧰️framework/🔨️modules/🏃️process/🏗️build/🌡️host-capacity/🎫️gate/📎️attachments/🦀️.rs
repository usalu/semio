//! 📎 Registers process roots on the physical reservation that samples them.

use super::{GrantIdentity, HOST_SCHEMA, LAYOUT, LedgerTransaction, invalid, record_schema};
use serde_json::{Value, json};
use std::io;
use std::time::Duration;

/// 🌱 One independently sampled process tree's kernel identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantProcessAttachment {
    pub pid: u64,
    pub start_ms: u64,
    pub boot_at_ms: u64,
}

impl GrantProcessAttachment {
    fn parse(value: &Value) -> io::Result<Self> {
        let field = |key| value[key].as_u64().ok_or_else(invalid);
        Ok(Self { pid: field("pid")?, start_ms: field("startMs")?, boot_at_ms: field("bootAtMs")? })
    }

    fn wire(&self) -> Value {
        json!({"pid": self.pid, "startMs": self.start_ms, "bootAtMs": self.boot_at_ms})
    }

    /// 🪪 Compares births exactly, allowing the protocol tolerance for the host boot clock.
    pub fn same_process(self, other: Self) -> bool {
        self.pid == other.pid && self.start_ms == other.start_ms && same_boot(self.boot_at_ms, other.boot_at_ms)
    }
}

#[path = "ownership.rs"]
mod ownership;
pub(crate) use ownership::overlaps_credit;

fn same_boot(first: u64, second: u64) -> bool {
    let tolerance = HOST_SCHEMA["definitions"]["Protocol"]["const"]["bootToleranceMilliseconds"]
        .as_u64().expect("boot tolerance");
    first.abs_diff(second) <= tolerance
}

pub(super) fn mode() -> &'static Value {
    &HOST_SCHEMA["definitions"]["Grant"]["properties"]["processAttachmentMode"]["const"]
}

fn roots(row: &Value) -> io::Result<Vec<GrantProcessAttachment>> {
    row["attachments"].as_array().into_iter().flatten().map(GrantProcessAttachment::parse).collect()
}

pub(super) fn validate_roots(row: &Value) -> io::Result<()> {
    if row.get("attachments").is_none() {
        return Ok(());
    }
    let boot = row["bootAtMs"].as_u64().ok_or_else(invalid)?;
    let roots = roots(row)?;
    if row["processAttachmentMode"] != *mode()
        || roots.iter().any(|root| !same_boot(boot, root.boot_at_ms))
        || roots.windows(2).any(|pair| pair[0].pid >= pair[1].pid)
    {
        return Err(invalid());
    }
    Ok(())
}

impl LedgerTransaction {
    /// 📂 Reads the monitor roster and revision only for the same admitted owner.
    pub fn process_attachments(
        &self, id: &str, expected: GrantIdentity,
    ) -> io::Result<Option<(u64, Vec<GrantProcessAttachment>)>> {
        let Some(row) = self.read_grant(id)? else { return Ok(None); };
        if GrantIdentity::from_grant(&row)? != expected { return Ok(None); }
        Ok(Some((row["revision"].as_u64().ok_or_else(invalid)?, roots(&row)?)))
    }

    fn active_attachment_grant(
        &self, id: &str, expected: GrantIdentity, root: GrantProcessAttachment, stale: Duration,
    ) -> io::Result<Option<Value>> {
        let Some((row, modified)) = self.read_grant_stamped(id)? else { return Ok(None); };
        if GrantIdentity::from_grant(&row)? != expected || row["processAttachmentMode"] != *mode()
            || row["quiet"] == true || row.get("lentSinceMs").is_some()
            || !row["reservedMegabytes"].as_u64().is_some_and(|memory| memory > 0)
            || modified.elapsed().unwrap_or_default() > stale
            || !same_boot(root.boot_at_ms, expected.boot_at_ms)
        {
            return Ok(None);
        }
        let definition = &HOST_SCHEMA["definitions"]["GrantProcessAttachment"];
        if !record_schema::validates(&root.wire(), definition, &HOST_SCHEMA) { return Err(invalid()); }
        Ok(Some(row))
    }

    /// 🧷 Updates only the current owner's roster and clears observations of the old roster.
    pub fn attach_process(
        &mut self, id: &str, expected: GrantIdentity, root: GrantProcessAttachment, stale: Duration,
        departed: impl Fn(GrantProcessAttachment) -> bool,
    ) -> io::Result<bool> {
        let Some(mut row) = self.active_attachment_grant(id, expected, root, stale)? else { return Ok(false); };
        let before = roots(&row)?;
        let mut next = before.clone();
        next.retain(|entry| if entry.pid == root.pid { entry.same_process(root) } else { !departed(*entry) });
        match next.binary_search_by_key(&root.pid, |entry| entry.pid) {
            Ok(_) => {}
            Err(index) => next.insert(index, root),
        }
        if before == next { return Ok(true); }
        if !before.iter().any(|entry| entry.same_process(root)) && self.attachment_conflicts(id, &row, root)? {
            return Ok(false);
        }
        let field = &HOST_SCHEMA["definitions"]["Grant"]["properties"]["attachments"];
        let wire = Value::Array(next.iter().map(GrantProcessAttachment::wire).collect());
        if !record_schema::validates(&wire, field, &HOST_SCHEMA) { return Ok(false); }
        let revision = row["revision"].as_u64().and_then(|revision| revision.checked_add(1)).ok_or_else(invalid)?;
        row["revision"] = revision.into();
        row["observedMegabytes"] = Value::Null;
        row["attachments"] = wire;
        super::grant_id(&row)?;
        self.replace(&self.root.join(&LAYOUT.grants), &format!("{id}.json"), &serde_json::to_vec(&row).map_err(io::Error::other)?)?;
        Ok(true)
    }

    /// 🎫 Checks membership and the live retained reservation used by the graph slice pool.
    pub fn verify_process_attachment(
        &self, id: &str, expected: GrantIdentity, root: GrantProcessAttachment, minimum: u64, stale: Duration,
    ) -> io::Result<bool> {
        let Some(row) = self.active_attachment_grant(id, expected, root, stale)? else { return Ok(false); };
        Ok(minimum > 0 && row["operation"] == "graph-plan" && row["retainReservation"] == true
            && row["reservedMegabytes"].as_u64().is_some_and(|memory| memory >= minimum)
            && roots(&row)?.iter().any(|entry| entry.same_process(root)))
    }
}

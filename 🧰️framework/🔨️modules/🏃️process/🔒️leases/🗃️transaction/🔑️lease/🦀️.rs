//! 🔑️ Acquires, renews and releases one shared or exclusive resource lease on the byte-exact SQLite lock protocol the TypeScript owner speaks.

use super::writer::{ensure, LeaseWriteTransaction};
use super::LeaseTransactionError::{self, Cancelled, Invalid};
use super::{LeaseReadTransaction, POLICY, SCHEMA};
use std::path::Path;

enum Held { Shared(LeaseReadTransaction), Exclusive(LeaseWriteTransaction) }

/// 🔒️ One held ordinary resource lease; the kernel byte-range lock is the lease, so a dead holder frees it and the next acquirer takes over.
pub struct Lease { held: Held, resource: String }

impl Lease {
    /// 🚦️ Tries once, without waiting, to hold `resource` in the shared or exclusive mode; contention with any TypeScript or Rust holder is `Busy`.
    pub fn try_acquire(directory:&Path, resource:&str, exclusive:bool, cancelled:&dyn Fn()->bool) -> Result<Self,LeaseTransactionError> {
        if cancelled() { return Err(Cancelled); }
        let held = if exclusive {
            Held::Exclusive(LeaseWriteTransaction::try_acquire(directory, resource, cancelled)?)
        } else {
            let rules = &SCHEMA["definitions"];
            if resource==POLICY.admission || rules["ClaimRetentionPolicy"]["properties"]["resource"]["const"]==resource { return Err(Invalid); }
            ensure(directory, &POLICY.admission, cancelled)?;
            ensure(directory, resource, cancelled)?;
            Held::Shared(LeaseReadTransaction::try_existing(directory, resource, cancelled)?)
        };
        Ok(Self { held, resource:resource.into() })
    }

    /// 🔁️ Confirms the lock still covers the original named resource and refreshes its idle clock.
    pub fn renew(&self) -> Result<(), LeaseTransactionError> {
        let original = match &self.held { Held::Shared(read) => read.original(), Held::Exclusive(write) => write.original() };
        if !original { return Err(Invalid); }
        self.stamp();
        Ok(())
    }

    /// 🔓️ Stamps the idle clock and gives the lock back.
    pub fn release(self) {}

    /// 🧭️ Names the held resource.
    pub fn resource(&self) -> &str { &self.resource }

    /// 🔐️ Reports whether the hold excludes every other holder.
    pub fn exclusive(&self) -> bool { matches!(self.held, Held::Exclusive(_)) }

    fn stamp(&self) {
        let rules = &SCHEMA["definitions"];
        let prefix = rules["ClaimCustodyPolicy"]["properties"]["resourcePrefix"]["const"].as_str().unwrap_or("\0");
        if self.resource==POLICY.admission || rules["ClaimRetentionPolicy"]["properties"]["resource"]["const"]==self.resource.as_str() || self.resource.starts_with(prefix) || self.resource=="resource-retirement" { return; }
        let resolution = IDLE["useResolutionMilliseconds"].as_u64().unwrap_or(60000);
        match &self.held { Held::Shared(read) => read.touch(resolution), Held::Exclusive(write) => write.touch(resolution) }
    }
}

impl Drop for Lease {
    fn drop(&mut self) { self.stamp(); }
}

static IDLE: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(||
    serde_json::from_str::<serde_json::Value>(include_str!("../../♻️retirement/🧬️schema/🔣️.json")).expect("retirement schema")["definitions"]["Idle"]["const"].clone());

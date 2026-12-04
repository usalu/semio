//! 🎫️ Canonical resource queue arrivals and the physical names of their claims.

use super::{database_path, LeaseTransactionError, POLICY, SCHEMA};
use std::path::{Path, PathBuf};

/// ⏳️ An arrival validated against the shared ticket protocol.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueTicket {
    name: String,
    arrived_at_ms: u64,
    pid: u64,
}

/// 🧾️ The queue entry and independently held claim database for one arrival.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueClaim {
    pub ticket_path: PathBuf,
    pub directory: PathBuf,
    pub resource: String,
    pub database: PathBuf,
}

fn digits(mut number: u64, base: u64, width: usize) -> String {
    let mut bytes = vec![b'0'; width];
    for digit in bytes.iter_mut().rev() {
        *digit = b"0123456789abcdefghijklmnopqrstuvwxyz"[(number % base) as usize];
        number /= base;
    }
    String::from_utf8(bytes).expect("ASCII ticket digits")
}

impl QueueTicket {
    /// ⏱️ Encodes the arrival time and process ID with the schema-declared digit widths.
    pub fn new(at: u64, pid: u64, owner: &str) -> Result<Self, LeaseTransactionError> {
        let limits = &SCHEMA["properties"];
        if at > limits["arrivedAtMs"]["maximum"].as_u64().unwrap() || pid < limits["pid"]["minimum"].as_u64().unwrap() ||
            pid > limits["pid"]["maximum"].as_u64().unwrap() || owner.is_empty() || owner.len() > 64 ||
            !owner.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_')) {
            return Err(LeaseTransactionError::Invalid);
        }
        let rule = &SCHEMA["definitions"]["Protocol"]["const"];
        let arrival = digits(at, rule["arrivalBase"].as_u64().unwrap(), rule["arrivalDigits"].as_u64().unwrap() as usize);
        let process = digits(pid, rule["pidBase"].as_u64().unwrap(), rule["pidDigits"].as_u64().unwrap() as usize);
        Ok(Self { name: format!("{arrival}-{process}-{owner}"), arrived_at_ms: at, pid })
    }

    /// 🧷️ Accepts only names which round-trip to the original canonical spelling.
    pub fn parse(name: &str) -> Result<Self, LeaseTransactionError> {
        let rule = &SCHEMA["definitions"]["Protocol"]["const"];
        let (at, tail) = name.split_once('-').ok_or(LeaseTransactionError::Invalid)?;
        let (pid, owner) = tail.split_once('-').ok_or(LeaseTransactionError::Invalid)?;
        if at.len() != rule["arrivalDigits"].as_u64().unwrap() as usize || pid.len() != rule["pidDigits"].as_u64().unwrap() as usize {
            return Err(LeaseTransactionError::Invalid);
        }
        let at = u64::from_str_radix(at, rule["arrivalBase"].as_u64().unwrap() as u32).map_err(|_| LeaseTransactionError::Invalid)?;
        let pid = u64::from_str_radix(pid, rule["pidBase"].as_u64().unwrap() as u32).map_err(|_| LeaseTransactionError::Invalid)?;
        let ticket = Self::new(at, pid, owner)?;
        if ticket.name != name { return Err(LeaseTransactionError::Invalid); }
        Ok(ticket)
    }

    /// 🏷️ Returns the canonical queue filename.
    pub fn name(&self) -> &str { &self.name }

    /// ⏱️ Returns the arrival timestamp in milliseconds.
    pub fn arrived_at_ms(&self) -> u64 { self.arrived_at_ms }

    /// 🧑‍💻 Returns the process named by the ticket.
    pub fn pid(&self) -> u64 { self.pid }

    /// 📍️ Resolves the resource-hashed queue and claim paths before opening either.
    pub fn claim(&self, directory: &Path, resource: &str) -> Result<QueueClaim, LeaseTransactionError> {
        let data = database_path(directory, resource)?;
        let ticket_path = data.with_extension("queue").join(&self.name);
        let length = ticket_path.to_str().ok_or(LeaseTransactionError::Invalid)?.encode_utf16().count();
        if length > POLICY.maximum_path { return Err(LeaseTransactionError::Invalid); }
        let policy = &SCHEMA["definitions"]["ClaimCustodyPolicy"]["properties"];
        let directory = directory.join(policy["claimDirectory"]["const"].as_str().unwrap());
        let hash = data.file_stem().and_then(|stem| stem.to_str()).ok_or(LeaseTransactionError::Invalid)?;
        let resource = format!("{}{hash}:{}", policy["resourcePrefix"]["const"].as_str().unwrap(), self.name);
        let database = database_path(&directory, &resource)?;
        Ok(QueueClaim { ticket_path, directory, resource, database })
    }
}

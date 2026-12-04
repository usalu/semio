//! 💼️ Read-only agent task observations of this checkout on the private dashboard endpoint.

use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind};
use std::sync::LazyLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    pub maximum_jobs: usize,
    pub observation_stale_ms: u64,
}

pub static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🌀️daemon/🔣️.json")).expect("dashboard control schema");
    serde_json::from_value(schema["definitions"]["AgentJobsPolicy"]["const"].clone()).expect("agent job policy")
});

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status { Running, Finished, Cancelled, FailedToStart, OutcomeUnavailable }

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub id: String,
    pub tool: String,
    pub agent: String,
    pub sequence: u64,
    pub updates: u64,
    pub status: Status,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "super::ipc::present")]
    pub exit_code: Option<i32>,
}

impl Job {
    pub fn validate(&self) -> io::Result<()> {
        const SAFE_INTEGER: u64 = (1 << 53) - 1;
        let token = |text: &str, maximum, marks: &[u8]| {
            !text.is_empty() && text.len() <= maximum
                && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || marks.contains(&byte))
        };
        if !token(&self.id, 64, b"-") || self.id.bytes().any(|byte| byte.is_ascii_uppercase())
            || !token(&self.agent, 64, b"_.-") || !token(&self.tool, 96, b"_.-")
            || !(1..=SAFE_INTEGER).contains(&self.sequence) || self.updates > SAFE_INTEGER
            || self.exit_code.is_some() != (self.status == Status::Finished)
        {
            return Err(io::Error::new(ErrorKind::InvalidInput, "invalid agent job observation"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observed {
    pub job: Job,
    pub observed_ms: u64,
}

impl Observed {
    pub fn validate(&self) -> io::Result<()> {
        if self.observed_ms == 0 { return Err(io::Error::new(ErrorKind::InvalidInput, "missing agent job observation time")); }
        self.job.validate()
    }
}

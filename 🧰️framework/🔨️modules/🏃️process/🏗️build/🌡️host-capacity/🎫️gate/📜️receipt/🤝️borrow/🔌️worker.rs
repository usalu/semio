//! 🔌 Projects a held ledger's exact supplemental child command.

use std::{io, path::Path, process::{Command, Stdio}};

pub(super) struct Launch<'a> {
    pub executable: &'a Path,
    pub worker: &'a str,
    pub directory: &'a Path,
    pub parent: &'a str,
    pub plan: &'a str,
    pub directory_env: &'a str,
    pub grant_env: &'a str,
    pub plan_env: &'a str,
}

pub(super) fn valid_id(id: &str) -> bool {
    (8..=32).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

impl Launch<'_> {
    pub(super) fn command(&self, id: &str, megabytes: u64) -> io::Result<Command> {
        if !valid_id(id) || id == self.parent || megabytes == 0 { return Err(io::ErrorKind::InvalidInput.into()); }
        let mut command = Command::new(self.executable);
        command.args([self.worker, id, &megabytes.to_string(), "0"])
            .env(self.directory_env, self.directory).env(self.grant_env, self.parent).env(self.plan_env, self.plan)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        Ok(command)
    }
}

#[cfg(test)]
#[path = "🧪️tests/worker.rs"]
mod tests;

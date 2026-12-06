//! 🏷️ The workspace identity and address a listening dashboard daemon publishes.

use super::{ipc, OwnedRecord};
use crate::lease::directory;
use semio_framework_filesystem_workspace::Workspace as PhysicalWorkspace;
use std::io;
use std::path::Path;

const MAX_RECORD_BYTES: u64 = 4096;

fn io_error(message: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message) }

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Workspace {
    key: String,
    device: String,
    index: String,
}

impl Workspace {
    fn new(root: &Path, (device, index): (u64, u64)) -> Self {
        Self { key: ipc::workspace_key(root), device: device.to_string(), index: index.to_string() }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u8,
    workspace: Workspace,
    endpoint: String,
}

impl Record {
    fn address(self, workspace: &Workspace) -> io::Result<String> {
        if self.version != 1 || &self.workspace != workspace || self.endpoint.is_empty() {
            return Err(io_error("dashboard endpoint does not belong to this workspace"));
        }
        Ok(self.endpoint)
    }
}

pub(super) fn prepare(root: &Path, identity: (u64, u64)) -> io::Result<()> {
    if directory(root)?.1 != identity { return Err(io_error("dashboard workspace changed before binding its endpoint")); }
    std::fs::create_dir_all(ipc::daemon_dir(root))
}

/// 📍 Publishes an endpoint bound to the workspace that owns this listener.
pub(super) fn write(root: &Path, endpoint: &str, identity: (u64, u64)) -> io::Result<OwnedRecord> {
    let (_owner, current) = directory(root)?;
    if current != identity { return Err(io_error("dashboard workspace changed before publishing its endpoint")); }
    let record = Record { version: 1, workspace: Workspace::new(root, identity), endpoint: endpoint.to_owned() };
    let encoded = serde_json::to_string(&record).map_err(io::Error::other)?;
    OwnedRecord::write(ipc::endpoint_path(root), &encoded)
}

/// 🔌 An authenticated address and the physical identity it must retain when connected.
pub(crate) struct Endpoint {
    pub(crate) address: String,
    identity: (u64, u64),
}

impl Endpoint {
    pub(super) fn verify_workspace(&self, root: &Path) -> io::Result<()> {
        if directory(root)?.1 != self.identity {
            return Err(io_error("dashboard workspace changed while connecting to its endpoint"));
        }
        Ok(())
    }
}

/// 🔎 Reads only the regular workspace record and verifies its physical and canonical authority.
pub(crate) fn read(root: &Path) -> io::Result<Endpoint> {
    let path = ipc::endpoint_path(root);
    let path = path.strip_prefix(root).map_err(io::Error::other)?;
    let relative = path.iter().map(|name| name.to_str()).collect::<Option<Vec<_>>>()
        .ok_or_else(|| io_error("dashboard endpoint record needs a Unicode path"))?.join("/");
    let physical = PhysicalWorkspace::new(root).map_err(io::Error::other)?;
    let identity = physical.root_identity().map_err(io::Error::other)?;
    let mut bytes = Vec::new();
    physical.observe_bytes(&relative, MAX_RECORD_BYTES, &|| false, &mut |part| bytes.extend_from_slice(part)).map_err(io::Error::other)?;
    let record: Record = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    let address = record.address(&Workspace::new(root, identity))?;
    #[cfg(windows)]
    if address != ipc::pipe_name(root) { return Err(io_error("dashboard endpoint is not the local named pipe")); }
    let endpoint = Endpoint { address, identity };
    endpoint.verify_workspace(root)?;
    Ok(endpoint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[derive(serde::Deserialize)]
    struct Fixtures {
        workspace: Workspace,
        cases: Vec<Case>,
    }

    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        record: Value,
        accepted: bool,
    }

    #[test]
    fn endpoint_record_must_belong_to_the_observed_workspace() {
        let fixtures: Fixtures = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in fixtures.cases {
            let accepted = serde_json::from_value::<Record>(case.record).ok()
                .and_then(|record| record.address(&fixtures.workspace).ok()).is_some();
            assert_eq!(accepted, case.accepted, "{}", case.name);
        }
    }
}

//! 🗳️ The merge policy this machine keeps for a document: persisted, local-only host state under `~/.semio/agent/merge-policy`,
//! one file per space and document, so a later MCP process merges under the policy an earlier one set.

use std::path::PathBuf;
use std::sync::Arc;

use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_routing::hub_relay::{GuestChoice, HubRelay};
use semio_os_mcp_schema::schema::untrusted_content_sha256;
use serde_json::{Value, json};

use crate::headless_workspace_state::{HeadlessWorkspace, WorkspaceOrigin};

/// 🏠️ `~/.semio/agent/merge-policy`, from `HOME` or `USERPROFILE`.
pub fn default_merge_policy_dir() -> PathBuf {
    let home = ["HOME", "USERPROFILE"].iter().find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()));
    home.map_or_else(|| PathBuf::from("."), PathBuf::from).join(".semio").join("agent").join("merge-policy")
}

/// 🔑️ The file name of one space and document: the SHA-256 of both, separated by a zero byte.
pub fn merge_policy_file_name(space: &str, document_id: &str) -> String {
    format!("{}.json", untrusted_content_sha256(&[space.as_bytes(), &[0], document_id.as_bytes()]))
}

impl HeadlessWorkspace {
    /// 🗺️ The space this workspace's documents live in: the hub space, else the folder.
    fn merge_policy_space(&self) -> String {
        match &self.origin {
            WorkspaceOrigin::Hub { base_url, space_id } => format!("{base_url}\n{space_id}"),
            WorkspaceOrigin::Folder { path } => std::fs::canonicalize(path).unwrap_or_else(|_| path.clone()).to_string_lossy().into_owned(),
        }
    }

    /// 💾️ Keeps `policy` for `artifact_id`, replacing the file in one rename.
    pub(crate) fn persist_merge_policy(&self, artifact_id: &str, policy: u8) -> Result<(), GatewayError> {
        let space = self.merge_policy_space();
        let path = self.merge_policy_dir.join(merge_policy_file_name(&space, artifact_id));
        let staged = path.with_extension(format!("{}.tmp", std::process::id()));
        let record = json!({ "space": space, "documentId": artifact_id, "mergePolicy": policy });
        std::fs::create_dir_all(&self.merge_policy_dir)
            .and_then(|()| std::fs::write(&staged, record.to_string()))
            .and_then(|()| std::fs::rename(&staged, &path))
            .map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("the merge policy holds for this session but could not be kept: {error}")))
    }

    /// 📖️ The policy kept for `artifact_id`, if any.
    pub fn persisted_merge_policy(&self, artifact_id: &str) -> Option<u8> {
        let space = self.merge_policy_space();
        let text = std::fs::read_to_string(self.merge_policy_dir.join(merge_policy_file_name(&space, artifact_id))).ok()?;
        let record: Value = serde_json::from_str(&text).ok()?;
        (record["space"] == space.as_str() && record["documentId"] == artifact_id).then(|| record["mergePolicy"].as_u64()).flatten().and_then(|policy| u8::try_from(policy).ok()).filter(|policy| *policy <= 2)
    }

    /// 🧵️ A fresh session relay for `artifact_id` that tells every guest the kept policy before anything it delivers.
    pub(crate) fn session_relay(&self, artifact_id: &str) -> Arc<HubRelay> {
        let relay = Arc::new(HubRelay::default());
        if let Some(policy) = self.persisted_merge_policy(artifact_id) {
            relay.record_choice(GuestChoice::Policy(policy));
        }
        relay
    }
}

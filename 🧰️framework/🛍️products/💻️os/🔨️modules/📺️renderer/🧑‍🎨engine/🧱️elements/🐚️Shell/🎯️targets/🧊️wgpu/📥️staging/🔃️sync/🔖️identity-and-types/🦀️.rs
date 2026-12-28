//! 🔃️ `shell-sync` staging of `identity-and-types`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region 🔖️IdentityPure
/// 🛟️ One rebootstrap reseed: the control the actor raised, the pair fetch in flight, and when to ask again after a failure.
pub struct ShellSyncReseed {
    pub control: semio_os_kernel::os_directory::RebootstrapRequired,
    pub pending: Option<ShellDetached<Result<semio_os_kernel::os_directory::CanonicalCheckpointPairV1, String>>>,
    pub retry_at_ms: f64,
}

/// 🪢️ What a hub document's seed step asks: the document's canonical checkpoint pair, admitted only as the
/// checkpoint its execution-target lease authorizes, over the shell's signed-in directory client.
#[derive(Clone)]
pub struct ShellHubDocumentSeed {
    pub client: std::sync::Arc<ShellDirectoryClient>,
    pub ctx: OperationContext,
    pub scope: semio_os_kernel::os_directory::DocumentScope,
    pub checkpoint: semio_os_kernel::os_directory::DocumentOpenCheckpointV1,
}

/// 🧷️ An open whose host half is prepared — the prior document retired, the socket surface and
/// execution target bound — waiting for the guest to hold the document before its actor binds.
pub struct ShellPreparedDocumentOpen {
    pub document_id: String,
    pub schema: String,
    pub bindings: Vec<PersistenceBinding>,
    pub backbone_uri: Option<String>,
    pub seed: Option<ShellHubDocumentSeed>,
    pub plugin: ProgramBridgeEntry,
    pub session: ActiveSession,
}

//#endregion 🔖️IdentityPure
//#region ShellTypes
//#region 🔖️NativeSyncChannel
/// 🧵️ One open document's live `framework/sync` actor channel held by the wgpu shell on both
/// targets. Mirrors `os-shell.tsx`'s `openArtifactSessionsRef` entry: the shell owns the `cmd_tx`/event
/// receiver while the sandboxed plugin instance's store pumps through the registered
/// `ChannelBackbone` (see `framework/product/os/core/rs`'s `ArtifactHost` canonical sequence).
pub struct ShellSyncChannel {
    pub document_id: String,
    pub document_key: ArtifactDocumentKey,
    pub actor_uri: String,
    pub instance_id: u32,
    pub plugin_id: String,
    pub app_id: String,
    pub hub_owner: Option<ShellSeededDocument>,
    pub binding_generation: u64,
    pub cmd_tx: ArtifactMailboxSender,
    pub events: tokio::sync::broadcast::Receiver<ArtifactEvent>,
    pub connected_at_ms: i64,
}

#[derive(Clone, Debug)]
pub struct ShellSeededDocument {
    pub scope: semio_os_kernel::os_directory::DocumentScope,
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
}

impl ShellSeededDocument {
    pub fn matches(&self, plugin: &str, app: &str, instance: u32, document: &str) -> bool {
        self.plugin_id == plugin && self.app_id == app && self.instance_id == instance && self.scope.document_id == document
    }

    pub fn matches_guest(&self, instance: u32, document: Option<&str>) -> bool {
        self.instance_id == instance && document == Some(self.scope.document_id.as_str())
    }
}

#[cfg(test)]
mod hub_owner_tests {
    use super::*;

    #[test]
    fn guest_identity_must_confirm_the_seeded_document() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/hub-guest-identity-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let proof = ShellSeededDocument { scope: semio_os_kernel::os_directory::DocumentScope::new("space", case["document"].as_str().unwrap()), plugin_id: "plugin".into(), app_id: "app".into(), instance_id: case["instance"].as_u64().unwrap() as u32 };
            assert_eq!(proof.matches_guest(case["guestInstance"].as_u64().unwrap() as u32, case["guestDocument"].as_str()), case["accepted"].as_bool().unwrap());
        }
    }

    #[test]
    fn document_and_instance_replacement_retire_proof() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/hub-owner-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let field = |key| case[key].as_str().unwrap();
            let proof = ShellSeededDocument { scope: semio_os_kernel::os_directory::DocumentScope::new(field("space"), field("document")), plugin_id: field("plugin").into(), app_id: field("app").into(), instance_id: case["instance"].as_u64().unwrap() as u32 };
            assert_eq!(proof.matches(field("livePlugin"), field("liveApp"), case["liveInstance"].as_u64().unwrap() as u32, field("liveDocument")), case["accepted"].as_bool().unwrap());
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellSyncOwner {
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
    pub binding_generation: u64,
    pub actor_uri: String,
    pub document_key: String,
}

impl ShellSyncChannel {
    /// 🪪️ A plugin may expose several apps with the same local instance number.
    pub fn owns_program(&self, plugin: &str, app: &str, instance: u32) -> bool {
        self.plugin_id == plugin && self.app_id == app && self.instance_id == instance
    }
}

pub fn shell_sync_channel_owner(channel: &ShellSyncChannel) -> ShellSyncOwner {
    ShellSyncOwner { plugin_id: channel.plugin_id.clone(), app_id: channel.app_id.clone(), instance_id: channel.instance_id, binding_generation: channel.binding_generation, actor_uri: channel.actor_uri.clone(), document_key: shell_hub_document_key(&channel.document_key) }
}

//#endregion 🔖️NativeSyncChannel
//#endregion ShellTypes


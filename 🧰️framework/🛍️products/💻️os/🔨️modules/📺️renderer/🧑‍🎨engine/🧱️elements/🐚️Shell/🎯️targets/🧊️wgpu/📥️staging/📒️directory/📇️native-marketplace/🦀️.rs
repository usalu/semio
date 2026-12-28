//! 📇️ Native Marketplace discovery owned by the active Directory session and space.

use super::{CancelToken, DirectoryState, ShellDirectoryClient};
use semio_os_kernel::os_directory::schema::native_plugin_roster::SpaceNativePluginRosterV1;
use std::sync::{Arc, atomic::{AtomicU64, Ordering}, mpsc};

static NATIVE_HUB_ROSTER_OFFER: AtomicU64 = AtomicU64::new(1);

struct NativeHubPluginScope {
    space_id: String,
    client: Arc<ShellDirectoryClient>,
}

impl NativeHubPluginScope {
    fn current(&self, directory: &DirectoryState) -> bool {
        directory.hub_workspace.open_space_id.as_deref() == Some(self.space_id.as_str())
            && directory.verified_session_authority.is_some()
            && directory.directory_client.as_ref().is_some_and(|current| Arc::ptr_eq(current, &self.client))
    }
}

struct NativeHubPluginRefresh {
    scope: NativeHubPluginScope,
    cancel: CancelToken,
    answer: mpsc::Receiver<Result<SpaceNativePluginRosterV1, String>>,
}

impl Drop for NativeHubPluginRefresh {
    fn drop(&mut self) { self.cancel.cancel_now(); }
}

/// 📋️ Tracks discovery and its published snapshot within one exact native scope.
#[derive(Default)]
pub struct NativeHubPluginMarketplace {
    snapshot: Option<(NativeHubPluginScope, u64, SpaceNativePluginRosterV1)>,
    refresh: Option<NativeHubPluginRefresh>,
}

impl DirectoryState {
    /// 🔓 Shows discovery only for a verified native session with an open Hub space.
    pub fn can_discover_native_hub_plugins(&self) -> bool {
        self.verified_session_authority.is_some() && self.directory_client.is_some()
            && self.hub_workspace.open_space_id.as_deref().is_some_and(|id| !id.is_empty())
    }

    /// 📚 Returns the publication only when the current interaction still owns its scope.
    pub fn native_hub_plugin_roster(&self) -> Option<(u64, &SpaceNativePluginRosterV1)> {
        self.native_hub_plugin_marketplace.snapshot.as_ref()
            .filter(|(scope, _, _)| scope.current(self)).map(|(_, offer, roster)| (*offer, roster))
    }

    /// ⏳ A live roster read owned by the current interaction.
    pub fn native_hub_plugin_roster_loading(&self) -> bool {
        self.native_hub_plugin_marketplace.refresh.as_ref()
            .is_some_and(|state| !state.cancel.is_cancelled_now() && state.scope.current(self))
    }

    /// 📡 Starts a detached roster read under the current credential and space.
    pub fn begin_native_hub_plugin_roster(&mut self) -> bool {
        if !self.can_discover_native_hub_plugins() || self.native_hub_plugin_roster_loading() { return false; }
        let Some(space_id) = self.hub_workspace.open_space_id.clone() else { return false; };
        let Some(client) = self.directory_client.clone() else { return false; };
        let context = self.directory_command_ctx();
        let scope = NativeHubPluginScope { space_id: space_id.clone(), client: client.clone() };
        let (sender, answer) = mpsc::sync_channel(1);
        self.native_hub_plugin_marketplace = NativeHubPluginMarketplace {
            snapshot: None,
            refresh: Some(NativeHubPluginRefresh { scope, cancel: context.cancel.clone(), answer }),
        };
        semio_renderer_wgpu_host_base::spawn_app_task(async move {
            let result = client.space_native_plugin_roster(&context, &space_id).await.map_err(|error| error.to_string());
            let _ = sender.send(result);
            semio_renderer_wgpu_host_base::wake_host();
        });
        true
    }

    /// 🛑 Withdraws an active discovery request without touching any plugin lifecycle operation.
    pub fn cancel_native_hub_plugin_roster(&mut self) -> bool {
        self.native_hub_plugin_marketplace.refresh.take().is_some()
    }

    /// 📬 Settles an owned result on the current interaction turn.
    pub fn poll_native_hub_plugin_roster(&mut self) -> Option<Result<(), String>> {
        if self.native_hub_plugin_marketplace.snapshot.as_ref().is_some_and(|(scope, _, _)| !scope.current(self)) {
            self.native_hub_plugin_marketplace.snapshot = None;
            return Some(Ok(()));
        }
        let state = self.native_hub_plugin_marketplace.refresh.as_ref()?;
        if state.cancel.is_cancelled_now() || !state.scope.current(self) {
            self.cancel_native_hub_plugin_roster();
            return Some(Ok(()));
        }
        let answer = match state.answer.try_recv() {
            Ok(answer) => answer,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Err("Hub roster request ended before returning a response".into()),
        };
        let scope = NativeHubPluginScope { space_id: state.scope.space_id.clone(), client: state.scope.client.clone() };
        self.cancel_native_hub_plugin_roster();
        Some(answer.map(|roster| { self.native_hub_plugin_marketplace.snapshot = Some((scope, NATIVE_HUB_ROSTER_OFFER.fetch_add(1, Ordering::Relaxed), roster)); }))
    }
}

//! ⚓️ `shell-dock` staging of `chrome-overlays-and-tour`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellChrome
//#region 🔖️ChromeOverlaysAndTour
//#region 🧯️TransientNoticeAndAgentOverlays
impl ShellDockState {
    /// 🎬️ One bounded agent-bridge turn, folded into the same 100 ms `PumpSync` slot the directory
    /// lane already rides. Answers whether the chrome must repaint; inbound chrome commands are the frame pumps' to carry out.
    ///
    /// 🧾️ `principal_actor` is React's own value for a shell with no signed-in identity
    /// (`"agent:unknown"`); a signed-in shell announces its hub user id, which is the `{userId}` half
    /// of the same actor grammar `shell_actor` already uses.
    pub fn pump_agent_bridge(&mut self, chrome: &mut ChromeState, directory: &mut DirectoryState) -> bool {
        let mut changed = false;
        #[cfg(not(target_arch = "wasm32"))]
        semio_renderer_wgpu_agent_elements::agent_bridge::offer_discovery::follow_offer_scope(&directory.agent_bridge_offer_scope.page_json());
        if let Some(config) = take_pending_agent_bridge_config() {
            changed = directory.set_agent_bridge_config(config, chrome);
        }
        if !directory.agent_bridge.is_armed() {
            return changed;
        }
        let session = directory.shell_session_id.clone();
        let principal = directory.identity.as_ref().map(|identity| identity.user_id.clone()).unwrap_or_else(|| "agent:unknown".to_string());
        let now = chrome_now_ms();
        #[cfg(not(target_arch = "wasm32"))]
        let status = chrome.chrome_build.agent.status;
        changed |= directory.agent_bridge.pump(&mut chrome.chrome_build.agent, &session, &principal, now);
        #[cfg(not(target_arch = "wasm32"))]
        {
            use semio_renderer_wgpu_agent_elements::agent_bridge::{offer_discovery::rescan_offers, AgentBridgeStatus};
            let after = chrome.chrome_build.agent.status;
            if after != status && !matches!(after, AgentBridgeStatus::Open | AgentBridgeStatus::Connecting) {
                rescan_offers();
            }
        }
        changed
    }

}

//#endregion 🧯️TransientNoticeAndAgentOverlays
//#endregion 🔖️ChromeOverlaysAndTour
//#endregion ShellChrome


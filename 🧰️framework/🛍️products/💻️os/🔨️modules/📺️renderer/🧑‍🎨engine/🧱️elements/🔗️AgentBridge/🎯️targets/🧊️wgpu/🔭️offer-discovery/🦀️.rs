//! 🔭️ Native offer discovery: the shell reads the gateway offers of `🌉️mcp/🛰️rendezvous` itself, where React asks its dev
//! host. Admission is that module's `dialable_offer_in`; an offer stays in memory and its credential is never logged.
//! It reads offer files only, never an MCP client's bearer token.

use super::AgentBridgeConfig;
use semio_os_mcp_foundation::rendezvous::{dialable_offer_in, publish_os_session_in, rendezvous_dir, BridgeOffer, OfferRefusal, PublishedOsSession, ShellOfferScope};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// ⏱️ The first discovery delay, doubled while no offer stands (`BRIDGE_DISCOVERY_MIN_INTERVAL_MS`).
pub const DISCOVERY_MIN_INTERVAL: Duration = Duration::from_millis(2_000);
/// ⏱️ The longest discovery delay, and the delay while an offer stands (`BRIDGE_DISCOVERY_MAX_INTERVAL_MS`).
pub const DISCOVERY_MAX_INTERVAL: Duration = Duration::from_millis(30_000);

/// 🔎️ One look at `root` for a shell whose published scope is `scope_json` (`null`, or anything unreadable, is a shell in
/// no hub space): the offer it may dial and the offer files refused.
pub fn discover_in(root: &Path, scope_json: &str) -> (Option<BridgeOffer>, Vec<(String, OfferRefusal)>) {
    let scope = serde_json::from_str::<ShellOfferScope>(scope_json).ok();
    dialable_offer_in(root, scope.as_ref())
}

/// 🔗️ The config an admitted offer is dialled with. Its proof admits one connection and the gateway rewrites the offer
/// with a fresh one once that connection closes, so a changed offer is a new config.
fn config_of(offer: &BridgeOffer) -> Option<AgentBridgeConfig> {
    AgentBridgeConfig::admit(&offer.url, &offer.admission_proof).ok()
}

#[derive(Default)]
struct Followed {
    scope: String,
    change: Option<Option<BridgeOffer>>,
    rescan: bool,
    stopped: bool,
}

/// 🛰️ A running discovery: one thread that watches the rendezvous and keeps the latest change for the shell to take.
/// Dropping it stops the thread and withdraws the session record.
pub struct OfferDiscovery {
    followed: Arc<(Mutex<Followed>, Condvar)>,
    _session: Option<PublishedOsSession>,
}

impl OfferDiscovery {
    /// 🚀️ Registers this shell under `root` and starts watching it.
    pub fn start(root: PathBuf) -> std::io::Result<Self> {
        let session = publish_os_session_in(&root, &format!("wgpu-native-{}", std::process::id()), "wgpu-native").ok();
        let followed = Arc::new((Mutex::new(Followed::default()), Condvar::new()));
        let watched = Arc::clone(&followed);
        std::thread::Builder::new().name("semio-bridge-offers".to_owned()).spawn(move || watch(&root, &watched))?;
        Ok(Self { followed, _session: session })
    }

    /// 🎯️ Follows the shell's published offer scope; a change is looked up at once.
    pub fn follow_scope(&self, scope_json: &str) {
        let mut followed = self.followed.0.lock().unwrap_or_else(PoisonError::into_inner);
        if followed.scope != scope_json {
            followed.scope = scope_json.to_owned();
            followed.rescan = true;
            self.followed.1.notify_all();
        }
    }

    /// 🔁️ Looks again at once and at the shortest interval, for a connection that closed or never opened: its proof may
    /// be spent.
    pub fn rescan(&self) {
        self.followed.0.lock().unwrap_or_else(PoisonError::into_inner).rescan = true;
        self.followed.1.notify_all();
    }

    /// 📥️ The change since the last take: a newly admitted offer, or `Some(None)` when the standing one went away.
    pub fn take(&self) -> Option<Option<BridgeOffer>> {
        self.followed.0.lock().unwrap_or_else(PoisonError::into_inner).change.take()
    }
}

impl Drop for OfferDiscovery {
    fn drop(&mut self) {
        self.followed.0.lock().unwrap_or_else(PoisonError::into_inner).stopped = true;
        self.followed.1.notify_all();
    }
}

fn watch(root: &Path, followed: &(Mutex<Followed>, Condvar)) {
    let mut standing: Option<BridgeOffer> = None;
    let mut reported = BTreeSet::new();
    let mut interval = DISCOVERY_MIN_INTERVAL;
    loop {
        let (scope, rescanned) = {
            let mut followed = followed.0.lock().unwrap_or_else(PoisonError::into_inner);
            if followed.stopped {
                return;
            }
            (followed.scope.clone(), std::mem::take(&mut followed.rescan))
        };
        let (found, refused) = discover_in(root, &scope);
        for (file, refusal) in refused {
            if reported.insert((file.clone(), refusal)) {
                let (english, german) = refusal.sentences();
                eprintln!("[semio-wgpu] agent bridge offer {file} refused ({}): {english} / {german}", refusal.code());
            }
        }
        interval = match (rescanned, &found) {
            (true, _) => DISCOVERY_MIN_INTERVAL,
            (false, Some(_)) => DISCOVERY_MAX_INTERVAL,
            (false, None) => (interval * 2).min(DISCOVERY_MAX_INTERVAL),
        };
        let mut guard = followed.0.lock().unwrap_or_else(PoisonError::into_inner);
        if found != standing {
            standing = found.clone();
            guard.change = Some(found);
        }
        let _ = followed.1.wait_timeout_while(guard, interval, |followed| !followed.stopped && !followed.rescan);
    }
}

static ARMED: Mutex<Option<OfferDiscovery>> = Mutex::new(None);

fn armed() -> std::sync::MutexGuard<'static, Option<OfferDiscovery>> {
    ARMED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 🔌️ Arms this process's discovery over the user's rendezvous. Only a native host entry calls it, so an embedder or a test
/// that never does is never attached to a gateway.
pub fn arm_offer_discovery() {
    match OfferDiscovery::start(rendezvous_dir()) {
        Ok(discovery) => *armed() = Some(discovery),
        Err(error) => eprintln!("[semio-wgpu] agent bridge discovery did not start / Die Suche nach der Agent-Bridge startete nicht: {error}"),
    }
}

/// 🔚️ Stops this process's discovery and withdraws its session record.
pub fn disarm_offer_discovery() {
    armed().take();
}

/// 🎯️ [`OfferDiscovery::follow_scope`] of the armed discovery.
pub fn follow_offer_scope(scope_json: &str) {
    if let Some(discovery) = armed().as_ref() {
        discovery.follow_scope(scope_json);
    }
}

/// 🔁️ [`OfferDiscovery::rescan`] of the armed discovery.
pub fn rescan_offers() {
    if let Some(discovery) = armed().as_ref() {
        discovery.rescan();
    }
}

/// 📥️ [`OfferDiscovery::take`] of the armed discovery, as the config to dial.
pub fn take_discovered_config() -> Option<Option<AgentBridgeConfig>> {
    armed().as_ref().and_then(OfferDiscovery::take).map(|offer| offer.as_ref().and_then(config_of))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

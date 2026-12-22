//! 📥️ Exact-request GLB delivery through the renderer's existing paged asset lane.
use std::sync::{Mutex, OnceLock};
use infinite_world::world::{RetainedSource, World3dMeshAsset, WorldAssetFault, WorldAssetRequestKind, WorldAssetRequestToken};

pub const CAPACITY: usize = 16;

struct Slot {
    token: WorldAssetRequestToken,
    asset: Option<World3dMeshAsset>,
    fault: Option<IconExportAssetFault>,
    cancelled: bool,
}

static SLOTS: OnceLock<Mutex<[Option<Slot>; CAPACITY]>> = OnceLock::new();

fn slots() -> &'static Mutex<[Option<Slot>; CAPACITY]> {
    SLOTS.get_or_init(|| Mutex::new(std::array::from_fn(|_| None)))
}

#[derive(Debug)]
pub enum IconExportAssetFault {
    Busy,
    Authority(WorldAssetFault),
    Transport { retryable: bool },
    Rejected(String),
}

impl IconExportAssetFault {
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Busy | Self::Authority(WorldAssetFault::ItemCapacity) | Self::Transport { retryable: true })
    }
}

impl std::fmt::Display for IconExportAssetFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Busy => formatter.write_str("icon export asset requests are at capacity"),
            Self::Authority(fault) => write!(formatter, "icon export asset request: {fault:?}"),
            Self::Transport { .. } => formatter.write_str("asset transport was unavailable"),
            Self::Rejected(detail) => formatter.write_str(detail),
        }
    }
}

pub struct IconExportAssetRequest {
    token: Option<WorldAssetRequestToken>,
}

impl IconExportAssetRequest {
    pub fn new(url: &str) -> Result<Self, IconExportAssetFault> {
        Self::reserve(|| crate::asset_authority::reserve_renderer_asset_request(WorldAssetRequestKind::Glb, url))
    }

    pub fn new_inline(handle: &str, source: RetainedSource) -> Result<Self, IconExportAssetFault> {
        Self::reserve(|| crate::asset_authority::reserve_renderer_inline_glb(handle, source))
    }

    fn reserve(reserve: impl FnOnce() -> Result<WorldAssetRequestToken, WorldAssetFault>) -> Result<Self, IconExportAssetFault> {
        let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let index = slots.iter().position(Option::is_none).ok_or(IconExportAssetFault::Busy)?;
        let token = reserve().map_err(IconExportAssetFault::Authority)?;
        slots[index] = Some(Slot { token, asset: None, fault: None, cancelled: false });
        Ok(Self { token: Some(token) })
    }

    pub fn take_ready(&mut self) -> Option<Result<World3dMeshAsset, IconExportAssetFault>> {
        let token = self.token?;
        let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let index = slots.iter().position(|slot| slot.as_ref().is_some_and(|slot| slot.token == token))?;
        let slot = slots[index].as_mut()?;
        if slot.cancelled {
            return None;
        }
        let result = if let Some(asset) = slot.asset.take() {
            Ok(asset)
        } else if let Some(fault) = slot.fault.take() {
            Err(fault)
        } else {
            return None;
        };
        slots[index] = None;
        self.token = None;
        Some(result)
    }

    pub fn cancel(&mut self) {
        let Some(token) = self.token else { return };
        if let Ok(mut slots) = slots().lock() {
            if let Some(slot) = slots.iter_mut().flatten().find(|slot| slot.token == token) {
                slot.cancelled = true;
            }
        }
        if let Ok(mut authority) = crate::asset_authority::renderer_asset_io().lock() {
            authority.cancel_request(token);
        }
    }

    pub fn close_step(&mut self) -> bool {
        self.cancel();
        let Some(token) = self.token else { return true };
        let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(index) = slots.iter().position(|slot| slot.as_ref().is_some_and(|slot| slot.token == token)) else {
            self.token = None;
            return true;
        };
        if close_slot(&mut slots[index]) {
            self.token = None;
            true
        } else {
            false
        }
    }
}

impl Drop for IconExportAssetRequest {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn close_slot(slot: &mut Option<Slot>) -> bool {
    if let Some(asset) = slot.as_mut().and_then(|slot| slot.asset.as_mut()) {
        if !asset.close_step() {
            return false;
        }
    }
    *slot = None;
    true
}

pub fn publish(token: WorldAssetRequestToken, asset: World3dMeshAsset) -> Result<(), World3dMeshAsset> {
    let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(slot) = slots.iter_mut().flatten().find(|slot| slot.token == token) else { return Err(asset) };
    if slot.cancelled || slot.asset.is_some() || slot.fault.is_some() {
        return Err(asset);
    }
    slot.asset = Some(asset);
    Ok(())
}

pub fn reject(token: WorldAssetRequestToken, fault: IconExportAssetFault) {
    let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(slot) = slots.iter_mut().flatten().find(|slot| slot.token == token) {
        if !slot.cancelled && slot.asset.is_none() && slot.fault.is_none() {
            slot.fault = Some(fault);
        }
    }
}

pub fn retire_cancelled_step() -> bool {
    let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(slot) = slots.iter_mut().find(|slot| slot.as_ref().is_some_and(|slot| slot.cancelled)) else { return false };
    close_slot(slot);
    true
}

pub fn close_all_step() -> bool {
    let mut slots = slots().lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(slot) = slots.iter_mut().find(|slot| slot.is_some()) else { return true };
    if let Some(slot) = slot.as_mut() {
        slot.cancelled = true;
        if let Ok(mut authority) = crate::asset_authority::renderer_asset_io().lock() {
            authority.cancel_request(slot.token);
        }
    }
    close_slot(slot);
    false
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../../🧪️tests/📤️asset-delivery/🦀️.rs"]
mod tests;

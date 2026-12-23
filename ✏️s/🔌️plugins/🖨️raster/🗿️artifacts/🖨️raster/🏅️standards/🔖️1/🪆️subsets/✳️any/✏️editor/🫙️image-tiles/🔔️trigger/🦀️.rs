//! 🔔️ The load a surface's `pending_effects` owes after a document opened or changed: once per instance and document
//! revision, as one hidden command.
use std::cell::RefCell;
use std::collections::BTreeMap;

use semio_plugin::host::blob_port::BlobDemand;
use semio_plugin::{Effect, RequestId};

pub const LOAD_IMAGE_TILES_ACTION: &str = "loadImageTiles";

thread_local! {
    static DEMANDS: RefCell<BTreeMap<u32, BlobDemand>> = const { RefCell::new(BTreeMap::new()) };
}

/// 🎯️ The dispatch of the load command, or `None` while this revision already asked or holds no image.
pub fn load_effect(instance: u32, revision: [u8; 32], has_images: bool) -> Option<Effect> {
    DEMANDS.with(|demands| demands.borrow_mut().entry(instance).or_default().arm(revision, has_images)).then(|| Effect::DispatchAction { req: RequestId(0), action: LOAD_IMAGE_TILES_ACTION.into(), args: None, delay_ms: 0 })
}

/// 🔁️ Lets the next pass dispatch again after a cancelled or failed load.
pub fn retry_load(instance: u32) {
    DEMANDS.with(|demands| demands.borrow_mut().entry(instance).or_default().retry());
}

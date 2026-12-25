//! 🛰️ Laws of the mounted CAD editor in a real reactor and plugin runtime, linked as one test executable so the editor runtime is instantiated once.
#![cfg(not(target_arch = "wasm32"))]

#[path = "🧰️apps.rs"]
mod apps;

#[path = "📂️folder.rs"]
mod folder_reopen;

#[path = "🧰️reactor.rs"]
mod reactor;

#[path = "🎞️spatial-media.rs"]
mod spatial_media;

#[path = "🎟️picker.rs"]
mod picker;

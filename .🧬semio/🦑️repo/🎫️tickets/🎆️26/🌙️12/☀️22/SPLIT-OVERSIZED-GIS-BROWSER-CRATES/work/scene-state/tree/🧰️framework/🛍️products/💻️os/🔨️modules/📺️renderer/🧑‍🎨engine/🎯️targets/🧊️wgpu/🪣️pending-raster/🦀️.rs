//! 🧺️ Pending raster: the bounded raster upload registry below the scene state, and the scene cell that holds the scene statics.
//!
//! The upload queues, surfaces, admissions, mounted rows and authority close with their statics, and the native `SceneCell` the scene state shares.

extern crate semio_renderer_wgpu_contracts as element_contracts;
use crate::element_contracts::{AdmittedSurfaceCloseOwner, AdmittedSurfaceEntry, AdmittedSurfaceMap, AdmittedSurfaceToken, RasterUploadRefusal, SCENE_SURFACE_CAPACITY, SCENE_SURFACE_ID_BYTE_CAPACITY};
use semio_ui_prepared::{PreparedRasterProducer, PreparedRasterRejected, PreparedRasterReservation};
use std::cell::RefCell;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_thread_isolation::{ISOLATED, isolated_cell};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, OnceLock};

/// 🧵️ Native scene state shared by the shared-pool workers; under `cfg(test)`, or in a target that enables the `isolated` feature of
/// `semio_renderer_wgpu_thread_isolation`, each test thread owns its own, so no law meets another law's scenes.
#[cfg(not(target_arch = "wasm32"))]
pub struct SceneCell<T>(OnceLock<Mutex<RefCell<T>>>);

#[cfg(not(target_arch = "wasm32"))]
impl<T> SceneCell<T> {
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T> Default for SceneCell<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Default + 'static> SceneCell<T> {
    pub fn with<R>(&self, f: impl FnOnce(&RefCell<T>) -> R) -> R {
        let state = if cfg!(test) || ISOLATED { isolated_cell::<RefCell<T>>(std::ptr::from_ref(self).addr(), || RefCell::new(T::default())) } else { self.0.get_or_init(|| Mutex::new(RefCell::new(T::default()))) };
        let guard = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&guard)
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    pub static PENDING_RASTER_STATE: RefCell<Option<AdmittedSurfaceMap<Box<PendingRasterSurface>>>> = const { RefCell::new(None) };
    pub static PENDING_RASTER_BOOTSTRAP: RefCell<Option<crate::element_contracts::AdmittedSurfaceMapBirth<Box<PendingRasterSurface>>>> = const { RefCell::new(None) };
    pub static PENDING_RASTER_MAP_CLOSING: RefCell<bool> = const { RefCell::new(false) };
    pub static PENDING_RASTER_ADMISSION: RefCell<Option<OwnedRasterAdmission>> = const { RefCell::new(None) };
    pub static PENDING_RASTER_ROW: RefCell<Option<OwnedMountedRasterRow>> = const { RefCell::new(None) };
    pub static PENDING_RASTER_CLOSE_OWNER: RefCell<Option<PendingRasterSurfaceRetirement>> = const { RefCell::new(None) };
}

#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_STATE: SceneCell<Option<AdmittedSurfaceMap<Box<PendingRasterSurface>>>> = SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_BOOTSTRAP: SceneCell<Option<crate::element_contracts::AdmittedSurfaceMapBirth<Box<PendingRasterSurface>>>> = SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_MAP_CLOSING: SceneCell<bool> = SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_ADMISSION: SceneCell<Option<OwnedRasterAdmission>> = SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_ROW: SceneCell<Option<OwnedMountedRasterRow>> = SceneCell::new();
#[cfg(not(target_arch = "wasm32"))]
pub static PENDING_RASTER_CLOSE_OWNER: SceneCell<Option<PendingRasterSurfaceRetirement>> = SceneCell::new();

#[path = "../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs"]
mod pending_raster;
pub use pending_raster::*;

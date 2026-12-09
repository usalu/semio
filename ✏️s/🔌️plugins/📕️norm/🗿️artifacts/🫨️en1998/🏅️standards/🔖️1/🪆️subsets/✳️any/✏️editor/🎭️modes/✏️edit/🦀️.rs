//! ✏️ EN 1998 editor windows: the generic model and diagram windows and the shared standard windows (checks, outliner, properties) the handcrafted workspace arranges per mode.

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
//#endregion 🪢️Mounts

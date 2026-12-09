//! ✏️ EN 1997 editor windows: the generic model, outliner, properties, checks and diagram windows the handcrafted workspace arranges per mode.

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

//! ✏️ EN 1996 play app — the shared building-block windows (standard outliner, properties and checks, 3D viewport, diagrams) the three handcrafted modes arrange; the modes themselves live in `crate::modes::*`.

//#region 🧪️Tests
//#endregion 🧪️Tests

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

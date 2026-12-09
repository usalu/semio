//! ✏️ EN 1993 editor windows: the host of the shared windows (outliner, properties, 3D viewport, diagrams, checks) and of the three signature windows (profile, buckling, connection) that the handcrafted modes of [`crate::handcrafted`] arrange.

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📉️buckling/🦀️.rs"]
    pub mod buckling;
    #[path = "🪟️windows/🔩️connection/🦀️.rs"]
    pub mod connection;
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🪪️profile/🦀️.rs"]
    pub mod profile;
    #[path = "🪟️windows/🖐️signature/🦀️.rs"]
    pub mod signature;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
//#endregion 🪢️Mounts

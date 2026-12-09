//! ✏️ EN 1994 editor windows: the host of the shared windows (outliner, properties, 3D viewport, diagrams, checks) and of the three signature windows (composite section, stud layout, composite slab) that the handcrafted modes of [`crate::handcrafted`] arrange.

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🧩️composite/🦀️.rs"]
    pub mod composite;
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🖐️signature/🦀️.rs"]
    pub mod signature;
    #[path = "🪟️windows/🧱️slab/🦀️.rs"]
    pub mod slab;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🔩️studs/🦀️.rs"]
    pub mod studs;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
//#endregion 🪢️Mounts

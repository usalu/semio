//! 👁️ EN 1994 viewer windows: the model and diagrams windows and the three read-only signature windows the three modes of `crate::handcrafted` arrange; ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1 only requires "at least one window" for a viewer packet.

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🖐️signature/🦀️.rs"]
    pub mod signature;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
//#endregion 🪢️Mounts

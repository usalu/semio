//! 🪟️ EN 1992 windows: the standard windows (checks, outliner, properties), the viewport and diagrams windows and the four signature windows (RC section designer, strain and stress block, M–N interaction, crack width panel) the three modes of `crate::handcrafted` arrange.

//#region 🪢️Mounts
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📐️section/🦀️.rs"]
    pub mod section;
    #[path = "🪟️windows/🖐️signature/🦀️.rs"]
    pub mod signature;
    #[path = "🪟️windows/🧮️strain/🦀️.rs"]
    pub mod strain;
    #[path = "🪟️windows/🎯️interaction/🦀️.rs"]
    pub mod interaction;
    #[path = "🪟️windows/〰️crack/🦀️.rs"]
    pub mod crack;
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
//#endregion 🪢️Mounts

//! 🖌️ Lowpoly paint content mutations: edit pixels, resize textures, and apply brush strokes.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod edit_paint_layer {
    #[path = "../🎨️edit-paint-layer/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🎨️edit-paint-layer/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🎨️edit-paint-layer/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod resize_paint_texture {
    #[path = "../🔲️resize-paint-texture/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔲️resize-paint-texture/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔲️resize-paint-texture/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod apply_paint_stroke {
    #[path = "../🖌️apply-paint-stroke/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🖌️apply-paint-stroke/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🖌️apply-paint-stroke/↩️inverse/🦀️.rs"]
    pub mod inverse;
}


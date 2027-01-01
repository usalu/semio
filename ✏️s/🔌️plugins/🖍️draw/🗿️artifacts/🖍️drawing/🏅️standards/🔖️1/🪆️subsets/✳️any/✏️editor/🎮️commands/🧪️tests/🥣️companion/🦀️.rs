//! 🥣️ Companion test crate of `semio-s-artifact-draw-drawing-editor-commands`: the unit laws of the drawing editor commands. The test files stay at their taxonomy nodes and are mounted here in the module nest the parent used.

#![cfg(test)]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;

#[path = "."]
pub mod add_layer {
    #[path = "../../➕️add-layer/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod combine_boolean {
    #[path = "../../🔀️combine-boolean/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod delete_selection {
    #[path = "../../✂️delete-selection/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod edit_selection {
    #[path = "../../🎛️edit-selection/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod edit_selection_panel {
    #[path = "../../🎛️edit-selection/🎚️panel/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod edit_selection_paths {
    #[path = "../../🎛️edit-selection/🪡️paths/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod import_image {
    #[path = "."]
    pub mod place {
        #[path = "../../📥️import-image/🧱️place/🧪️tests/🔬️unit/🦀️.rs"]
        pub mod tests;
    }
    #[path = "."]
    pub mod publication {
        #[path = "../../📥️import-image/🧵️publication/🧪️tests/🦀️.rs"]
        pub mod tests;
    }
    #[path = "../../📥️import-image/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod move_layer {
    #[path = "../../🚚️move-layer/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod nudge_selection {
    #[path = "../../🕹️nudge-selection/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod patch_layer {
    #[path = "../../🩹️patch-layer/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}

#[path = "."]
pub mod edit_stroke_paint {
    #[path = "../../🖌️edit-stroke-paint/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}

#[path = "."]
pub mod artboard {
    #[path = "../../🖼️artboard/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod view_window {
    #[path = "../../🔭️view-window/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod layer_flags {
    #[path = "../../🚩️layer-flags/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}

#[path = "."]
pub mod drawing_creation {
    #[path = "../../🆕️new-drawing/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod edit_selection_text_style {
    #[path = "../../🎛️edit-selection/🔤️text-style/🧪️tests/🦀️.rs"]
    pub mod tests;
}

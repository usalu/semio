//! 🍰️ Companion test crate of `semio-s-artifact-draw-drawing-editor`: the unit laws of the drawing editor commands, clipboard, completion, argument bridge and gesture operation owner outside the shared unit context. The test files stay at their taxonomy nodes and are mounted here in the module nest the parent used.

#![cfg(test)]
#![recursion_limit = "256"]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🌉️args-bridge/🦀️.rs"]
pub mod args_bridge_tests;
#[path = "."]
pub mod child_editor {
    #[path = "../../🪆️child/🧪️tests/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod clipboard_job {
    #[path = "."]
    pub mod metadata {
        #[path = "../../📋️clipboard/🧵️job/📋️metadata/🧪️tests/🔬️unit/🦀️.rs"]
        pub mod tests;
    }
}
#[path = "."]
pub mod completion {
    #[path = "../../📬️completion/🧪️tests/🦀️.rs"]
    pub mod tests;
}
#[path = "../🔬️gesture-operation-owner/🦀️.rs"]
pub mod gesture_operation_owner_tests;
#[path = "."]
pub mod import_job {
    #[path = "../../🎮️commands/📥️import-document/🧵️admission/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
    #[path = "../../🎮️commands/📥️import-image/🧵️stream/🧪️tests/🔬️unit/🦀️.rs"]
    mod paged_import;
}
#[path = "."]
pub mod image_job {
    #[path = "../../🎮️commands/📥️import-image/🧵️admission/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}
#[path = "."]
pub mod region_job {
    #[path = "../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🔬️unit/🦀️.rs"]
    pub mod tests;
}

#[path = "../../🎮️commands/📤️export-document/🧵️export/🧪️tests/🔬️unit/🦀️.rs"]
mod export_work_tests;
#[path = "../🔬️unit-2/🦀️.rs"]
pub mod unit_tests_2;

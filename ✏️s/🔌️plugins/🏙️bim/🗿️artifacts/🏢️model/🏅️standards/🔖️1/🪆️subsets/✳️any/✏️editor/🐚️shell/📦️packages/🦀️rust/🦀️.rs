//! 🐚️ What the host shell of `semio-s-artifact-bim-model` reads beside the command table: the canvas pointer commands, the fault notices and the argument pick lists.

extern crate semio_os_kernel as dsl;
extern crate semio_framework_value_derive as value_derive;

/// 🪞️ The mirrored module nest of this crate, over the files where they lie in the editor.
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "../../../📋️manifest/🗂️picks/🦀️.rs"]
        pub mod picks;
        #[path = "../../../📢️fault-notices/🦀️.rs"]
        pub mod fault_notices;
        #[path = "."]
        pub mod commands {
            #[path = "."]
            pub mod canvas_pointer_down {
                #[path = "../../../🎮️commands/🖱️canvas-pointer-down/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod canvas_pointer_move {
                #[path = "../../../🎮️commands/↔️canvas-pointer-move/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod canvas_pointer_up {
                #[path = "../../../🎮️commands/⬆️canvas-pointer-up/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod canvas_double_click {
                #[path = "../../../🎮️commands/👆️canvas-double-click/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}

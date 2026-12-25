//! ✏️ `stdio.dwg` editors, viewers and examples of both standards.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod dwg_ac1024 {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🧭️edit-rules/🦀️.rs"]
        pub mod edit_rules;
        #[path = "../../🎮️commands/🦀️.rs"]
        pub mod commands;
        #[path = "../../📐️input/🦀️.rs"]
        pub mod input;
        #[path = "../../📏️shapes/🦀️.rs"]
        pub mod shapes;
        #[path = "../../⌨️command-line/🦀️.rs"]
        pub mod command_line;
        #[path = "../../👻️preview/🦀️.rs"]
        pub mod preview;
        #[path = "../../🧠️session/🦀️.rs"]
        pub mod session;
        #[path = "../../🫧️transient/🦀️.rs"]
        pub mod transient;
        #[path = "../../🏷️labels/🦀️.rs"]
        pub mod labels;
        #[path = "../../🕹️interaction/🦀️.rs"]
        pub mod interaction;
        #[path = "../../📤️export/🦀️.rs"]
        pub mod export;
        #[path = "../../📌️panels/🦀️.rs"]
        pub mod panels;
        #[path = "../../📋️clipboard/🦀️.rs"]
        pub mod clipboard;
        #[path = "."]
        pub mod presence {
            #[path = "../../👥️presence/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod config {
            #[path = "../../🎚️config/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "../../🎭️modes/✏️edit/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        #[path = "../../🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod dwg_ac1024 {
        #[path = "../../../👁️viewer/🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../../👁️viewer/🖼️canvas/🦀️.rs"]
        pub mod canvas;
        #[path = "."]
        pub mod presence {
            #[path = "../../../👁️viewer/👥️presence/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod config {
            #[path = "../../../👁️viewer/🎚️config/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod view {
                #[path = "../../../👁️viewer/🎭️modes/👁️view/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        #[path = "../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}

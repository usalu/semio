//! 👁️ DWG AC1024 viewer.

extern crate semio_os_kernel as protocol;

#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod dwg_ac1024 {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;

        #[path = "../../🖼️canvas/🦀️.rs"]
        pub mod canvas;

        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod view {
                #[path = "../../🎭️modes/👁️view/🦀️.rs"]
                mod component;
                pub use component::*;

                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        #[path = "../../🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}

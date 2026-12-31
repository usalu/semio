//! 👁️ remodeling viewer.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod remodeling {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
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
                    pub mod model {
                        #[path = "../../🎭️modes/👁️view/🪟️windows/🧊️model/🦀️.rs"]
                        mod component;
                        pub use component::*;
                        #[path = "../../🎭️modes/👁️view/🪟️windows/🧊️model/🎚️config/🦀️.rs"]
                        pub mod config;
                        #[path = "../../🎭️modes/👁️view/🪟️windows/🧊️model/🏠️preview-cache/🦀️.rs"]
                        pub mod preview_cache;
                    }
                }
            }
        }
    }
}

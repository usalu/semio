//! ✏️ `stdio.gltf` editor, viewer and examples.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod demo {
        #[path = "../../../📚️examples/🎬️demo/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod metabolism {
        #[path = "../../../📚️examples/🌱️metabolism/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod material_balls {
        #[path = "../../../📚️examples/⚪️material-balls/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod figure_skin {
        #[path = "../../../📚️examples/🦴️figure-skin/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod morph_weight {
        #[path = "../../../📚️examples/🫧️morph-weight/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod lights_cameras {
        #[path = "../../../📚️examples/💡️lights-cameras/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod furnished_room {
        #[path = "../../../📚️examples/🛋️furnished-room/🦀️.rs"]
        mod component;
        pub use component::*;
    }
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod gltf {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🎮️commands/🦀️.rs"]
        pub mod commands;
        #[path = "."]
        pub mod panels {
            #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
            pub mod inspection;
        }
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
    pub mod gltf {
        #[path = "../../../👁️viewer/🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../../👁️viewer/🧩️surface/🦀️.rs"]
        pub mod surface;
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
